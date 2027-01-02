//! The gull, who has opinions, and the whale, who visits.

use crate::ink;
use crate::people::straw_hat;
use harbour::play::{Being, Part, Pose};
use world_paint::{hex, Op, Paint, Path, Pen};

pub fn gull(pen: &mut Pen, being: &Being, t: f32) {
    let fly = being.pose() == Pose::Fly;
    let white = hex(0xfffdf6);
    let wing = hex(0xa9b8c2);
    pen.at((being.get(Part::X), being.get(Part::Y)), |pen| {
        pen.fade(being.get(Part::Show));
        let lift = being.get(Part::Lift);
        if !fly && lift < 1.0 {
            pen.oval(0.0, 1.0, 16.0, 4.0, ink().fade(0.2));
        }
        pen.shift(0.0, -lift);
        pen.turn(being.get(Part::Tilt));
        pen.scale(being.get(Part::Face) * 1.12, 1.12);
        if !fly {
            let foot = hex(0xdd8a2e);
            pen.line(&[(-3.0, -9.0), (-3.0, 0.0), (2.0, 0.0)], 2.6, foot);
            pen.line(&[(5.0, -9.0), (5.0, 0.0), (10.0, 0.0)], 2.6, foot);
        }
        pen.poly(
            &[
                (-22.0, -20.0),
                (-40.0, -24.0),
                (-37.0, -14.0),
                (-20.0, -12.0),
            ],
            ink(),
        );
        pen.oval_at((0.0, -20.0), 24.0, 13.0, -0.12, white);
        pen.oval(2.0, -14.0, 18.0, 7.0, hex(0xd5dce0));
        pen.at((-4.0, -24.0), |pen| {
            if fly {
                pen.turn(-(t * 13.0).sin() * 0.75);
                pen.poly(
                    &[(-10.0, 0.0), (12.0, 0.0), (-6.0, -46.0), (-20.0, -40.0)],
                    wing,
                );
                pen.poly(&[(-6.0, -46.0), (-20.0, -40.0), (-22.0, -52.0)], ink());
            } else {
                pen.oval_at((-4.0, 4.0), 19.0, 8.0, 0.1, wing);
            }
        });
        pen.shift(18.0, -29.0);
        if being.pose() == Pose::Peck {
            pen.turn((t * 12.0).sin().max(0.0) * 0.7);
        }
        pen.oval(3.0, -7.0, 12.0, 11.5, white);
        let open = if being.get(Part::Talking) > 0.5 {
            4.0
        } else {
            0.0
        };
        pen.poly(
            &[(12.0, -10.0), (30.0, -5.0 - open), (12.0, -5.0)],
            hex(0xeba233),
        );
        pen.poly(
            &[(12.0, -5.5), (29.0, -4.5 + open), (12.0, -1.0)],
            hex(0xd98a28),
        );
        pen.oval(6.0, -9.0, 2.5, 2.8, ink());
        // Its eyebrow is always like that.
        pen.line(&[(2.0, -14.0), (10.0, -13.0)], 2.2, ink());
        if being.mode() == 1 {
            pen.scale(0.72, 0.72);
            straw_hat(pen, 3.0, -24.0);
        }
    });
}

/// The other gull, who is a little smaller and has a scarf.
pub fn mate(pen: &mut Pen, being: &Being, t: f32) {
    let mut being = *being;
    being.0[Part::Face as usize] = -0.92;
    gull(pen, &being, t + 2.0);
    let at = (
        being.get(Part::X),
        being.get(Part::Y) - being.get(Part::Lift),
    );
    pen.at(at, |pen| {
        pen.fade(being.get(Part::Show));
        pen.card(-20.0, -31.0, 17.0, 6.0, 3.0, hex(0xe0708f));
        pen.poly(&[(-6.0, -29.0), (4.0, -36.0), (3.0, -23.0)], hex(0xb8324a));
    });
}

/// The young whale: the same, and not half as large.
pub fn calf(pen: &mut Pen, being: &Being, t: f32) {
    let mut being = *being;
    being.0[Part::Lift as usize] = 1.0 + being.get(Part::Lift) / 60.0;
    being.0[Part::Scale as usize] = 0.4;
    whale(pen, &being, t + 1.3);
}

/// `lift` is how much of it has come up, from 0 to 1.
pub fn whale(pen: &mut Pen, being: &Being, t: f32) {
    let up = being.get(Part::Lift).clamp(0.0, 1.0);
    if up <= 0.0 || being.get(Part::Show) < 0.5 {
        return;
    }
    let sing = being.mode() == 1;
    let k = being.get(Part::Scale);
    let (x, sea) = (being.get(Part::X), being.get(Part::Y));
    let drawn = pen.ops.len();
    pen.at(
        (x, sea + (1.0 - up) * 160.0 * k + (t * 1.6).sin() * 5.0 * k),
        |pen| {
            pen.scale(k, k);
            pen.fill(
                Path::from((-150.0, 40.0))
                    .curve((-160.0, -60.0), (-70.0, -110.0), (10.0, -106.0))
                    .curve((100.0, -102.0), (140.0, -30.0), (150.0, 40.0))
                    .close(),
                Paint::down(hex(0x5c8fab), hex(0x2b5270)),
            );
            pen.fill(
                Path::from((-150.0, 40.0))
                    .curve((-151.0, -4.0), (-90.0, -18.0), (-30.0, -4.0))
                    .curve((20.0, 8.0), (40.0, 26.0), (44.0, 40.0))
                    .close(),
                hex(0xdbe6e4),
            );
            for index in 0..5 {
                let i = index as f32;
                pen.line(
                    &[
                        (-132.0 + i * 26.0, 6.0 + i * 4.0),
                        (-124.0 + i * 26.0, 40.0),
                    ],
                    2.0,
                    hex(0xa9bcc2),
                );
            }
            let open = if sing {
                6.0 + (t * 5.0).sin().abs() * 8.0
            } else {
                2.0
            };
            pen.oval(-112.0, -12.0, 20.0, open, hex(0x7a2f45));
            pen.oval(-62.0, -34.0, 5.5, 6.5, ink());
            pen.oval(-64.0, -36.0, 2.0, 2.0, hex(0xffffff));
            pen.oval(-52.0, -18.0, 10.0, 5.0, hex(0xe2745a).fade(0.33));
        },
    );
    // What is under the water is not seen.
    let mut index = drawn;
    while index < pen.ops.len() {
        match &mut pen.ops[index] {
            Op::Stroke { path, .. } if path.bounds().1 >= sea => {
                pen.ops.remove(index);
                continue;
            }
            Op::Fill { path, .. } | Op::Stroke { path, .. } => {
                *path = path.above(sea);
            }
            Op::Glow { .. } => {}
        }
        index += 1;
    }
    pen.at((x, sea), |pen| {
        pen.scale(k, k);
        pen.fade(up);
        if sing {
            for index in 0..9 {
                let u = (t * 0.9 + index as f32 / 9.0) % 1.0;
                let side = if index % 2 == 1 { 1.0 } else { -1.0 };
                pen.oval(
                    20.0 + side * u * 34.0,
                    -108.0 - (u * 2.6).sin() * 70.0,
                    5.0 * (1.0 - u * 0.5),
                    6.0 * (1.0 - u * 0.4),
                    hex(0xd9eef2).fade(0.9),
                );
            }
        }
        for index in 0..9 {
            pen.oval(
                -152.0 + index as f32 * 38.0,
                1.0 + (t * 2.0 + index as f32).sin() * 1.5,
                25.0,
                5.0,
                hex(0xe6f3f2).fade(0.7),
            );
        }
    });
}
