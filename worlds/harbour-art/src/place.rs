//! The harbour itself: sky, hill, town, street, quay, beach and light.
//! It stands still, so it is painted once for the day and once for the
//! night and kept.

use crate::{ink, tone};
use world_paint::{hex, mix, Colour, Paint, Path, Pen, P};

/// Which way the year has turned. A game is one season.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    /// The first game is in summer.
    pub fn of(season: i64) -> Self {
        match season.rem_euclid(4) {
            1 => Self::Summer,
            2 => Self::Autumn,
            3 => Self::Winter,
            _ => Self::Spring,
        }
    }

    /// Leaves: dark, middle, light.
    fn leaves(self) -> [Colour; 3] {
        match self {
            Self::Spring => [hex(0x5f8f5a), hex(0xe59fb2), hex(0xf8d3da)],
            Self::Summer => [hex(0x3f6b4c), hex(0x5a8a56), hex(0x86ae66)],
            Self::Autumn => [hex(0x9a4a2c), hex(0xcc7433), hex(0xeaa94a)],
            Self::Winter => [hex(0x6f7f88), hex(0xb9c8cf), hex(0xf4f7f6)],
        }
    }

    fn grass(self) -> [Colour; 2] {
        match self {
            Self::Spring => [hex(0xa9c4a4), hex(0x97bd80)],
            Self::Summer => [hex(0x9fb7a6), hex(0x86a878)],
            Self::Autumn => [hex(0xb9b192), hex(0xb79a5f)],
            Self::Winter => [hex(0xd3dee2), hex(0xe7eeee)],
        }
    }
}

struct Rng(u32);

impl Rng {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = (self.0 ^ (self.0 >> 15)).wrapping_mul(1 | self.0);
        t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        ((t ^ (t >> 14)) >> 8) as f32 / 16_777_216.0
    }

    fn upto(&mut self, n: usize) -> usize {
        ((self.next() * n as f32) as usize).min(n - 1)
    }

    fn odd(&mut self, chance: f32) -> bool {
        self.next() < chance
    }
}

/// Where the sea meets the quay, and lamps stand.
pub const SEA: f32 = 806.0;
const LAMPS: [P; 5] = [
    (438.0, 548.0),
    (1168.0, 548.0),
    (356.0, 718.0),
    (838.0, 704.0),
    (24.0, 720.0),
];
/// How much of a lamp's light, or a lantern's, falls on somebody at (x, y).
pub(crate) fn lit(stage: &harbour::play::Stage, x: f32, y: f32) -> f32 {
    use harbour::play::Part;
    let near = |at: P, reach: f32| {
        let far = (at.0 - x).hypot((at.1 - y) * 1.5);
        (1.0 - far / reach).max(0.0)
    };
    let lanterns = harbour::cast::Actor::all().filter_map(|actor| {
        let being = stage.get(actor);
        let shows = being.get(Part::Show) > 0.5 && crate::shines(actor, being);
        (shows && actor.as_thing().is_some())
            .then(|| near((being.get(Part::X), being.get(Part::Y)), 260.0))
    });
    let lamps = LAMPS.into_iter().map(|at| near(at, 210.0));
    lamps.chain(lanterns).fold(0.0, f32::max).sqrt() * 0.75
}

pub(crate) const NIGHT: Colour = hex(0x4a559c);

struct Brush<'a> {
    pen: &'a mut Pen,
    rng: Rng,
    season: Season,
    night: bool,
    lit: Vec<(f32, f32, f32, f32)>,
}

/// The whole place from `left` to `right` and `top` to `foot`.
pub fn place(
    pen: &mut Pen,
    season: Season,
    night: bool,
    left: f32,
    right: f32,
    top: f32,
    foot: f32,
) {
    let mut brush = Brush {
        pen,
        rng: Rng(11),
        season,
        night,
        lit: Vec::new(),
    };
    brush.sky(left, right, top);
    // The stars are not to move the houses about.
    brush.rng = Rng(23);
    let dark = night.then_some((NIGHT, 1.0));
    brush.pen.wash(dark);
    brush.far(left, right);
    brush.town(left, right);
    if night {
        // Before the street is put in front of them.
        brush.pen.wash(None);
        brush.windows();
        brush.pen.wash(dark);
    }
    brush.street(left, right);
    brush.sea(left, right, foot);
    brush.pub_();
    brush.tall_house();
    brush.bakery();
    brush.pier();
    brush.lighthouse();
    brush.lamps(true);
    brush.tree();
    brush.furniture();
    brush.pen.wash(None);
    if night {
        brush.lights();
    }
}

impl Brush<'_> {
    fn sky(&mut self, left: f32, right: f32, top: f32) {
        let (high, low) = match (self.night, self.season) {
            (true, _) => (hex(0x141a3c), hex(0x3d4a80)),
            (_, Season::Spring) => (hex(0x9fcfe0), hex(0xfbe9e2)),
            (_, Season::Summer) => (hex(0x7fc0db), hex(0xf6ecd2)),
            (_, Season::Autumn) => (hex(0x93b9cd), hex(0xfbe0bd)),
            (_, Season::Winter) => (hex(0xaac4d6), hex(0xf0f1ee)),
        };
        // Each goes well under the next, so no hair shows between them in a
        // small picture.
        self.pen.rect(left, top, right - left, 100.0 - top, high);
        self.pen.rect(left, 280.0, right - left, 136.0, low);
        self.pen
            .rect(left, 58.0, right - left, 260.0, Paint::down(high, low));
        if self.night {
            for _ in 0..150 {
                let x = left + self.rng.next() * (right - left);
                let y = top + self.rng.next() * (240.0 - top);
                let r = 0.7 + self.rng.next() * 1.2;
                let a = 0.3 + self.rng.next() * 0.6;
                self.pen.oval(x, y, r, r, hex(0xffffff).fade(a));
            }
            self.pen.glow(1130.0, 96.0, 120.0, hex(0xfff3cf).fade(0.35));
            self.pen.oval(1130.0, 96.0, 30.0, 30.0, hex(0xfff6dc));
            self.pen.oval(1119.0, 88.0, 7.0, 6.0, hex(0xe9dfc4));
            self.pen.oval(1139.0, 106.0, 5.0, 4.0, hex(0xe9dfc4));
        } else {
            self.pen.glow(1130.0, 90.0, 210.0, hex(0xfff4cf).fade(0.55));
            self.pen.oval(1130.0, 90.0, 27.0, 27.0, hex(0xfffbea));
        }
    }

    fn hill(&mut self, left: f32, right: f32, heights: &[f32], colour: Colour) {
        let step = (right - left) / (heights.len() - 1) as f32;
        let mut path = Path::from((left, 640.0)).to((left, heights[0]));
        for (index, two) in heights.windows(2).enumerate() {
            let x = left + step * index as f32;
            path = path.curve(
                (x + step * 0.5, two[0]),
                (x + step * 0.5, two[1]),
                (x + step, two[1]),
            );
        }
        self.pen.fill(path.to((right, 640.0)).close(), colour);
    }

    fn far(&mut self, left: f32, right: f32) {
        self.pen.rect(
            left,
            286.0,
            right - left,
            240.0,
            Paint::down(hex(0x8fbccb), hex(0x4d8ba3)),
        );
        let [far, near] = self.season.grass();
        self.hill(
            left,
            right,
            &[300.0, 268.0, 286.0, 262.0, 290.0, 304.0, 284.0, 300.0],
            far,
        );
        self.hill(
            left,
            right,
            &[
                262.0, 236.0, 214.0, 196.0, 218.0, 262.0, 330.0, 372.0, 380.0,
            ],
            near,
        );
        let [dark, _, light] = self.season.leaves();
        for _ in 0..300 {
            let x = left + self.rng.next() * (right - left);
            let fall = (x - 900.0).max(0.0) * 0.24;
            let y = 236.0 + fall + self.rng.next() * 160.0;
            let colour = if self.rng.odd(0.5) { dark } else { light };
            let (rx, ry) = (8.0 + self.rng.next() * 16.0, 3.0 + self.rng.next() * 4.0);
            self.pen.oval(x, y, rx, ry, colour.fade(0.22));
        }
    }

    fn cottage(&mut self, x: f32, base: f32, w: f32, h: f32, air: f32) {
        const WALL: [u32; 6] = [0xf1e4cb, 0xe6c6a2, 0xdd9a80, 0xecd9a8, 0xb3c9cb, 0xf4efe4];
        const ROOF: [u32; 5] = [0xb0584a, 0x8f4a3e, 0x5b7084, 0x7d5f52, 0xc0704c];
        let haze = hex(0xc9dbd6);
        let wall = hex(WALL[self.rng.upto(6)]);
        let mut roof = hex(ROOF[self.rng.upto(5)]);
        if self.season == Season::Winter {
            roof = mix(roof, hex(0xffffff), 0.82);
        }
        let (wall_, roof_) = (mix(wall, haze, air), mix(roof, haze, air));
        let top = base - h;
        if self.rng.odd(0.5) {
            self.pen.poly(
                &[(x, top), (x + w / 2.0, top - w * 0.52), (x + w, top)],
                wall_,
            );
            self.pen.line(
                &[
                    (x - 3.0, top + 3.0),
                    (x + w / 2.0, top - w * 0.55),
                    (x + w + 3.0, top + 3.0),
                ],
                5.5,
                roof_,
            );
        } else {
            self.pen.poly(
                &[
                    (x - 4.0, top + 2.0),
                    (x + w * 0.12, top - w * 0.42),
                    (x + w * 0.88, top - w * 0.42),
                    (x + w + 4.0, top + 2.0),
                ],
                roof_,
            );
        }
        self.pen.rect(x, top, w, h, wall_);
        let shade = mix(mix(wall, hex(0x5b4a66), 0.22), haze, air);
        self.pen.rect(x + w * 0.86, top, w * 0.14, h, shade);
        let many = if w > 50.0 { 3 } else { 2 };
        for index in 0..many {
            let wx = x + w * (index as f32 + 0.5) / many as f32 - 5.0;
            self.pen.rect(
                wx - 1.5,
                top + 9.0,
                13.0,
                17.0,
                mix(hex(0xf3ead8), haze, air),
            );
            self.pen
                .rect(wx, top + 10.5, 10.0, 14.0, mix(hex(0x48637a), haze, air));
            if self.rng.odd(0.55) {
                self.lit.push((wx, top + 10.5, 10.0, 14.0));
            }
        }
    }

    fn town(&mut self, left: f32, right: f32) {
        let haze = hex(0xc9dbd6);
        let [dark, middle, _] = self.season.leaves();
        for (row, (base, air, width)) in
            [(300.0, 0.5, 42.0), (366.0, 0.32, 50.0), (440.0, 0.14, 58.0)]
                .into_iter()
                .enumerate()
        {
            let mut x = left + 7.0 * row as f32;
            while x < right {
                let w = width * (1.0 + self.rng.next() * 0.4);
                let dip = (x - 820.0).max(0.0) * [0.26, 0.17, 0.08][row];
                let gone = row == 0 && x > 1020.0 || row == 1 && x > 1290.0;
                if gone || self.rng.odd(0.16) {
                    self.pen.oval(
                        x + 18.0,
                        base + dip - 22.0,
                        20.0,
                        22.0,
                        mix(dark, haze, air),
                    );
                    self.pen.oval(
                        x + 12.0,
                        base + dip - 30.0,
                        13.0,
                        12.0,
                        mix(middle, haze, air),
                    );
                    x += 40.0;
                    continue;
                }
                let h = 46.0 + self.rng.next() * 22.0;
                self.cottage(x, base + dip, w, h + 40.0, air);
                x += w + 2.0;
            }
        }
    }

    fn paving(&mut self, left: f32, right: f32, top: f32, foot: f32, rows: usize) {
        let joint = hex(0x7a6555).fade(0.12);
        for row in 0..rows {
            let at = |row: usize| top + (foot - top) * (row as f32 / rows as f32).powf(1.25);
            let (y, high) = (at(row), at(row + 1) - at(row));
            self.pen.rect(left, y, right - left, 1.6, joint);
            let wide = 44.0 + row as f32 * 9.0;
            let mut x = left + if row % 2 == 1 { wide / 2.0 } else { 0.0 };
            while x < right {
                self.pen.rect(x, y, 1.6, high, joint);
                if self.rng.odd(0.2) {
                    let light = if self.rng.odd(0.5) {
                        hex(0xfff3d4).fade(0.16)
                    } else {
                        joint
                    };
                    self.pen
                        .rect(x + 2.0, y + 2.0, wide - 4.0, high - 2.0, light);
                }
                x += wide;
            }
        }
    }

    fn street(&mut self, left: f32, right: f32) {
        let wide = right - left;
        let (light, dark) = if self.season == Season::Winter {
            (hex(0xeef1ee), hex(0xd6dcdc))
        } else {
            (hex(0xdccaa5), hex(0xcfb98f))
        };
        // Upper street.
        self.pen
            .rect(left, 470.0, wide, 124.0, Paint::down(light, dark));
        self.paving(left, right, 494.0, 590.0, 5);
        // The terrace wall, and its stairs.
        self.pen.rect(
            left,
            590.0,
            wide,
            46.0,
            Paint::down(hex(0xb7a27f), hex(0x8f7d68)),
        );
        self.pen
            .rect(left, 584.0, wide, 9.0, mix(hex(0xe9dab8), light, 0.5));
        for row in 0..3 {
            let mut x = left + if row % 2 == 1 { 22.0 } else { 0.0 };
            while x < right {
                if self.rng.odd(0.6) {
                    let colour = if self.rng.odd(0.5) {
                        hex(0x5d4c4c)
                    } else {
                        hex(0xf0dfb8)
                    };
                    self.pen
                        .rect(x, 596.0 + row as f32 * 13.0, 42.0, 12.0, colour.fade(0.15));
                }
                x += 44.0;
            }
        }
        for step in 0..7 {
            let step = step as f32;
            let colour = if step as usize % 2 == 1 {
                hex(0xe3d2ac)
            } else {
                hex(0xd4c199)
            };
            let (x, w) = (712.0 - step * 4.0, 120.0 + step * 8.0);
            self.pen
                .rect(x, 584.0 + step * 8.0, w, 8.5, mix(colour, light, 0.3));
            self.pen
                .rect(x, 591.0 + step * 8.0, w, 2.0, hex(0x5d4c4c).fade(0.22));
        }
        // Lower quay.
        let snow = if self.season == Season::Winter {
            0.85
        } else {
            0.4
        };
        self.pen.rect(
            left,
            636.0,
            wide,
            142.0,
            Paint::down(
                mix(hex(0xd3bf97), light, snow),
                mix(hex(0xe2d1ab), light, snow),
            ),
        );
        self.paving(left, right, 642.0, 778.0, 6);
        self.pen
            .rect(left, 636.0, wide, 9.0, hex(0x5d4c4c).fade(0.18));
        let [dark, middle, _] = self.season.leaves();
        for _ in 0..64 {
            let x = left + self.rng.next() * wide;
            if (690.0..850.0).contains(&x) {
                continue;
            }
            let (rx, ry) = (8.0 + self.rng.next() * 12.0, 5.0 + self.rng.next() * 5.0);
            let colour = if self.rng.odd(0.5) { dark } else { middle };
            self.pen.oval(x, 635.0, rx, ry, colour);
        }
    }

    fn sea(&mut self, left: f32, right: f32, foot: f32) {
        let wide = right - left;
        let (shallow, deep) = match self.season {
            Season::Winter => (hex(0x7ba3b1), hex(0x3f6a80)),
            _ => (hex(0x4f9fb0), hex(0x1f5d7a)),
        };
        self.pen.rect(
            left,
            SEA,
            wide,
            foot.max(960.0) - SEA,
            Paint::down(shallow, deep),
        );
        // The beach runs down into it.
        let sand = if self.season == Season::Winter {
            hex(0xeceae0)
        } else {
            hex(0xf0dcab)
        };
        let shore = |by: f32| {
            Path::from((742.0 - by, 748.0))
                .curve((790.0, 726.0), (1000.0, 722.0), (1072.0 + by, 748.0))
                .curve(
                    (1108.0 + by, 768.0),
                    (1136.0 + by, 790.0),
                    (1150.0 + by, 808.0),
                )
                .curve(
                    (1080.0, 836.0 + by),
                    (960.0, 846.0 + by),
                    (880.0, 842.0 + by),
                )
                .curve(
                    (800.0, 840.0 + by),
                    (700.0, 826.0 + by),
                    (652.0 - by, 808.0),
                )
                .curve(
                    (674.0 - by, 790.0),
                    (706.0 - by, 770.0),
                    (742.0 - by, 748.0),
                )
                .close()
        };
        let foam = |by: f32| {
            Path::from((652.0 - by * 1.6, 804.0))
                .curve(
                    (700.0, 826.0 + by),
                    (800.0, 840.0 + by),
                    (880.0, 842.0 + by),
                )
                .curve(
                    (960.0, 846.0 + by),
                    (1080.0, 836.0 + by),
                    (1150.0 + by * 1.6, 804.0),
                )
                .close()
        };
        self.pen.fill(foam(16.0), shallow.mix(hex(0xffffff), 0.28));
        self.pen.fill(foam(9.0), hex(0xf4fbf8).fade(0.85));
        // Quay wall.
        self.pen.rect(left, 774.0, wide, 14.0, hex(0xefe1c0));
        self.pen.rect(
            left,
            783.0,
            wide,
            30.0,
            Paint::down(hex(0x94806f), hex(0x5f5460)),
        );
        for row in 0..2 {
            let mut x = left + if row == 1 { 26.0 } else { 0.0 };
            while x < right {
                let colour = if self.rng.odd(0.5) {
                    hex(0x3d3447)
                } else {
                    hex(0xe8d3ae)
                };
                self.pen
                    .rect(x, 785.0 + row as f32 * 12.0, 49.0, 10.0, colour.fade(0.13));
                x += 52.0;
            }
        }
        self.pen.fill(shore(5.0), mix(sand, hex(0x9a7a4e), 0.35));
        self.pen
            .fill(shore(0.0), Paint::down(mix(sand, hex(0xe2d1ab), 0.5), sand));
        for _ in 0..90 {
            let (x, y) = (
                740.0 + self.rng.next() * 330.0,
                748.0 + self.rng.next() * 58.0,
            );
            self.pen.oval(x, y, 1.6, 1.0, hex(0x8a6a45).fade(0.35));
        }
        for (x, y, colour) in [
            (772.0, 790.0, 0xf6b7a4),
            (1052.0, 772.0, 0xfff6ea),
            (1010.0, 802.0, 0xe9a9b5),
        ] {
            self.pen.oval(x, y, 5.0, 3.6, hex(colour));
            self.pen
                .line(&[(x, y + 3.0), (x, y - 3.0)], 0.9, hex(0x8a5a4a).fade(0.5));
        }
    }

    fn shade(&mut self, x: f32, y: f32, w: f32) {
        self.pen.oval(x, y, w, 8.0, ink().fade(0.2));
    }

    fn window(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let frame = hex(0xf3ead8);
        self.pen.rect(x - 3.0, y - 3.0, w + 6.0, h + 6.0, frame);
        self.pen
            .rect(x, y, w, h, Paint::down(hex(0x7d9db1), hex(0x34506a)));
        self.pen.poly(
            &[
                (x, y + h * 0.7),
                (x + w * 0.55, y),
                (x + w * 0.8, y),
                (x, y + h),
            ],
            hex(0xffffff).fade(0.12),
        );
        self.pen.rect(x + w / 2.0 - 1.2, y, 2.4, h, frame);
        self.pen.rect(x, y + h * 0.45, w, 2.2, frame);
        self.pen
            .rect(x - 4.0, y + h + 3.0, w + 8.0, 3.0, ink().fade(0.26));
        self.lit.push((x, y, w, h));
    }

    fn grain(
        &mut self,
        (x, y, w, h): (f32, f32, f32, f32),
        colour: Colour,
        many: usize,
        much: f32,
    ) {
        for _ in 0..many {
            let a = much * self.rng.next();
            let (gx, gy) = (x + self.rng.next() * w * 0.94, y + self.rng.next() * h);
            let (gw, gh) = (3.0 + self.rng.next() * 12.0, 1.5 + self.rng.next() * 2.0);
            self.pen
                .rect(gx, gy, gw.min(x + w - gx), gh, colour.fade(a));
        }
    }

    /// A roof with a straight eave and ridge, tiled.
    fn tiles(&mut self, x: f32, w: f32, eave: f32, ridge: f32, inset: f32, colour: Colour) {
        let snow = self.season == Season::Winter;
        let colour = if snow { hex(0xf3f6f6) } else { colour };
        self.pen.poly(
            &[
                (x, eave),
                (x + inset, ridge),
                (x + w - inset, ridge),
                (x + w, eave),
            ],
            Paint::across(
                mix(colour, hex(0xffd9a8), 0.16),
                mix(colour, hex(0x2a2140), 0.2),
            ),
        );
        let deep = hex(0x2a2140).fade(if snow { 0.06 } else { 0.15 });
        let mut y = ridge + 9.0;
        let mut row = 0;
        while y < eave {
            let u = (eave - y) / (eave - ridge);
            let (from, to) = (x + inset * u, x + w - inset * u);
            self.pen.rect(from, y, to - from, 1.6, deep);
            let mut tile = from + if row % 2 == 1 { 9.0 } else { 0.0 };
            while tile + 18.0 < to {
                if self.rng.odd(0.42) {
                    let tint = if self.rng.odd(0.5) {
                        hex(0xffe0b0).fade(0.12)
                    } else {
                        hex(0x2a2140).fade(0.1)
                    };
                    self.pen.rect(tile, y + 1.6, 17.0, 8.4, tint);
                }
                tile += 18.0;
            }
            y += 10.0;
            row += 1;
        }
        self.pen.rect(
            x + inset - 3.0,
            ridge - 3.0,
            w - inset * 2.0 + 6.0,
            6.0,
            mix(colour, ink(), 0.25),
        );
    }

    fn chimney(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.pen
            .rect(x, y, w, h, Paint::across(hex(0x9a6350), hex(0x74473a)));
        self.pen.rect(x - 4.0, y - 4.0, w + 8.0, 7.0, hex(0x5f3d35));
    }

    fn pub_(&mut self) {
        let (x, b, w, h) = (116.0, 506.0, 268.0, 134.0);
        let t = b - h;
        let beam = hex(0x5d3c30);
        self.shade(x + w / 2.0 + 10.0, b, w * 0.55);
        self.pen
            .rect(x, t, w, h, Paint::across(hex(0xf7f0e4), hex(0xcdbdb2)));
        self.grain((x, t, w, h), hex(0x6d5a55), 50, 0.13);
        for (bx, by, bw, bh) in [
            (x, t, 7.0, h),
            (x + w - 7.0, t, 7.0, h),
            (x, t + 56.0, w, 7.0),
            (x + 86.0, t, 6.0, 58.0),
            (x + 176.0, t, 6.0, 58.0),
        ] {
            self.pen.rect(bx, by, bw, bh, beam);
        }
        self.pen
            .line(&[(x + 92.0, t + 56.0), (x + 128.0, t + 3.0)], 5.0, beam);
        self.pen
            .line(&[(x + 176.0, t + 56.0), (x + 140.0, t + 3.0)], 5.0, beam);
        self.chimney(x + 40.0, t - 118.0, 26.0, 50.0);
        self.tiles(x - 20.0, w + 40.0, t + 4.0, t - 86.0, 46.0, hex(0x7d4a3b));
        self.window(x + 24.0, t + 14.0, 42.0, 32.0);
        self.window(x + 202.0, t + 14.0, 42.0, 32.0);
        self.window(x + 22.0, b - 56.0, 72.0, 36.0);
        self.window(x + 188.0, b - 56.0, 56.0, 36.0);
        self.pen
            .rect(x + 118.0, b - 68.0, 44.0, 68.0, hex(0x2f5a4a));
        self.pen
            .rect(x + 124.0, b - 60.0, 32.0, 24.0, hex(0x24463a));
        self.pen.oval(x + 155.0, b - 32.0, 2.6, 2.6, hex(0xe2b45a));
        // An anchor on a board.
        let sign = hex(0xf0e6d2);
        let (sx, sy) = (x + w + 24.0, t + 30.0);
        self.pen.line(
            &[(x + w - 4.0, sy - 4.0), (sx + 22.0, sy - 4.0)],
            4.0,
            ink(),
        );
        self.pen.card(sx - 20.0, sy, 40.0, 46.0, 5.0, hex(0x2b4560));
        self.pen
            .line(&[(sx, sy + 12.0), (sx, sy + 36.0)], 3.0, sign);
        self.pen
            .line(&[(sx - 6.0, sy + 17.0), (sx + 6.0, sy + 17.0)], 3.0, sign);
        self.pen.bend(
            (sx - 10.0, sy + 27.0),
            (sx, sy + 45.0),
            (sx + 10.0, sy + 27.0),
            3.0,
            sign,
        );
        self.pen.oval(sx, sy + 9.0, 3.2, 3.2, sign);
    }

    fn tall_house(&mut self) {
        let (x, b, w, t) = (484.0, 506.0, 262.0, 268.0);
        self.shade(x + w / 2.0 + 8.0, b, w * 0.54);
        self.pen
            .rect(x, t, w, b - t, Paint::across(hex(0xe6ab8d), hex(0xb87566)));
        self.grain((x, t, w, b - t), hex(0x6d3a35), 90, 0.13);
        for floor in 0..2 {
            for column in 0..4 {
                self.window(
                    x + 24.0 + column as f32 * 60.0,
                    t + 32.0 + floor as f32 * 66.0,
                    34.0,
                    40.0,
                );
            }
        }
        self.pen.rect(x, t + 158.0, w, 5.0, hex(0xf1e4cb).fade(0.6));
        self.window(x + 24.0, b - 56.0, 40.0, 34.0);
        self.window(x + 92.0, b - 56.0, 40.0, 34.0);
        self.window(x + 206.0, b - 56.0, 34.0, 34.0);
        self.pen
            .rect(x + 154.0, b - 66.0, 44.0, 66.0, hex(0xf1e4cb));
        self.pen
            .rect(x + 159.0, b - 61.0, 34.0, 61.0, hex(0x34507a));
        self.pen.oval(x + 187.0, b - 30.0, 2.4, 2.4, hex(0xe2b45a));
        // The deck, its parapet, the hutch over the stairs, and a chimney.
        let deck = if self.season == Season::Winter {
            hex(0xf3f6f6)
        } else {
            hex(0xe6d3b0)
        };
        self.pen.poly(
            &[
                (x - 2.0, t + 2.0),
                (x + 16.0, t - 24.0),
                (x + w - 16.0, t - 24.0),
                (x + w + 2.0, t + 2.0),
            ],
            Paint::down(mix(deck, hex(0x8a7a6a), 0.25), deck),
        );
        self.pen.rect(x - 9.0, t, w + 18.0, 12.0, hex(0xf6ead2));
        self.pen.rect(x, t + 12.0, w, 6.0, ink().fade(0.2));
        self.pen
            .rect(x + 206.0, t - 62.0, 40.0, 46.0, hex(0xc98b76));
        self.pen
            .rect(x + 213.0, t - 54.0, 26.0, 38.0, hex(0x5a3f45));
        self.pen.poly(
            &[
                (x + 200.0, t - 60.0),
                (x + 206.0, t - 72.0),
                (x + 248.0, t - 72.0),
                (x + 252.0, t - 60.0),
            ],
            mix(
                hex(0x8f4a3e),
                deck,
                if self.season == Season::Winter {
                    0.8
                } else {
                    0.0
                },
            ),
        );
        self.chimney(x + 16.0, t - 58.0, 22.0, 44.0);
    }

    fn bakery(&mut self) {
        let (x, b, w, h) = (838.0, 506.0, 248.0, 122.0);
        let t = b - h;
        self.shade(x + w / 2.0 + 10.0, b, w * 0.55);
        self.pen
            .rect(x, t, w, h, Paint::across(hex(0xf5e6be), hex(0xcdb08d)));
        self.grain((x, t, w, h), hex(0x8a6a45), 50, 0.13);
        self.chimney(x + 178.0, t - 110.0, 28.0, 54.0);
        self.tiles(x - 18.0, w + 36.0, t + 4.0, t - 78.0, 44.0, hex(0xb0584a));
        // A loaf on the board says what it sells in any language.
        self.pen
            .card(x + 46.0, t + 9.0, w - 92.0, 30.0, 4.0, hex(0x7a3a35));
        let crust = hex(0xe3a65c);
        for by in [-44.0, 0.0, 44.0] {
            let at = x + w / 2.0 + by;
            self.pen.oval(at, t + 24.0, 16.0, 8.5, crust);
            for cut in [-7.0, 0.0, 7.0] {
                self.pen.line(
                    &[(at + cut - 2.0, t + 28.0), (at + cut + 2.0, t + 20.0)],
                    2.0,
                    hex(0xfbe3b4),
                );
            }
        }
        self.window(x + 20.0, b - 62.0, 104.0, 44.0);
        for index in 0..5 {
            self.pen.oval(
                x + 34.0 + index as f32 * 19.0,
                b - 24.0,
                9.0,
                6.0,
                hex(0xc98a4b),
            );
        }
        self.pen
            .rect(x + 146.0, b - 64.0, 40.0, 64.0, hex(0x7a3a35));
        self.pen
            .rect(x + 152.0, b - 57.0, 28.0, 25.0, hex(0x592a28));
        self.window(x + 204.0, b - 62.0, 26.0, 42.0);
        let wide = (w - 12.0) / 11.0;
        for index in 0..11 {
            let ax = x + 6.0 + index as f32 * wide;
            let y = b - 80.0;
            let colour = if index % 2 == 1 {
                hex(0xf7efdf)
            } else {
                hex(0xc14b3b)
            };
            let path = Path::from((ax, y))
                .to((ax + wide, y))
                .to((ax + wide, y + 14.0))
                .quad((ax + wide / 2.0, y + 25.0), (ax, y + 14.0))
                .close();
            self.pen.fill(path, colour);
        }
        self.pen
            .rect(x + 2.0, b - 83.0, w - 4.0, 5.0, hex(0x8f3535));
    }

    fn lighthouse(&mut self) {
        let (x, b) = (1322.0, 742.0);
        for (ax, ay, w, h, colour) in [
            (0.0, 0.0, 104.0, 30.0, 0x6f6a72),
            (-66.0, 10.0, 48.0, 20.0, 0x837d82),
            (62.0, 12.0, 56.0, 22.0, 0x77727a),
            (-14.0, -14.0, 72.0, 22.0, 0x8d878b),
            (34.0, 26.0, 66.0, 18.0, 0x69646d),
        ] {
            self.pen
                .oval(x + ax, b + ay + 10.0, w, h, tone(hex(colour), self.season));
        }
        let top = 318.0;
        let at = |v: f32| (46.0 - 15.0 * v, b - (b - top) * v);
        let slice = |a: f32, c: f32| {
            let ((w1, y1), (w2, y2)) = (at(a), at(c));
            [(x - w1, y1), (x - w2, y2), (x + w2, y2), (x + w1, y1)]
        };
        self.pen.poly(
            &slice(0.0, 1.0),
            Paint::across(hex(0xfffaf0), hex(0xb5aab4)),
        );
        for (a, c) in [(0.2, 0.4), (0.6, 0.8)] {
            self.pen
                .poly(&slice(a, c), Paint::across(hex(0xdb6852), hex(0x853744)));
        }
        self.pen.card(x - 48.0, top - 8.0, 96.0, 11.0, 2.0, ink());
        let mut rail = -44.0;
        while rail <= 44.0 {
            self.pen
                .line(&[(x + rail, top - 8.0), (x + rail, top - 28.0)], 2.4, ink());
            rail += 11.0;
        }
        self.pen.line(
            &[(x - 45.0, top - 28.0), (x + 45.0, top - 28.0)],
            3.0,
            ink(),
        );
        self.pen.rect(
            x - 25.0,
            top - 62.0,
            50.0,
            54.0,
            Paint::down(hex(0xa9c6cf), hex(0x86a7b5)),
        );
        for bar in [-25.0, -8.0, 8.0, 25.0] {
            self.pen
                .line(&[(x + bar, top - 62.0), (x + bar, top - 8.0)], 2.6, ink());
        }
        self.pen.poly(
            &[
                (x - 35.0, top - 61.0),
                (x, top - 104.0),
                (x + 35.0, top - 61.0),
            ],
            Paint::across(hex(0xc0503f), hex(0x8f3535)),
        );
        self.pen.card(x - 5.0, 212.0, 10.0, 8.0, 2.0, hex(0xe2b45a));
        let door = Path::from((x - 16.0, b + 2.0))
            .to((x - 16.0, b - 30.0))
            .curve(
                (x - 16.0, b - 52.0),
                (x + 16.0, b - 52.0),
                (x + 16.0, b - 30.0),
            )
            .to((x + 16.0, b + 2.0))
            .close();
        self.pen.fill(door, hex(0x4a3a3c));
        self.window(x - 9.0, 540.0, 18.0, 26.0);
        self.window(x - 8.0, 370.0, 16.0, 22.0);
    }

    fn pier(&mut self) {
        for x in [74.0, 186.0, 312.0] {
            for y in [826.0, 840.0] {
                self.pen.rect(
                    x,
                    770.0,
                    13.0,
                    y - 752.0,
                    Paint::across(hex(0x7b563c), hex(0x4c3530)),
                );
            }
        }
        for row in 0..5 {
            let row = row as f32;
            let colour = if row as usize % 2 == 1 {
                hex(0xa97f54)
            } else {
                hex(0xc39a6b)
            };
            let y = 768.0 + row * 10.4;
            self.pen.poly(
                &[
                    (52.0 - row * 1.6, y),
                    (348.0 + row * 1.6, y),
                    (349.6 + row * 1.6, y + 10.6),
                    (50.4 - row * 1.6, y + 10.6),
                ],
                colour,
            );
        }
        self.pen.rect(44.0, 820.0, 312.0, 9.0, hex(0x5a3f35));
        self.grain((52.0, 770.0, 294.0, 48.0), hex(0x4c3530), 46, 0.25);
        for x in [58.0, 342.0] {
            self.pen
                .card(x - 7.0, 790.0, 14.0, 26.0, 4.0, hex(0x4a3a3c));
            self.pen.oval(x, 791.0, 7.0, 3.0, hex(0x6b5a58));
        }
    }

    fn tree(&mut self) {
        let bark = hex(0x6b4c3d);
        let (x, y) = (474.0, 690.0);
        self.shade(x + 14.0, y + 2.0, 96.0);
        self.pen.fill(
            Path::from((x - 17.0, y + 3.0))
                .quad((x - 6.0, y - 40.0), (x - 12.0, y - 110.0))
                .to((x + 14.0, y - 110.0))
                .quad((x + 6.0, y - 40.0), (x + 20.0, y + 3.0))
                .close(),
            Paint::across(hex(0x8c6a50), bark),
        );
        self.pen.line(
            &[
                (x + 2.0, y - 60.0),
                (x + 34.0, y - 98.0),
                (x + 50.0, y - 120.0),
            ],
            11.0,
            bark,
        );
        crown(self.pen, self.season);
    }

    fn lamps(&mut self, behind: bool) {
        let iron = hex(0x34384a);
        for (x, y) in LAMPS.into_iter().filter(|(_, y)| (*y < 600.0) == behind) {
            self.shade(x + 3.0, y, 13.0);
            self.pen.line(&[(x, y), (x, y - 104.0)], 5.0, iron);
            self.pen.card(x - 8.0, y - 9.0, 16.0, 9.0, 2.0, iron);
            self.pen.poly(
                &[
                    (x - 8.0, y - 104.0),
                    (x + 8.0, y - 104.0),
                    (x + 11.0, y - 128.0),
                    (x - 11.0, y - 128.0),
                ],
                hex(0xe3e8de),
            );
            self.pen.poly(
                &[(x - 15.0, y - 127.0), (x + 15.0, y - 127.0), (x, y - 141.0)],
                iron,
            );
        }
    }

    fn furniture(&mut self) {
        self.lamps(false);
        for (x, y) in [(-42.0, 742.0), (1448.0, 700.0), (1484.0, 706.0)] {
            self.shade(x + 3.0, y, 20.0);
            self.pen.card(
                x - 17.0,
                y - 42.0,
                34.0,
                42.0,
                8.0,
                Paint::across(hex(0xb9824f), hex(0x7d5233)),
            );
            for by in [34.0, 12.0] {
                self.pen.rect(x - 17.0, y - by, 34.0, 4.0, hex(0x4a3a3c));
            }
        }
        for (x, y) in [(1090.0, 666.0), (120.0, 666.0)] {
            self.shade(x, y, 46.0);
            self.pen
                .card(x - 42.0, y - 16.0, 84.0, 18.0, 5.0, hex(0xa08e78));
            let [dark, middle, light] = self.season.leaves();
            for _ in 0..24 {
                let (bx, by) = (self.rng.next() * 72.0, self.rng.next() * 14.0);
                let colour = if self.rng.odd(0.5) { dark } else { middle };
                self.pen
                    .oval(x - 36.0 + bx, y - 20.0 - by, 8.0, 7.0, colour);
            }
            for index in 0..12 {
                let (bx, by) = (self.rng.next() * 68.0, self.rng.next() * 14.0);
                let colour = match self.season {
                    Season::Winter => light,
                    _ => [hex(0xe9a9b5), hex(0xf3d06a), hex(0xfbf5e6)][index % 3],
                };
                self.pen
                    .oval(x - 34.0 + bx, y - 22.0 - by, 4.0, 4.0, colour);
            }
        }
        // A line of flags from the tall house to the bakery.
        let (from, to) = ((752.0, 300.0), (846.0, 330.0));
        self.pen.bend(from, (800.0, 350.0), to, 1.6, hex(0xf3ead8));
        for index in 1..7 {
            let u = index as f32 / 7.0;
            let at = |a: f32, by: f32, b: f32| {
                a * (1.0 - u) * (1.0 - u) + 2.0 * by * u * (1.0 - u) + b * u * u
            };
            let (x, y) = (at(from.0, 800.0, to.0), at(from.1, 350.0, to.1));
            let colour = [0xd6503f, 0xf3c44f, 0x2f7f86][index % 3];
            self.pen
                .poly(&[(x - 5.0, y), (x + 5.0, y), (x, y + 12.0)], hex(colour));
        }
    }

    /// Lights whatever windows have been put in since last asked.
    fn windows(&mut self) {
        let warm = hex(0xffc464);
        let lit = std::mem::take(&mut self.lit);
        for (x, y, w, h) in lit {
            if w > 12.0 && self.rng.odd(0.2) {
                continue;
            }
            self.pen
                .glow(x + w / 2.0, y + h / 2.0, w.max(h) * 1.6, warm.fade(0.32));
            self.pen
                .rect(x, y, w, h, Paint::down(hex(0xffe39a), hex(0xf5b95c)));
            if w > 12.0 {
                let frame = hex(0x6b4f4a);
                self.pen.rect(x + w / 2.0 - 1.2, y, 2.4, h, frame);
                self.pen.rect(x, y + h * 0.45, w, 2.2, frame);
            }
        }
    }

    fn lights(&mut self) {
        self.windows();
        let warm = hex(0xffc464);
        for (x, y) in LAMPS {
            self.pen.glow(x, y - 114.0, 130.0, warm.fade(0.5));
            self.pen.at((x, y), |pen| {
                pen.scale(1.0, 0.24);
                pen.fill(Path::oval(0.0, 0.0, 78.0, 78.0, 0.0), warm.fade(0.13));
            });
            self.pen.poly(
                &[
                    (x - 8.0, y - 104.0),
                    (x + 8.0, y - 104.0),
                    (x + 11.0, y - 128.0),
                    (x - 11.0, y - 128.0),
                ],
                hex(0xffe9b0),
            );
        }
        self.pen.glow(1322.0, 284.0, 150.0, hex(0xffe9b0).fade(0.6));
        self.pen
            .rect(1300.0, 260.0, 44.0, 48.0, hex(0xfff1c4).fade(0.9));
        for y in [848.0, 884.0, 910.0] {
            for x in [356.0, 838.0, 1130.0] {
                self.pen
                    .oval(x + (y * 7.0) % 23.0, y, 26.0, 1.6, warm.fade(0.3));
            }
        }
    }
}

/// Where the big tree has its leaves, and how far down the street they are.
pub(crate) const CROWN: ([f32; 2], f32) = ([345.0, 655.0], 640.0);

/// The big tree's leaves, which hide whoever goes by behind it.
pub(crate) fn crown(pen: &mut Pen, season: Season) {
    let (x, y) = (474.0, 690.0);
    let mut rng = Rng(31);
    let leaves = season.leaves();
    for (index, (many, by, size)) in [(44, 10.0, 1.0), (40, 0.0, 0.94), (26, -14.0, 0.7)]
        .into_iter()
        .enumerate()
    {
        for _ in 0..many {
            let (u, d) = (rng.next() * std::f32::consts::TAU, rng.next().sqrt());
            let turn = rng.next() * 3.0;
            let (rx, ry) = (15.0 + rng.next() * 16.0, 10.0 + rng.next() * 10.0);
            pen.oval_at(
                (
                    x + 26.0 + u.cos() * d * 104.0 * size + by,
                    y - 126.0 + u.sin() * d * 50.0 * size + by,
                ),
                rx,
                ry,
                turn,
                leaves[index],
            );
        }
    }
    if matches!(season, Season::Summer | Season::Autumn) {
        for index in 0..9 {
            let u = index as f32 * 0.7 + 0.3;
            let (ax, ay) = (x + 26.0 + u.cos() * 80.0, y - 124.0 + u.sin() * 36.0);
            pen.oval(ax, ay, 6.0, 6.4, hex(0xc9452f));
            pen.oval(ax - 2.0, ay - 2.0, 2.0, 2.0, hex(0xf0957a));
        }
    }
}
