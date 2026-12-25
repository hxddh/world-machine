//! The town's hillside (2.0): an old town climbing in terraces behind
//! the street, with the sea open wherever the hill dips, in place of the
//! lawn the town used to stand on. All of it is backdrop: nobody lives in
//! these houses and nothing here is recorded; what the World built stands
//! in front of them, nearer, stronger and unveiled by the air.
//!
//! Everything is a function of the stage position and the place's seed, so
//! tiles meet without a seam and a pan changes nothing. Colours are mixed
//! toward the haze as they are laid (the air between the terraces); the
//! hour's light is laid over the whole tile after, and the lit windows
//! last ([`paint_lights`]), as they make their own.

use super::*;

/// How many terraces of houses climb behind the street.
const TERRACES: usize = 4;

/// Each terrace's line (0 the ridge, 1 the foot of the hill), how big its
/// houses stand beside a cottage on the waterfront, and the air before it.
const STEPS: [(f32, f32, f32); TERRACES] = [
    (0.20, 0.27, 0.46),
    (0.45, 0.34, 0.33),
    (0.71, 0.42, 0.21),
    (1.00, 0.50, 0.10),
];

const WALLS: [u32; 8] = [
    0xefe3cc, 0xe2c9a6, 0xd98f74, 0xe9d9b4, 0xa9bfc0, 0xf1ece0, 0xc9a07c, 0xd7b8a4,
];
const ROOFS: [u32; 6] = [0xa8503c, 0x8d4437, 0x56687a, 0x7a5a4b, 0xb5653f, 0x4c5b66];
const DOORS: [u32; 4] = [0x2f5b62, 0x7a3a35, 0x34507a, 0x56663c];

/// Whether a frame's place has a hillside town behind it: a town on the
/// water, large enough to show one.
pub(super) fn has(frame: &Frame) -> bool {
    frame.setting.climbs_a_hill() && frame.water
}

/// A place's own random numbers, by what they are for.
fn roll(seed: u32, a: i32, b: i32) -> impl Fn(i32) -> f32 {
    move |salt| {
        let h = painter::hash2(a.wrapping_mul(31).wrapping_add(salt), b, seed ^ 0x4c1f);
        (h % 10_007) as f32 / 10_007.0
    }
}

/// How high the hill stands at stage `x`: 1 at its highest, under 0 where
/// it dips below the horizon and the sea shows.
fn rise(frame: &Frame, x: f32) -> f32 {
    let w = frame.view_w.max(1.0);
    let phase = (seed_of_scenery(&frame.scenery) % 100) as f32 / 100.0;
    (0.36
        + 0.74 * (x / (0.36 * w) - 1.9).sin()
        + 0.10 * (x / (0.13 * w) + phase * 6.0).sin()
        + 0.03 * (x / (0.031 * w) + phase * 9.0).sin())
    .min(1.0)
}

/// The top of the land at stage `x`: the hill's ridge, or where it dips,
/// the shore under the sea's horizon.
pub(super) fn ridge(frame: &Frame, x: f32) -> f32 {
    let up = rise(frame, x);
    let h = frame.height;
    if frame.blend_top {
        // A nearer row of a folded postcard stands before the row behind:
        // its hill would hide it.
        return frame.horizon + (frame.base - frame.horizon) * 0.3;
    }
    if up >= 0.0 {
        frame.horizon + 0.012 * h - up * 0.135 * h
    } else {
        frame.horizon + 0.012 * h - up * 0.075 * h
    }
}

/// Where what the World built stands `along` the ridge, in stage pixels:
/// its middle and its foot.
pub(super) fn mark_at(frame: &Frame, along: f32) -> (f32, f32) {
    let x = frame.width * (0.03 + 0.94 * along);
    (x, ridge(frame, x) + frame.height * 0.006)
}

/// The highest the land and what stands on it reaches, in stage pixels.
pub(super) fn top(frame: &Frame) -> f32 {
    frame.horizon - frame.height * 0.13 - frame.building_h * 0.42
}

/// The foot of the hill, where the street begins.
fn foot(frame: &Frame) -> f32 {
    frame.base - frame.height * 0.012
}

/// Terrace `n`'s line at stage `x`.
fn line_of(frame: &Frame, n: usize, x: f32) -> f32 {
    let (from, to) = (ridge(frame, x), foot(frame));
    from + (to - from) * STEPS[n].0
}

/// One house of the backdrop, standing on its terrace.
#[derive(Clone, Copy, Debug)]
struct House {
    x: f32,
    base: f32,
    w: f32,
    h: f32,
    terrace: usize,
    /// Its gable, not its long roof, faces the sea.
    gable: bool,
    seed: i32,
}

impl House {
    fn roof(&self) -> f32 {
        self.w * if self.gable { 0.62 } else { 0.46 }
    }

    /// Whether it covers the point, body or roof.
    fn hides(&self, x: f32, y: f32) -> bool {
        let across = (x - self.x) / self.w;
        if !(0.0..=1.0).contains(&across) || y > self.base {
            return false;
        }
        let eaves = self.base - self.h;
        if y >= eaves {
            return true;
        }
        let up = (eaves - y) / self.roof();
        if self.gable {
            up <= 1.0 - (across * 2.0 - 1.0).abs()
        } else {
            up <= 0.95 && (0.1 * up..=1.0 - 0.1 * up).contains(&across)
        }
    }

    /// Its windows: each one's box, whether it is lit after dark, and what
    /// is painted in the last place of the ground floor, its door.
    fn windows(&self, seed: u32) -> (Vec<(Rect, bool)>, Rect) {
        let r = roll(seed, self.seed, 700 + self.terrace as i32);
        let columns = ((self.w / self.h.max(1.0) * 2.6).round() as i32).clamp(2, 4);
        let door = (r(1) * columns as f32) as i32;
        let cell = self.w / columns as f32;
        let floor = self.h / 2.0;
        let mut out = Vec::new();
        let mut at_door = (0.0, 0.0, 0.0, 0.0);
        for row in 0..2 {
            for column in 0..columns {
                let mid = self.x + cell * (column as f32 + 0.5);
                if row == 1 && column == door {
                    let (dw, dh) = (cell * 0.42, floor * 0.76);
                    at_door = (mid - dw / 2.0, self.base - dh, dw, dh);
                    continue;
                }
                let (ww, wh) = ((cell * 0.4).min(floor * 0.42), floor * 0.46);
                let y = self.base - self.h + floor * (row as f32 + 0.26);
                let lit = r(20 + row * 7 + column) < 0.46;
                out.push(((mid - ww / 2.0, y, ww, wh), lit));
            }
        }
        if self.gable {
            let (ww, wh) = (self.w * 0.15, self.roof() * 0.3);
            let y = self.base - self.h - self.roof() * 0.42;
            out.push(((self.x + self.w / 2.0 - ww / 2.0, y, ww, wh), r(50) < 0.4));
        }
        (out, at_door)
    }
}

/// A tree or a bush on a terrace: its foot, how big, and its number.
type Tree = (f32, f32, f32, i32);

/// The houses and trees standing between stage `from` and `to`, terrace by
/// terrace, back to front.
fn town(frame: &Frame, (from, to): (f32, f32)) -> Vec<(Vec<House>, Vec<Tree>)> {
    let seed = seed_of_scenery(&frame.scenery);
    let cottage = frame.building_h;
    let reach = cottage;
    (0..TERRACES)
        .map(|n| {
            let (_, scale, _) = STEPS[n];
            let (mut houses, mut trees) = (Vec::new(), Vec::new());
            // Lots of one width along the terrace, so a house's place is
            // its number's alone.
            let lot = cottage * scale * 0.86;
            let first = ((from - reach) / lot).floor() as i32;
            let last = ((to + reach) / lot).ceil() as i32;
            for number in first..=last {
                let r = roll(seed, number, n as i32);
                let x = number as f32 * lot;
                let middle = x + lot / 2.0;
                let base = line_of(frame, n, middle);
                let up = rise(frame, middle);
                // The town thins toward the shore and the sea shows over
                // its last roofs; its highest street does not reach the
                // hill's shoulders.
                let bare = up < [0.42, 0.28, 0.16, 0.06][n];
                let choice = r(1);
                if bare || choice < 0.2 {
                    if up > -0.2 && choice < 0.34 {
                        let size = cottage * scale * (0.2 + r(4) * 0.14);
                        trees.push((x + lot * (0.2 + r(5) * 0.6), base, size, number));
                    }
                    continue;
                }
                let w = lot * (0.8 + r(2) * 0.34);
                houses.push(House {
                    x: x + (lot - w) / 2.0,
                    base: base + lot * (r(6) - 0.5) * 0.06,
                    w,
                    h: cottage * scale * (0.5 + r(3) * 0.3),
                    terrace: n,
                    gable: r(7) < 0.45,
                    seed: number,
                });
            }
            (houses, trees)
        })
        .collect()
}

/// What the season does to a colour of the hill: snow over it, leaves
/// turning, dust.
fn seasoned(frame: &Frame, ink: Hsla, share: f32) -> Hsla {
    match frame.cover {
        Some(GroundCover::Snow) => mix(ink, art::hex(0xeef3f8), 0.82 * share),
        Some(GroundCover::Frost) => mix(ink, art::hex(0xe9eff3), 0.3 * share),
        Some(GroundCover::Leaves) => mix(ink, art::hex(0xb98a48), 0.3 * share),
        _ => ink,
    }
}

/// The hill and its town, for stage `x` from `from` to `to`.
pub(super) fn paint(canvas: &mut Canvas, frame: &Frame, (from, to): (f32, f32)) {
    let seed = seed_of_scenery(&frame.scenery);
    let haze = frame.haze();
    let bottom = frame.height;
    let k = (frame.height / 848.0).clamp(0.3, 1.3);
    let step = 9.0 * k;
    let below = |line: &dyn Fn(f32) -> f32| {
        let mut shape = Shape::new();
        let mut x = (from / step).floor() * step - step;
        shape.move_to(x, bottom);
        while x < to + step {
            shape.line_to(x, line(x));
            x += step;
        }
        shape.line_to(x, line(x)).line_to(x, bottom).close();
        shape
    };
    let grass = [0x86a06c, 0x7c9a64, 0x73905b, 0x6c8a57];
    let seen = |x: f32, r: f32| x + r > from && x - r < to;
    let (cut_top, cut_bottom) = (
        canvas.origin.1,
        canvas.origin.1 + canvas.height() as f32 / canvas.scale,
    );
    if cut_top > foot(frame) + 4.0 {
        return;
    }
    if frame.blend_top {
        paint_bank(canvas, frame, (from, to), k, seed);
        return;
    }
    // The hill itself, over the crest and down to the first terrace.
    let crest = seasoned(frame, mix(art::hex(grass[0]), haze, 0.42), 1.0);
    canvas.fill(&below(&|x| ridge(frame, x)), crest);
    daub(canvas, frame, (from, to), (0.0, 0.3), crest, k, seed, 5);
    super::scene::paint_ridge(canvas, frame, (from, to), &|along| mark_at(frame, along));
    for (n, (houses, trees)) in town(frame, (from, to)).iter().enumerate() {
        let (_, scale, air) = STEPS[n];
        let veil = |ink: Hsla| mix(ink, haze, air);
        // The ground the terrace stands on, from just over its own line.
        let ground = seasoned(frame, veil(art::hex(grass[n])), 1.0);
        let lift = frame.building_h * scale * 0.16;
        canvas.fill(
            &below(&|x| (line_of(frame, n, x) - lift).max(ridge(frame, x))),
            ground,
        );
        let depth = (STEPS[n].0, STEPS.get(n + 1).map_or(1.05, |next| next.0));
        daub(
            canvas,
            frame,
            (from, to),
            depth,
            ground,
            k,
            seed,
            11 + n as i32,
        );
        for (x, base, r, number) in trees {
            if seen(*x, r * 2.0) && base - r * 4.0 < cut_bottom {
                tree(canvas, frame, (*x, *base, *r), seed, *number, &veil);
            }
        }
        for house in houses {
            if !seen(house.x + house.w / 2.0, house.w)
                || house.base - house.h - house.roof() * 1.6 > cut_bottom
                || house.base + 6.0 < cut_top
            {
                continue;
            }
            paint_house(canvas, frame, house, seed, &veil);
        }
        // The terrace's wall: warm stone, its coping lit, its foot in
        // shade; where the hill is too low for a street there is none.
        let high = frame.building_h * scale * 0.09;
        let stone = seasoned(frame, veil(art::hex(0xb9a78f)), 0.4);
        let mut x = (from / step).floor() * step - step;
        while x < to + step {
            if rise(frame, x) > [0.36, 0.2, 0.08, -0.4][n] {
                let (a, b) = (line_of(frame, n, x), line_of(frame, n, x + step));
                let wall = Shape::polygon(&[
                    (x - 0.3, a),
                    (x + step + 0.3, b),
                    (x + step + 0.3, b + high),
                    (x - 0.3, a + high),
                ]);
                canvas.fill(&wall, stone);
                let mut edge = Shape::new();
                edge.move_to(x, a).line_to(x + step, b);
                canvas.stroke(&edge, 0.9 * k, art::shade(stone, 0.22).opacity(0.8));
                let mut under = Shape::new();
                under.move_to(x, a + high).line_to(x + step, b + high);
                canvas.stroke(&under, 1.2 * k, art::shade(stone, -0.4).opacity(0.5));
            }
            x += step;
        }
    }
}

/// The bank a nearer row of a folded postcard stands on, in front of the
/// street behind it: a slope of grass with a hedge along its top. Its own
/// houses on the hill would stand on that street, so they are left out.
fn paint_bank(canvas: &mut Canvas, frame: &Frame, (from, to): (f32, f32), k: f32, seed: u32) {
    let (top, foot) = (ridge(frame, 0.0), foot(frame));
    let grass = seasoned(frame, art::hex(0x7c9a64), 1.0);
    let bush = seasoned(frame, art::hex(0x5d8054), 0.7);
    // Its top waves, over the line the land's own colour begins at.
    let wave = |x: f32| {
        let u = x / frame.figure_h;
        top - k * (4.5 + 5.0 * (u * 1.7).sin() + 3.0 * (u * 4.3 + 1.0).sin())
    };
    let mut bank = Shape::new();
    bank.move_to(from - 8.0, frame.height);
    let step = 6.0 * k;
    for n in (from / step).floor() as i32 - 2..=(to / step).ceil() as i32 + 2 {
        bank.line_to(n as f32 * step, wave(n as f32 * step));
    }
    bank.line_to(to + 8.0, frame.height).close();
    painter::fill_shaded(
        canvas,
        &bank,
        (0.0, top),
        (0.0, foot),
        &[
            (0.0, art::shade(mix(grass, bush, 0.7), -0.1)),
            (0.35, grass),
            (1.0, grass),
        ],
    );
    let bay = frame.figure_h * 0.42;
    for n in (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32 {
        let r = roll(seed, n, 2500);
        let x = (n as f32 + 0.5 * r(1)) * bay;
        let size = bay * (0.42 + 0.22 * r(2));
        let top = wave(x) + (4.0 + 20.0 * (r(4) - 0.5)) * k;
        let tone = mix(bush, art::hex(0xf2d98a), 0.18 * r(3));
        art::ellipse(
            canvas,
            x,
            top + 6.0 * k,
            size * 1.4,
            size * 0.66,
            art::shade(tone, -0.16),
        );
        art::ellipse(canvas, x - k, top + 3.0 * k, size * 1.1, size * 0.5, tone);
    }
}

/// Dabs of the brush over a slope of the hill: lights and darks of its own
/// colour, between the shares `depth` of the way down it.
#[allow(clippy::too_many_arguments)]
fn daub(
    canvas: &mut Canvas,
    frame: &Frame,
    (from, to): (f32, f32),
    depth: (f32, f32),
    ink: Hsla,
    k: f32,
    seed: u32,
    salt: i32,
) {
    let cell = 13.0 * k;
    let first = ((from - 40.0 * k) / cell).floor() as i32;
    let last = ((to + 40.0 * k) / cell).ceil() as i32;
    for number in first..=last {
        let r = roll(seed, number, 900 + salt);
        for n in 0..3 {
            let x = (number as f32 + r(10 * n + 1)) * cell;
            let (up, down) = (ridge(frame, x), foot(frame));
            let share = depth.0 + (depth.1 - depth.0) * (0.12 + 0.88 * r(10 * n + 2));
            let y = up + 3.0 * k + (down - up) * share;
            let dark = r(10 * n + 3) < 0.55;
            let colour = if dark {
                art::shade(ink, -0.24)
            } else {
                mix(ink, art::hex(0xe4d79a), 0.4)
            };
            let long = (5.0 + 12.0 * r(10 * n + 4)) * k;
            art::ellipse(
                canvas,
                x,
                y,
                long,
                long * (0.16 + 0.12 * r(10 * n + 5)),
                colour.opacity(0.12 + 0.16 * r(10 * n + 6)),
            );
        }
    }
}

/// A tree: a leaning trunk and a crown of three tones of leaves, light
/// from the upper left.
fn tree(
    canvas: &mut Canvas,
    frame: &Frame,
    (x, base, r): (f32, f32, f32),
    seed: u32,
    number: i32,
    veil: &dyn Fn(Hsla) -> Hsla,
) {
    let roll = roll(seed, number, 1300);
    let leaf = match (frame.cover, roll(1) < 0.4) {
        (Some(GroundCover::Leaves), true) => 0xb7793a,
        (Some(GroundCover::Leaves), false) => 0xa9923f,
        (Some(GroundCover::Blossom), true) => 0xe3b6bd,
        _ => 0x5d8054,
    };
    let leaf = seasoned(frame, art::hex(leaf), 0.5);
    canvas.soft(
        x + r * 0.5,
        base,
        r * 1.1,
        r * 0.2,
        r * 0.3,
        art::hex(0x28263a).opacity(0.24),
    );
    let mut trunk = Shape::new();
    trunk
        .move_to(x, base)
        .curve_to(x - r * 0.03, base - r * 1.2, x + r * 0.12, base - r * 0.6);
    canvas.stroke(&trunk, r * 0.17, veil(art::hex(0x5e4a40)));
    for (tone, count, spread, off) in [
        (mix(leaf, art::hex(0x22304a), 0.4), 12, 0.86, 0.18),
        (leaf, 13, 0.86, 0.0),
        (mix(leaf, art::hex(0xf2d98a), 0.4), 8, 0.58, -0.24),
    ] {
        for n in 0..count {
            let angle = roll(n * 3 + count) * std::f32::consts::TAU;
            let far = roll(n * 3 + 1 + count).sqrt() * r * spread;
            let size = r * (0.2 + 0.18 * roll(n * 3 + 2 + count));
            art::ellipse(
                canvas,
                x + angle.cos() * far + off * r,
                base - r * 1.55 + angle.sin() * far * 0.86 + off * r,
                size,
                size * 0.78,
                veil(tone),
            );
        }
    }
}

/// One house: its walls lit from the left, its roof tiled or gabled, its
/// chimney, door and dark windows.
fn paint_house(
    canvas: &mut Canvas,
    frame: &Frame,
    house: &House,
    seed: u32,
    veil: &dyn Fn(Hsla) -> Hsla,
) {
    let r = roll(seed, house.seed, 40 + house.terrace as i32);
    let House { x, base, w, h, .. } = *house;
    let shade = art::hex(0x5b4a66);
    let wall = art::hex(WALLS[(r(1) * 8.0) as usize % 8]);
    let roof = seasoned(frame, art::hex(ROOFS[(r(2) * 6.0) as usize % 6]), 1.0);
    let eaves = base - h;
    let rh = house.roof();
    let line = art::hex(0x3a2f45);
    let snow = frame.cover == Some(GroundCover::Snow);
    let sides = [
        (0.0, veil(mix(wall, gpui::white(), 0.16))),
        (0.45, veil(wall)),
        (1.0, veil(mix(wall, shade, 0.26))),
    ];
    let across = |canvas: &mut Canvas, shape: &Shape, stops: &[(f32, Hsla)]| {
        painter::fill_shaded(canvas, shape, (x, 0.0), (x + w, 0.0), stops);
    };
    // Its shadow on the ground, and the chimney behind the roof.
    canvas.soft(
        x + w * 0.56,
        base + 1.0,
        w * 0.62,
        h * 0.07 + 1.5,
        3.0,
        art::hex(0x2d283c).opacity(0.28),
    );
    let (cx, cw) = (x + w * if house.gable { 0.7 } else { 0.17 }, w * 0.1);
    let cy = eaves - rh * 0.98;
    art::rect(canvas, cx, cy, cw, rh * 0.62, 0.0, veil(art::hex(0x8a5644)));
    art::rect(
        canvas,
        cx + cw * 0.58,
        cy,
        cw * 0.42,
        rh * 0.62,
        0.0,
        veil(art::hex(0x5f3d42)),
    );
    let pot = if snow { 0xeef3f8 } else { 0x5f3d35 };
    art::rect(
        canvas,
        cx - w * 0.015,
        cy - w * 0.035,
        cw + w * 0.03,
        w * 0.04,
        0.0,
        veil(art::hex(pot)),
    );
    let mut body = Shape::new();
    body.move_to(x, base).line_to(x, eaves);
    if house.gable {
        body.line_to(x + w / 2.0, eaves - rh);
    }
    body.line_to(x + w, eaves).line_to(x + w, base).close();
    across(canvas, &body, &sides);
    // Damp at its foot.
    art::rect(
        canvas,
        x,
        base - h * 0.07,
        w,
        h * 0.07,
        0.0,
        veil(shade).opacity(0.3),
    );
    let e = w * 0.07;
    if house.gable {
        // Its two planes seen on edge, the left one in the light.
        let top = eaves - rh - e * 0.5;
        let thick = w * 0.1;
        let mid = x + w / 2.0;
        let inner = Shape::polygon(&[
            (x, eaves + e * 1.7),
            (mid, top + thick),
            (x + w, eaves + e * 1.7),
            (x + w, eaves + e * 2.7),
            (mid, top + thick * 1.8),
            (x, eaves + e * 2.7),
        ]);
        canvas.fill(&inner, line.opacity(0.2 * (1.0 - STEPS[house.terrace].2)));
        for (side, tone) in [
            (-1.0, mix(roof, art::hex(0xffd9a8), 0.22)),
            (1.0, mix(roof, art::hex(0x2a2140), 0.26)),
        ] {
            let end = mid + side * (w / 2.0 + e);
            let plane = Shape::polygon(&[
                (end, eaves + e * 0.8),
                (mid, top),
                (mid, top + thick),
                (end - side * e * 0.7, eaves + e * 1.7),
            ]);
            canvas.fill(&plane, veil(tone));
        }
    } else {
        let slope = [
            (x - e, eaves + e * 0.6),
            (x + w * 0.1, eaves - rh * 0.94),
            (x + w * 0.9, eaves - rh * 0.94),
            (x + w + e, eaves + e * 0.6),
        ];
        across(
            canvas,
            &Shape::polygon(&slope),
            &[
                (0.0, veil(mix(roof, art::hex(0xffd9a8), 0.24))),
                (0.5, veil(roof)),
                (1.0, veil(mix(roof, art::hex(0x2a2140), 0.28))),
            ],
        );
        // Courses of tiles, where it stands near enough to see them.
        if !snow {
            let rows = 5;
            for row in 1..rows {
                let t = row as f32 / rows as f32;
                let y = eaves - rh * 0.94 + (rh * 0.94 + e * 0.6) * t;
                let inset = w * 0.1 * (1.0 - t) - e * t;
                let mut course = Shape::new();
                course.move_to(x + inset, y).line_to(x + w - inset, y);
                canvas.stroke(&course, (w * 0.012).max(0.5), line.opacity(0.2));
            }
        }
        art::rect(
            canvas,
            x,
            eaves + e * 0.6,
            w,
            h * 0.07,
            0.0,
            line.opacity(0.22),
        );
    }
    let (windows, (dx, dy, dw, dh)) = house.windows(seed);
    let frame_ink = veil(art::hex(0xefe6d4));
    let rim = (w * 0.018).max(0.4);
    for ((wx, wy, ww, wh), _) in &windows {
        art::rect(
            canvas,
            wx - rim,
            wy - rim,
            ww + rim * 2.0,
            wh + rim * 2.0,
            0.0,
            frame_ink,
        );
        art::rect(canvas, *wx, *wy, *ww, *wh, 0.0, veil(art::hex(0x4a6076)));
        bars(canvas, (*wx, *wy, *ww, *wh), rim, frame_ink);
    }
    art::rect(
        canvas,
        dx - rim,
        dy - rim,
        dw + rim * 2.0,
        dh + rim,
        0.0,
        frame_ink,
    );
    let door = DOORS[(r(5) * 4.0) as usize % 4];
    art::rect(canvas, dx, dy, dw, dh, 0.0, veil(art::hex(door)));
}

/// A window's glazing bars.
fn bars(canvas: &mut Canvas, (x, y, w, h): Rect, thick: f32, ink: Hsla) {
    let t = (thick * 0.8).max(0.4);
    art::rect(canvas, x + w / 2.0 - t / 2.0, y, t, h, 0.0, ink);
    art::rect(canvas, x, y + h * 0.45, w, t, 0.0, ink);
}

/// The windows lit on the hill after dark, over the hour's light: each
/// one's glass and its glow, none where a nearer house stands before it.
pub(super) fn paint_lights(canvas: &mut Canvas, frame: &Frame, view: (f32, f32)) {
    // A nearer row of a folded postcard has no hill of its own.
    if frame.blend_top {
        return;
    }
    let on = super::works::window_light(frame.hour);
    if on <= 0.02 || canvas.origin.1 > foot(frame) + 4.0 {
        return;
    }
    let seed = seed_of_scenery(&frame.scenery);
    let terraces = town(frame, view);
    for (n, (houses, _)) in terraces.iter().enumerate() {
        let (_, _, air) = STEPS[n];
        for (at, house) in houses.iter().enumerate() {
            for ((x, y, w, h), lit) in house.windows(seed).0 {
                let (mx, my) = (x + w / 2.0, y + h / 2.0);
                let hidden = houses[at + 1..]
                    .iter()
                    .chain(terraces[n + 1..].iter().flat_map(|(nearer, _)| nearer))
                    .any(|nearer| nearer.hides(mx, my));
                if !lit || hidden {
                    continue;
                }
                let strength = on * (1.0 - air * 0.5);
                painter::fill_shaded(
                    canvas,
                    &Shape::rounded(x, y, w, h, 0.0),
                    (0.0, y),
                    (0.0, y + h),
                    &[
                        (0.0, art::hex(0xffe3a0).opacity(strength)),
                        (1.0, art::hex(0xf6a850).opacity(strength)),
                    ],
                );
                bars(
                    canvas,
                    (x, y, w, h),
                    w * 0.12,
                    art::hex(0x7a4424).opacity(0.5),
                );
                painter::glow(
                    canvas,
                    mx,
                    my,
                    w * 2.6 + 3.0,
                    w * 2.6 + 3.0,
                    art::hex(0xffab4e).opacity(0.34 * strength),
                );
            }
        }
    }
}

/// The open sea between the horizon and the shore, with a far headland on
/// it, on the band behind the land: `line` the horizon in the band, `tall`
/// the band's height.
pub(super) fn paint_sea(
    canvas: &mut Canvas,
    frame: &Frame,
    (from, to): (f32, f32),
    (line, tall): (f32, f32),
) {
    let haze = frame.haze();
    let near = art::hex(frame.scenery.near);
    let seed = seed_of_scenery(&frame.scenery);
    let w = frame.view_w.max(1.0);
    let far = art::hex(frame.scenery.far);
    let h = frame.height;
    // Two headlands, paler than anything ashore.
    for (n, (high, air)) in [(0.055, 0.72), (0.03, 0.58)].into_iter().enumerate() {
        let crest = |x: f32| {
            let t = x / (w * (0.52 - 0.2 * n as f32)) + 2.1 * n as f32 + (seed % 7) as f32;
            line + 1.0 - h * high * (t.sin() * 0.9 + 0.12 * (t * 4.3).sin()).max(-0.02)
        };
        let mut land = Shape::new();
        land.move_to(from, line + 2.0);
        let mut x = from;
        while x <= to {
            land.line_to(x, crest(x));
            x += 8.0;
        }
        land.line_to(x, line + 2.0).close();
        canvas.fill(&land, seasoned(frame, mix(far, haze, air), 0.5));
    }
    painter::fill_shaded(
        canvas,
        &Shape::polygon(&[
            (from, line),
            (to, line),
            (to, tall + 4.0),
            (from, tall + 4.0),
        ]),
        (0.0, line),
        (0.0, tall),
        &[
            (0.0, mix(near, haze, 0.62)),
            (0.3, mix(near, haze, 0.32)),
            (1.0, mix(near, haze, 0.06)),
        ],
    );
    // Lines of light on it, longer toward the shore.
    let cell = 34.0;
    for number in (from / cell).floor() as i32 - 1..=(to / cell).ceil() as i32 {
        let r = roll(seed, number, 1700);
        for n in 0..5 {
            let depth = r(n * 5 + 1);
            let y = line + 3.0 + depth * depth * (tall - line);
            let long = (5.0 + 26.0 * depth) * (0.5 + r(n * 5 + 2));
            let bright = r(n * 5 + 3) < 0.6;
            let ink = if bright {
                mix(haze, gpui::white(), 0.4)
            } else {
                art::shade(near, -0.2)
            };
            art::ellipse(
                canvas,
                (number as f32 + r(n * 5 + 4)) * cell,
                y,
                long,
                0.5 + depth * 0.8,
                ink.opacity(0.14 + 0.2 * r(n * 5)),
            );
        }
    }
}

/// The street the town stands on, from the foot of the hill to the waterfront:
/// setts in courses, nearer ones larger, with a wall where each row of
/// buildings steps up behind it.
pub(super) fn paint_street(canvas: &mut Canvas, frame: &Frame, (from, to): (f32, f32)) {
    let (top, bottom) = (foot(frame), frame.quay_top());
    let k = (frame.height / 848.0).clamp(0.3, 1.3);
    let seed = seed_of_scenery(&frame.scenery);
    let stone = stone(frame);
    let edge = |x: f32| top + 2.0 * k * (x / (0.19 * frame.view_w.max(1.0))).sin();
    let mut ground = Shape::new();
    ground.move_to(from, bottom + 2.0);
    let mut x = from;
    while x < to + 24.0 {
        ground.line_to(x, edge(x));
        x += 24.0;
    }
    ground.line_to(x, bottom + 2.0).close();
    painter::fill_shaded(
        canvas,
        &ground,
        (0.0, top),
        (0.0, bottom),
        &[
            (0.0, mix(art::shade(stone, -0.1), frame.haze(), 0.12)),
            (1.0, art::shade(stone, 0.03)),
        ],
    );
    if frame.height < 360.0 {
        return;
    }
    // Setts: each course deeper than the one behind it.
    let joint = art::shade(stone, -0.34);
    let mut y = top + 5.0 * k;
    let mut course = 0;
    while y < bottom {
        let near = (y - top) / (bottom - top).max(1.0);
        let deep = (4.6 + 6.4 * near) * k;
        let wide = deep * 2.1;
        let offset = if course % 2 == 0 { 0.0 } else { wide / 2.0 };
        let first = ((from - offset) / wide).floor() as i32 - 1;
        let last = ((to - offset) / wide).ceil() as i32 + 1;
        for number in first..=last {
            let r = roll(seed, number, 2000 + course);
            let x = number as f32 * wide + offset;
            // Only some are picked out, as a painter would.
            let pick = r(1);
            if pick < 0.34 {
                let tone = if pick < 0.17 {
                    art::shade(stone, -0.2)
                } else {
                    mix(stone, art::hex(0xfff0cf), 0.5)
                };
                canvas.rect(
                    x + 0.6 * k,
                    y + 0.6 * k,
                    wide - 1.2 * k,
                    deep - 1.2 * k,
                    deep * 0.28,
                    tone.opacity(0.1 + 0.18 * r(2)),
                );
            }
            if r(3) < 0.55 {
                let mut cut = Shape::new();
                cut.move_to(x, y + 0.8 * k).line_to(x, y + deep - 0.8 * k);
                canvas.stroke(&cut, 0.7 * k, joint.opacity(0.2));
            }
        }
        let mut row = Shape::new();
        row.move_to(from, y).line_to(to, y);
        canvas.stroke(&row, 0.7 * k, joint.opacity(0.17));
        y += deep;
        course += 1;
    }
    paint_commons(canvas, frame, (from, to), k, seed);
    paint_greens(canvas, frame, (from, to), k, seed, Row::Upper);
    // The upper street stands a few steps over the lower one: a low wall
    // with stairs let into it.
    let (line, high) = (frame.height * 0.562, frame.figure_h * 0.24);
    if line < top + high {
        paint_greens(canvas, frame, (from, to), k, seed, Row::Lower);
        return;
    }
    let bay = stair_bay(frame);
    let face = mix(art::shade(stone, -0.16), art::hex(0x7d7678), 0.3);
    art::rect(canvas, from, line, to - from, high, 0.0, face);
    blocks(canvas, (from, to), (line, high), 3, face, seed, k);
    art::rect(
        canvas,
        from,
        line - 1.6 * k,
        to - from,
        2.6 * k,
        0.0,
        art::shade(stone, 0.16),
    );
    canvas.gradient(
        from,
        line + high,
        to - from,
        high * 0.8,
        180.0,
        (art::hex(0x2d283c).opacity(0.26), 0.0),
        (art::hex(0x2d283c).opacity(0.0), 1.0),
    );
    for number in (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32 {
        let (x, wide) = (stairs_at(frame, seed, number), frame.figure_h * 1.5);
        for step in 0..4 {
            let share = step as f32 / 4.0;
            let y = line + high * share;
            let out = wide * (1.0 + 0.1 * share);
            let left = x - (out - wide) / 2.0;
            art::rect(
                canvas,
                left,
                y,
                out,
                high * 0.15,
                0.0,
                art::shade(stone, 0.12),
            );
            art::rect(
                canvas,
                left,
                y + high * 0.15,
                out,
                high * 0.13,
                0.0,
                art::shade(stone, -0.3),
            );
        }
    }
    let steps = (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32;
    let steps = steps
        .map(|number| stairs_at(frame, seed, number) + frame.figure_h * 0.75)
        .collect::<Vec<_>>();
    let bed = super::pavement::Bed {
        top: line + high,
        bottom,
        stone,
        k,
        seed,
    };
    super::pavement::paint_street(canvas, frame, bed, (from, to), &steps);
    // What grows at the foot of the wall stands in front of it.
    paint_greens(canvas, frame, (from, to), k, seed, Row::Lower);
}

/// Which street's trees and planters: the upper one's stand on the terrace,
/// behind its wall, the lower one's in front.
#[derive(Clone, Copy, PartialEq)]
enum Row {
    Upper,
    Lower,
}

/// How far apart the stairs between the two streets are.
fn stair_bay(frame: &Frame) -> f32 {
    frame.view_w.max(1.0) * 0.21
}

/// Where the middle of one flight of them is.
fn stairs_at(frame: &Frame, seed: u32, number: i32) -> f32 {
    (number as f32 + 0.2 + 0.5 * roll(seed, number, 2400)(1)) * stair_bay(frame)
}

/// The town's commons: the middle of the upper street is grass, a lawn
/// between each flight of stairs and the next with a kerb round it, so the
/// paths run where people walk and no stretch of the street is bare stone.
/// It lies flat under everything that stands there, a house's garden or a
/// green for a maypole alike.
fn paint_commons(canvas: &mut Canvas, frame: &Frame, (from, to): (f32, f32), k: f32, seed: u32) {
    let (p, stone) = (frame.figure_h, stone(frame));
    let (top, bottom) = (foot(frame) + p * 0.42, frame.height * 0.562 - p * 0.2);
    let deep = bottom - top;
    if deep < p * 0.35 {
        return;
    }
    let bay = stair_bay(frame);
    let snow = matches!(frame.cover, Some(GroundCover::Snow));
    let grass = if snow {
        mix(stone, art::hex(0xf2f6fa), 0.75)
    } else {
        mix(seasoned(frame, art::hex(0x7f9a5c), 0.75), stone, 0.1)
    };
    for number in (from / bay).floor() as i32 - 2..=(to / bay).ceil() as i32 + 1 {
        let r = roll(seed, number, 2300);
        let path = p * 0.62;
        let left = stairs_at(frame, seed, number) + path;
        let right = stairs_at(frame, seed, number + 1) - path;
        let wide = right - left;
        if wide < p * 1.4 || right < from - p || left > to + p {
            continue;
        }
        let round = (deep * 0.46).min(wide * 0.3);
        // Its kerb, a shade under it and light along the top.
        canvas.rect(
            left - 3.0 * k,
            top - 1.5 * k,
            wide + 6.0 * k,
            deep + 6.0 * k,
            round,
            art::shade(stone, -0.3).opacity(0.75),
        );
        canvas.rect(
            left - 3.0 * k,
            top - 3.0 * k,
            wide + 6.0 * k,
            deep + 6.0 * k,
            round,
            art::shade(stone, 0.13),
        );
        canvas.rect(left, top, wide, deep, round, art::shade(grass, -0.1));
        canvas.rect(
            left + 1.5 * k,
            top + 2.5 * k,
            wide - 3.0 * k,
            deep - 3.0 * k,
            round,
            grass,
        );
        // The light lying over it in long soft swathes.
        for n in 0..4 {
            let along = left + wide * (0.18 + 0.64 * r(10 + n));
            let down = top + deep * (0.28 + 0.46 * r(20 + n));
            let reach = (wide * 0.16).min(p * 1.1);
            canvas.soft(
                along,
                down,
                reach,
                deep * 0.13,
                deep * 0.1,
                if n % 2 == 0 {
                    mix(grass, art::hex(0xf0e6a0), 0.35).opacity(0.5)
                } else {
                    art::shade(grass, -0.16).opacity(0.45)
                },
            );
        }
        if snow {
            continue;
        }
        // Blades here and there, and daisies in drifts.
        let blades = (wide / (p * 0.13)) as i32;
        for n in 0..blades {
            let (u, v) = (r(100 + n * 3), r(101 + n * 3));
            // Clear of the rounded corners.
            let x = left + round * 0.7 + (wide - round * 1.4) * u;
            let y = top + deep * (0.14 + 0.76 * v);
            let tall = p * (0.045 + 0.035 * r(102 + n * 3));
            let ink = if n % 3 == 0 {
                mix(grass, art::hex(0xf0e6a0), 0.35)
            } else {
                art::shade(grass, -0.24)
            };
            let mut tuft = Shape::new();
            for lean in [-0.45_f32, 0.0, 0.45] {
                tuft.move_to(x + lean * tall * 0.4, y)
                    .line_to(x + lean * tall * 1.5, y - tall * (1.0 - lean.abs() * 0.4));
            }
            canvas.stroke(&tuft, 1.1 * k, ink.opacity(0.75));
        }
        if matches!(frame.cover, Some(GroundCover::Frost)) {
            continue;
        }
        for drift in 0..3 {
            let at = left + wide * (0.15 + 0.7 * r(400 + drift));
            let down = top + deep * (0.25 + 0.55 * r(410 + drift));
            let flower = [0xf6f0e2, 0xf0d27a, 0xe9b8b0][(r(420 + drift) * 3.0) as usize % 3];
            for n in 0..7 {
                let (u, v) = (r(430 + drift * 20 + n) - 0.5, r(440 + drift * 20 + n) - 0.5);
                art::circle(
                    canvas,
                    at + u * p * 1.1,
                    down + v * deep * 0.3,
                    (1.2 + 0.9 * r(450 + n)) * k,
                    art::hex(flower).opacity(0.9),
                );
            }
        }
    }
}

/// The town's trees and planted beds, in the gaps the buildings and the
/// things on the street leave: along the back of the upper street, and
/// on the lower one, close under its wall.
fn paint_greens(
    canvas: &mut Canvas,
    frame: &Frame,
    (from, to): (f32, f32),
    k: f32,
    seed: u32,
    row: Row,
) {
    let p = frame.figure_h;
    let itself = |ink: Hsla| ink;
    let clear = |x: f32, base: f32, half: f32| {
        frame.buildings.iter().all(|b| {
            (b.x - x).abs() > b.w * 0.5 + half || base < b.base - b.h * 1.1 || base > b.base + p
        }) && frame
            .things
            .iter()
            .all(|t| (t.x - x).abs() > t.w * 0.5 + half || (t.base - base).abs() > p * 1.6)
    };
    let (row, line, size, stride) = match row {
        Row::Upper => (0, 0.508, 0.42, 2.3),
        Row::Lower => (1, 0.606, 0.52, 3.1),
    };
    let base = frame.height * line;
    if base >= foot(frame) + p * 0.3 {
        let bay = p * stride;
        for number in (from / bay).floor() as i32 - 1..=(to / bay).ceil() as i32 + 1 {
            let r = roll(seed, number, 2200 + row);
            let x = (number as f32 + 0.25 + 0.5 * r(1)) * bay;
            let half = p * 0.5;
            if !clear(x, base, half) {
                continue;
            }
            if r(2) < 0.3 {
                paint_stores(canvas, frame, (x, base, p), &r);
                continue;
            }
            // A bed cut into the stones: its kerb, its earth, its plants.
            let (deep, wide) = (p * 0.15, half * (0.75 + 0.35 * r(3)));
            canvas.soft(
                x + 2.0 * k,
                base + deep * 0.6,
                wide * 1.15,
                deep,
                4.0 * k,
                art::hex(0x2d283c).opacity(0.2),
            );
            art::ellipse(
                canvas,
                x,
                base + k,
                wide,
                deep,
                art::shade(stone(frame), -0.3),
            );
            art::ellipse(canvas, x, base, wide, deep, art::shade(stone(frame), 0.14));
            art::ellipse(
                canvas,
                x,
                base,
                wide * 0.88,
                deep * 0.74,
                seasoned(frame, art::hex(0x6d7d4e), 0.8),
            );
            if r(4) < 0.62 {
                tree(
                    canvas,
                    frame,
                    (x, base, p * size * (0.85 + 0.4 * r(5))),
                    seed,
                    number + 7000 * (row + 1),
                    &itself,
                );
                continue;
            }
            let bush = seasoned(frame, art::hex(0x5d8054), 0.5);
            for n in 0..7 {
                let along = (n as f32 / 6.0 - 0.5) * wide * 1.4;
                let r_ = p * (0.09 + 0.05 * r(20 + n));
                let tone = if r(30 + n) < 0.5 {
                    bush
                } else {
                    mix(bush, art::hex(0xf2d98a), 0.3)
                };
                art::ellipse(canvas, x + along, base - r_ * 0.7, r_ * 1.25, r_, tone);
                if r(40 + n) < 0.55
                    && !matches!(frame.cover, Some(GroundCover::Snow | GroundCover::Frost))
                {
                    let flower = [0xe9b8b0, 0xf0d9a0, 0xf4ece0][(r(50 + n) * 3.0) as usize % 3];
                    art::circle(
                        canvas,
                        x + along,
                        base - r_ * 1.4,
                        1.7 * k,
                        art::hex(flower),
                    );
                }
            }
        }
    }
}

/// What a working day leaves about the street: a stack of crates, a
/// barrel or two, a coil of rope.
fn paint_stores(
    canvas: &mut Canvas,
    frame: &Frame,
    (x, base, p): (f32, f32, f32),
    r: &dyn Fn(i32) -> f32,
) {
    let wood = [0xa97c50, 0x94683f, 0xb58a5c].map(art::hex);
    let shade = art::hex(0x2d283c);
    canvas.soft(
        x + p * 0.1,
        base,
        p * 0.5,
        p * 0.07,
        p * 0.05,
        shade.opacity(0.26),
    );
    let boxed = |canvas: &mut Canvas, left: f32, foot: f32, w: f32, h: f32, tone: Hsla| {
        art::rect(
            canvas,
            left,
            foot - h,
            w,
            h,
            p * 0.012,
            art::shade(tone, -0.42),
        );
        let e = p * 0.014;
        for board in 0..3 {
            let deep = (h - e * 4.0) / 3.0;
            art::rect(
                canvas,
                left + e,
                foot - h + e + (deep + e) * board as f32,
                w - e * 2.0,
                deep,
                0.0,
                art::shade(tone, 0.06 - 0.07 * board as f32),
            );
        }
        for post in [left + e, left + w - p * 0.05 - e] {
            art::rect(
                canvas,
                post,
                foot - h + e,
                p * 0.05,
                h - e * 2.0,
                0.0,
                art::shade(tone, -0.12),
            );
        }
        // Its far side in shade.
        art::rect(
            canvas,
            left + w * 0.72,
            foot - h,
            w * 0.28,
            h,
            0.0,
            shade.opacity(0.13),
        );
    };
    let barrel = |canvas: &mut Canvas, at: f32, h: f32, tone: Hsla| {
        let (w, top) = (h * 0.36, base - h);
        let mut body = Shape::new();
        body.move_to(at - w * 0.8, top)
            .line_to(at + w * 0.8, top)
            .curve_to(at + w * 0.8, base, at + w * 1.35, base - h * 0.5)
            .line_to(at - w * 0.8, base)
            .curve_to(at - w * 0.8, top, at - w * 1.35, base - h * 0.5)
            .close();
        canvas.fill(&body, tone);
        canvas.stroke(&body, p * 0.018, art::shade(tone, -0.45));
        for hoop in [0.24, 0.72] {
            let half = w * 0.98;
            art::rect(
                canvas,
                at - half,
                top + h * hoop,
                half * 2.0,
                h * 0.07,
                0.0,
                art::hex(0x4a4a50),
            );
        }
        art::ellipse(canvas, at, top, w * 0.8, h * 0.06, art::shade(tone, -0.25));
        art::rect(
            canvas,
            at + w * 0.35,
            top + h * 0.04,
            w * 0.6,
            h * 0.92,
            w * 0.3,
            shade.opacity(0.13),
        );
    };
    let pick = |n: i32| wood[(r(n) * 3.0) as usize % 3];
    if r(61) < 0.55 {
        let (w, h) = (p * 0.4, p * 0.26);
        boxed(canvas, x - w, base, w, h, pick(62));
        boxed(canvas, x + p * 0.02, base, w * 0.86, h * 0.86, pick(63));
        if r(64) < 0.7 {
            boxed(canvas, x - w * 0.62, base - h, w * 0.8, h * 0.9, pick(65));
        }
    } else {
        barrel(canvas, x - p * 0.16, p * 0.44, pick(66));
        barrel(canvas, x + p * 0.18, p * 0.4, pick(67));
    }
    if matches!(frame.cover, Some(GroundCover::Snow)) {
        canvas.soft(
            x,
            base,
            p * 0.45,
            p * 0.04,
            p * 0.03,
            art::hex(0xf2f6fa).opacity(0.7),
        );
    }
}

/// The town's stone: warm, a step darker than its limewashed walls.
pub(super) fn stone(frame: &Frame) -> Hsla {
    seasoned(frame, art::hex(0xc9b9a2), 0.9)
}

/// Blocks of masonry over a face of wall `high` tall from `top` down.
fn blocks(
    canvas: &mut Canvas,
    (from, to): (f32, f32),
    (top, high): (f32, f32),
    rows: i32,
    ink: Hsla,
    seed: u32,
    k: f32,
) {
    let deep = high / rows as f32;
    let wide = deep * 2.7;
    for row in 0..rows {
        let y = top + deep * row as f32;
        let offset = wide * 0.5 * (row % 2) as f32;
        for number in ((from - offset) / wide).floor() as i32..=((to - offset) / wide).ceil() as i32
        {
            let r = roll(seed, number, 2600 + row);
            let tone = if r(1) < 0.5 {
                art::shade(ink, -0.16 * r(2))
            } else {
                mix(ink, art::hex(0xf0d8ae), 0.24 * r(2))
            };
            canvas.rect(
                number as f32 * wide + offset + 0.5 * k,
                y + 0.5 * k,
                wide - 1.0 * k,
                deep - 1.0 * k,
                1.2 * k,
                tone,
            );
        }
    }
}

/// The waterfront's face going down into the water: coursed stone under a pale
/// coping, dark and green where the tide has been.
pub(super) fn paint_wall(canvas: &mut Canvas, frame: &Frame, (from, to): (f32, f32)) {
    let k = (frame.height / 848.0).clamp(0.3, 1.3);
    let seed = seed_of_scenery(&frame.scenery);
    let top = frame.front - 7.0 * k;
    let high = wall_foot(frame) - top;
    let stone = stone(frame);
    let face = mix(art::shade(stone, -0.3), art::hex(0x6a6672), 0.5);
    art::rect(
        canvas,
        from,
        top,
        to - from,
        high,
        0.0,
        art::shade(face, -0.28),
    );
    blocks(canvas, (from, to), (top, high), 4, face, seed, k);
    canvas.gradient(
        from,
        top,
        to - from,
        high,
        180.0,
        (art::hex(0x2a2238).opacity(0.05), 0.0),
        (art::hex(0x2a2238).opacity(0.42), 1.0),
    );
    // The weed line, ragged along its top.
    let weed = art::hex(0x3f4f3a);
    let cell = 5.0 * k;
    for number in (from / cell).floor() as i32..=(to / cell).ceil() as i32 {
        let r = roll(seed, number, 2800);
        let tall = high * (0.12 + 0.14 * r(1));
        art::rect(
            canvas,
            number as f32 * cell,
            top + high - tall,
            cell + 0.4,
            tall,
            0.0,
            weed.opacity(0.85),
        );
    }
    art::rect(
        canvas,
        from,
        top - 5.0 * k,
        to - from,
        6.0 * k,
        0.0,
        art::shade(stone, 0.12),
    );
    art::rect(
        canvas,
        from,
        top + 1.0 * k,
        to - from,
        2.4 * k,
        0.0,
        art::hex(0x2a2238).opacity(0.34),
    );
    // Its shade on the water under it.
    canvas.gradient(
        from,
        top + high,
        to - from,
        high * 0.9,
        180.0,
        (art::hex(0x101a30).opacity(0.4), 0.0),
        (art::hex(0x101a30).opacity(0.0), 1.0),
    );
}

/// Where the waterfront's wall meets the water.
pub(super) fn wall_foot(frame: &Frame) -> f32 {
    let k = (frame.height / 848.0).clamp(0.3, 1.3);
    frame.front - 7.0 * k + frame.figure_h * 0.62
}

/// The town upside down in the water, broken into strips by the swell:
/// the wall's stone first, then the walls and roofs of what stands on the
/// waterfront over it, each fading as it goes down.
pub(super) fn paint_mirror(canvas: &mut Canvas, frame: &Frame, (from, to): (f32, f32)) {
    let k = (frame.height / 848.0).clamp(0.3, 1.3);
    let seed = seed_of_scenery(&frame.scenery);
    let line = wall_foot(frame);
    let reach = (frame.height - line) * 0.8;
    let near = art::hex(frame.scenery.near);
    let mut strips = |x: f32, half: f32, depth: (f32, f32), ink: Hsla, salt: i32| {
        if x + half < from || x - half > to {
            return;
        }
        let mut y = line + reach * depth.0 + 1.0;
        let mut row = 0;
        while y < line + reach * depth.1 {
            let down = (y - line) / reach;
            let r = roll(seed, row, salt);
            let thick = (1.1 + 2.6 * down) * k;
            let sway = (r(1) - 0.5) * half * (0.12 + 0.5 * down);
            let wide = half * (0.72 + 0.5 * r(2));
            // Broken unevenly, its ends drawn out thin by the swell.
            if r(4) > 0.16 + 0.3 * down {
                art::ellipse(
                    canvas,
                    x + sway,
                    y,
                    wide * (0.55 + 0.6 * r(5)),
                    thick * 0.62,
                    ink.opacity(0.5 * (1.0 - down).powf(1.2) * (0.5 + 0.5 * r(6))),
                );
            }
            y += thick * (1.1 + 1.5 * r(3));
            row += 1;
        }
    };
    let cell = 46.0 * k;
    let stone = mix(stone(frame), near, 0.5);
    for number in (from / cell).floor() as i32 - 1..=(to / cell).ceil() as i32 + 1 {
        let r = roll(seed, number, 2990);
        strips(
            (number as f32 + r(1)) * cell,
            cell * (0.4 + 0.5 * r(2)),
            (0.0, 0.08 + 0.16 * r(3)),
            stone,
            3000 + number,
        );
    }
    for building in &frame.buildings {
        // Only what stands near the waterfront reaches the water.
        let far = (frame.front - building.base) / frame.height;
        if building.moving() || !(-0.02..0.2).contains(&far) {
            continue;
        }
        let (wall, roof) = (
            mix(building.palette.wall, near, 0.42),
            mix(building.palette.roof, near, 0.35),
        );
        let begin = 0.06 + far * 1.4;
        let salt = 4000 + building.index as i32 * 7;
        let half = building.w * 0.42;
        strips(building.x, half, (begin, begin + 0.34), wall, salt);
        strips(
            building.x,
            half * 0.8,
            (begin + 0.34, begin + 0.52),
            roof,
            salt + 1,
        );
    }
}

/// Where the walls of a building meet the ground, left and right of its
/// middle in its own widths, a little inside them.
fn walls_of(building: &BuildingPaint) -> (f32, f32) {
    use world_projection::DrawShape;
    let Some(drawing) = &building.drawing else {
        let palette = &building.palette;
        let (from, to) = palette
            .art
            .or_else(|| crate::works::kit(palette.setting, building.shape))
            .and_then(crate::works::foot_of)
            .unwrap_or((-0.45, 0.45));
        let (from, to) = if building.flip {
            (-to, -from)
        } else {
            (from, to)
        };
        return (from.min(-0.02) + 0.02, to.max(0.02) - 0.02);
    };
    let (mut from, mut to) = (0.0_f32, 0.0_f32);
    for part in &drawing.parts {
        let (l, r, foot) = match &part.shape {
            DrawShape::Rect { x, y, w, .. } => (*x, x + w, *y),
            DrawShape::Ellipse { x, y, rx, ry } => (x - rx * 0.5, x + rx * 0.5, y - ry),
            DrawShape::Polygon { points } => {
                let foot = points.iter().map(|at| at.1).fold(f32::MAX, f32::min);
                let on = points.iter().filter(|at| at.1 <= foot + 0.02);
                on.fold((0.0_f32, 0.0_f32, foot), |(l, r, foot), at| {
                    (l.min(at.0), r.max(at.0), foot)
                })
            }
            DrawShape::Line { .. } => continue,
        };
        if foot <= 0.04 {
            (from, to) = (from.min(l), to.max(r));
        }
    }
    if building.flip {
        (from, to) = (-to, -from);
    }
    (from.max(-0.47) + 0.02, to.min(0.47) - 0.02)
}

/// The shadow a building casts on the street, in its own outline: walls,
/// eaves and ridge laid down away from the sun, fading toward the shore.
pub(super) fn paint_cast(
    canvas: &mut Canvas,
    building: &BuildingPaint,
    (away, high): (f32, f32),
    ink: Hsla,
    shore: Option<(f32, f32)>,
) {
    let (w, h) = (building.w, building.h);
    let long = 0.14 + 0.36 * (1.0 - high);
    let room = shore.map_or(f32::MAX, |(from, _)| (from - building.base).max(0.0));
    let down = (h * long * 0.42).min(room);
    let over = away.signum() * (h * long * 1.15).min(down * 2.4);
    let (left, right, base) = (
        building.x - w * 0.47,
        building.x + w * 0.47,
        building.base - 0.5,
    );
    let at = |x: f32, up: f32| (x + over * up, base + down * up);
    // It begins at the foot of the walls, within them: eaves lay their
    // shadow further out, on a slope, not a straight line beside the wall.
    let (from, to) = walls_of(building);
    let (from, to) = (building.x + w * from, building.x + w * to);
    let outline = Shape::polygon(&[
        at(from, 0.0),
        at(left.clamp(from - down, from), 0.62),
        at(building.x - w * 0.2, 1.0),
        at(building.x + w * 0.2, 1.0),
        at(right.clamp(to, to + down), 0.62),
        at(to, 0.0),
    ]);
    painter::fill_shaded(
        canvas,
        &outline,
        (0.0, base),
        (0.0, base + down.max(1.0)),
        &[(0.0, ink.opacity(0.26)), (1.0, ink.opacity(0.08))],
    );
}

/// A cloud with a flat foot and a heaped head: its body in the hour's
/// shade, its crown in the light.
pub(super) fn paint_cloud(
    window: &mut dyn Brush,
    (x, y): (f32, f32),
    s: f32,
    ink: Hsla,
    frame: &Frame,
    index: i32,
) {
    let (top, _) = sky_colours(frame);
    let shade = mix(ink, top, 0.42).opacity(ink.a * 0.8);
    let long = 1.0 + 0.35 * (index % 3) as f32;
    for (dx, dy, rx, ry) in [
        (0.0, 9.0, 92.0, 7.0),
        (-46.0, 3.0, 34.0, 10.0),
        (-10.0, -3.0, 38.0, 15.0),
        (30.0, 1.0, 34.0, 12.0),
        (62.0, 6.0, 26.0, 7.0),
    ] {
        window.soft(
            x + dx * s * long,
            y + dy * s,
            rx * s,
            ry * s,
            7.0 * s,
            shade,
        );
    }
    for (dx, dy, rx, ry) in [
        (-44.0, -2.0, 26.0, 5.5),
        (-8.0, -10.0, 30.0, 8.0),
        (32.0, -5.0, 26.0, 6.0),
    ] {
        window.soft(
            x + dx * s * long,
            y + dy * s,
            rx * s,
            ry * s,
            6.0 * s,
            ink.opacity(ink.a * 0.85),
        );
    }
}
