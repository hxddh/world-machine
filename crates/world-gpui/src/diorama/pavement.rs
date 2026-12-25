//! The front street's paving (2.1): what breaks up the bare stone of a
//! town on its hill where nothing stands yet. A carriageway of large worn
//! slabs runs along the street between two gutters, with a paved crossing
//! from the foot of every flight of steps down to the water, drains let
//! into the gutter, a round iron cover here and there, a patch or two laid
//! again in other stone, and what grows in the joints at the wall's foot;
//! along its edge, mooring rings and the damp round them.
//!
//! All of it lies flat and close to the stone's own colour: it is there to
//! be walked over, and nobody standing on it is ever lost against it.

use super::*;

/// How far the paving runs down the stage: from the foot of the terrace's
/// wall to the kerb of the waterfront.
#[derive(Clone, Copy)]
pub(super) struct Bed {
    pub top: f32,
    pub bottom: f32,
    pub stone: Hsla,
    pub k: f32,
    pub seed: u32,
}

fn roll(seed: u32, a: i32, b: i32) -> impl Fn(i32) -> f32 {
    let seed = painter::hash2(a, b, seed);
    move |n| (painter::hash2(n, 77, seed) % 10_000) as f32 / 10_000.0
}

/// The front street's paving between stage `from` and `to`; `steps` are
/// the middles of the flights of steps down to it, wherever they are.
pub(super) fn paint_street(
    canvas: &mut Canvas,
    frame: &Frame,
    bed: Bed,
    (from, to): (f32, f32),
    steps: &[f32],
) {
    let Bed {
        top,
        bottom,
        stone,
        k,
        seed,
    } = bed;
    let (p, deep) = (frame.figure_h, bottom - top);
    if deep < p * 0.8 {
        return;
    }
    let dark = art::shade(stone, -0.36);
    let pale = mix(stone, art::hex(0xf6ead2), 0.5);
    let (a, b) = (top + deep * 0.36, top + deep * 0.72);

    // The crossings from the steps down to the front, under the way along.
    for x in steps {
        if x + p < from || x - p > to {
            continue;
        }
        slabs(
            canvas,
            (x - p * 0.55, top + 1.0 * k, p * 1.1, deep),
            (p * 0.55, p * 0.2),
            (pale, dark),
            (seed ^ 0x57, k),
        );
        // Edged with a course of small stones, so it reads as a path laid
        // across and never as a change of tone in the picture.
        let (wide, high) = (p * 0.085, p * 0.13);
        for side in [-0.55, 0.55] {
            for n in 0..(deep / high).ceil() as i32 {
                let r = roll(seed, n, 3050 + (x + side * p) as i32);
                let y = top + 1.0 * k + n as f32 * high;
                canvas.rect(
                    x + side * p - wide / 2.0,
                    y + 0.5 * k,
                    wide,
                    (high - 1.0 * k).min(bottom - y),
                    1.4 * k,
                    art::shade(stone, -0.2 + 0.14 * r(1)).opacity(0.9),
                );
            }
        }
    }

    // The way along the street, in courses of large slabs.
    let long = p * 0.78;
    let first = (from / long).floor() * long - long;
    slabs(
        canvas,
        (first, a, to - first + long, b - a),
        (long, (b - a) / 3.0),
        (pale, dark),
        (seed, k),
    );
    // A gutter either side of it, a course of small dark setts, with the
    // drains in the nearer one.
    let sett = p * 0.12;
    for (line, y) in [(0, a), (1, b)] {
        let high = p * 0.05;
        canvas.rect(
            from,
            y - high / 2.0,
            to - from,
            high,
            0.0,
            dark.opacity(0.2),
        );
        for n in (from / sett).floor() as i32..=(to / sett).ceil() as i32 {
            let r = roll(seed, n, 3100 + line);
            canvas.rect(
                n as f32 * sett + 0.5 * k,
                y - high / 2.0 + 0.4 * k,
                sett - 1.0 * k,
                high - 0.8 * k,
                0.8 * k,
                art::shade(stone, -0.22 + 0.16 * r(1)).opacity(0.7),
            );
        }
    }
    let bay = p * 6.4;
    for n in (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32 {
        let r = roll(seed, n, 3200);
        let at = |share: f32| (n as f32 + share) * bay;
        drain(canvas, (at(0.15 + 0.3 * r(1)), b, p), (stone, k));
        if r(2) < 0.45 {
            cover(canvas, (at(0.62 + 0.3 * r(3)), (a + b) / 2.0, p), stone);
        }
        // A patch laid again: the same setts in other stone, its edge
        // following their courses.
        if r(4) < 0.6 {
            let (x, y) = (at(0.5 + 0.4 * r(5)), top + deep * (0.12 + 0.06 * r(6)));
            let tone = if r(7) < 0.5 {
                mix(stone, art::hex(0x8c8a90), 0.4)
            } else {
                mix(stone, art::hex(0xb98f6c), 0.35)
            };
            for row in 0..3 {
                for column in 0..5 {
                    let r = roll(seed, n * 40 + row * 8 + column, 3300);
                    let edge = row == 0 || row == 2 || column == 0 || column == 4;
                    if edge && r(1) < 0.45 {
                        continue;
                    }
                    let (w, h) = (p * 0.17, p * 0.075);
                    let shift = if row % 2 == 0 { 0.0 } else { w / 2.0 };
                    canvas.rect(
                        x + column as f32 * w + shift + 0.6 * k,
                        y + row as f32 * h + 0.5 * k,
                        w - 1.2 * k,
                        h - 1.0 * k,
                        h * 0.25,
                        art::shade(tone, -0.08 + 0.14 * r(2)).opacity(0.7),
                    );
                }
            }
        }
    }

    // What grows in the joints along the foot of the wall.
    if !matches!(
        frame.cover,
        Some(GroundCover::Snow | GroundCover::Frost | GroundCover::Dust)
    ) {
        let bay = p * 0.8;
        for n in (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32 {
            let r = roll(seed, n, 3400);
            let x = (n as f32 + r(1)) * bay;
            if r(2) < 0.5 || steps.iter().any(|step| (step - x).abs() < p * 0.95) {
                continue;
            }
            let green = mix(stone, art::hex(0x66804f), 0.7);
            let y = top + p * (0.02 + 0.05 * r(3));
            let mut tuft = Shape::new();
            for blade in 0..5 {
                let lean = (blade as f32 - 2.0) * 0.4 + 0.3 * (r(10 + blade) - 0.5);
                let tall = p * (0.05 + 0.06 * r(20 + blade));
                tuft.move_to(x + lean * p * 0.04, y)
                    .line_to(x + lean * p * 0.1, y - tall);
            }
            canvas.stroke(&tuft, 1.1 * k, green.opacity(0.85));
        }
    }
    // The light over all of it is not quite even: cloud and roofs lay long
    // soft shade across the stone.
    let bay = frame.view_w.max(1.0) * 0.3;
    for n in (from / bay).floor() as i32 - 2..=(to / bay).ceil() as i32 + 1 {
        let r = roll(seed, n, 3500);
        canvas.soft(
            (n as f32 + r(1)) * bay,
            top + deep * (0.2 + 0.7 * r(2)),
            bay * (0.3 + 0.2 * r(3)),
            deep * (0.1 + 0.08 * r(4)),
            deep * 0.14,
            if r(5) < 0.6 {
                art::hex(0x3b3450).opacity(0.075)
            } else {
                art::hex(0xfff2d4).opacity(0.13)
            },
        );
    }
}

/// Paving in slabs over (`x`, `y`, `w`, `h`), each about `size`, its
/// courses staggered: a wash of `ink`'s paler stone, some slabs a shade
/// lighter or darker than their neighbours, and their `ink.1` joints.
fn slabs(
    canvas: &mut Canvas,
    (x, y, w, h): (f32, f32, f32, f32),
    size: (f32, f32),
    (pale, dark): (Hsla, Hsla),
    (seed, k): (u32, f32),
) {
    canvas.rect(x, y, w, h, 0.0, pale.opacity(0.32));
    let courses = (h / size.1).round().max(1.0) as i32;
    let deep = h / courses as f32;
    for course in 0..courses {
        let top = y + deep * course as f32;
        let shift = if course % 2 == 0 { 0.0 } else { size.0 / 2.0 };
        // Counted from the stage's own edge, so a slab is the same slab in
        // whichever tile it is painted.
        let first = ((x - shift) / size.0).floor() as i32;
        let last = ((x + w - shift) / size.0).ceil() as i32;
        for n in first..last {
            let r = roll(seed, n, 3000 + course);
            let left = (n as f32 * size.0 + shift).max(x);
            let right = ((n + 1) as f32 * size.0 + shift).min(x + w);
            if right - left < 2.0 * k {
                continue;
            }
            let tone = r(1);
            if tone < 0.6 {
                let ink = if tone < 0.28 {
                    dark.opacity(0.05 + 0.1 * r(2))
                } else {
                    art::shade(pale, 0.2).opacity(0.1 + 0.2 * r(2))
                };
                canvas.rect(
                    left + 0.7 * k,
                    top + 0.7 * k,
                    right - left - 1.4 * k,
                    deep - 1.4 * k,
                    1.5 * k,
                    ink,
                );
            }
            // Now and then one has cracked across.
            if r(3) < 0.07 {
                let mut crack = Shape::new();
                let at = left + (right - left) * (0.3 + 0.4 * r(4));
                crack
                    .move_to(at, top)
                    .line_to(at + deep * 0.2, top + deep * 0.45)
                    .line_to(at - deep * 0.05, top + deep);
                canvas.stroke(&crack, 0.8 * k, dark.opacity(0.28));
            }
            if left > x {
                let mut joint = Shape::new();
                joint
                    .move_to(left, top + 0.8 * k)
                    .line_to(left, top + deep - 0.8 * k);
                canvas.stroke(&joint, 0.9 * k, dark.opacity(0.3));
            }
        }
        if course > 0 {
            let mut joint = Shape::new();
            joint.move_to(x, top).line_to(x + w, top);
            canvas.stroke(&joint, 0.9 * k, dark.opacity(0.27));
        }
    }
}

/// A drain in the gutter: an iron grating in a stone surround, and the
/// stone round it darker where the water runs to it.
fn drain(canvas: &mut Canvas, (x, y, p): (f32, f32, f32), (stone, k): (Hsla, f32)) {
    let (w, h) = (p * 0.34, p * 0.13);
    let iron = art::hex(0x3d3a44);
    canvas.soft(
        x,
        y,
        w * 1.5,
        h * 0.9,
        h * 0.8,
        art::shade(stone, -0.45).opacity(0.26),
    );
    canvas.rect(
        x - w / 2.0 - 2.0 * k,
        y - h / 2.0 - 1.6 * k,
        w + 4.0 * k,
        h + 3.2 * k,
        1.5 * k,
        art::shade(stone, 0.08),
    );
    canvas.rect(x - w / 2.0, y - h / 2.0, w, h, 1.0 * k, iron.opacity(0.85));
    for bar in 0..6 {
        let left = x - w / 2.0 + w * (bar as f32 + 0.35) / 6.0;
        canvas.rect(
            left,
            y - h * 0.36,
            w * 0.07,
            h * 0.72,
            0.0,
            art::shade(stone, -0.25).opacity(0.7),
        );
    }
}

/// A round iron cover let into the paving.
fn cover(canvas: &mut Canvas, (x, y, p): (f32, f32, f32), stone: Hsla) {
    let (rx, ry) = (p * 0.23, p * 0.085);
    let iron = mix(art::hex(0x55525c), stone, 0.35);
    art::ellipse(canvas, x, y, rx * 1.14, ry * 1.18, art::shade(stone, -0.24));
    art::ellipse(canvas, x, y, rx, ry, iron);
    art::ellipse(canvas, x, y, rx * 0.74, ry * 0.7, art::shade(iron, 0.14));
    art::ellipse(canvas, x, y, rx * 0.62, ry * 0.56, iron);
    for (dx, dy) in [(-0.3, 0.0), (0.3, 0.0), (0.0, -0.3), (0.0, 0.3)] {
        art::ellipse(
            canvas,
            x + rx * dx,
            y + ry * dy,
            rx * 0.12,
            ry * 0.14,
            art::shade(iron, 0.2),
        );
    }
}

/// What lies along the edge: an iron ring let into the coping every so often
/// with the stone damp round it, and the odd slab worn paler by feet.
pub(super) fn paint_quay(canvas: &mut Canvas, frame: &Frame, bed: Bed, (from, to): (f32, f32)) {
    let Bed {
        top,
        bottom,
        stone,
        k,
        seed,
    } = bed;
    let (p, deep) = (frame.figure_h, bottom - top);
    // Worn by feet along the middle, where everyone walks.
    let bay = p * 2.6;
    for n in (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32 {
        let r = roll(seed, n, 3600);
        canvas.soft(
            (n as f32 + r(1)) * bay,
            top + deep * (0.38 + 0.2 * r(2)),
            bay * 0.42,
            deep * 0.09,
            deep * 0.12,
            mix(stone, art::hex(0xfff4dc), 0.6).opacity(0.3),
        );
    }
    let bay = p * 5.2;
    for n in (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32 {
        let r = roll(seed, n, 3700);
        let (x, y) = ((n as f32 + 0.2 + 0.6 * r(1)) * bay, top + deep * 0.86);
        canvas.soft(
            x,
            y,
            p * 0.5,
            deep * 0.06,
            deep * 0.08,
            art::hex(0x3b4050).opacity(0.17),
        );
        let iron = art::hex(0x4b4650);
        art::ellipse(canvas, x, y - p * 0.03, p * 0.05, p * 0.022, iron);
        let mut ring = Shape::new();
        for step in 0..=16 {
            let turn = std::f32::consts::TAU * step as f32 / 16.0;
            let at = (
                x + p * 0.085 * turn.cos(),
                y + p * 0.02 + p * 0.036 * turn.sin(),
            );
            if step == 0 {
                ring.move_to(at.0, at.1);
            } else {
                ring.line_to(at.0, at.1);
            }
        }
        canvas.stroke(&ring, 1.8 * k, iron);
    }
}
