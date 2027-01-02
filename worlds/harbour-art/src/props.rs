//! The small things scenes bring with them.

use crate::ink;
use crate::people::cream;
use crate::things::{goldfish, Still};
use world_paint::{hex, Paint, Path, Pen};

pub fn prop(pen: &mut Pen, name: &str, how: Still) {
    let (mode, t) = (how.mode, how.t);
    match name {
        "boat" => {
            pen.at((0.0, (t * 2.0).sin() * 2.0), |pen| {
                pen.poly(
                    &[(-62.0, -26.0), (66.0, -26.0), (48.0, 4.0), (-46.0, 4.0)],
                    Paint::down(hex(0xc98a5b), hex(0x8a5a3c)),
                );
                pen.rect(-60.0, -29.0, 124.0, 5.0, hex(0xe3b98a));
                pen.line(&[(20.0, -26.0), (58.0, 6.0)], 4.0, hex(0x7b563c));
                pen.oval(0.0, 6.0, 62.0, 4.0, hex(0xe6f3f2).fade(0.5));
            });
        }
        "ship" => {
            pen.at((0.0, (t * 1.4).sin() * 2.0), |pen| {
                pen.poly(
                    &[(-120.0, -46.0), (130.0, -54.0), (98.0, 8.0), (-98.0, 8.0)],
                    Paint::down(hex(0xc9524a), hex(0x8a2f3a)),
                );
                pen.rect(-104.0, -8.0, 206.0, 5.0, cream());
                pen.card(-70.0, -92.0, 84.0, 44.0, 4.0, hex(0xfffaf0));
                pen.rect(-72.0, -98.0, 90.0, 8.0, hex(0x2f7f86));
                for x in [-58.0, -32.0, -6.0] {
                    pen.card(x, -82.0, 16.0, 15.0, 7.0, hex(0xffd37a));
                }
                pen.line(&[(56.0, -50.0), (56.0, -128.0)], 5.0, hex(0x7b563c));
                pen.poly(
                    &[(58.0, -126.0), (90.0, -117.0), (58.0, -108.0)],
                    hex(0xf3c44f),
                );
            });
        }
        "bread" => {
            pen.oval(
                0.0,
                -9.0,
                20.0,
                10.0,
                Paint::down(hex(0xe9b06c), hex(0xb06a34)),
            );
            for x in [-9.0, 0.0, 9.0] {
                pen.line(&[(x - 2.0, -7.0), (x + 3.0, -15.0)], 2.4, hex(0xfbe3b4));
            }
        }
        "mugs" => {
            for index in 0..mode.max(1) {
                let x = index as f32 * 22.0;
                pen.ring(x + 9.0, -10.0, 5.0, 6.0, 2.6, hex(0xd8b56a));
                pen.card(
                    x - 8.0,
                    -20.0,
                    16.0,
                    20.0,
                    3.0,
                    Paint::across(hex(0xf0c060), hex(0xc98a3d)),
                );
                for (by, r) in [(-5.0, 5.0), (1.0, 6.0), (6.0, 4.6)] {
                    pen.oval(x + by, -21.0, r, r * 0.8, hex(0xfffdf6));
                }
            }
        }
        "steps" => {
            let wood = hex(0xc99a63);
            pen.line(&[(-14.0, 4.0), (-6.0, -236.0)], 5.0, wood);
            pen.line(&[(14.0, 4.0), (16.0, -236.0)], 5.0, wood);
            for index in 0..12 {
                let y = -8.0 - index as f32 * 19.0;
                let by = index as f32 * 0.6;
                pen.line(&[(-14.0 + by, y), (14.0, y)], 4.0, hex(0x9a6b42));
            }
        }
        "brolly" => {
            pen.line(&[(20.0, -40.0), (20.0, -118.0)], 3.4, ink());
            pen.fill(
                Path::from((-30.0, -112.0))
                    .curve((-22.0, -152.0), (62.0, -152.0), (70.0, -112.0))
                    .quad((60.0, -120.0), (45.0, -112.0))
                    .quad((32.0, -120.0), (20.0, -112.0))
                    .quad((8.0, -120.0), (-5.0, -112.0))
                    .quad((-18.0, -120.0), (-30.0, -112.0))
                    .close(),
                Paint::across(hex(0xdd5a48), hex(0x9a2f33)),
            );
        }
        "blanket" => {
            pen.fill(
                Path::from((-26.0, -58.0))
                    .quad((0.0, -70.0), (24.0, -56.0))
                    .to((30.0, -14.0))
                    .quad((0.0, -6.0), (-28.0, -16.0))
                    .close(),
                Paint::across(hex(0xc9524a), hex(0x8a2f3a)),
            );
            for y in [-46.0, -32.0] {
                pen.line(&[(-26.0, y), (27.0, y)], 3.0, hex(0xf3c44f));
            }
        }
        "moon" => {
            let sway = (t * 3.0).sin() * 3.0;
            pen.glow(sway, -2.0, 60.0, hex(0xfff3cf).fade(0.5));
            pen.oval(sway, -2.0, 17.0, 4.4, hex(0xfff6dc));
        }
        "fireflies" => {
            for index in 0..26 {
                let i = index as f32;
                let (s, c) = (i * 2.4 + t * (0.5 + (i % 5.0) * 0.12)).sin_cos();
                let r = 34.0 + (i * 17.0) % 46.0;
                let a = 0.45 + 0.55 * (t * 3.0 + i).sin().abs();
                let (x, y) = (c * r, s * r * 0.75);
                pen.glow(x, y, 13.0, hex(0xe9ff9a).fade(0.6 * a));
                pen.oval(x, y, 2.0, 2.0, hex(0xfbffd8).fade(a));
            }
        }
        "sock" => {
            pen.fill(
                Path::from((-9.0, -56.0))
                    .to((9.0, -56.0))
                    .to((9.0, -20.0))
                    .curve((26.0, -16.0), (26.0, 0.0), (10.0, 0.0))
                    .to((-3.0, 0.0))
                    .quad((-11.0, -2.0), (-10.0, -14.0))
                    .close(),
                Paint::across(hex(0xe0708f), hex(0xb8324a)),
            );
            pen.card(-12.0, -62.0, 24.0, 11.0, 4.0, hex(0xffffff));
        }
        "apple" => {
            pen.oval(-3.0, -8.0, 7.0, 8.0, hex(0xc9452f));
            pen.oval(3.0, -8.0, 7.0, 8.0, hex(0xb8382c));
            pen.oval(-4.0, -11.0, 2.0, 2.4, hex(0xf6b09a));
            pen.line(&[(0.0, -15.0), (2.0, -21.0)], 2.0, hex(0x5a3f35));
            pen.oval_at((6.0, -19.0), 5.0, 2.4, -0.4, hex(0x5a8a56));
        }
        "beam" => {
            // From the lamp to the mirror, and off it to the sea.
            let warm = hex(0xffedb0);
            pen.poly(
                &[
                    (140.0, -448.0),
                    (150.0, -424.0),
                    (6.0, -42.0),
                    (-10.0, -76.0),
                ],
                Paint::down(warm.fade(0.75), warm.fade(0.5)),
            );
            pen.poly(
                &[(4.0, -76.0), (2.0, -40.0), (-900.0, 190.0), (-900.0, 40.0)],
                Paint::across(warm.fade(0.06), warm.fade(0.6)),
            );
            pen.glow(0.0, -58.0, 80.0, warm.fade(0.9));
        }
        "fish" => pen.at((0.0, 0.0), |pen| {
            pen.scale(1.2, 1.2);
            pen.turn(-0.3);
            goldfish(pen, 1.0);
        }),
        "letter" => {
            pen.card(-15.0, -20.0, 30.0, 20.0, 2.0, hex(0xfffaf0));
            pen.line(
                &[(-14.0, -19.0), (0.0, -8.0), (14.0, -19.0)],
                1.6,
                hex(0xb9a894),
            );
            pen.oval(0.0, -8.0, 3.4, 3.4, hex(0xc9343f));
        }
        "ball" => pen.oval(
            0.0,
            -8.0,
            9.0,
            7.5,
            // Iron, or a coconut.
            if mode > 0 {
                Paint::across(hex(0x9a6a48), hex(0x5f3a28))
            } else {
                Paint::across(hex(0xaaa5a8), hex(0x77727a))
            },
        ),
        "picture" => picture(pen, mode),
        "bees" => {
            for index in 0..12 {
                let i = index as f32;
                let (x, y) = if mode == 1 {
                    // In pairs, in time.
                    let (s, c) = (i.div_euclid(2.0) * 1.05 + t * 1.6).sin_cos();
                    let (s2, c2) = (t * 5.0 + i * std::f32::consts::PI).sin_cos();
                    (c * 46.0 + c2 * 7.0, s * 22.0 + s2 * 5.0)
                } else {
                    let (s, _) = (t * (2.0 + (i % 4.0) * 0.5) + i * 1.9).sin_cos();
                    let (_, c) = (t * (1.6 + (i % 3.0) * 0.6) + i * 2.7).sin_cos();
                    (s * 24.0, c * 15.0)
                };
                pen.oval_at((x - 1.0, y - 4.0), 3.6, 2.2, -0.5, hex(0xffffff).fade(0.8));
                pen.oval(x, y, 4.2, 3.0, hex(0xf3c044));
                pen.line(&[(x, y - 2.4), (x, y + 2.4)], 1.5, ink());
            }
        }
        "crab" => {
            let red = hex(0xd9573f);
            let step = (t * 14.0).sin() * 2.0;
            for side in [-1.0, 1.0] {
                for index in 0..3 {
                    let i = index as f32;
                    pen.line(
                        &[
                            (side * 10.0, -9.0),
                            (side * (20.0 + i * 2.0), -4.0 - i * 3.0),
                            (side * (22.0 + i * 3.0), 1.0 + step * (i - 1.0) * 0.5),
                        ],
                        2.6,
                        red,
                    );
                }
                pen.line(&[(side * 13.0, -14.0), (side * 22.0, -24.0)], 4.0, red);
                pen.oval_at((side * 25.0, -28.0), 7.0, 5.5, side * -0.6, red);
                pen.line(&[(side * 5.0, -16.0), (side * 6.0, -25.0)], 2.0, red);
                pen.oval(side * 6.0, -26.0, 3.4, 3.4, hex(0xffffff));
                pen.oval(side * 6.0 + 1.0, -26.0, 1.6, 1.6, ink());
            }
            pen.oval(
                0.0,
                -10.0,
                17.0,
                10.0,
                Paint::down(hex(0xe8705a), hex(0xb8432f)),
            );
            pen.bend((-5.0, -7.0), (0.0, -3.0), (5.0, -7.0), 1.8, hex(0x6a2420));
            if mode == 1 {
                pen.poly(
                    &[(20.0, -34.0), (22.0, -26.0), (46.0, -36.0)],
                    hex(0xef8a34),
                );
            }
            if mode == 2 {
                // It was the harbour master's.
                pen.fill(
                    Path::from((-15.0, -30.0))
                        .curve((-15.0, -48.0), (15.0, -48.0), (15.0, -30.0))
                        .close(),
                    hex(0x2d4f7c),
                );
                pen.card(-2.0, -33.0, 22.0, 5.0, 2.5, hex(0x1f3350));
            }
        }
        "chick" => {
            let gold = hex(0xf6d262);
            for x in [-4.0, 4.0] {
                pen.line(&[(x, -5.0), (x, 0.0), (x + 4.0, 0.0)], 2.0, hex(0xdd8a2e));
            }
            pen.oval(0.0, -13.0, 12.0, 11.0, gold);
            pen.oval(3.0, -26.0, 9.5, 9.0, gold);
            pen.poly(
                &[(11.0, -28.0), (19.0, -25.0), (11.0, -22.0)],
                hex(0xeba233),
            );
            pen.oval(6.0, -28.0, 1.9, 2.1, ink());
            pen.oval_at((-3.0, -13.0), 7.0, 4.6, 0.3, hex(0xe6b843));
            pen.line(&[(2.0, -34.0), (0.0, -40.0)], 2.0, gold);
        }
        "star" => {
            let white = hex(0xfffbe6);
            pen.glow(0.0, 0.0, 30.0, white.fade(0.8));
            pen.poly(
                &[(0.0, -4.0), (0.0, 4.0), (-120.0, -46.0)],
                Paint::across(white.fade(0.0), white.fade(0.9)),
            );
            pen.oval(0.0, 0.0, 4.6, 4.6, white);
        }
        "spoon" => {
            pen.line(&[(0.0, 0.0), (0.0, -44.0)], 4.0, hex(0xa8794c));
            pen.oval(0.0, 4.0, 7.0, 9.0, hex(0xc99a63));
        }
        "seat" => crate::things::bench(pen),
        "pie" => {
            pen.oval(0.0, 0.0, 19.0, 4.0, hex(0xe9edef));
            pen.card(-16.0, -9.0, 32.0, 9.0, 3.0, hex(0xc98a4b));
            pen.oval(0.0, -9.0, 17.0, 5.0, hex(0xe8b46c));
            for x in [-7.0, 0.0, 7.0] {
                pen.oval(x, -9.5, 2.4, 1.6, hex(0xb3263a));
            }
        }
        other => crate::kept::kept(pen, other, how),
    }
}

fn picture(pen: &mut Pen, mode: u8) {
    match mode {
        // Drawn on the lighthouse.
        1 => {
            for x in [-15.0, 15.0] {
                pen.oval(x, -26.0, 5.0, 7.0, ink());
                pen.oval(x - 1.6, -29.0, 1.6, 2.2, hex(0xffffff));
            }
            pen.bend((-20.0, -10.0), (0.0, 10.0), (20.0, -10.0), 5.0, ink());
            pen.oval(-25.0, -12.0, 6.0, 4.0, hex(0xe2745a).fade(0.6));
            pen.oval(25.0, -12.0, 6.0, 4.0, hex(0xe2745a).fade(0.6));
        }
        // Footprints, going away.
        2 => {
            for index in 0..7 {
                let (x, y) = (index as f32 * 24.0, if index % 2 == 0 { 0.0 } else { 7.0 });
                for by in [-4.0, 0.0, 4.0] {
                    pen.line(
                        &[(x - 5.0, y), (x + 5.0, y + by * 0.7)],
                        2.0,
                        hex(0x8a6a45).fade(0.8),
                    );
                }
            }
        }
        // A spade.
        3 => {
            pen.turn(0.4);
            pen.line(&[(0.0, -20.0), (0.0, -64.0)], 5.0, hex(0xa8794c));
            pen.line(&[(-8.0, -65.0), (8.0, -65.0)], 5.0, hex(0x7b563c));
            pen.fill(
                Path::from((-11.0, -26.0))
                    .to((11.0, -26.0))
                    .quad((11.0, -4.0), (0.0, 2.0))
                    .quad((-11.0, -4.0), (-11.0, -26.0))
                    .close(),
                Paint::across(hex(0xaebcc7), hex(0x6f7f8e)),
            );
        }
        _ => {}
    }
}
