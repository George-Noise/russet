//! The icon button's pixel-grid snapping (owner request 2026-12-03, "the
//! icons are blurry"): the crispness contract of `tool_icons::paint_icon`,
//! proven on the REAL button path. egui's tessellator passes image meshes
//! through verbatim (only text and rect shapes get pixel-rounded), so the
//! `Shape::Mesh` vertices in a pass's output are exactly what the GPU
//! samples: every vertex must sit on an integral PHYSICAL pixel, and the
//! quad must measure EXACTLY the raster's pixel count — one texel per
//! pixel, no linear-filter blend, no stretch. egui's own `Image::paint_at`
//! solves the same problem for SVG (round the destination rect, rasterize
//! at exactly that many pixels); the atlas adopts the contract with a
//! pre-rasterized source. The 1.1 scale is the discriminating one: the
//! unsnapped quad measured 24 pt × 1.1 = 26.4 px over the 26 px raster.

use super::super::tool_icons;
use super::super::{TOOL_BUTTON_PT, settings_panel::icon_button_state};
use super::common::SCREEN;
use crate::tools::Tool;
use eframe::egui::{self, Color32, Context, Pos2, RawInput, Rect, Shape};

/// The 1.1 scale: fractional in both the quad position and the quad size
/// (24 × 1.1 = 26.4), so the pre-fix blur showed deterministically.
const SCALE: f32 = 1.1;

#[test]
fn the_tool_button_paints_its_icon_mesh_on_the_physical_pixel_grid() {
    let ctx = Context::default();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        ..RawInput::default()
    };
    // set_pixels_per_point becomes active at the START of the next pass
    // (the atlas-lifecycle test's convention); this pass also uploads the
    // font atlas — its deltas are cleared below, like every headless pass.
    ctx.set_pixels_per_point(SCALE);
    let mut warm = ctx.run_pass(input.clone(), |_| {});
    warm.textures_delta.clear();

    // The REAL atlas: the raster is round(24 × 1.1) = 26 px per button icon.
    let mut atlas = None;
    tool_icons::ensure(&mut atlas, &ctx, false);
    let texture = tool_icons::texture_id(&atlas, Tool::Fill)
        .expect("ensure built the atlas and the Fill tool has its texture");

    let mut output = ctx.run_pass(input.clone(), |_| {});
    output.textures_delta.clear();
    // egui sizes a fresh area on the frame after its first layout — the
    // first pass paints nothing (the headless-pass quirk), so the paint
    // pass runs TWICE and the settled one is read.
    let mut settle = ctx.run_pass(input.clone(), |ctx| {
        egui::Area::new(egui::Id::unique("icon_snap_probe"))
            .fixed_pos(Pos2::ZERO)
            // The default fade-in ANIMATES new areas' opacity over their
            // first passes — the mesh tint would read mid-fade gray. No
            // animation: the tint must be deterministic.
            .fade_in(false)
            .show(ctx, |ui| {
                icon_button_state(ui, TOOL_BUTTON_PT, Some(texture), "Fill (F)", false, true);
            });
    });
    settle.textures_delta.clear();
    let mut output = ctx.run_pass(input, |ctx| {
        egui::Area::new(egui::Id::unique("icon_snap_probe"))
            .fixed_pos(Pos2::ZERO)
            .fade_in(false)
            .show(ctx, |ui| {
                icon_button_state(ui, TOOL_BUTTON_PT, Some(texture), "Fill (F)", false, true);
            });
    });
    // The ensure() texture uploads ride THIS pass's deltas (the manager has
    // them either way; the `atlas` binding keeps the handles alive).
    output.textures_delta.clear();

    let meshes: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            Shape::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .collect();
    assert_eq!(
        meshes.len(),
        1,
        "an icon button paints exactly one image mesh (the icon quad); \
         backgrounds and strokes are rect shapes"
    );
    let mesh = &meshes[0];
    assert_eq!(mesh.vertices.len(), 4, "the icon quad has four corners");

    let ppp = ctx.pixels_per_point();
    for v in &mesh.vertices {
        let x = v.pos.x * ppp;
        let y = v.pos.y * ppp;
        assert!(
            (x - x.round()).abs() < 1e-3 && (y - y.round()).abs() < 1e-3,
            "every icon-mesh vertex must sit on an integral physical pixel at \
             ppp {ppp}, got ({x}, {y})"
        );
    }
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (
        f32::INFINITY,
        f32::INFINITY,
        f32::NEG_INFINITY,
        f32::NEG_INFINITY,
    );
    for v in &mesh.vertices {
        min_x = min_x.min(v.pos.x);
        min_y = min_y.min(v.pos.y);
        max_x = max_x.max(v.pos.x);
        max_y = max_y.max(v.pos.y);
    }
    let width_px = (max_x - min_x) * ppp;
    let height_px = (max_y - min_y) * ppp;
    let raster_px = (tool_icons::ICON_PT * ppp).round();
    assert!(
        (width_px - raster_px).abs() < 1e-3,
        "the quad must measure exactly the raster's width — one texel per pixel, \
         got {width_px} vs {raster_px}"
    );
    assert!(
        (height_px - raster_px).abs() < 1e-3,
        "the quad must measure exactly the raster's height — one texel per pixel, \
         got {height_px} vs {raster_px}"
    );
    // The tint survives the swap: the enabled button paints its icon WHITE.
    assert_eq!(mesh.vertices[0].color, Color32::WHITE);
}
