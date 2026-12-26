//! Strokes as numbers, for the page to draw one after another
//! (`site/game.js` reads them).

use world_machine_desktop::table::Fit;
use world_paint::{Colour, Op, Paint, Path, Seg};

fn ink(out: &mut Vec<f32>, colour: Colour) {
    let of = |part: f32| part * 255.0;
    out.extend([of(colour.r), of(colour.g), of(colour.b), colour.a]);
}

fn trace(out: &mut Vec<f32>, path: &Path) {
    out.push(path.0.len() as f32);
    for seg in &path.0 {
        match *seg {
            Seg::Move(p) => out.extend([0.0, p.0, p.1]),
            Seg::Line(p) => out.extend([1.0, p.0, p.1]),
            Seg::Curve(a, b, p) => out.extend([2.0, a.0, a.1, b.0, b.1, p.0, p.1]),
            Seg::Close => out.push(3.0),
        }
    }
}

/// Writes down those of `ops` that can be seen in `view`.
pub fn write(ops: &[Op], view: Fit, out: &mut Vec<f32>) {
    out.clear();
    let seen = |(left, top, right, foot): (f32, f32, f32, f32)| {
        right > view.left && left < view.right && foot > view.top && top < view.foot
    };
    for op in ops {
        match op {
            Op::Fill { path, paint } if seen(path.bounds()) => {
                match paint {
                    Paint::Flat(colour) => {
                        out.push(0.0);
                        ink(out, *colour);
                    }
                    Paint::Run { from, to, way } => {
                        let (left, top, right, foot) = path.bounds();
                        let across = (right - left) * way.0.abs() + (foot - top) * way.1.abs();
                        let (x, y) = ((left + right) / 2.0, (top + foot) / 2.0);
                        let (dx, dy) = (way.0 * across / 2.0, way.1 * across / 2.0);
                        out.push(1.0);
                        ink(out, *from);
                        ink(out, *to);
                        out.extend([x - dx, y - dy, x + dx, y + dy]);
                    }
                }
                trace(out, path);
            }
            Op::Stroke {
                path,
                width,
                colour,
            } if seen(path.bounds()) => {
                out.extend([2.0, *width]);
                ink(out, *colour);
                trace(out, path);
            }
            Op::Glow { x, y, r, colour } if seen((x - r, y - r, x + r, y + r)) => {
                out.extend([3.0, *x, *y, *r]);
                ink(out, *colour);
            }
            _ => {}
        }
    }
}
