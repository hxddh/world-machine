//! People, toy-sized: a big head, a coat, and a way of standing.

use crate::ink;
use harbour::cast::Actor;
use harbour::play::{Being, Frame, Mood, Part, Pose, LOOKS};
use world_paint::{hex, mix, Colour, Paint, Path, Pen, P};

struct Look {
    coat: u32,
    legs: u32,
    skin: u32,
    hair: u32,
    beard: Option<u32>,
    cap: Option<u32>,
    apron: Option<u32>,
    long: bool,
    tails: bool,
    skirt: bool,
    cane: bool,
    chef: bool,
    souwester: bool,
    small: f32,
}

const PLAIN: Look = Look {
    coat: 0,
    legs: 0,
    skin: 0,
    hair: 0,
    beard: None,
    cap: None,
    apron: None,
    long: false,
    tails: false,
    skirt: false,
    cane: false,
    chef: false,
    souwester: false,
    small: 1.0,
};

/// Nobody looks straight ahead for long.
fn idle(actor: Actor, t: f32) -> (f32, f32) {
    let own = actor.index() as f32 * 2.3;
    let turn = (t * 0.31 + own).sin() + (t * 0.17 + own * 1.9).sin();
    match turn {
        turn if turn > 0.7 => (0.8, 0.1),
        turn if turn < -1.0 => (-0.8, 0.0),
        _ => (0.0, 0.0),
    }
}

/// As the residents are listed: Evan, Emma, Leo, Noah, Mara, Sofia, Mia,
/// Jonas.
const LOOK: [Look; 8] = [
    Look {
        coat: 0xc98a3d,
        legs: 0x39506b,
        skin: 0xe8b58e,
        hair: 0x6b3d28,
        cap: Some(0xb8432f),
        beard: Some(0x8a4a2c),
        ..PLAIN
    },
    Look {
        coat: 0x76589c,
        legs: 0x3a3654,
        skin: 0xf3cba8,
        hair: 0xe9c463,
        long: true,
        skirt: true,
        ..PLAIN
    },
    Look {
        coat: 0x2f5a4a,
        legs: 0x4a4048,
        skin: 0x8f5f42,
        hair: 0xd9d6d0,
        beard: Some(0xd9d6d0),
        cane: true,
        ..PLAIN
    },
    Look {
        coat: 0x2d4f7c,
        legs: 0x2b3040,
        skin: 0xedc09c,
        hair: 0xf0ede6,
        beard: Some(0xf0ede6),
        cap: Some(0x27395a),
        ..PLAIN
    },
    Look {
        coat: 0xf4eee2,
        legs: 0x7a3a35,
        skin: 0xdba07a,
        hair: 0x5a3326,
        chef: true,
        skirt: true,
        apron: Some(0xc14b3b),
        ..PLAIN
    },
    Look {
        coat: 0x2f8a8a,
        legs: 0x3a4a5a,
        skin: 0xf0c2a0,
        hair: 0xc4502f,
        long: true,
        skirt: true,
        ..PLAIN
    },
    Look {
        coat: 0xe0708f,
        legs: 0x4a5a8a,
        skin: 0x9a6444,
        hair: 0x33241f,
        tails: true,
        skirt: true,
        small: 0.78,
        ..PLAIN
    },
    Look {
        coat: 0xefb93a,
        legs: 0x3d4a5a,
        skin: 0xd99c78,
        hair: 0x4a3226,
        beard: Some(0x4a3226),
        souwester: true,
        ..PLAIN
    },
];

/// How high over the ground someone's mood shows.
pub fn crown(who: usize, being: &Being) -> f32 {
    let height = match being.pose() {
        Pose::Sit | Pose::Sleep => 124.0,
        Pose::Lie => 66.0,
        _ => 134.0,
    };
    let hat = if LOOK[who].chef && being.pose() != Pose::Lie {
        22.0
    } else {
        0.0
    };
    (height + hat) * LOOK[who].small + being.get(Part::Lift)
}

/// What shows on somebody's face: how they feel, and where they look, from
/// -1 to 1 across and up and down.
#[derive(Clone, Copy, Default)]
pub struct Mind {
    mood: Option<Mood>,
    gaze: (f32, f32),
}

impl Mind {
    pub fn of(actor: Actor, frame: &Frame<'_>, t: f32) -> Self {
        let being = frame.stage.get(actor);
        let mut feelings = frame.feelings.iter();
        let mood = feelings.find(|it| it.0 == actor).map(|it| it.1);
        let seen = frame.eyes.filter(|(.., who)| *who != Some(actor));
        let gaze = seen.map_or_else(
            || idle(actor, t),
            |(x, y, _)| {
                let own = being.get(Part::Y) - being.get(Part::Lift) - 92.0;
                let across = (x - being.get(Part::X)) * being.get(Part::Face);
                let up = y - own;
                let far = across.hypot(up).max(60.0);
                (across / far, up / far)
            },
        );
        Self { mood, gaze }
    }
}

pub fn person(pen: &mut Pen, who: usize, being: &Being, t: f32, mind: Mind) {
    let look = &LOOK[who];
    let k = look.small * being.get(Part::Scale);
    let seed = who as f32 * 1.7 + 0.4;
    let pose = being.pose();
    let (x, y, lift) = (
        being.get(Part::X),
        being.get(Part::Y),
        being.get(Part::Lift),
    );
    pen.at((x, y), |pen| {
        pen.fade(being.get(Part::Show));
        if lift.abs() < 1.0 && pose != Pose::Lie {
            pen.oval(4.0, 2.0, 24.0 * k, 6.0, ink().fade(0.2));
        }
        let hop = match pose {
            Pose::Dance => (t * 6.0 + seed).sin().abs() * 13.0,
            Pose::Cheer => (t * 8.0 + seed).sin().abs() * 9.0,
            _ => 0.0,
        };
        pen.shift(0.0, -lift - hop);
        pen.turn(being.get(Part::Tilt));
        if pose == Pose::Dance {
            pen.turn((t * 3.0 + seed).sin() * 0.16);
        }
        pen.scale(being.get(Part::Face) * k, k);
        if pose == Pose::Lie {
            // On the back, head to the pillow.
            pen.shift(70.0, -20.0);
            pen.turn(-std::f32::consts::FRAC_PI_2);
        }
        body(pen, look, being, pose, t, seed, mind);
    });
}

fn body(pen: &mut Pen, look: &Look, being: &Being, pose: Pose, t: f32, seed: f32, mind: Mind) {
    let night = hex(0x241a38);
    let coat = hex(look.coat);
    let legs = hex(look.legs);
    let far_leg = mix(legs, hex(0x111524), 0.25);
    let sheet = LOOKS[being.mode() as usize % LOOKS.len()] == "sheet";
    let walking = being.get(Part::Walking) > 0.5;
    let stride = if walking {
        (t * 14.0 + seed).sin()
    } else {
        0.0
    };
    let breath = (t * 2.0 + seed).sin() * 0.8;
    let sit = matches!(pose, Pose::Sit | Pose::Sleep);
    let shoe = ink();
    if sit {
        pen.shift(0.0, -2.0);
        pen.line(&[(-7.0, -30.0), (12.0, -30.0), (13.0, -3.0)], 11.0, far_leg);
        pen.line(&[(2.0, -30.0), (19.0, -30.0), (20.0, -3.0)], 11.0, legs);
        pen.oval(17.0, -1.0, 8.0, 4.0, shoe);
        pen.oval(24.0, -1.0, 8.0, 4.0, shoe);
        pen.shift(-3.0, 8.0);
    } else {
        let a = if being.get(Part::Lift) > 30.0 && pose != Pose::Lie {
            (t * 9.0).sin() * 6.0
        } else {
            stride * 11.0
        };
        pen.line(
            &[(-7.0, -34.0), (-7.0 - a * 0.4, -18.0), (-7.0 - a, -3.0)],
            11.0,
            far_leg,
        );
        pen.line(
            &[(7.0, -34.0), (7.0 + a * 0.4, -18.0), (7.0 + a, -3.0)],
            11.0,
            legs,
        );
        pen.oval(-4.0 - a, -2.0, 8.5, 4.4, shoe);
        pen.oval(10.0 + a, -2.0, 8.5, 4.4, shoe);
    }
    if sheet {
        ghost(pen, t);
        return;
    }
    let shaded = mix(coat, night, 0.25);
    let arm = |pen: &mut Pen, side: f32| -> P {
        let x = side * 14.0;
        let (elbow, hand) = match pose {
            Pose::Up | Pose::Cheer | Pose::Dance => (
                (x + side * 13.0, -72.0),
                (x + side * (12.0 + (t * 7.0 + side).sin() * 4.0), -98.0),
            ),
            Pose::Reach => ((x + 14.0, -60.0), (x + 30.0, -62.0 + breath)),
            Pose::Lie => ((x + side * 5.0, -50.0), (x - side * 6.0, -42.0)),
            Pose::Sit => ((x + side * 9.0, -46.0), (x + side * 4.0 + 9.0, -34.0)),
            _ => (
                (x + side * 9.0, -46.0 + stride * side * 3.0),
                (x + side * (8.0 + stride.abs() * 4.0), -32.0),
            ),
        };
        let sleeve = if side < 0.0 {
            shaded
        } else {
            mix(coat, night, 0.1)
        };
        pen.line(&[(x, -64.0), elbow, hand], 10.0, sleeve);
        pen.oval(hand.0, hand.1, 5.6, 5.6, hex(look.skin));
        hand
    };
    arm(pen, -1.0);
    let hem = if look.skirt { 22.0 } else { 18.0 };
    let shape = Path::from((-15.0, -70.0))
        .quad((0.0, -77.0), (15.0, -70.0))
        .to((hem, -28.0))
        .quad((0.0, -22.0), (-hem, -28.0))
        .close();
    pen.fill(
        shape,
        Paint::across(mix(coat, hex(0xfff2d0), 0.18), mix(coat, night, 0.2)),
    );
    if let Some(apron) = look.apron {
        pen.poly(
            &[(-10.0, -62.0), (10.0, -62.0), (13.0, -29.0), (-13.0, -29.0)],
            hex(apron),
        );
        pen.rect(-6.0, -46.0, 12.0, 8.0, hex(0xffffff).fade(0.2));
    } else {
        for y in [-58.0, -48.0, -38.0] {
            pen.oval(3.0, y, 1.8, 1.8, hex(0xfbf5e6).fade(0.8));
        }
    }
    let hand = arm(pen, 1.0);
    if look.cane && !sit && matches!(pose, Pose::Stand | Pose::Sad) {
        pen.line(
            &[(hand.0 + 2.0, hand.1 + 2.0), (hand.0 + 4.0, 0.0)],
            3.4,
            hex(0x5a3f35),
        );
    }
    if pose == Pose::Lie {
        pen.card(
            -25.0,
            -62.0,
            50.0,
            64.0,
            8.0,
            Paint::across(hex(0x7f9fd0), hex(0x48669a)),
        );
        pen.card(-26.0, -66.0, 52.0, 12.0, 5.0, hex(0xf6efe2));
    }
    pen.shift(0.0, -92.0 + breath);
    match pose {
        Pose::Sleep => pen.turn(0.3 + (t * 1.6).sin() * 0.05),
        Pose::Sad => pen.turn(0.22),
        _ => {}
    }
    head(pen, look, being, pose, t, seed, mind);
}

fn head(pen: &mut Pen, look: &Look, being: &Being, pose: Pose, t: f32, seed: f32, mind: Mind) {
    let skin = hex(look.skin);
    let hair = hex(look.hair);
    let on = LOOKS[being.mode() as usize % LOOKS.len()];
    let talking = being.get(Part::Talking) > 0.5;
    if look.long {
        pen.fill(
            Path::from((-22.0, -6.0))
                .quad((-28.0, 30.0), (-14.0, 32.0))
                .to((12.0, 26.0))
                .to((18.0, 0.0))
                .close(),
            mix(hair, hex(0x2a1420), 0.2),
        );
    }
    if look.tails {
        pen.oval_at((-23.0, 2.0), 8.0, 12.0, 0.5, hair);
        pen.oval_at((23.0, 2.0), 8.0, 12.0, -0.5, hair);
    }
    pen.oval(0.0, 0.0, 22.0, 22.0, skin);
    pen.oval(-21.0, 3.0, 4.0, 5.0, skin);
    if let Some(beard) = look.beard {
        pen.fill(
            Path::from((-20.0, 2.0))
                .quad((-18.0, 28.0), (3.0, 28.0))
                .quad((23.0, 26.0), (21.0, 2.0))
                .quad((12.0, 9.0), (3.0, 9.0))
                .quad((-10.0, 9.0), (-20.0, 2.0))
                .close(),
            hex(beard),
        );
    }
    pen.fill(
        Path::from((-23.0, 2.0))
            .curve((-26.0, -32.0), (26.0, -32.0), (23.0, -2.0))
            .quad((12.0, -13.0), (0.0, -12.0))
            .quad((-18.0, -12.0), (-23.0, 2.0))
            .close(),
        hair,
    );
    if on == "soot" {
        pen.oval(12.0, 1.0, 9.0, 9.0, ink().fade(0.85));
        pen.oval(12.0, 1.0, 5.0, 5.0, hex(0xffffff));
        pen.oval(12.0, 1.0, 2.7, 3.3, ink());
    }
    let shut = matches!(pose, Pose::Sleep | Pose::Lie) || (t * 1.3 + seed * 3.0) % 5.0 < 0.12;
    let mood = mind.mood;
    let glad =
        matches!(mood, Some(Mood::Love | Mood::Note)) || matches!(pose, Pose::Cheer | Pose::Dance);
    let sad = pose == Pose::Sad;
    let (gx, gy) = (mind.gaze.0 * 2.8, mind.gaze.1 * 2.2);
    let brow = mix(hair, ink(), 0.45);
    for (x, out) in [(-2.0, -1.0), (12.0, 1.0)] {
        if on == "soot" && x > 0.0 {
            continue;
        }
        if glad && !shut {
            pen.bend((x - 3.6, 2.6), (x, -3.4), (x + 3.6, 2.6), 2.3, ink());
        } else if shut {
            pen.bend((x - 3.0, 1.0), (x, 4.0), (x + 3.0, 1.0), 2.2, ink());
        } else {
            if mood == Some(Mood::Surprise) {
                pen.oval(x, 0.0, 5.0, 5.8, hex(0xfffaf0));
                pen.oval(x + gx * 0.7, 0.4 + gy * 0.8, 2.5, 3.0, ink());
            } else {
                pen.oval(x + gx, 1.0 + gy, 2.7, 3.3, ink());
            }
        }
        let lift = match mood {
            Some(Mood::Surprise) => 4.0,
            Some(Mood::Wonder) if out > 0.0 => 3.4,
            _ => 0.0,
        };
        match mood {
            Some(Mood::Cross) => {
                pen.line(&[(x + out * 4.6, -8.0), (x - out * 3.4, -3.8)], 2.6, brow)
            }
            Some(Mood::Surprise | Mood::Wonder | Mood::Idea) => pen.bend(
                (x - 4.0, -5.4 - lift),
                (x, -8.4 - lift),
                (x + 4.0, -5.4 - lift),
                2.3,
                brow,
            ),
            _ if sad => pen.line(&[(x + out * 4.4, -3.8), (x - out * 3.0, -7.4)], 2.3, brow),
            _ => {}
        }
    }
    let blush = hex(0xe2745a).fade(0.33);
    pen.oval(-6.0, 8.0, 4.0, 2.6, blush);
    pen.oval(17.0, 8.0, 3.4, 2.6, blush);
    if talking {
        let open = 2.0 + (t * 16.0).sin().abs() * 3.0;
        pen.oval(5.0, 12.0, 4.0, open, hex(0x7a2f35));
    } else {
        let bearded = look.beard.is_some();
        let line = if bearded {
            mix(hex(look.beard.unwrap_or(0)), hex(0x3a1c1c), 0.62)
        } else {
            hex(0x7a3a3a)
        };
        let y = if bearded { 13.0 } else { 11.0 };
        match mood {
            Some(Mood::Surprise) => pen.oval(5.0, y + 2.4, 2.8, 3.6, hex(0x7a2f35)),
            Some(Mood::Wonder) => pen.line(&[(3.0, y + 2.0), (8.6, y + 0.6)], 2.0, line),
            Some(Mood::Cross) => {
                pen.bend((0.6, y + 4.0), (5.0, y - 1.6), (9.4, y + 4.0), 2.2, line)
            }
            _ if sad => pen.bend((1.4, y + 3.4), (5.0, y - 0.4), (8.6, y + 3.4), 2.0, line),
            _ if glad => pen.fill(
                Path::from((-0.6, y - 0.6))
                    .quad((5.0, y + 11.0), (10.6, y - 0.6))
                    .close(),
                hex(0x7a2f35),
            ),
            _ if bearded => pen.bend((1.6, y), (5.0, y + 2.8), (8.4, y), 2.0, line),
            _ => pen.bend((1.0, 11.0), (5.0, 15.0), (9.0, 11.0), 2.0, line),
        }
    }
    match on {
        "crown" => {
            pen.poly(
                &[
                    (-19.0, -12.0),
                    (-22.0, -34.0),
                    (-10.0, -23.0),
                    (0.0, -38.0),
                    (10.0, -23.0),
                    (22.0, -34.0),
                    (19.0, -12.0),
                ],
                Paint::down(hex(0xf6cf63), hex(0xcf9428)),
            );
            for (x, colour) in [(-11.0, 0xc9343f), (0.0, 0x2f7f86), (11.0, 0xc9343f)] {
                pen.oval(x, -17.0, 2.6, 2.6, hex(colour));
            }
            return;
        }
        "wig" => {
            for (x, y) in [
                (-22.0, 14.0),
                (-24.0, 0.0),
                (-18.0, -14.0),
                (-7.0, -22.0),
                (7.0, -22.0),
                (18.0, -14.0),
                (24.0, 0.0),
                (22.0, 14.0),
            ] {
                pen.oval(x, y, 9.0, 9.0, hex(0xf4f1ea));
                pen.ring(x, y, 4.0, 4.0, 1.2, hex(0xcfc8bf));
            }
            return;
        }
        _ => {}
    }
    if let Some(cap) = look.cap.filter(|_| on != "cap") {
        let colour = hex(cap);
        pen.fill(
            Path::from((-23.5, -8.0))
                .curve((-23.5, -38.0), (23.5, -38.0), (23.5, -8.0))
                .close(),
            Paint::across(mix(colour, hex(0xffffff), 0.12), mix(colour, ink(), 0.15)),
        );
        pen.card(2.0, -11.0, 27.0, 6.0, 3.0, mix(colour, hex(0x1a1426), 0.3));
    }
    if look.chef {
        let white = hex(0xffffff);
        for (x, y) in [(-13.0, -31.0), (0.0, -36.0), (13.0, -31.0)] {
            pen.oval(x, y, 13.0, 11.0, white);
        }
        pen.card(-19.0, -25.0, 38.0, 13.0, 3.0, white);
        pen.rect(-19.0, -15.0, 38.0, 3.0, ink().fade(0.1));
    }
    if look.souwester {
        pen.fill(
            Path::from((-24.0, -9.0))
                .curve((-24.0, -40.0), (24.0, -40.0), (24.0, -9.0))
                .close(),
            hex(0xf2c043),
        );
        pen.poly(
            &[(-34.0, -2.0), (-24.0, -12.0), (26.0, -12.0), (30.0, -6.0)],
            hex(0xcf9428),
        );
    }
    match on {
        "splat" | "cream" => {
            let colour = if on == "splat" {
                hex(0xb52a37)
            } else {
                hex(0xfff8ea)
            };
            pen.oval(0.0, -22.0, 21.0, 10.0, colour);
            for (x, y) in [(-14.0, -4.0), (-3.0, 0.0), (10.0, -7.0)] {
                pen.line(&[(x, -20.0), (x, y)], 6.0, colour);
            }
            if on == "cream" {
                pen.oval(4.0, -34.0, 5.0, 5.0, hex(0xc9343f));
            }
        }
        "moustache" => {
            for side in [-1.0, 1.0] {
                pen.fill(
                    Path::from((5.0, 7.0))
                        .quad((5.0 + side * 12.0, 4.0), (5.0 + side * 20.0, 13.0))
                        .quad((5.0 + side * 9.0, 14.0), (5.0, 10.0))
                        .close(),
                    ink(),
                );
            }
        }
        "hat" => straw_hat(pen, 0.0, -18.0),
        "goggles" => {
            pen.line(&[(-22.0, 0.0), (22.0, 0.0)], 4.0, hex(0x6b3f2d));
            for x in [-3.0, 13.0] {
                pen.oval(x, 1.0, 8.0, 8.0, hex(0xc98a3d));
                pen.oval(x, 1.0, 5.6, 5.6, hex(0xbfe0e6));
                pen.oval(x + 1.0, 1.0, 2.2, 2.6, ink());
            }
        }
        _ => {}
    }
}

fn ghost(pen: &mut Pen, t: f32) {
    let sway = (t * 5.0).sin() * 3.0;
    pen.fill(
        Path::from((-30.0, -8.0))
            .curve((-34.0, -90.0), (-30.0, -122.0), (0.0, -122.0))
            .curve((30.0, -122.0), (34.0, -90.0), (30.0 + sway, -8.0))
            .quad((22.0, -20.0), (14.0 + sway, -6.0))
            .quad((6.0, -20.0), (-2.0 + sway, -6.0))
            .quad((-12.0, -20.0), (-18.0, -6.0))
            .quad((-24.0, -18.0), (-30.0, -8.0))
            .close(),
        Paint::across(hex(0xffffff), hex(0xcfd6e6)),
    );
    for x in [-6.0, 10.0] {
        pen.oval(x, -92.0, 4.5, 6.5, ink());
    }
    pen.oval(3.0, -76.0, 5.0, 6.0, ink());
}

pub fn straw_hat(pen: &mut Pen, x: f32, y: f32) {
    pen.oval(x, y + 4.0, 24.0, 6.0, hex(0xb98a3d));
    pen.poly(
        &[
            (x - 13.0, y + 3.0),
            (x - 9.0, y - 15.0),
            (x + 10.0, y - 13.0),
            (x + 13.0, y + 3.0),
        ],
        hex(0xd3a650),
    );
    pen.rect(x - 12.0, y - 2.0, 25.0, 5.0, hex(0x8f3535));
}

pub fn cream() -> Colour {
    hex(0xfbf5e6)
}
