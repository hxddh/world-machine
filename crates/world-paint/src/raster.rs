//! The list of strokes, painted on the CPU.

use crate::{Colour, Op, Paint, Path, Seg};
use tiny_skia as skia;
pub use tiny_skia::Pixmap;

/// `ops` on a clear sheet `width` by `height` pixels, `scale` pixels to
/// the picture's unit, with the picture's `corner` at the sheet's.
pub fn draw(ops: &[Op], width: u32, height: u32, scale: f32, corner: (f32, f32)) -> Pixmap {
    let mut sheet = Pixmap::new(width.max(1), height.max(1)).expect("a sheet has a size");
    draw_on(&mut sheet, ops, scale, corner);
    sheet
}

pub fn draw_on(sheet: &mut Pixmap, ops: &[Op], scale: f32, corner: (f32, f32)) {
    let view =
        skia::Transform::from_row(scale, 0.0, 0.0, scale, -corner.0 * scale, -corner.1 * scale);
    for op in ops {
        match op {
            Op::Fill { path, paint } => {
                let Some(shape) = outline(path) else { continue };
                let shader = match paint {
                    Paint::Flat(colour) => skia::Shader::SolidColor(ink(*colour)),
                    Paint::Run { from, to, way } => {
                        let (left, top, right, foot) = path.bounds();
                        let (w, h) = (right - left, foot - top);
                        let half = (w * way.0.abs() + h * way.1.abs()) / 2.0;
                        let (x, y) = (left + w / 2.0, top + h / 2.0);
                        run(
                            (x - way.0 * half, y - way.1 * half),
                            (x + way.0 * half, y + way.1 * half),
                            *from,
                            *to,
                        )
                    }
                };
                sheet.fill_path(&shape, &with(shader), skia::FillRule::Winding, view, None);
            }
            Op::Stroke {
                path,
                width,
                colour,
            } => {
                let Some(shape) = outline(path) else { continue };
                let stroke = skia::Stroke {
                    width: *width,
                    line_cap: skia::LineCap::Round,
                    line_join: skia::LineJoin::Round,
                    ..skia::Stroke::default()
                };
                let paint = with(skia::Shader::SolidColor(ink(*colour)));
                sheet.stroke_path(&shape, &paint, &stroke, view, None);
            }
            Op::Glow { x, y, r, colour } => {
                let stops = GLOW
                    .iter()
                    .map(|(at, much)| skia::GradientStop::new(*at, ink(colour.fade(*much))))
                    .collect();
                let Some(shader) = skia::RadialGradient::new(
                    skia::Point::from_xy(*x, *y),
                    skia::Point::from_xy(*x, *y),
                    r.max(0.01),
                    stops,
                    skia::SpreadMode::Pad,
                    skia::Transform::identity(),
                ) else {
                    continue;
                };
                if let Some(shape) = outline(&Path::oval(*x, *y, *r, *r, 0.0)) {
                    sheet.fill_path(&shape, &with(shader), skia::FillRule::Winding, view, None);
                }
            }
        }
    }
}

/// How a glow falls away: how far out, and how much is left there.
const GLOW: [(f32, f32); 5] = [
    (0.0, 1.0),
    (0.25, 0.55),
    (0.5, 0.24),
    (0.75, 0.07),
    (1.0, 0.0),
];

fn run(a: (f32, f32), b: (f32, f32), from: Colour, to: Colour) -> skia::Shader<'static> {
    skia::LinearGradient::new(
        skia::Point::from_xy(a.0, a.1),
        skia::Point::from_xy(b.0, b.1),
        vec![
            skia::GradientStop::new(0.0, ink(from)),
            skia::GradientStop::new(1.0, ink(to)),
        ],
        skia::SpreadMode::Pad,
        skia::Transform::identity(),
    )
    .unwrap_or(skia::Shader::SolidColor(ink(from)))
}

fn with(shader: skia::Shader<'_>) -> skia::Paint<'_> {
    skia::Paint {
        shader,
        anti_alias: true,
        ..skia::Paint::default()
    }
}

fn ink(c: Colour) -> skia::Color {
    let at = |v: f32| {
        if v.is_finite() {
            v.clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    skia::Color::from_rgba(at(c.r), at(c.g), at(c.b), at(c.a)).expect("held to 0..1")
}

fn outline(path: &Path) -> Option<skia::Path> {
    let mut made = skia::PathBuilder::new();
    for seg in &path.0 {
        match *seg {
            Seg::Move((x, y)) => made.move_to(x, y),
            Seg::Line((x, y)) => made.line_to(x, y),
            Seg::Curve(a, b, p) => made.cubic_to(a.0, a.1, b.0, b.1, p.0, p.1),
            Seg::Close => made.close(),
        }
    }
    made.finish()
}
