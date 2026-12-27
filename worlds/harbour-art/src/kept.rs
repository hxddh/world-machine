//! What stays in the harbour after a story: things nobody puts away.

use crate::ink;
use crate::people::{cream, straw_hat};
use crate::things::Still;
use world_paint::{hex, mix, Paint, Path, Pen};

pub fn kept(pen: &mut Pen, name: &str, how: Still) {
    let t = how.t;
    match name {
        "far" => far(pen, how),
        "table" => table(pen),
        "trophy" => {
            let gold = Paint::across(hex(0xf6cf63), hex(0xc98a2d));
            pen.card(-12.0, -16.0, 24.0, 16.0, 2.0, hex(0x6b3f2d));
            pen.rect(-7.0, -11.0, 14.0, 5.0, hex(0xf0cf84));
            pen.rect(-7.0, -20.0, 14.0, 4.0, hex(0xc98a2d));
            pen.rect(-2.0, -29.0, 4.0, 10.0, hex(0xc98a2d));
            for side in [-1.0, 1.0] {
                pen.ring(side * 12.0, -42.0, 5.0, 6.0, 2.6, hex(0xd9a33c));
            }
            pen.fill(
                Path::from((-12.0, -51.0))
                    .to((12.0, -51.0))
                    .curve((12.0, -34.0), (6.0, -28.0), (0.0, -28.0))
                    .curve((-6.0, -28.0), (-12.0, -34.0), (-12.0, -51.0))
                    .close(),
                gold,
            );
            pen.oval(-5.0, -44.0, 2.0, 5.0, hex(0xffffff).fade(0.6));
        }
        "straw" => {
            // Smaller than its father, and with a scarf.
            let straw = hex(0xe3bf6a);
            pen.line(&[(0.0, 0.0), (0.0, -52.0)], 4.0, hex(0x7b563c));
            pen.line(&[(-22.0, -38.0), (22.0, -38.0)], 4.0, hex(0x7b563c));
            for x in [-24.0, 24.0] {
                for by in [-4.0, 0.0, 4.0] {
                    pen.line(&[(x * 0.8, -38.0), (x * 1.15, -38.0 + by)], 2.0, straw);
                }
            }
            pen.poly(
                &[(-13.0, -44.0), (13.0, -44.0), (16.0, -16.0), (-16.0, -16.0)],
                Paint::across(hex(0x6fa8a0), hex(0x3f7a78)),
            );
            pen.rect(-7.0, -32.0, 8.0, 8.0, hex(0xe9b06c));
            pen.oval(0.0, -57.0, 13.0, 13.0, hex(0xecd49a));
            for x in [-5.0, 5.0] {
                pen.oval(x, -59.0, 1.8, 2.2, ink());
            }
            pen.bend((-5.0, -52.0), (0.0, -48.0), (5.0, -52.0), 2.0, ink());
            pen.card(-12.0, -47.0, 24.0, 6.0, 3.0, hex(0xc14b3b));
            pen.at((0.0, -66.0), |pen| {
                pen.scale(0.7, 0.7);
                straw_hat(pen, 0.0, 0.0);
            });
        }
        "redkite" => {
            let (s, c) = (t * 0.9).sin_cos();
            let (x, y) = (56.0 + s * 12.0, -176.0 + c * 7.0);
            pen.line(&[(0.0, 4.0), (0.0, -20.0)], 4.0, hex(0x7b563c));
            pen.bend(
                (0.0, -18.0),
                (x * 0.7, y * 0.4),
                (x, y + 26.0),
                1.5,
                hex(0xffffff).fade(0.9),
            );
            pen.at((x, y), |pen| {
                pen.turn(0.25 + s * 0.1);
                pen.poly(&[(0.0, -32.0), (0.0, 30.0), (-22.0, -4.0)], hex(0xd6503f));
                pen.poly(&[(0.0, -32.0), (22.0, -4.0), (0.0, 30.0)], hex(0xb8382c));
                pen.line(&[(-22.0, -4.0), (22.0, -4.0)], 1.6, hex(0xf3c44f));
                for index in 0..4 {
                    let i = index as f32;
                    let by = (t * 2.4 - i * 0.9).sin() * 6.0;
                    pen.poly(
                        &[
                            (by - 6.0, 38.0 + i * 12.0),
                            (by + 6.0, 44.0 + i * 12.0),
                            (by + 6.0, 38.0 + i * 12.0),
                            (by - 6.0, 44.0 + i * 12.0),
                        ],
                        [hex(0xf3c44f), hex(0x2f7f86)][index % 2],
                    );
                }
            });
        }
        "mini" => {
            let snow = Paint::across(hex(0xffffff), hex(0xcfdce8));
            pen.oval(0.0, 0.0, 13.0, 3.0, ink().fade(0.2));
            pen.oval(0.0, -9.0, 11.0, 10.0, snow);
            pen.oval(0.0, -24.0, 8.0, 8.0, snow);
            for x in [-3.0, 3.0] {
                pen.oval(x, -26.0, 1.2, 1.5, ink());
            }
            pen.poly(&[(0.0, -24.0), (0.0, -21.0), (9.0, -22.0)], hex(0xef8a34));
            pen.oval(0.0, -10.0, 1.2, 1.2, ink());
            pen.card(-8.0, -19.0, 16.0, 4.0, 2.0, hex(0xc14b3b));
            pen.rect(-7.0, -33.0, 14.0, 2.4, ink());
            pen.rect(-4.5, -41.0, 9.0, 9.0, ink());
        }
        "shop" => shop(pen, t),
        "dial" => {
            pen.oval(0.0, 0.0, 27.0, 27.0, hex(0x5a3f35));
            pen.oval(0.0, 0.0, 23.0, 23.0, cream());
            for index in 0..12 {
                let (s, c) = (index as f32 * std::f32::consts::TAU / 12.0).sin_cos();
                pen.oval(s * 19.0, c * 19.0, 1.5, 1.5, ink());
            }
            // It is five.
            let (s, c) = (5.0 * std::f32::consts::TAU / 12.0).sin_cos();
            pen.line(&[(0.0, 0.0), (s * 12.0, -c * 12.0)], 3.4, ink());
            pen.line(&[(0.0, 0.0), (0.0, -17.0)], 2.4, ink());
            pen.oval(0.0, 0.0, 2.6, 2.6, hex(0xc14b3b));
        }
        "chalk" => {
            let chalk = hex(0xffffff).fade(0.8);
            let line = |pen: &mut Pen, points: &[(f32, f32)]| pen.line(points, 3.0, chalk);
            // A plan of the house, flat on the ground: the walls, the way in
            // by the front, a bed, a table.
            line(pen, &[(-38.0, 26.0), (-104.0, 26.0), (-84.0, -26.0)]);
            line(pen, &[(-84.0, -26.0), (84.0, -26.0), (104.0, 26.0)]);
            line(pen, &[(104.0, 26.0), (2.0, 26.0)]);
            pen.bend((-38.0, 26.0), (-34.0, 4.0), (-6.0, 6.0), 2.0, chalk);
            line(pen, &[(20.0, -26.0), (24.0, 2.0)]);
            line(pen, &[(40.0, -18.0), (76.0, -18.0), (82.0, 4.0)]);
            line(pen, &[(82.0, 4.0), (44.0, 4.0), (40.0, -18.0)]);
            line(pen, &[(66.0, -18.0), (71.0, 4.0)]);
            pen.ring(-46.0, -8.0, 15.0, 6.0, 2.4, chalk);
        }
        "stall" => {
            let wood = Paint::down(hex(0xc98a5b), hex(0x8a5a3c));
            for x in [-38.0, 38.0] {
                pen.line(&[(x, 0.0), (x, -84.0)], 4.0, hex(0x7b563c));
            }
            pen.card(-42.0, -28.0, 84.0, 28.0, 3.0, wood);
            pen.rect(-45.0, -32.0, 90.0, 5.0, hex(0xe3b98a));
            for index in 0..6 {
                let x = -46.0 + index as f32 * 15.4;
                let colour = [hex(0xc9524a), hex(0xfffaf0)][index % 2];
                pen.rect(x, -92.0, 15.6, 12.0, colour);
                pen.oval(x + 7.8, -80.0, 7.8, 6.0, colour);
            }
            // For sale: a carrot, a sock and a button.
            pen.poly(
                &[(-34.0, -37.0), (-34.0, -32.0), (-14.0, -34.0)],
                hex(0xef8a34),
            );
            pen.oval(24.0, -35.0, 4.0, 3.0, hex(0x2f7f86));
            pen.card(29.0, -42.0, 6.0, 10.0, 2.0, hex(0xe0708f));
        }
        "score" => score(pen),
        "palm" => palm(pen, t),
        "cloud" => cloud(pen, t),
        "glass" => {
            let gold = Paint::across(hex(0xf0c560), hex(0xb57f2c));
            pen.line(&[(-9.0, 0.0), (0.0, -8.0), (9.0, 0.0)], 3.0, hex(0xb57f2c));
            pen.line(&[(0.0, -14.0), (0.0, -4.0)], 4.0, hex(0xb57f2c));
            pen.oval(0.0, -31.0, 16.0, 19.0, gold);
            let sky = Paint::down(hex(0xe6f5f7), hex(0x9cc9d4));
            pen.oval(0.0, -31.0, 12.5, 15.5, sky);
            // Whoever looks in is always there, looking out.
            pen.oval(-1.0, -21.0, 9.0, 6.0, hex(0xffffff));
            pen.oval(-2.0, -30.0, 6.0, 6.5, hex(0xffffff));
            pen.poly(&[(3.0, -32.0), (3.0, -28.0), (10.0, -29.0)], hex(0xef8a34));
            pen.oval(-0.5, -32.0, 1.3, 1.5, ink());
            pen.line(
                &[(-7.0, -38.0), (-2.0, -43.0)],
                2.0,
                hex(0xffffff).fade(0.8),
            );
        }
        "cuckoo" => cuckoo(pen, t),
        "castle" => castle(pen, t, how.mode > 0),
        "globe" => globe(pen, t),
        other => unreachable!("nothing draws {other}"),
    }
}

/// The other lighthouse, over the water.
fn far(pen: &mut Pen, how: Still) {
    // It lights itself, so it says for itself how dark it is.
    let haze = |colour: u32| {
        mix(
            mix(hex(colour), hex(0xc9dbd6), 0.35),
            hex(0x26345f),
            how.night * 0.55,
        )
    };
    if how.night > 0.3 {
        let beat = 0.6 + 0.4 * (how.t * 1.6).sin();
        pen.glow(0.0, -50.0, 46.0, hex(0xffe7a0).fade(0.9 * beat));
    }
    pen.oval(0.0, 1.0, 26.0, 5.0, haze(0x6f7a6a));
    pen.poly(
        &[(-7.0, 0.0), (7.0, 0.0), (5.0, -44.0), (-5.0, -44.0)],
        haze(0xf4efe4),
    );
    for y in [-14.0, -34.0] {
        pen.rect(-6.2, y, 12.4, 9.0, haze(0x2f6f8c));
    }
    pen.rect(-4.0, -55.0, 8.0, 11.0, hex(0xffe7a0));
    pen.poly(&[(-7.0, -54.0), (7.0, -54.0), (0.0, -64.0)], haze(0x2f6f8c));
}

/// A table for two, one of whom is always early.
fn table(pen: &mut Pen) {
    let wood = hex(0x8a5a3c);
    pen.card(34.0, -19.0, 26.0, 5.0, 2.0, wood);
    for x in [38.0, 56.0] {
        pen.line(&[(x, -15.0), (x, 0.0)], 3.4, wood);
    }
    pen.line(&[(0.0, -34.0), (0.0, -2.0)], 4.0, hex(0x5a3f35));
    pen.line(&[(-11.0, 0.0), (11.0, 0.0)], 4.0, hex(0x5a3f35));
    pen.oval(0.0, -36.0, 26.0, 6.0, hex(0xfffaf0));
    pen.poly(
        &[(-26.0, -36.0), (26.0, -36.0), (22.0, -24.0), (-22.0, -24.0)],
        hex(0xf1e6d2),
    );
    for x in [-14.0, 0.0, 14.0] {
        pen.oval(x, -26.0, 3.0, 3.0, hex(0xc9524a).fade(0.8));
    }
    for x in [-10.0, 11.0] {
        pen.ring(x + 6.0, -42.0, 3.0, 3.4, 1.8, hex(0x2f7f86));
        pen.card(x - 5.0, -47.0, 11.0, 10.0, 2.0, hex(0x3f8f95));
    }
}

/// The sign with two sides, which the wind decides between.
fn shop(pen: &mut Pen, t: f32) {
    let turn = (t * 0.45).sin();
    let wide = (turn * 6.0).clamp(-1.0, 1.0);
    pen.line(&[(-30.0, -84.0), (30.0, -84.0)], 4.0, ink());
    pen.line(&[(-30.0, -84.0), (-30.0, 0.0)], 4.0, ink());
    pen.at((4.0, -78.0), |pen| {
        pen.scale(wide.abs().max(0.08), 1.0);
        for x in [-16.0, 16.0] {
            pen.line(&[(x, -4.0), (x, 4.0)], 1.8, ink());
        }
        let (back, front) = if wide > 0.0 {
            (hex(0xa4673f), hex(0xfffaf0))
        } else {
            (hex(0x8f3535), hex(0xfbe3b4))
        };
        pen.card(-24.0, 3.0, 48.0, 36.0, 4.0, back);
        pen.card(-20.0, 7.0, 40.0, 28.0, 3.0, front);
        let loaf = |pen: &mut Pen, x: f32| {
            pen.oval(x, 22.0, 8.0, 5.0, hex(0xd6934f));
            pen.line(&[(x - 3.0, 20.0), (x, 24.0)], 1.5, hex(0xfbe3b4));
            pen.line(&[(x + 1.0, 19.0), (x + 4.0, 23.0)], 1.5, hex(0xfbe3b4));
        };
        let pot = |pen: &mut Pen, x: f32| {
            pen.card(x - 6.0, 16.0, 12.0, 12.0, 2.0, hex(0xb3263a));
            pen.card(x - 7.0, 13.0, 14.0, 4.0, 1.5, hex(0xe9d6b0));
        };
        // Whichever comes first is the one whose name does.
        if wide > 0.0 {
            loaf(pen, -9.0);
            pot(pen, 10.0);
        } else {
            pot(pen, -10.0);
            loaf(pen, 9.0);
        }
    });
}

/// What the pub keeps count of: the harbour master nothing, the statue two.
fn score(pen: &mut Pen) {
    let wood = hex(0x8a5a3c);
    let chalk = hex(0xf4efe4);
    for x in [-22.0, 22.0] {
        pen.line(&[(x * 0.8, -60.0), (x, 0.0)], 4.0, wood);
    }
    pen.card(-31.0, -74.0, 62.0, 56.0, 3.0, wood);
    pen.card(-27.0, -70.0, 54.0, 48.0, 2.0, hex(0x33454a));
    pen.line(&[(0.0, -65.0), (0.0, -27.0)], 1.8, chalk.fade(0.7));
    pen.line(&[(-22.0, -50.0), (22.0, -50.0)], 1.8, chalk.fade(0.7));
    // A cap, and a head of stone.
    pen.oval(-13.0, -58.0, 7.0, 4.0, hex(0x6f9fc4));
    pen.line(&[(-20.0, -55.0), (-5.0, -55.0)], 2.4, hex(0x6f9fc4));
    pen.oval(13.0, -59.0, 5.0, 6.0, hex(0xb9b8b4));
    pen.line(&[(6.0, -53.0), (20.0, -53.0)], 2.4, hex(0xb9b8b4));
    pen.ring(-13.0, -37.0, 5.0, 8.0, 2.6, chalk);
    pen.bend((8.0, -42.0), (14.0, -51.0), (18.0, -41.0), 2.6, chalk);
    pen.line(&[(18.0, -41.0), (8.0, -29.5), (19.0, -29.5)], 2.6, chalk);
}

/// From the south, by way of a scarecrow.
fn palm(pen: &mut Pen, t: f32) {
    let sway = (t * 0.8).sin() * 3.0;
    pen.oval(0.0, 0.0, 22.0, 5.0, ink().fade(0.16));
    let bark = [hex(0xa9764a), hex(0x8f6040)];
    for index in 0..9 {
        let u = index as f32 / 8.0;
        let x = 16.0 * u * u + sway * u;
        let wide = 8.0 - 3.0 * u;
        let y = -9.0 - 92.0 * u;
        pen.poly(
            &[
                (x - wide - 1.5, y),
                (x + wide + 1.5, y),
                (x + wide - 1.0, y + 13.0),
                (x - wide + 1.0, y + 13.0),
            ],
            bark[index % 2],
        );
    }
    let top = (16.0 + sway, -106.0);
    let leaves = [
        (-52.0, 26.0, 0x3f7f4c),
        (54.0, 24.0, 0x3f7f4c),
        (-60.0, -2.0, 0x5a9c58),
        (60.0, -4.0, 0x5a9c58),
        (-36.0, -26.0, 0x72b063),
        (38.0, -28.0, 0x72b063),
    ];
    for (index, (x, y, green)) in leaves.into_iter().enumerate() {
        let (x, y) = (x, y + (t * 1.1 + index as f32).sin() * 2.5);
        let up = -26.0 - y.min(0.0) * 0.4;
        let tip = (top.0 + x, top.1 + y);
        pen.fill(
            Path::from(top)
                .curve(
                    (top.0 + x * 0.35, top.1 + up),
                    (top.0 + x * 0.8, top.1 + up * 0.6),
                    tip,
                )
                .curve(
                    (top.0 + x * 0.7, top.1 + up * 0.1),
                    (top.0 + x * 0.35, top.1 + up * 0.1),
                    top,
                )
                .close(),
            hex(green),
        );
    }
    for (x, y) in [(-6.0, 5.0), (6.0, 6.0), (0.0, 9.0)] {
        pen.oval(top.0 + x, top.1 + y, 5.5, 5.5, hex(0x6b3f2d));
        pen.oval(top.0 + x - 1.5, top.1 + y - 2.0, 1.6, 1.6, hex(0xb98a63));
    }
}

/// A small one, on a string. It rains a little, on nobody in particular.
fn cloud(pen: &mut Pen, t: f32) {
    let (x, y) = (-34.0 + (t * 0.5).sin() * 8.0, -92.0 + (t * 0.8).cos() * 4.0);
    pen.bend(
        (0.0, 0.0),
        (x * 0.1, y * 0.5),
        (x, y + 12.0),
        1.8,
        hex(0xffffff).fade(0.95),
    );
    for index in 0..5 {
        let fall = (t * 0.7 + index as f32 * 0.37).fract();
        let drop = (x - 26.0 + index as f32 * 13.0, y + 16.0 + fall * 34.0);
        let blue = hex(0x5a9cc0).fade(0.85 * (1.0 - fall));
        pen.line(&[drop, (drop.0 - 1.5, drop.1 + 6.0)], 2.2, blue);
    }
    for (dx, dy, rx, ry, colour) in [
        (0.0, 5.0, 40.0, 13.0, 0xcbdbe6),
        (-20.0, -1.0, 20.0, 15.0, 0xe4edf3),
        (20.0, 0.0, 21.0, 14.0, 0xdbe7ef),
        (0.0, -9.0, 23.0, 19.0, 0xf6fafc),
        (0.0, 2.0, 37.0, 11.0, 0xeef4f8),
    ] {
        pen.oval(x + dx, y + dy, rx, ry, hex(colour));
    }
    for side in [-7.0, 7.0] {
        pen.oval(x + side, y - 3.0, 2.0, 2.6, ink());
        pen.oval(x + side * 2.0, y + 3.0, 4.0, 2.4, hex(0xe89a9a).fade(0.6));
    }
    pen.bend(
        (x - 4.0, y + 2.5),
        (x, y + 6.0),
        (x + 4.0, y + 2.5),
        1.8,
        ink(),
    );
}

/// It is five whenever the gull is hungry.
fn cuckoo(pen: &mut Pen, t: f32) {
    let wood = Paint::across(hex(0xa9764a), hex(0x7b4f34));
    pen.card(-19.0, -44.0, 38.0, 46.0, 3.0, wood);
    pen.poly(
        &[(-27.0, -42.0), (27.0, -42.0), (0.0, -66.0)],
        hex(0xb8483c),
    );
    pen.oval(0.0, -14.0, 13.0, 13.0, cream());
    let (s, c) = (5.0 * std::f32::consts::TAU / 12.0).sin_cos();
    pen.line(&[(0.0, -14.0), (s * 7.0, -14.0 - c * 7.0)], 2.6, ink());
    pen.line(&[(0.0, -14.0), (0.0, -24.0)], 2.0, ink());
    pen.oval(0.0, -36.0, 8.0, 7.0, hex(0x33292d));
    // Out it comes, now and then.
    let out = ((t * 0.5).sin() * 6.0 - 4.6).clamp(0.0, 1.0);
    if out > 0.0 {
        let x = -12.0 * out;
        pen.oval(x * 0.5, -35.0, 8.0, 5.5, hex(0xffffff));
        pen.oval(x, -38.0, 5.5, 5.5, hex(0xffffff));
        pen.poly(
            &[(x - 4.0, -40.0), (x - 4.0, -35.5), (x - 12.0, -36.5)],
            hex(0xef8a34),
        );
        pen.oval(x - 1.5, -39.5, 1.2, 1.4, ink());
    }
    for x in [-7.0, 7.0] {
        let low = 16.0 + (t * 0.6 + x).sin() * 4.0;
        pen.line(&[(x, 2.0), (x, low)], 1.6, hex(0xc98a2d));
        pen.oval(x, low + 4.0, 3.0, 5.0, hex(0x6b3f2d));
    }
}

/// Walls of sand, and somebody behind them.
fn castle(pen: &mut Pen, t: f32, let_out: bool) {
    let sand = Paint::across(hex(0xf2dba6), hex(0xcfa869));
    let shade = hex(0xb98f55);
    pen.oval(0.0, 1.0, 58.0, 7.0, shade.fade(0.45));
    let wall = |pen: &mut Pen, x: f32, wide: f32, high: f32| {
        pen.poly(
            &[
                (x - wide - 3.0, 0.0),
                (x + wide + 3.0, 0.0),
                (x + wide, -high),
                (x - wide, -high),
            ],
            sand,
        );
        let mut tooth = -wide;
        while tooth < wide {
            pen.rect(x + tooth, -high - 6.0, wide * 0.4, 7.0, hex(0xe6c78b));
            tooth += wide * 0.8;
        }
    };
    wall(pen, 0.0, 30.0, 34.0);
    wall(pen, -36.0, 14.0, 48.0);
    wall(pen, 36.0, 14.0, 48.0);
    for x in [-36.0, 36.0] {
        pen.oval(x, -34.0, 3.6, 5.0, hex(0x6b4a34));
    }
    // Whoever it is let to looks out of the front door.
    pen.oval(0.0, -10.0, 13.0, 15.0, hex(0x6b4a34));
    pen.rect(-14.0, 0.0, 28.0, 5.5, hex(0xe9cd96));
    if let_out {
        let up = (t * 0.7).sin() * 1.6;
        pen.oval(0.0, -3.0 + up, 9.0, 6.0, hex(0xd6503f));
        for x in [-4.0, 4.0] {
            pen.line(&[(x, -6.0 + up), (x, -12.0 + up)], 1.8, hex(0xb8382c));
            pen.oval(x, -13.0 + up, 3.0, 3.0, hex(0xffffff));
            pen.oval(x, -13.0 + up, 1.3, 1.6, ink());
        }
    }
    pen.line(&[(36.0, -52.0), (36.0, -80.0)], 2.4, hex(0x7b563c));
    let wave = (t * 3.0).sin() * 3.0;
    pen.poly(
        &[(37.0, -80.0), (58.0, -73.0 + wave), (37.0, -66.0)],
        hex(0x2f7f86),
    );
}

/// A bottle it is always winter in.
fn globe(pen: &mut Pen, t: f32) {
    pen.oval(0.0, 1.0, 34.0, 6.0, ink().fade(0.2));
    let glass = Paint::down(hex(0xdff1f5), hex(0x9fc8d6));
    pen.card(-11.0, -84.0, 22.0, 24.0, 5.0, glass);
    pen.card(-9.0, -94.0, 18.0, 14.0, 3.0, hex(0xb98a5b));
    pen.card(-32.0, -66.0, 64.0, 67.0, 22.0, glass);
    pen.oval(0.0, -7.0, 27.0, 7.0, hex(0xffffff));
    pen.at((0.0, -7.0), |pen| {
        kept(pen, "mini", Still::default());
    });
    for index in 0..11 {
        let i = index as f32;
        let fall = (t * 0.16 + i * 0.618).fract();
        let x = ((i * 2.4).sin() * 23.0) + (t + i).sin() * 2.0;
        pen.oval(x, -60.0 + fall * 50.0, 1.9, 1.9, hex(0xffffff));
    }
    let shine = hex(0xffffff).fade(0.6);
    pen.line(&[(-25.0, -48.0), (-25.0, -26.0)], 3.4, shine);
    pen.line(&[(-6.0, -78.0), (-6.0, -70.0)], 2.6, shine);
}
