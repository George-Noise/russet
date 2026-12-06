//! Tests of the magnetized tool-settings panel (owner request 2026-11-17):
//! the pure per-tool content decisions, and headless-egui regression tests
//! of the panel builder's magnet semantics — `Window::fixed_pos` re-applies
//! the position on EVERY frame, so no stored area position (a drag, a stale
//! state) can ever win and the panel cannot be detached from the Tools
//! window. Since the owner request 2026-11-19 also the collapse rule: while
//! the Tools window is collapsed to its title bar the panel hides with it.

use super::super::settings_panel::{
    line_settings_ui, settings_panel_shown, shape_settings_ui, tool_has_settings, tool_uses_size,
};
use super::common::{SCREEN, show_once, show_tools_once};
use crate::tools::{LineMode, ShapeKind, ShapeOutline, ShapePaint, Tool, ToolState};
use eframe::egui::{self, Pos2, Rect};

/// Owner request 2026-11-19: while the Tools window is COLLAPSED to its
/// title bar (the collapse button / a title double-click), the magnetized
/// settings panel must hide with it. The guard keys on `Window::show`
/// reporting `inner: None` while collapsed (`window.rs` show-doc: "Returns
/// `Some(InnerResponse { inner: None })` if the window is collapsed") — this
/// pins that semantic to the exact builder the app runs (expanded: a body is
/// reported and the window is taller than its title bar; seeded collapsed via
/// the same `CollapsingState` egui stores under `<window id> + "collapsing"`:
/// NO body and a title-bar-only height), plus the pure decision both ways.
#[test]
fn the_settings_panel_hides_while_the_tools_window_is_collapsed() {
    // The pure decision: the panel needs BOTH a visible tools body AND a
    // tool with settings.
    assert!(settings_panel_shown(true, Tool::Brush));
    assert!(
        !settings_panel_shown(false, Tool::Brush),
        "collapsed: no panel"
    );
    assert!(
        !settings_panel_shown(true, Tool::Pencil),
        "no settings: no panel"
    );

    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };

    // Expanded (egui default): a body IS reported, the window is taller
    // than its title bar. Three passes — egui sizes a fresh window on the
    // frame after its first layout, so the settled geometry is asserted.
    let expanded_ctx = egui::Context::default();
    for _ in 0..3 {
        let (rect, body) = show_tools_once(&expanded_ctx, &input);
        assert!(body, "the expanded Tools window must report a body");
        assert!(rect.height() > 60.0, "expanded height {}", rect.height());
    }

    // Seeded COLLAPSED: NO body is reported and the window shrinks to its
    // title bar — the exact condition the panel guard hides on.
    let collapsed_ctx = egui::Context::default();
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        &collapsed_ctx,
        super::super::tools_window_id().with("collapsing"),
        true,
    );
    state.set_open(false);
    state.store(&collapsed_ctx);
    for _ in 0..3 {
        let (rect, body) = show_tools_once(&collapsed_ctx, &input);
        assert!(!body, "the collapsed Tools window must report NO body");
        assert!(rect.height() < 60.0, "collapsed height {}", rect.height());
    }
}

#[test]
fn size_is_shown_only_for_the_size_affected_tools() {
    assert!(tool_uses_size(Tool::Brush));
    assert!(tool_uses_size(Tool::Eraser));
    assert!(tool_uses_size(Tool::Line));
    assert!(tool_uses_size(Tool::Shape));
    // The others get NO slider, not a disabled one (owner request
    // 2026-11-17).
    assert!(!tool_uses_size(Tool::Pencil));
    assert!(!tool_uses_size(Tool::Eyedropper));
    assert!(!tool_uses_size(Tool::Text));
}

#[test]
fn pencil_and_eyedropper_draw_no_settings_panel() {
    for tool in [Tool::Pencil, Tool::Eyedropper] {
        assert!(!tool_has_settings(tool), "{tool:?} must show no panel");
    }
    for tool in [
        Tool::Brush,
        Tool::Eraser,
        Tool::Line,
        Tool::Shape,
        Tool::Text,
    ] {
        assert!(tool_has_settings(tool), "{tool:?} must show the panel");
    }
}

#[test]
fn the_settings_panel_follows_its_fixed_pos_every_frame() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let settled = show_once(&ctx, &input, Pos2::new(20.0, 30.0));
    let _ = show_once(&ctx, &input, Pos2::new(20.0, 30.0));

    // The magnet: even though the area state now carries the old position,
    // the builder's `fixed_pos` wins — the panel lands exactly where the
    // next position says, so it can never be dragged off the Tools window.
    let moved = show_once(&ctx, &input, Pos2::new(500.0, 300.0));
    assert_eq!(moved.min, Pos2::new(500.0, 300.0));
    assert_eq!(
        moved.size(),
        settled.size(),
        "the panel size must not change with the position"
    );
}

/// The Shape panel's MODE radio rule (owner request 2026-11-20: the V51
/// toggle pair — whose "both on" state was reachable only by a hidden
/// second click — became a THREE-way radio over [`ShapePaint`]): clicking
/// a radio selects it (assignment — no helper anymore), so EXACTLY one of
/// Fill / Outline / Fill+Outline is ever active and a shape always paints
/// something by construction. The pure halves the radio drives live on the
/// enum ([`ShapePaint::fills`] / [`ShapePaint::outlines`], tested in
/// `tools/tests.rs`) and the gesture start consumes them (tested in
/// `preview/tests.rs`); this test pins the STARTUP pick: the default is
/// Outline, exactly what the old checkboxes' default state was.
#[test]
fn the_shape_paint_radio_starts_on_outline_and_stays_single() {
    let tools = crate::tools::ToolState::new();
    assert_eq!(tools.shape_paint, ShapePaint::Outline);
    assert!(tools.shape_paint.outlines() && !tools.shape_paint.fills());
    // Selecting any radio keeps EXACTLY one active — the click handler is
    // a plain assignment, so the invariant "one of three" is the enum's by
    // construction; assert the handler's exact shape on all three choices.
    for pick in [
        ShapePaint::Fill,
        ShapePaint::Outline,
        ShapePaint::FillOutline,
    ] {
        let mut tools = crate::tools::ToolState::new();
        tools.shape_paint = pick; // the exact assignment the click runs
        assert_eq!(tools.shape_paint, pick);
        assert!(tools.shape_paint.fills() || tools.shape_paint.outlines());
    }
}

/// The Shape panel's PLACEMENT radio rule (owner request 2026-11-20, the
/// second three-way radio): three outline placements — outside the two
/// mouse points / centered (exactly the old look) / inside them — clicking
/// a radio selects it (the same assignment semantics as the paint radio).
/// This test pins the STARTUP pick (Center — nothing changes for existing
/// gestures until the owner picks a mode) and the assignment on all three
/// choices.
#[test]
fn the_shape_outline_radio_starts_centered_and_stays_single() {
    let tools = crate::tools::ToolState::new();
    assert_eq!(tools.shape_outline, ShapeOutline::Center);
    // Selecting any radio keeps EXACTLY one active — the click handler is
    // a plain assignment; assert the handler's exact shape on all three.
    for pick in [
        ShapeOutline::Outside,
        ShapeOutline::Center,
        ShapeOutline::Inside,
    ] {
        let mut tools = crate::tools::ToolState::new();
        tools.shape_outline = pick; // the exact assignment the click runs
        assert_eq!(tools.shape_outline, pick);
    }
}

/// The Shape panel's three icon rows (owner requests 2026-11-20) render
/// COMPACT headless — the exact `shape_settings_ui` the app runs, atlas
/// omitted (the buttons draw without icons the same way the Tools window
/// does before the atlas lands). A leaked width/height (egui's 340-pt
/// default window width, the 800-pt screen) fails here.
#[test]
fn the_shape_rows_render_compact_headless() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let mut rect = Rect::NOTHING;
    // Two passes: egui settles an area's geometry on the second one.
    for _ in 0..2 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            let mut tools = crate::tools::ToolState::new();
            tools.tool = Tool::Shape;
            egui::Area::new(egui::Id::unique("shape_rows_probe"))
                .fixed_pos(Pos2::ZERO)
                .show(ctx, |ui| {
                    let min = ui.cursor().min;
                    shape_settings_ui(ui, &mut tools, &None);
                    rect = Rect::from_min_size(min, ui.min_size());
                });
        });
        output.textures_delta.clear();
    }
    // Three 28-pt button rows + the two group gaps (the KIND pair, the
    // three-button MODE radio and the three-button PLACEMENT radio —
    // owner requests 2026-11-20): 3 × 28 + 2 × (9 gap + 3 spacing) = 108.
    // Nothing near a full window.
    assert!(rect.height() < 120.0, "shape rows height {}", rect.height());
    assert!(rect.width() < 110.0, "shape rows width {}", rect.width());
}

/// The Shape panel's SPACING rule (owner request 2026-11-20): within a row
/// the buttons sit EXACTLY the Tools window's element gap apart
/// horizontally, and the rows sit FURTHER apart vertically so the three
/// groups read as groups. Measured on the REAL rects `shape_settings_ui`
/// lays out — the 28×28 button squares the panel itself paints (headless,
/// no atlas: geometry only, and egui paints nothing on an area's first
/// pass, so the settled LAST pass is read).
#[test]
fn the_shape_panel_buttons_sit_a_tools_grid_gap_apart_horizontally_and_further_apart_vertically() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let mut rects: Vec<Rect> = Vec::new();
    for _ in 0..3 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            let mut tools = crate::tools::ToolState::new();
            tools.tool = Tool::Shape;
            egui::Area::new(egui::Id::unique("shape_gaps_probe"))
                .fixed_pos(Pos2::ZERO)
                .show(ctx, |ui| {
                    shape_settings_ui(ui, &mut tools, &None);
                });
        });
        output.textures_delta.clear();
        // The buttons are the only 28×28 squares the panel paints (each
        // button adds a fill AND a stroke rect over the same rect — the
        // exact-equality dedupe keeps one). egui nests paint commands
        // (`Shape::Vec`) — collect recursively.
        fn button_rects(shape: &egui::Shape, out: &mut Vec<Rect>) {
            match shape {
                egui::Shape::Rect(rect_shape) => {
                    let r = rect_shape.rect;
                    if r.width() == super::super::TOOL_BUTTON_PT
                        && r.height() == super::super::TOOL_BUTTON_PT
                        && !out.contains(&r)
                    {
                        out.push(r);
                    }
                }
                egui::Shape::Vec(children) => {
                    children.iter().for_each(|c| button_rects(c, out));
                }
                _ => {}
            }
        }
        rects.clear();
        for clipped in &output.shapes {
            button_rects(&clipped.shape, &mut rects);
        }
    }
    // 2 KIND + 3 MODE + 3 PLACEMENT buttons.
    assert_eq!(rects.len(), 8, "the panel's button squares: {rects:?}");

    // Group the rects into ROWS (a row shares its top edge).
    let mut rows: Vec<Vec<Rect>> = Vec::new();
    for r in rects {
        match rows.last_mut() {
            Some(row) if (row[0].top() - r.top()).abs() < 0.5 => row.push(r),
            _ => rows.push(vec![r]),
        }
    }
    assert_eq!(rows.len(), 3, "KIND, MODE and PLACEMENT rows: {rows:?}");

    // Horizontally: every in-row gap is EXACTLY the Tools window's grid
    // gap (the owner: "exactly the same as the gap between the elements in the
    // Tools window") — the 28-pt buttons and the shared TOOL_GRID_GAP.
    for row in &rows {
        assert!(
            row.len() == 2 || row.len() == 3,
            "the KIND row has 2 buttons, the others 3: {row:?}"
        );
        for pair in row.windows(2) {
            let gap = pair[1].left() - pair[0].right();
            assert!(
                (gap - super::super::TOOL_GRID_GAP).abs() < 0.5,
                "in-row horizontal gap {gap} must be the Tools grid gap {}",
                super::super::TOOL_GRID_GAP
            );
        }
    }

    // Vertically: the rows sit FURTHER apart than the buttons do within a
    // row — the item spacing's y half plus SHAPE_GROUP_GAP, a step above
    // the 6-pt horizontal gap so the groups read apart.
    for pair in rows.windows(2) {
        let gap = pair[1][0].top() - pair[0][0].bottom();
        assert!(
            (gap - (3.0 + super::super::SHAPE_GROUP_GAP)).abs() < 0.5,
            "the row gap {gap} must be 3-pt item spacing + SHAPE_GROUP_GAP {}",
            super::super::SHAPE_GROUP_GAP
        );
        assert!(
            gap > super::super::TOOL_GRID_GAP,
            "the vertical gap {gap} must read further apart than the {}-pt horizontal one",
            super::super::TOOL_GRID_GAP
        );
    }
}

/// The Line panel's radio rule (owner request 2026-11-20): the word "Mode"
/// radio became two icon buttons in the Tools window's style; the click
/// handler is the same plain assignment the Shape radios run. This test
/// pins the STARTUP pick (Straight — nothing changes for existing
/// gestures) and the assignment on both choices.
#[test]
fn the_line_mode_radio_starts_straight_and_stays_single() {
    let tools = crate::tools::ToolState::new();
    assert_eq!(tools.line_mode, LineMode::Straight);
    // Selecting any radio keeps EXACTLY one active — the click handler is
    // a plain assignment; assert the handler's exact shape on all three
    // (owner request 2026-12-05 added the Bezier).
    for pick in [LineMode::Straight, LineMode::Curve, LineMode::Bezier] {
        let mut tools = crate::tools::ToolState::new();
        tools.line_mode = pick; // the exact assignment the click runs
        assert_eq!(tools.line_mode, pick);
    }
    // The CAP checkboxes (owner request 2026-12-05) start with BOTH caps
    // rounded — the fully-rounded look every earlier version drew.
    assert!(tools.line_caps.start && tools.line_caps.end);
}

/// The TESTING diameter-circle checkbox (owner request 2026-11-21): the
/// Shape panel shows it ONLY for the Ellipse kind — the rectangle's Shift
/// rule is untouched, so the toggle must not tempt anyone into reading it
/// through the rectangle. No dead controls: with the Rectangle kind the
/// row does not exist at all (the Size-slider rule), and the startup state
/// is ON while the feature is under test.
#[test]
fn the_diameter_circle_checkbox_shows_only_for_the_ellipse_kind() {
    fn painted_texts(kind: ShapeKind) -> Vec<String> {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            ..egui::RawInput::default()
        };
        let mut texts: Vec<String> = Vec::new();
        fn collect_texts(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(text) => out.push(text.galley.job.text.clone()),
                egui::Shape::Vec(children) => {
                    children.iter().for_each(|c| collect_texts(c, out));
                }
                _ => {}
            }
        }
        // Three passes: egui paints real shapes from the second pass on and
        // settles fresh-area geometry on the frame after the first layout —
        // the LAST pass is read.
        for _ in 0..3 {
            let mut output = ctx.run_pass(input.clone(), |ctx| {
                let mut tools = crate::tools::ToolState::new();
                tools.shape_kind = kind;
                egui::Area::new(egui::Id::unique("diameter_checkbox_probe"))
                    .fixed_pos(Pos2::ZERO)
                    .show(ctx, |ui| {
                        shape_settings_ui(ui, &mut tools, &None);
                    });
            });
            output.textures_delta.clear();
            texts.clear();
            for clipped in &output.shapes {
                collect_texts(&clipped.shape, &mut texts);
            }
        }
        texts
    }

    let tools = crate::tools::ToolState::new();
    assert!(
        tools.shape_diameter_circle,
        "the feature starts ON while under test"
    );

    let ellipse = painted_texts(ShapeKind::Ellipse);
    assert!(
        ellipse.iter().any(|t| t.contains("Diameter circle")),
        "the checkbox shows for the Ellipse kind: {ellipse:?}"
    );
    let rectangle = painted_texts(ShapeKind::Rectangle);
    assert!(
        rectangle.iter().all(|t| !t.contains("Diameter circle")),
        "no diameter checkbox through the rectangle: {rectangle:?}"
    );
}

/// The Line panel's ONE icon row renders COMPACT headless — the exact
/// `line_settings_ui` the app runs, atlas omitted (the Shape rows test's
/// rule). Straight mode: the two 28-pt buttons only (2 × 28 + the 6-pt gap
/// = 62 wide). Curve mode: the same row PLUS the two hint lines — taller,
/// still nothing near a full window.
#[test]
fn the_line_rows_render_compact_headless() {
    fn line_row_rect(mode: LineMode) -> Rect {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            ..egui::RawInput::default()
        };
        let mut rect = Rect::NOTHING;
        // Two passes: egui settles an area's geometry on the second one.
        for _ in 0..2 {
            let mut output = ctx.run_pass(input.clone(), |ctx| {
                let mut tools = crate::tools::ToolState::new();
                tools.tool = Tool::Line;
                tools.line_mode = mode;
                egui::Area::new(egui::Id::unique("line_rows_probe"))
                    .fixed_pos(Pos2::ZERO)
                    .show(ctx, |ui| {
                        let min = ui.cursor().min;
                        line_settings_ui(ui, &mut tools, &None);
                        rect = Rect::from_min_size(min, ui.min_size());
                    });
            });
            output.textures_delta.clear();
        }
        rect
    }
    // Owner request 2026-12-05: the mode row holds THREE buttons and a
    // second row (the two cap checkbox-buttons) sits under it — straight
    // mode = the two rows only.
    let straight = line_row_rect(LineMode::Straight);
    assert!(
        straight.width() < 110.0,
        "straight rows width {}",
        straight.width()
    );
    assert!(
        straight.height() > 50.0 && straight.height() < 100.0,
        "straight rows height {}",
        straight.height()
    );
    let curve = line_row_rect(LineMode::Curve);
    assert!(
        curve.height() > straight.height(),
        "the Curve hints must add height under the same rows"
    );
    assert!(
        curve.height() < 160.0,
        "curve rows height {}",
        curve.height()
    );
}

/// The Line panel's SPACING rule (owner request 2026-11-20 — "the same in
/// style and spacing" as the Shape panel): within the row the two buttons
/// sit EXACTLY the Tools window's element gap apart horizontally. Measured
/// on the REAL rects `line_settings_ui` lays out — the 28×28 button squares
/// the panel itself paints (headless, no atlas: geometry only, and egui
/// paints nothing on an area's first pass, so the settled LAST pass is
/// read).
#[test]
fn the_line_panel_buttons_sit_a_tools_grid_gap_apart_horizontally() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let mut rects: Vec<Rect> = Vec::new();
    for _ in 0..3 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            let mut tools = crate::tools::ToolState::new();
            tools.tool = Tool::Line;
            egui::Area::new(egui::Id::unique("line_gaps_probe"))
                .fixed_pos(Pos2::ZERO)
                .show(ctx, |ui| {
                    line_settings_ui(ui, &mut tools, &None);
                });
        });
        output.textures_delta.clear();
        // The buttons are the only 28×28 squares the panel paints (each
        // button adds a fill AND a stroke rect over the same rect — the
        // exact-equality dedupe keeps one). egui nests paint commands
        // (`Shape::Vec`) — collect recursively.
        fn button_rects(shape: &egui::Shape, out: &mut Vec<Rect>) {
            match shape {
                egui::Shape::Rect(rect_shape) => {
                    let r = rect_shape.rect;
                    if r.width() == super::super::TOOL_BUTTON_PT
                        && r.height() == super::super::TOOL_BUTTON_PT
                        && !out.contains(&r)
                    {
                        out.push(r);
                    }
                }
                egui::Shape::Vec(children) => {
                    children.iter().for_each(|c| button_rects(c, out));
                }
                _ => {}
            }
        }
        rects.clear();
        for clipped in &output.shapes {
            button_rects(&clipped.shape, &mut rects);
        }
    }
    // Owner request 2026-12-05: THREE mode buttons in the first row and
    // the TWO cap checkbox-buttons in the second (after the group gap) —
    // every row's in-row gap is the Tools grid gap.
    assert_eq!(rects.len(), 5, "the Line panel's button squares: {rects:?}");
    rects.sort_by_key(|r| (r.top().round() as i64, r.left().round() as i64));
    let (mode_row, cap_row) = rects.split_at(3);
    for row in [mode_row, cap_row] {
        let gap = row[1].left() - row[0].right();
        assert!(
            (gap - super::super::TOOL_GRID_GAP).abs() < 0.5,
            "in-row horizontal gap {gap} must be the Tools grid gap {}",
            super::super::TOOL_GRID_GAP
        );
    }
    assert!(
        (mode_row[2].left() - mode_row[1].right() - super::super::TOOL_GRID_GAP).abs() < 0.5,
        "the mode row's second gap too"
    );
    assert!(
        cap_row[0].top() > mode_row[0].bottom(),
        "the cap row sits BELOW the mode row (the group gap)"
    );
}

#[test]
fn the_settings_panel_hugs_its_content() {
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let mut rect = Rect::NOTHING;
    // egui sizes a fresh window on the frame after its first layout, so
    // run three passes and assert the settled geometry.
    for _ in 0..3 {
        rect = show_once(&ctx, &input, Pos2::new(20.0, 30.0));
    }
    // One label is ~20 pt tall; egui's 420-pt default outer height (or
    // anything near the 800-pt screen) means the window did NOT hug its
    // content.
    assert!(rect.height() < 100.0, "panel height {}", rect.height());
    // The default outer width is 340 pt; anything screen-wide means a
    // first-pass available-width leak.
    assert!(rect.width() < 400.0, "panel width {}", rect.width());
}

#[test]
fn the_tolerance_block_is_the_fill_panels_knob() {
    // Owner request 2026-11-23: the Fill panel's slider — the Size block's
    // look, functioning as the flood threshold in percent (the users' unit).
    let ctx = egui::Context::default();
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..egui::RawInput::default()
    };
    let mut tools = ToolState::new();
    tools.flood_tolerance_pct = 40;
    let mut labels = Vec::new();
    for _ in 0..2 {
        let mut output = ctx.run_pass(input.clone(), |ctx| {
            egui::Area::new(egui::Id::unique("fill_tolerance_probe"))
                .fixed_pos(Pos2::ZERO)
                .show(ctx, |ui| {
                    super::super::settings_panel::tolerance_block_ui(ui, &mut tools);
                });
        });
        labels = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => Some(text.galley.text().to_string()),
                _ => None,
            })
            .collect();
        output.textures_delta.clear();
    }
    assert!(
        labels.iter().any(|t| t == "Tolerance"),
        "the block labels itself, texts: {labels:?}"
    );
    // The number box carries the % suffix (the unit is FOR PEOPLE).
    assert!(
        labels.iter().any(|t| t.ends_with('%')),
        "the value renders with the percent sign, texts: {labels:?}"
    );
    // The startup value survived the passes untouched.
    assert_eq!(tools.flood_tolerance_pct, 40);
}
