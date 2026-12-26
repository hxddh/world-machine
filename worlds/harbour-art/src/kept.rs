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
