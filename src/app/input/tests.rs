use super::*;

use crate::app::App;
use crate::selection::Region;
use eframe::egui::pos2;

/// The alpha of the active layer's pixel (the paste/cut probes read it).
fn alpha_at(app: &App, x: u32, y: u32) -> u8 {
    app.layers
        .active()
        .pixmap()
        .pixel(x, y)
        .expect("in bounds")
        .alpha()
}

#[test]
fn pointer_moves_extract_only_move_events_in_order() {
    let events = vec![
        egui::Event::PointerMoved(Pos2::new(1.0, 2.0)),
        egui::Event::PointerGone,
        egui::Event::PointerMoved(Pos2::new(3.0, 4.0)),
        egui::Event::Text("x".into()),
    ];
    assert_eq!(
        pointer_move_positions(&events),
        vec![Pos2::new(1.0, 2.0), Pos2::new(3.0, 4.0)]
    );
}

#[test]
fn a_frame_without_moves_yields_an_empty_stream() {
    assert!(pointer_move_positions(&[egui::Event::PointerGone]).is_empty());
    assert!(pointer_move_positions(&[]).is_empty());
}

#[test]
fn the_platform_clipboard_combos_arrive_as_dedicated_events() {
    // egui-winit (clipboard_shortcuts, ON by default) converts Ctrl+C/X/V
    // into `Event::Copy` / `Event::Cut` / `Event::Paste` and swallows the
    // Key events — the ops must run off the dedicated events (owner bug
    // report 2026-11-20: the combos never fired through consume_key).
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );

    let ctx = egui::Context::default();
    let input = egui::RawInput::default();
    let mut output = ctx.run_pass(input.clone(), |ctx| {
        ctx.input_mut(|i| i.events.push(egui::Event::Copy));
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();
    assert!(app.clipboard.is_some(), "Event::Copy runs the copy op");

    let mut output = ctx.run_pass(input.clone(), |ctx| {
        ctx.input_mut(|i| i.events.push(egui::Event::Cut));
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();
    assert_eq!(alpha_at(&app, 15, 15), 0, "Event::Cut erased the square");

    let mut output = ctx.run_pass(input, |ctx| {
        ctx.input_mut(|i| i.events.push(egui::Event::Paste("os text".into())));
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();
    assert!(
        app.layers.active().pixmap().data().iter().any(|&b| b != 0),
        "Event::Paste stamped the clipboard back"
    );
}

#[test]
fn a_plain_ctrl_c_key_event_runs_the_copy() {
    // The egui-winit clipboard-shortcuts conversion is DISABLED (owner
    // decision 2026-11-20 — NativeOptions::clipboard_shortcuts = false),
    // so the native combos arrive as plain Key events and consume_key
    // must see them (this used to be impossible while the conversion was
    // ON: egui-winit swallowed the Key event after pushing Event::Copy).
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );
    assert!(app.clipboard.is_none(), "nothing copied yet");

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::C,
                physical_key: Some(egui::Key::C),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(app.clipboard.is_some(), "the Key combo ran the copy op");
}

#[test]
fn a_key_op_wins_over_its_dedicated_twin_in_one_pass() {
    // The web backend can carry the same gesture twice in one frame (the
    // keydown's Key event AND the browser copy event's dedicated
    // Event::Copy) — at most ONE op must run. The signal is a TRANSLUCENT
    // paste: one stamp over the transparent layer leaves the source's
    // alpha (128), a double stamp would compound it (~192).
    let mut app = App::new_headless();
    if let Some(half) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 128) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = half;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );
    app.copy_selection();
    assert!(app.clipboard.is_some(), "the clipboard seeded");

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::V,
                physical_key: Some(egui::Key::V),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            });
            i.events.push(egui::Event::Paste("os text".into()));
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    let bounds = app.selection.bounds().expect("the paste selected its rect");
    let pixel = app
        .layers
        .active()
        .pixmap()
        .pixel(bounds.x as u32 + 1, bounds.y as u32 + 1)
        .expect("in bounds");
    assert_eq!(
        pixel.red(),
        127,
        "exactly ONE paste ran despite both channels carrying the gesture (the headless layer is WHITE — the half-alpha black halves it once; a second stamp would blend it to ~190)"
    );
}

// -----------------------------------------------------------------------
// The selection-clipped freehand commit (owner request 2026-11-21): the
// gesture snapshots the mask at press (`stroke_clip`) and both paint
// paths transfer only masked pixels — the press dot and the frame's
// smoothed pieces alike.
// -----------------------------------------------------------------------

/// An app with a half-canvas selection and a brush stroke in flight at
/// (20, 20) — the state the press sets up, minus the egui plumbing.
fn stroking_app() -> (App, crate::selection::Mask) {
    let mut app = App::new_headless();
    let (w, h) = (app.canvas.width, app.canvas.height);
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(0.0, 0.0),
            b: pos2(20.0, h as f32),
        }),
        w,
        h,
    );
    let mask = app.selection.build_mask(w, h).expect("non-empty selection");
    app.tools.tool = Tool::Brush;
    app.tools.size = 4.0;
    app.tools.primary = Color32::BLACK;
    app.stroke_paint = Some(app.tools.primary);
    app.stroke_trail = PencilTrail::starting_from(pencil_pixel(pos2(20.0, 20.0)));
    (app, mask)
}

#[test]
fn the_press_dot_and_smoothed_pieces_confine_to_the_selection() {
    let (mut app, mask) = stroking_app();
    app.stroke_clip = Some(mask);

    // The press dot OUTSIDE the selection: nothing changes...
    let slate = app
        .layers
        .active()
        .pixmap()
        .pixel(30, 20)
        .expect("in bounds");
    app.paint_segment(pos2(30.0, 20.0), pos2(30.0, 20.0));
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(30, 20)
            .expect("in bounds"),
        slate,
        "the press dot outside the selection must not paint"
    );

    // ...and a frame's smoothed pieces crossing the edge paint only inside.
    let pieces = [SmoothPiece::Line {
        from: pos2(6.0, 20.0),
        to: pos2(34.0, 20.0),
    }];
    app.paint_smooth_pieces(&pieces, None);
    for x in [21, 27, 33] {
        assert_eq!(
            app.layers
                .active()
                .pixmap()
                .pixel(x, 20)
                .expect("in bounds"),
            slate,
            "outside the selection must stay untouched at {x}"
        );
    }
    assert!(
        app.layers
            .active()
            .pixmap()
            .pixel(10, 20)
            .expect("in bounds")
            .alpha()
            > 0,
        "inside the selection the stroke paints"
    );
}

/// The owner's bug report 2026-11-23: with a semi-transparent brush color
/// the stroke's joint circles turned LESS transparent than the stroke body.
/// Every frame rasterizes its pieces as an independent tiny-skia stroke —
/// the new frame's start cap and the press dot sat exactly on the previous
/// frame's end cap, and premultiplied source-over stacked the alpha at
/// every overlap (α 0.5 twice ≈ 0.75). The gesture must composite the whole
/// stroke ONCE, so a joint pixel is indistinguishable from the body.
#[test]
fn translucent_brush_joints_match_the_stroke_body() {
    let mut app = App::new_headless();
    let color = Color32::from_rgba_unmultiplied(10, 20, 30, 128);
    app.tools.tool = Tool::Brush;
    app.tools.size = 8.0;
    app.tools.primary = color;
    app.stroke_button = Some(PointerButton::Primary);
    app.is_stroking = true;
    app.stroke_paint = Some(color);

    // The gesture: the press dot, then two drag frames whose pieces share
    // the midpoint (60, 50) — the second frame's start cap disc overlaps
    // the first frame's end cap disc (and the dot) exactly.
    app.paint_segment(pos2(50.0, 50.0), pos2(50.0, 50.0));
    app.paint_smooth_pieces(
        &[SmoothPiece::Line {
            from: pos2(50.0, 50.0),
            to: pos2(60.0, 50.0),
        }],
        None,
    );
    app.paint_smooth_pieces(
        &[SmoothPiece::Line {
            from: pos2(60.0, 50.0),
            to: pos2(70.0, 50.0),
        }],
        None,
    );

    let layer = app.layers.active().pixmap();
    let pixel = |x: i32, y: i32| {
        layer
            .pixel(x as u32, y as u32)
            .expect("in bounds")
            .demultiply()
    };
    let body = pixel(55, 50);
    let joint = pixel(60, 50);
    let press = pixel(50, 50);
    assert_eq!(
        (joint.red(), joint.green(), joint.blue(), joint.alpha()),
        (body.red(), body.green(), body.blue(), body.alpha()),
        "the joint circle must be indistinguishable from the stroke body"
    );
    assert_eq!(
        (press.red(), press.green(), press.blue(), press.alpha()),
        (body.red(), body.green(), body.blue(), body.alpha()),
        "the press dot must not darken under the first frame's cap"
    );
}

#[test]
fn a_stroke_without_a_selection_paints_everywhere() {
    let (mut app, _) = stroking_app();
    // No selection: `stroke_clip` stays None — the direct fast path.
    app.paint_segment(pos2(30.0, 20.0), pos2(30.0, 20.0));
    assert!(
        app.layers
            .active()
            .pixmap()
            .pixel(30, 20)
            .expect("in bounds")
            .alpha()
            > 0,
        "without a selection the press dot paints anywhere"
    );
}

#[test]
fn a_fill_inside_the_cut_hole_survives_and_paints() {
    // Owner bug report 2026-11-23: after a select + cut the hole's pixels
    // are fully transparent, and a fill click inside it CRASHED the app.
    // The exact steps: paint an opaque square, select it, cut, fill.
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        app.canvas.width,
        app.canvas.height,
    );
    app.cut_selection();
    assert_eq!(alpha_at(&app, 15, 15), 0, "the hole is fully transparent");

    // The fill click inside the hole (the primary black): the same steps
    // handle_fill_input runs.
    let seed = (15i64, 15i64);
    let color = app.tools.primary;
    let clip = app.selection_clip();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), seed, tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    assert!(!spans.is_empty(), "the flood reaches the hole");
    let bounds = app.paint_flood_spans(&spans, color, clip.as_ref());
    let (x, y) = (bounds.0.max(0) as u32, bounds.1.max(0) as u32);
    let (w, h) = (bounds.2 as u32, bounds.3 as u32);
    app.composite_dirty(x, y, w, h);
    app.sync_texture(x, y, w, h);
    // The hole is now painted with the primary color (black, opaque).
    assert_eq!(alpha_at(&app, 15, 15), 255, "the fill paints the hole");
    let px = app
        .layers
        .active()
        .pixmap()
        .pixel(15, 15)
        .expect("in bounds");
    assert_eq!((px.red(), px.green(), px.blue()), (0, 0, 0));
}

#[test]
fn a_translucent_fill_reaches_transparent_pixels() {
    // The neighbor case the owner asked to test ("test the other
    // possible bugs nearby"): a TRANSLUCENT fill over the fully
    // transparent pixels a cut leaves. The blend runs in premultiplied
    // space — egui's Color32 stores premultiplied bytes
    // (from_rgba_unmultiplied(255, 0, 0, 128) gives r() = 128), so the
    // half-alpha red lands as premultiplied (128, 0, 0, 128) and the
    // `from_rgba` validation can never reject a real color. This locks
    // the behavior in (a naive straight-space mix would double-blend it).
    let mut app = App::new_headless();
    app.tools.primary = eframe::egui::Color32::from_rgba_unmultiplied(255, 0, 0, 128);
    // A fully transparent destination: the same state a cut leaves.
    if let Some(clear) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 0) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 5..25 {
            for x in 5..25 {
                layer.pixels_mut()[y as usize * stride + x as usize] = clear;
            }
        }
    }
    let seed = (15i64, 15i64);
    let clip = app.selection_clip();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), seed, tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    let bounds = app.paint_flood_spans(&spans, app.tools.primary, clip.as_ref());
    assert!(bounds.2 > 0, "the flood wrote something");
    let px = app
        .layers
        .active()
        .pixmap()
        .pixel(15, 15)
        .expect("in bounds");
    assert_eq!(
        (px.red(), px.green(), px.blue(), px.alpha()),
        (128, 0, 0, 128),
        "half-alpha red lands premultiplied, not skipped"
    );
}

#[test]
fn a_flood_entirely_outside_the_selection_paints_nothing_and_survives() {
    // THE OWNER'S CRASH: after a cut the selection stays around the hole,
    // but the hole is INVISIBLE on screen (the canvas shows white beneath
    // the transparent pixels — the same white as the background). A fill
    // click that lands on the surrounding white floods EVERY white pixel,
    // the mask skips them all, and the bbox arithmetic
    // `i64::MIN - i64::MAX` used to overflow → debug panic → the app
    // died. Two layers of defense: the click gate
    // ([`App::fill_click_inside_selection`]) now stops such a click before
    // the flood, and this test pins the deeper layer — a zero written-bbox
    // (the sentinel (0, 0, 0, 0)) plus the caller's early return — so a
    // future regression cannot reintroduce the overflow.
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    // The selection sits over the square; the fill click happens on the
    // white background far away (e.g. (80, 80)) — the flood spreads over
    // every white pixel, ALL of them outside the mask.
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        app.canvas.width,
        app.canvas.height,
    );
    let clip = app.selection_clip();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), (80, 80), tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    assert!(!spans.is_empty(), "the white flood is huge");
    let bounds = app.paint_flood_spans(&spans, app.tools.primary, clip.as_ref());
    assert_eq!(
        bounds,
        (0, 0, 0, 0),
        "every pixel masked out — the sentinel zero bbox"
    );
    // The canvas is untouched: the square's pixels stay exactly as they were.
    assert_eq!(alpha_at(&app, 15, 15), 255, "the square survived");
}

#[test]
fn a_fill_click_outside_an_active_selection_never_fires() {
    // Owner request 2026-11-23: "if even one pixel is selected the fill
    // must only fire inside the selection". The gate rejects a click
    // whose seed lies outside an active selection — before ANY flood runs,
    // so a mis-click (the one that caused the cut-hole crash) neither
    // paints nor records a node. No selection = the fill fires anywhere.
    let mut app = App::new_headless();
    if let Some(black) = tiny_skia::PremultipliedColorU8::from_rgba(0, 0, 0, 255) {
        let layer = app.layers.active_mut().pixmap_mut();
        let stride = layer.width() as usize;
        for y in 10..30 {
            for x in 10..30 {
                layer.pixels_mut()[y as usize * stride + x as usize] = black;
            }
        }
    }
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        app.canvas.width,
        app.canvas.height,
    );
    let clip = app.selection_clip();
    let gate = |seed| App::fill_click_inside_selection(clip.as_ref(), seed);
    assert!(
        !gate((80, 80)),
        "the background click is outside the selection"
    );
    assert!(
        !gate((5, 5)),
        "the corner click is outside the selection too"
    );
    assert!(gate((15, 15)), "the click inside the selected square fires");
    assert!(
        gate((25, 25)),
        "the click on the selection's edge pixel fires"
    );

    // The handler-level outcome of a gated click: the app is untouched —
    // no pixels change and NO history node is recorded (an undo after it
    // still undoes the previous action).
    let head_before = app.layers.head();
    let tolerance = crate::selection::tolerance_from_percent(app.tools.flood_tolerance_pct);
    // The handler returns BEFORE the flood — the pixels list is never even
    // computed; here the flood is run anyway to prove the gated click
    // leaves the canvas byte-identical.
    let spans = {
        let pm = app.layers.active().pixmap();
        crate::selection::flood_spans(pm.width(), pm.height(), (80, 80), tolerance, |px, py| {
            pm.pixel(px as u32, py as u32)
                .map(crate::tools::sample_bytes_of)
        })
    };
    let _ = app.paint_flood_spans(&spans, app.tools.primary, clip.as_ref());
    assert_eq!(
        app.layers.head(),
        head_before,
        "a gated click records no node"
    );
    assert_eq!(alpha_at(&app, 80, 80), 255, "the background stays white");
    assert_eq!(alpha_at(&app, 15, 15), 255, "the square stays black");
}

#[test]
fn a_fill_without_a_selection_fires_anywhere() {
    // The gate's other half: no selection at all — every click fires, the
    // fill behaves exactly as before the confinement existed.
    let app = App::new_headless();
    assert!(app.selection_clip().is_none());
    assert!(App::fill_click_inside_selection(None, (80, 80)));
    assert!(App::fill_click_inside_selection(None, (0, 0)));
}

#[test]
fn a_ctrl_a_key_event_selects_the_whole_canvas() {
    // Owner request 2026-11-24: "Ctrl+A needs to select everything on
    // the current layer" — the GLOBAL Select All, from ANY tool's frame (the
    // selection is document state, the Esc-deselect convention).
    let mut app = App::new_headless();
    let (width, height) = (app.canvas.width, app.canvas.height);
    app.tools.tool = Tool::Brush; // any tool — the combo is global
    assert!(app.selection.is_empty(), "nothing selected yet");

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::A,
                physical_key: Some(egui::Key::A),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    let bounds = app.selection.bounds().expect("the whole canvas selected");
    assert_eq!(
        (bounds.x, bounds.y, bounds.w, bounds.h),
        (0, 0, width, height),
        "the selection is the full-canvas rect"
    );
    assert_eq!(
        app.action_log.items().last().map(|e| e.label.as_str()),
        Some("Select all"),
        "the Tool Log names the action"
    );
}

#[test]
fn a_plain_a_key_event_does_not_select() {
    // The pan key A (§3.4's WASD hold) must never masquerade as Select
    // All: only the Ctrl combo selects.
    let mut app = App::new_headless();

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::A,
                physical_key: Some(egui::Key::A),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(app.selection.is_empty(), "no selection without Ctrl");
    assert!(
        app.action_log.items().is_empty(),
        "nothing landed in the Tool Log"
    );
}

#[test]
fn ctrl_a_stands_down_while_a_canvas_gesture_is_pending() {
    // The side-button rule: a pending gesture owns the canvas — replacing
    // the selection a MoveDrag is carrying would corrupt its commit (the
    // commit translates the selection it finds at release).
    use crate::app::selection::{RegionOp, SelectGesture};

    let mut app = App::new_headless();
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(10.0, 10.0),
            b: pos2(30.0, 30.0),
        }),
        100,
        100,
    );
    app.select_gesture = SelectGesture::RectDrag {
        start: pos2(15.0, 15.0),
        current: pos2(20.0, 20.0),
        op: RegionOp::Replace,
    };

    let ctx = egui::Context::default();
    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::A,
                physical_key: Some(egui::Key::A),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    let bounds = app.selection.bounds().expect("the old selection survives");
    assert_eq!(
        (bounds.x, bounds.y, bounds.w, bounds.h),
        (10, 10, 20, 20),
        "the pending gesture's selection is untouched"
    );
    assert!(
        !app.action_log
            .items()
            .iter()
            .any(|e| e.label == "Select all"),
        "no Select All line while the gesture is pending"
    );
}

/// Arms a freehand gesture the way `handle_stroke`'s press branch does
/// (the state the release's commit consumes), without the egui frame.
fn arm_stroke(app: &mut App, tool: Tool) {
    app.tools.tool = tool;
    app.stroke_paint = Some(Color32::BLACK);
    app.stroke_tool = Some(tool);
    app.is_stroking = true;
}

#[test]
fn an_off_canvas_pencil_stroke_records_no_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    arm_stroke(&mut app, Tool::Pencil);
    // The stray press outside the canvas (owner request 2026-12-05): the
    // gesture paints, but the rasterizer writes nothing — the release
    // must record no node and no Tool Log row.
    app.paint_segment(pos2(-40.0, -40.0), pos2(-40.0, -40.0));
    app.commit_stroke_gesture();
    assert_eq!(app.layers.head(), head_before, "nothing written: no node");
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn an_on_canvas_pencil_still_records_its_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    arm_stroke(&mut app, Tool::Pencil);
    let before = app
        .layers
        .active()
        .pixmap()
        .pixel(40, 40)
        .expect("in bounds");
    app.paint_segment(pos2(40.0, 40.0), pos2(40.0, 40.0));
    app.commit_stroke_gesture();
    assert_ne!(
        app.layers
            .active()
            .pixmap()
            .pixel(40, 40)
            .expect("in bounds"),
        before,
        "the press dot paints"
    );
    assert_ne!(app.layers.head(), head_before, "the dot records its node");
    assert_eq!(
        app.action_log
            .items()
            .last()
            .expect("the commit logs")
            .label,
        "Pencil stroke",
        "the Tool Log row rides the node"
    );
}

#[test]
fn a_brush_click_outside_the_canvas_records_no_node() {
    let mut app = App::new_headless();
    let head_before = app.layers.head();
    let log_before = app.action_log.items().len();
    arm_stroke(&mut app, Tool::Brush);
    app.paint_segment(pos2(-40.0, -40.0), pos2(-40.0, -40.0));
    app.commit_stroke_gesture();
    assert_eq!(app.layers.head(), head_before, "nothing written: no node");
    assert_eq!(
        app.action_log.items().len(),
        log_before,
        "no Tool Log row either"
    );
}

#[test]
fn a_brush_click_outside_the_selection_records_no_node() {
    let mut app = App::new_headless();
    let (width, height) = (app.canvas.width, app.canvas.height);
    app.selection.replace(
        Some(Region::Rect {
            a: pos2(0.0, 0.0),
            b: pos2(20.0, height as f32),
        }),
        width,
        height,
    );
    let head_before = app.layers.head();
    arm_stroke(&mut app, Tool::Brush);
    app.tools.size = 8.0;
    // The gesture's clip snapshot (the press branch's job).
    app.stroke_clip = app.selection_clip();
    // The dot sits fully outside the selection — its ink never crosses
    // the strip's edge — but its PADDED region still touches the mask's
    // bounds, so the composite sees a non-empty region with nothing to
    // write (owner request 2026-12-05: no write, no node).
    let before = app
        .layers
        .active()
        .pixmap()
        .pixel(25, 40)
        .expect("in bounds");
    app.paint_segment(pos2(25.0, 40.0), pos2(25.0, 40.0));
    app.commit_stroke_gesture();
    assert_eq!(
        app.layers.head(),
        head_before,
        "every inked pixel masked out: no node"
    );
    assert_eq!(
        app.layers
            .active()
            .pixmap()
            .pixel(25, 40)
            .expect("in bounds"),
        before,
        "outside the selection the canvas stays untouched"
    );
}

#[test]
fn f2_opens_the_rename_editor_for_the_active_layer() {
    // Owner request 2026-12-14: F2 renames the ACTIVE layer — the inline
    // editor seeds from the layer's name, like the row's double-click.
    let mut app = App::new_headless();
    app.layers.add_layer(800, 600); // the model switches active to it ("Layer 2")
    let ctx = egui::Context::default();

    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::F2,
                physical_key: Some(egui::Key::F2),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    let (index, buffer) = app.layer_rename.clone().expect("the editor opened");
    assert_eq!(index, 1, "the ACTIVE layer's index");
    assert_eq!(buffer, "Layer 2", "the buffer seeds from the layer's name");
}

#[test]
fn f2_is_a_no_op_without_the_layers_window() {
    // The editor lives in the Layers window's rows — with the window
    // closed (or a drag session live) the key is consumed but does
    // nothing.
    let mut app = App::new_headless();
    app.layers_window_open = false;
    let ctx = egui::Context::default();

    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::F2,
                physical_key: Some(egui::Key::F2),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(app.layer_rename.is_none(), "no window, no editor");

    // A live drag session keeps it out too: the drag starts through the
    // window's own pass (a left-button press on a row).
    app.layers_window_open = true;
    // Three warm-up passes: the window's first pass is a sizing pass whose
    // widgets are not registered for the next pass's hit-test (the
    // egui-quirks synthesized-drag rule).
    for _ in 0..3 {
        let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
            app.layers_window(ctx);
        });
        output.textures_delta.clear();
    }
    let row = app.layer_row_rects[0].center();
    let mut output = ctx.run_pass(
        egui::RawInput {
            events: vec![egui::Event::PointerButton {
                pos: row,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        },
        |ctx| {
            app.layers_window(ctx);
        },
    );
    output.textures_delta.clear();
    // `drag_started_by` turns true on the pass after the press hit-tested
    // the row (the egui-quirks three-pass rule) — move the pointer once.
    let mut output = ctx.run_pass(
        egui::RawInput {
            events: vec![egui::Event::PointerMoved(row + egui::vec2(40.0, 0.0))],
            ..Default::default()
        },
        |ctx| {
            app.layers_window(ctx);
        },
    );
    output.textures_delta.clear();
    assert!(app.layer_drag.is_some(), "the drag session is live");

    let mut output = ctx.run_pass(egui::RawInput::default(), |ctx| {
        ctx.input_mut(|i| {
            i.events.push(egui::Event::Key {
                key: egui::Key::F2,
                physical_key: Some(egui::Key::F2),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
        app.handle_hotkeys(ctx);
    });
    output.textures_delta.clear();

    assert!(app.layer_rename.is_none(), "a live drag keeps F2 out");
}
