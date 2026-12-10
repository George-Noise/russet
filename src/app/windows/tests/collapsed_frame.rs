//! Tests of the collapsed AUTO-SIZED windows' window-frame paint (owner
//! report 2026-12-10: collapsing "Tools" or "Palette" grew a few gray pixels
//! sticking out at the strip's left edge).
//!
//! The bug, in one paragraph: egui clamps the title strip's cursor advance to
//! ZERO WIDTH for auto-sized windows (`window.rs::title_ui`, "We may not
//! allocate in the horizontal direction as that would break auto sizing"),
//! and a collapsed window has no body — so the `Resize` container's last
//! content size collapses to ~0 and the window's own AREA rect degenerates to
//! a ~stroke-width sliver, while `title_ui` keeps painting the strip's own
//! fill+stroke rounded rect at the atoms rect (that paint IS the visible
//! strip). The window frame still paints fill+stroke on the sliver — a
//! rounded rect (radius 6) NARROWER than its own corner radius — and that
//! stroke tessellates into a self-intersecting path whose ink sticks out past
//! the strip's rounded corners at the left edge. Pixel-measured headless: the
//! settled area rect was [[8 382] - [10 418]] against the strip's painted
//! [[8 382] - [85 418]]. The fix (`windows.rs::window_frame_unless_collapsed`)
//! suppresses the window frame's paint when the window's animated openness is
//! 0; the strip's own paint carries the same window_fill / window_stroke /
//! rounding, so the collapsed look is unchanged. These tests pin the
//! contract on the exact builders the app runs: NO degenerate painted rect
//! when collapsed, the strip's own paint intact, the normal window frame
//! back when expanded AND while the body animates open.

use super::super::palette_window::{palette_window_builder, palette_window_id};
use super::super::tools_window_builder;
use super::super::tools_window_id;
use super::common::SCREEN;
use eframe::egui::{self, Id, Pos2, Rect};

/// The body every probe window shows: the Tools grid's width — the widest
/// widget the real window has — so the expanded rect mirrors the app's.
fn body_width() -> f32 {
    62.0
}

/// One painted (visible) rect: its rect and the largest corner radius.
/// Invisible rects (transparent fill AND empty stroke — e.g. the strip's own
/// `Frame::NONE` atoms frame) are kept out: they paint nothing and cannot
/// grow pixels. egui nests paint commands (`Shape::Vec`) — collect
/// recursively.
fn painted_rects(output: &egui::FullOutput) -> Vec<(Rect, f32)> {
    fn collect(shape: &egui::Shape, out: &mut Vec<(Rect, f32)>) {
        match shape {
            egui::Shape::Rect(rect_shape) => {
                if rect_shape.fill != egui::Color32::TRANSPARENT || !rect_shape.stroke.is_empty() {
                    let radius = rect_shape
                        .corner_radius
                        .nw
                        .max(rect_shape.corner_radius.ne)
                        .max(rect_shape.corner_radius.sw)
                        .max(rect_shape.corner_radius.se) as f32;
                    out.push((rect_shape.rect, radius));
                }
            }
            egui::Shape::Vec(children) => {
                children.iter().for_each(|child| collect(child, out));
            }
            _ => {}
        }
    }
    let mut rects = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut rects);
    }
    rects
}

/// Seeds the COLLAPSED state the same way the settings-panel test does: the
/// `CollapsingState` egui stores under `<window id> + "collapsing"`.
fn seed_collapsed(ctx: &egui::Context, area_id: Id) {
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ctx,
        area_id.with("collapsing"),
        true,
    );
    state.set_open(false);
    state.store(ctx);
}

/// The two rects coincide (same edges, half-a-point slack for rounding).
fn rects_close(a: Rect, b: Rect) -> bool {
    (a.min.x - b.min.x).abs() < 0.5
        && (a.min.y - b.min.y).abs() < 0.5
        && (a.max.x - b.max.x).abs() < 0.5
        && (a.max.y - b.max.y).abs() < 0.5
}

/// The bug's own signature: a painted rounded rect NARROWER than twice its
/// corner radius. egui's window frame paints one when an auto-sized window
/// is fully collapsed (the ~2-pt area sliver against the 6-pt window
/// rounding), and its stroke tessellates into a self-intersecting path whose
/// ink lands past the strip's rounded corners — the owner's left-edge
/// pixels. Nothing else egui paints for these windows comes close: the
/// strip's rect is ~10× wider than its radius, and every other rect has
/// radius 0 or a normal width.
fn assert_no_degenerate_rect(rects: &[(Rect, f32)]) {
    for (rect, radius) in rects {
        assert!(
            !(*radius > 0.0 && rect.width() < 2.0 * radius),
            "a degenerate rounded rect (width {} < 2 × radius {}) — its stroke \
             bulges past the strip's rounded corners: {rect:?}",
            rect.width(),
            radius
        );
    }
}

/// The strip's OWN paint: a ROUNDED (radius ≥ 4 — the window rounding is 6)
/// rect the size of the strip. The rounding is the discriminator: egui's
/// TOPMOST-window highlight ("`window_highlight_topmost`", `title_ui`'s
/// `active` branch) fills the strip's atoms rect with
/// `widgets.open.weak_bg_fill` through the `Frame::NONE` header frame — but
/// at radius 0 with NO stroke, so a bare size assert would pass on a window
/// whose title frame was suppressed (the first draft of this suite caught
/// exactly that highlight and missed the missing strip background — the
/// owner's V110 regression). The highlight is also TRANSIENT per frame in
/// the app (only while the window is the top layer), never a replacement
/// for the strip's own paint.
fn assert_strip_paint_present(rects: &[(Rect, f32)]) {
    assert!(
        rects.iter().any(|(rect, radius)| {
            *radius >= 4.0 && rect.width() >= 40.0 && rect.height() >= 20.0
        }),
        "the strip's own fill+stroke rounded paint (radius 6, strip-sized) \
         must remain — a radius-0 topmost-highlight fill does not count: \
         {rects:?}"
    );
}

#[test]
fn a_fully_collapsed_tools_window_paints_no_degenerate_window_frame() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    seed_collapsed(&ctx, tools_window_id());

    let mut window_rect = Rect::NOTHING;
    let mut last = None;
    for _ in 0..3 {
        let mut open = true;
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            let shown = tools_window_builder(ctx, &mut open, false).show(ctx, |ui| {
                ui.allocate_exact_size(egui::vec2(body_width(), 10.0), egui::Sense::hover());
            });
            if let Some(shown) = &shown {
                window_rect = shown.response.rect;
            }
        });
        output.textures_delta.clear();
        last = Some(output);
    }
    // The egui-side shape of the bug: the collapsed area rect degenerates to
    // the ~stroke-width sliver (the strip's zero-width advance + no body).
    // Pinned so a future egui bump that heals the sliver reads as an egui
    // change, not as this contract breaking.
    assert!(
        window_rect.width() < 12.0,
        "the collapsed area rect must degenerate to the stroke sliver, got {}",
        window_rect.width()
    );

    let output = last.expect("passes ran");
    let rects = painted_rects(&output);

    assert_no_degenerate_rect(&rects);

    // The strip's own paint IS the visible collapsed strip — it must stay:
    // a fill+stroke ROUNDED rect the size of the strip (its buttons row),
    // not the sliver, not the radius-0 topmost-highlight fill.
    assert_strip_paint_present(&rects);
}

#[test]
fn a_fully_collapsed_palette_window_paints_no_degenerate_window_frame() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    seed_collapsed(&ctx, palette_window_id());

    let mut last = None;
    for _ in 0..3 {
        let mut open = true;
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            palette_window_builder(ctx, &mut open, false).show(ctx, |ui| {
                ui.allocate_exact_size(egui::vec2(body_width(), 10.0), egui::Sense::hover());
            });
        });
        output.textures_delta.clear();
        last = Some(output);
    }
    let output = last.expect("passes ran");
    assert_no_degenerate_rect(&painted_rects(&output));
}

/// The FIRST collapsed-strip cut (owner report 2026-12-10, "V110 стало
/// хуже") suppressed the window frame without giving the Palette window an
/// explicit `.title_frame` — and egui resolves the strip's paint frame as
/// `title_frame.unwrap_or(window_frame)` (`window.rs::show_dyn`), so the
/// strip INHERITED the suppressed `Frame::NONE` and painted NO background:
/// the collapsed window kept only its title text on the desktop (the
/// owner's screenshot: a bare, low-contrast "Palette" label where the white
/// strip should be — with the topmost-highlight fill at best, radius 0 and
/// strokeless; the Tools strip survived because its `tools_title_frame` was
/// already explicit). This pins the missing half of the contract: a fully
/// collapsed Palette still paints its strip's background — the same
/// fill+stroke ROUNDED rect the expanded strip paints. The first draft of
/// this test asserted only "a rect of the strip's size exists" and PASSED on
/// the regression: with the window topmost, `title_ui`'s `active` branch
/// fills the atoms rect with `widgets.open.weak_bg_fill` through the
/// suppressed `Frame::NONE` header frame at radius 0 — a highlight, not the
/// strip. The rounding pin (see [`assert_strip_paint_present`]) closes that
/// hole; this test is RED on the builder without the explicit
/// `.title_frame`.
#[test]
fn a_fully_collapsed_palette_window_still_paints_its_strip_background() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    seed_collapsed(&ctx, palette_window_id());

    let mut last = None;
    for _ in 0..3 {
        let mut open = true;
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            palette_window_builder(ctx, &mut open, false).show(ctx, |ui| {
                ui.allocate_exact_size(egui::vec2(body_width(), 10.0), egui::Sense::hover());
            });
        });
        output.textures_delta.clear();
        last = Some(output);
    }
    let output = last.expect("passes ran");
    let rects = painted_rects(&output);

    assert_strip_paint_present(&rects);
    assert_no_degenerate_rect(&rects);
}

#[test]
fn an_expanded_auto_sized_window_still_paints_its_window_frame() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let mut window_rect = Rect::NOTHING;
    let mut last = None;
    for _ in 0..3 {
        let mut open = true;
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            let shown = tools_window_builder(ctx, &mut open, false).show(ctx, |ui| {
                ui.allocate_exact_size(egui::vec2(body_width(), 10.0), egui::Sense::hover());
            });
            if let Some(shown) = &shown {
                window_rect = shown.response.rect;
            }
        });
        output.textures_delta.clear();
        last = Some(output);
    }
    // The suppression must be collapse-only: expanded, the window frame
    // still paints the window's background+stroke ON the window rect —
    // the look is untouched.
    let output = last.expect("passes ran");
    let rects = painted_rects(&output);
    assert!(
        rects
            .iter()
            .any(|(rect, _)| rects_close(*rect, window_rect)),
        "the window frame's paint must span the window rect {window_rect:?}: {rects:?}"
    );
    assert!(
        window_rect.width() > 60.0,
        "the expanded window keeps its body width, got {}",
        window_rect.width()
    );
}

#[test]
fn the_window_frame_is_back_while_the_body_animates_open() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    seed_collapsed(&ctx, tools_window_id());
    for _ in 0..3 {
        let mut open = true;
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            tools_window_builder(ctx, &mut open, false).show(ctx, |ui| {
                ui.allocate_exact_size(egui::vec2(body_width(), 10.0), egui::Sense::hover());
            });
        });
        output.textures_delta.clear();
    }

    // The expand toggle (the same store the ▼ handler runs through
    // `CollapsingState`): the NEXT pass is mid-animation (openness > 0),
    // the body is reported again — and it needs its window background.
    let mut state =
        egui::collapsing_header::CollapsingState::load(&ctx, tools_window_id().with("collapsing"))
            .expect("the collapse state exists after the collapsed passes");
    state.set_open(true);
    state.store(&ctx);

    let mut body_shown = false;
    let mut window_rect = Rect::NOTHING;
    let mut output = ctx.run_pass(input.clone(), |ctx| {
        let mut open = true;
        let shown = tools_window_builder(ctx, &mut open, false).show(ctx, |ui| {
            ui.allocate_exact_size(egui::vec2(body_width(), 10.0), egui::Sense::hover());
        });
        if let Some(shown) = &shown {
            body_shown = shown.inner.is_some();
            window_rect = shown.response.rect;
        }
    });
    output.textures_delta.clear();

    assert!(body_shown, "the body is reported the frame openness is > 0");
    assert!(
        window_rect.width() >= 12.0,
        "the animating window rect is NOT yet the degenerate sliver, got {}",
        window_rect.width()
    );
    let rects = painted_rects(&output);
    // The window frame is the ONLY all-corners-rounded fill+stroke rect
    // here: while the window is open, `title_ui` squares the strip's BOTTOM
    // corners (`corner_radius.sw/se = 0` when expanded) to merge it with the
    // body, so a sw/se > 0 rect can only be the frame's paint. (Its rect
    // lags the response rect by half the height delta on animating frames —
    // the pivot re-anchor runs in `Area::end` after the paint — so the
    // position is not asserted, only the paint itself.)
    assert!(
        rects
            .iter()
            .any(|(rect, radius)| { rect.intersects(window_rect) && *radius > 0.0 }),
        "the window frame must paint on the animating body: {rects:?}"
    );
    assert_no_degenerate_rect(&rects);
}
