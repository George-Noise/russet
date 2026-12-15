use super::super::*;
use eframe::egui::pos2;

pub(super) fn rect(a: (f32, f32), b: (f32, f32)) -> Region {
    Region::Rect {
        a: pos2(a.0, a.1),
        b: pos2(b.0, b.1),
    }
}

pub(super) fn lasso(points: &[(f32, f32)]) -> Region {
    Region::Lasso {
        points: points.iter().map(|p| pos2(p.0, p.1)).collect(),
    }
}
