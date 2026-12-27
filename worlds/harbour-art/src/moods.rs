//! What someone feels, over their head, and what flies when something
//! lands.

use harbour::play::{Burst, Mood, BURST, COLOURS};
use world_paint::{hex, Colour, Path, Pen, P};

/// A thing on someone's mind, in a cloud over their head at `at`.
pub fn thought(pen: &mut Pen, at: P, things: &[usize], age: f32) {
    let pop = (age / 0.3).clamp(0.0, 1.0);
    pen.at((at.0, at.1 - (age * 1.6).sin() * 2.0), |pen| {
        let k = pop.max(0.01) * 1.3;
        pen.scale(k, k);
        let cloud = [
            (0.0, -44.0, 34.0, 25.0),
            (-26.0, -40.0, 17.0, 16.0),
            (26.0, -42.0, 18.0, 17.0),
            (-12.0, -57.0, 20.0, 15.0),
            (14.0, -58.0, 19.0, 14.0),
            (4.0, -11.0, 6.5, 5.5),
            (-1.0, 0.0, 3.6, 3.2),
        ];
        for (grown, colour) in [(2.0, hex(0x3a3140).fade(0.22)), (0.0, white())] {
            for (x, y, rx, ry) in cloud {
                pen.oval(x, y, rx + grown, ry + grown, colour);
            }
        }
        // Two that go together, side by side.
        let (wide, tall) = match things.len() {
            1 => (23.0, 38.0),
            _ => (13.5, 32.0),
        };
        for (index, thing) in things.iter().enumerate() {
            let (half, high) = crate::size(*thing);
            let k = (wide / half).min(tall / high);
            let x = (index as f32 - (things.len() - 1) as f32 / 2.0) * 31.0;
            pen.at((x, -45.0 + high * k / 2.0), |pen| {
                pen.scale(k, k);
                crate::thing(pen, *thing, crate::Still::default());
            });
        }
    });
}

/// `age` seconds in, with `left` to go.
pub fn mood(pen: &mut Pen, at: P, mood: Mood, age: f32, left: f32) {
    let pop = (age / 0.18).clamp(0.0, 1.0);
    let k = pop * (1.0 + 0.35 * (1.0 - pop)) * 1.1;
    pen.at((at.0, at.1 - (age * 3.0).sin() * 2.0), |pen| {
        pen.fade((left / 0.25).clamp(0.0, 1.0));
        pen.scale(k.max(0.01), k.max(0.01));
        match mood {
            Mood::Surprise => {
                let red = hex(0xc9343f);
                for (wide, colour) in [(13.0, white()), (6.5, red)] {
                    pen.line(&[(0.0, -30.0), (0.0, -14.0)], wide, colour);
                    pen.line(&[(0.0, -3.0), (0.0, -2.6)], wide, colour);
                }
            }
            Mood::Wonder => {
                let blue = hex(0x2f6f86);
                for (wide, colour) in [(12.0, white()), (5.5, blue)] {
                    let hook = Path::from((-8.0, -26.0))
                        .curve((-7.0, -38.0), (11.0, -37.0), (9.0, -25.0))
                        .curve((8.0, -19.0), (0.0, -19.0), (0.0, -11.0));
                    pen.stroke(hook, wide, colour);
                    pen.line(&[(0.0, -2.6), (0.0, -2.2)], wide, colour);
                }
            }
            Mood::Love => {
                pen.scale(
                    1.0 + (age * 7.0).sin() * 0.06,
                    1.0 + (age * 7.0).sin() * 0.06,
                );
                heart(pen, 1.24, white());
                heart(pen, 1.0, hex(0xe0506a));
            }
            Mood::Cross => {
                let red = hex(0xc9343f);
                pen.shift(14.0, -8.0);
                for (wide, colour) in [(9.0, white()), (4.2, red)] {
                    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                        pen.bend(
                            (3.0 * sx, 11.0 * sy),
                            (3.0 * sx, 3.0 * sy),
                            (11.0 * sx, 3.0 * sy),
                            wide,
                            colour,
                        );
                    }
                }
            }
            Mood::Note => {
                let teal = hex(0x2f7f86);
                pen.shift(-4.0, -age * 14.0);
                for (wide, by, colour) in [(9.0, 2.6, white()), (3.6, 0.0, teal)] {
                    pen.line(
                        &[(-1.0, -3.0), (-1.0, -28.0), (15.0, -32.0), (15.0, -7.0)],
                        wide,
                        colour,
                    );
                    pen.oval_at((-6.0, -2.0), 6.0 + by, 4.6 + by, -0.4, colour);
                    pen.oval_at((10.0, -6.0), 6.0 + by, 4.6 + by, -0.4, colour);
                }
            }
            Mood::Asleep => {
                let blue = hex(0x5566a0);
                for index in 0..3 {
                    let u = (age * 0.5 + index as f32 / 3.0) % 1.0;
                    pen.at((8.0 + u * 26.0, -4.0 - u * 30.0), |pen| {
                        pen.fade((u * 5.0).min(1.0) * ((1.0 - u) * 4.0).min(1.0));
                        let k = 0.55 + u * 0.6;
                        pen.scale(k, k);
                        for (wide, colour) in [(9.0, white()), (4.0, blue)] {
                            pen.line(
                                &[(-7.0, -16.0), (7.0, -16.0), (-7.0, 0.0), (7.0, 0.0)],
                                wide,
                                colour,
                            );
                        }
                    });
                }
            }
            Mood::Idea => {
                pen.glow(0.0, -20.0, 40.0, hex(0xffc464).fade(0.7));
                pen.oval(0.0, -22.0, 14.0, 14.0, white());
                pen.oval(0.0, -22.0, 11.0, 11.0, hex(0xffd35a));
                pen.card(-6.0, -12.0, 12.0, 10.0, 3.0, hex(0x7b8794));
            }
        }
    });
}

fn white() -> Colour {
    hex(0xffffff)
}

fn heart(pen: &mut Pen, k: f32, colour: Colour) {
    let y = |v: f32| -16.0 + v * k;
    pen.fill(
        Path::from((0.0, y(15.0)))
            .curve((-22.0 * k, y(0.0)), (-15.0 * k, y(-19.0)), (0.0, y(-7.0)))
            .curve((15.0 * k, y(-19.0)), (22.0 * k, y(0.0)), (0.0, y(15.0)))
            .close(),
        colour,
    );
}

pub fn burst(pen: &mut Pen, burst: &Burst, start: f32, now: f32) {
    let u = ((now - start) / BURST).clamp(0.0, 1.0);
    let seconds = u * BURST;
    let name = COLOURS[burst.colour];
    let colour = hex(match name {
        "red" => 0xb52a37,
        "water" => 0xcfeaf2,
        "straw" => 0xe2bd5c,
        "flour" | "snow" => 0xfffdf6,
        "smoke" => 0xa9a5ad,
        "gold" => 0xf3c44f,
        "leaf" => 0x5fa38c,
        _ => 0xcdb68e,
    });
    for index in 0..burst.many {
        let r = |salt: u32| {
            let n = (index * 7 + salt)
                .wrapping_mul(0x9e37_79b1)
                .wrapping_add(start.to_bits());
            ((n ^ (n >> 15)).wrapping_mul(0x85eb_ca6b) >> 12) as f32 / 1_048_576.0
        };
        let way = r(1) * std::f32::consts::TAU;
        let fast = 40.0 + r(2) * 130.0;
        let (vx, vy) = (way.cos() * fast, way.sin() * fast * 0.7 - 80.0);
        let float = matches!(name, "smoke" | "flour");
        let fall = match name {
            _ if float => -10.0,
            "gold" | "leaf" | "red" => 210.0,
            _ => 420.0,
        };
        let slow = if float { 0.45 } else { 1.0 };
        let x = burst.x + vx * seconds * slow;
        let y = burst.y + vy * seconds * slow + fall * seconds * seconds;
        let size = if float {
            7.0 + r(3) * 9.0 + u * 10.0
        } else {
            2.0 + r(3) * 3.4
        };
        let ghost = colour.fade((1.0 - u) * if float { 0.6 } else { 0.95 });
        if name == "gold" || name == "leaf" {
            pen.at((x, y), |pen| {
                pen.turn(r(4) * 6.0 + seconds * 9.0);
                pen.rect(-size, -size * 0.5, size * 2.0, size, ghost);
            });
        } else {
            pen.oval(x, y, size, size, ghost);
        }
    }
}
