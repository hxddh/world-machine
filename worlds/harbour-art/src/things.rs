//! The thirty-six things. Each stands at (0, 0) and is about as big as
//! someone can be surprised by. `mode` is what a scene has made of it.

use crate::ink;
use crate::people::{cream, straw_hat};
use harbour::cast::THINGS;
use harbour::play::Pose;
use world_paint::{hex, mix, Paint, Path, Pen, P};

/// What a thing is drawn by.
#[derive(Clone, Copy, Debug)]
pub struct Still {
    pub mode: u8,
    pub pose: Pose,
    /// Seconds, for whatever sways.
    pub t: f32,
    /// How high it is held, for what flies when it is.
    pub lift: f32,
    /// 0 at noon, 1 at night, for whatever is lit.
    pub night: f32,
}

impl Default for Still {
    fn default() -> Self {
        Self {
            mode: 0,
            pose: Pose::Stand,
            t: 0.0,
            lift: 0.0,
            night: 0.0,
        }
    }
}

const WOOD: u32 = 0xa8693f;
const BRASS: u32 = 0xe2b45a;

pub fn thing(pen: &mut Pen, index: usize, how: Still) {
    match THINGS[index].id {
        "bench" => bench(pen),
        "jam" => jam(pen),
        "scarecrow" => scarecrow(pen, how),
        "gramophone" => gramophone(pen, how),
        "tub" => tub(pen, how),
        "kite" => kite(pen, how),
        "mirror" => mirror(pen),
        "lantern" => lantern(pen, how),
        "umbrella" => umbrella(pen),
        "ladder" => ladder(pen),
        "snowman" => snowman(pen, how),
        "fishbowl" => fishbowl(pen, how),
        "telescope" => telescope(pen),
        "bell" => bell(pen),
        "chess" => chess(pen, how),
        "bed" => bed(pen),
        "door" => door(pen, how),
        "mailbox" => mailbox(pen),
        "piano" => piano(pen),
        "statue" => statue(pen, how),
        "cake" => cake(pen, how),
        "balloons" => balloons(pen, how),
        "seesaw" => seesaw(pen, how),
        "drum" => drum(pen),
        "egg" => egg(pen, how),
        "goat" => goat(pen, how),
        "cannon" => cannon(pen, how),
        "trunk" => trunk(pen, how),
        "easel" => easel(pen, how),
        "tent" => tent(pen, how),
        "signpost" => signpost(pen, how),
        "beehive" => beehive(pen),
        "rug" => rug(pen, how),
        "clock" => clock(pen, how),
        "pot" => pot(pen, how),
        "bottle" => bottle(pen, how),
        other => unreachable!("nothing draws {other}"),
    }
}

pub fn bench(pen: &mut Pen) {
    let iron = hex(0x3b4a5a);
    for (x, by) in [(-46.0, 2.0), (40.0, -2.0)] {
        pen.rect(x, -26.0, 7.0, 27.0, iron);
        pen.rect(x + by, -54.0, 5.0, 34.0, iron);
    }
    for y in [-54.0, -42.0] {
        pen.card(-56.0, y, 112.0, 9.0, 3.0, hex(WOOD));
    }
    pen.card(-58.0, -28.0, 116.0, 10.0, 3.0, hex(0xbb7a4a));
    pen.rect(-54.0, -27.0, 108.0, 3.0, hex(0xffffff).fade(0.13));
}

pub fn jam(pen: &mut Pen) {
    pen.card(
        -15.0,
        -32.0,
        30.0,
        32.0,
        7.0,
        Paint::across(hex(0xe0564a), hex(0xa62a35)),
    );
    pen.card(-13.0, -41.0, 26.0, 10.0, 3.0, hex(0xf4e9d2));
    for index in 0..3 {
        pen.rect(-11.0 + index as f32 * 9.0, -41.0, 4.0, 10.0, hex(0xc14b3b));
    }
    pen.card(-10.0, -24.0, 20.0, 13.0, 2.0, cream());
    pen.oval(0.0, -17.0, 4.0, 4.0, hex(0xc9343f));
    pen.rect(-11.0, -30.0, 3.0, 18.0, hex(0xffffff).fade(0.4));
}

fn scarecrow(pen: &mut Pen, how: Still) {
    let pole = hex(0x7b563c);
    let straw = hex(0xe2bd5c);
    pen.line(&[(0.0, 2.0), (0.0, -70.0)], 7.0, pole);
    pen.line(&[(-38.0, -66.0), (38.0, -66.0)], 6.0, pole);
    pen.poly(
        &[(-24.0, -74.0), (24.0, -74.0), (30.0, -26.0), (-28.0, -28.0)],
        Paint::across(hex(0x55799a), hex(0x3d5a72)),
    );
    pen.poly(
        &[
            (-24.0, -74.0),
            (-44.0, -70.0),
            (-40.0, -56.0),
            (-20.0, -58.0),
        ],
        hex(0x4b6d86),
    );
    pen.poly(
        &[(24.0, -74.0), (44.0, -70.0), (40.0, -56.0), (20.0, -58.0)],
        hex(0x3d5a72),
    );
    pen.card(2.0, -54.0, 16.0, 15.0, 2.0, hex(0xc98a4b));
    for (x, y) in [
        (-42.0, -62.0),
        (42.0, -62.0),
        (-14.0, -26.0),
        (4.0, -25.0),
        (18.0, -26.0),
    ] {
        for index in -2..3 {
            let i = index as f32;
            let to = if f32::abs(x) > 30.0 {
                (x + i * 1.5 + x.signum() * 12.0, y + i * 3.5)
            } else {
                (x + i * 4.0, y + 12.0)
            };
            pen.line(&[(x, y), to], 2.4, straw);
        }
    }
    pen.oval(0.0, -90.0, 18.0, 19.0, hex(0xecd49a));
    for x in [-7.0, 7.0] {
        pen.line(&[(x - 3.0, -95.0), (x + 3.0, -89.0)], 2.4, ink());
        pen.line(&[(x + 3.0, -95.0), (x - 3.0, -89.0)], 2.4, ink());
    }
    pen.bend((-8.0, -81.0), (0.0, -74.0), (8.0, -81.0), 2.4, ink());
    if how.mode != 1 {
        straw_hat(pen, 0.0, -105.0);
    } else {
        for x in [-8.0, -2.0, 5.0] {
            pen.line(&[(x, -106.0), (x * 1.6, -116.0)], 2.4, straw);
        }
    }
}

fn gramophone(pen: &mut Pen, how: Still) {
    let on = how.mode == 1;
    let beat = if on { (how.t * 9.0).sin() * 2.0 } else { 0.0 };
    pen.card(
        -26.0,
        -28.0,
        52.0,
        28.0,
        4.0,
        Paint::across(hex(0xa4673f), hex(0x6b3f2d)),
    );
    pen.rect(-20.0, -10.0, 40.0, 3.0, hex(BRASS));
    pen.oval(0.0, -31.0, 24.0, 6.0, ink());
    pen.oval(0.0, -31.0, 8.0, 2.4, hex(0xc14b3b));
    pen.line(
        &[(14.0, -32.0), (30.0, -54.0), (12.0, -60.0)],
        6.0,
        hex(0xc08c3c),
    );
    pen.at((8.0, -62.0), |pen| {
        pen.turn(-0.5 + beat * 0.015);
        pen.scale(1.0 + beat * 0.02, 1.0 + beat * 0.02);
        pen.poly(
            &[(6.0, 6.0), (-34.0, -30.0), (-6.0, -46.0), (14.0, 2.0)],
            Paint::across(hex(0xf2cc72), hex(0xb67a34)),
        );
        pen.oval_at((-20.0, -38.0), 20.0, 11.0, 0.55, hex(0x8a5a2c));
        pen.oval_at((-20.0, -38.0), 14.0, 7.0, 0.55, hex(0x5d3c24));
    });
}

fn tub(pen: &mut Pen, how: Still) {
    let brass = hex(0xc79a3f);
    for x in [-44.0, 40.0] {
        pen.oval(x, -3.0, 7.0, 6.0, brass);
    }
    pen.fill(
        Path::from((-62.0, -48.0))
            .curve((-60.0, -4.0), (-40.0, -5.0), (0.0, -5.0))
            .curve((40.0, -5.0), (60.0, -4.0), (62.0, -48.0))
            .close(),
        Paint::across(hex(0xffffff), hex(0xb9c6cf)),
    );
    pen.card(-68.0, -54.0, 136.0, 10.0, 5.0, hex(0xffffff));
    let inside = match how.mode {
        1 | 3 => hex(0x8cc3d6),
        2 => hex(0xb52a37),
        _ => hex(0xc3ced6),
    };
    pen.oval(0.0, -50.0, 60.0, 5.0, inside);
    if how.mode == 3 {
        let x = (how.t * 1.4).sin() * 40.0;
        pen.poly(
            &[(x - 7.0, -50.0), (x + 7.0, -50.0), (x, -62.0)],
            hex(0xf08a3c),
        );
    }
    pen.line(&[(52.0, -54.0), (52.0, -72.0), (40.0, -70.0)], 5.0, brass);
}

fn kite(pen: &mut Pen, how: Still) {
    let up = how.lift > 30.0;
    let (red, gold) = (hex(0xd6503f), hex(0xf3c44f));
    pen.shift(0.0, -44.0);
    pen.turn(if up { (how.t * 2.0).sin() * 0.12 } else { 0.12 });
    pen.poly(
        &[(0.0, -44.0), (30.0, -6.0), (0.0, 42.0), (-30.0, -6.0)],
        red,
    );
    pen.poly(&[(0.0, -44.0), (30.0, -6.0), (0.0, -6.0)], gold);
    pen.poly(&[(0.0, 42.0), (-30.0, -6.0), (0.0, -6.0)], hex(0x2f7f86));
    pen.line(&[(0.0, -44.0), (0.0, 42.0)], 2.0, ink());
    pen.line(&[(-30.0, -6.0), (30.0, -6.0)], 2.0, ink());
    if !up {
        // On the ground its tail lies in a heap.
        pen.bend((0.0, 42.0), (26.0, 44.0), (36.0, 34.0), 2.0, ink());
        for (x, y, colour) in [(16.0, 42.0, red), (32.0, 37.0, gold)] {
            bow(pen, x, y, colour);
        }
        return;
    }
    let mut y = 42.0;
    let mut from = 0.0;
    for index in 0..4 {
        let to = (how.t * 4.0 - index as f32).sin() * 6.0;
        pen.line(&[(from, y), (to, y + 13.0)], 2.0, ink());
        y += 13.0;
        bow(pen, to, y, if index % 2 == 1 { gold } else { red });
        from = to;
    }
}

fn bow(pen: &mut Pen, x: f32, y: f32, colour: world_paint::Colour) {
    pen.poly(&[(x - 7.0, y - 4.0), (x, y), (x - 7.0, y + 4.0)], colour);
    pen.poly(&[(x + 7.0, y - 4.0), (x, y), (x + 7.0, y + 4.0)], colour);
}

fn mirror(pen: &mut Pen) {
    let gilt = hex(0x8a5a2c);
    pen.line(&[(-20.0, -10.0), (-27.0, 2.0)], 6.0, gilt);
    pen.line(&[(20.0, -10.0), (27.0, 2.0)], 6.0, gilt);
    pen.card(
        -32.0,
        -110.0,
        64.0,
        106.0,
        30.0,
        Paint::across(hex(0xe2b265), hex(0x8f6128)),
    );
    pen.card(
        -25.0,
        -103.0,
        50.0,
        92.0,
        24.0,
        Paint::down(hex(0xe4f3f4), hex(0xa7cad4)),
    );
    let shine = hex(0xffffff).fade(0.55);
    pen.line(&[(-12.0, -40.0), (10.0, -86.0)], 5.0, shine);
    pen.line(&[(2.0, -34.0), (14.0, -62.0)], 3.0, shine);
}

fn lantern(pen: &mut Pen, how: Still) {
    let post = hex(0x5a3f35);
    if how.lift < 60.0 {
        pen.line(&[(-22.0, 2.0), (-22.0, -92.0), (0.0, -96.0)], 5.0, post);
    }
    let lit = 0.25 + how.night * 0.75;
    let sway = (how.t * 2.0).sin() * 2.0;
    pen.at((1.0 + sway, -70.0), |pen| {
        pen.line(&[(-sway, -26.0), (0.0, -20.0)], 2.0, ink());
        pen.glow(0.0, 0.0, 130.0, hex(0xffbe5a).fade(0.55 * lit));
        pen.oval(
            0.0,
            0.0,
            21.0,
            22.0,
            Paint::across(
                mix(hex(0xe46650), hex(0xffd98a), lit),
                mix(hex(0xb33a30), hex(0xff9d4a), lit),
            ),
        );
        for x in [3.0, 11.0] {
            pen.ring(0.0, 0.0, x, 21.0, 1.6, hex(0x7a1f22).fade(0.33));
        }
        pen.card(-10.0, -25.0, 20.0, 6.0, 2.0, ink());
        pen.card(-10.0, 19.0, 20.0, 6.0, 2.0, ink());
        pen.line(&[(0.0, 25.0), (0.0, 37.0)], 2.4, hex(BRASS));
    });
}

fn umbrella(pen: &mut Pen) {
    pen.line(&[(0.0, 2.0), (0.0, -146.0)], 6.0, hex(0xcdb08d));
    let (red, white) = (hex(0xd6503f), hex(0xfdf3df));
    let stops = [-96.0, -58.0, -20.0, 20.0, 58.0, 96.0];
    for (index, two) in stops.windows(2).enumerate() {
        let (a, b) = (two[0], two[1]);
        let foot = |x: f32| -118.0 + (x / 96.0).powi(2) * 16.0;
        pen.fill(
            Path::from((a, foot(a)))
                .quad(((a + b) / 2.0, foot((a + b) / 2.0) + 9.0), (b, foot(b)))
                .quad((b * 0.72, -152.0), (0.0, -164.0))
                .quad((a * 0.72, -152.0), (a, foot(a)))
                .close(),
            if index % 2 == 0 { red } else { white },
        );
    }
    pen.oval(0.0, -165.0, 4.5, 5.0, hex(BRASS));
}

fn ladder(pen: &mut Pen) {
    let (light, dark) = (hex(0xc99a63), hex(0x9a6b42));
    pen.line(&[(20.0, 2.0), (4.0, -150.0)], 5.0, dark);
    pen.line(&[(36.0, 2.0), (12.0, -150.0)], 5.0, dark);
    for index in 0..8 {
        let u = index as f32 / 8.0 + 0.07;
        let y = 2.0 - 152.0 * u;
        pen.line(&[(-34.0 + 27.0 * u, y), (-8.0 + 13.0 * u, y)], 5.0, light);
    }
    pen.line(&[(-36.0, 2.0), (-8.0, -150.0)], 6.0, light);
    pen.line(&[(-10.0, 2.0), (6.0, -150.0)], 6.0, light);
    pen.card(-13.0, -156.0, 30.0, 9.0, 3.0, dark);
}

fn snowman(pen: &mut Pen, how: Still) {
    if how.mode == 2 {
        pen.oval(0.0, -2.0, 46.0, 8.0, hex(0xb7dbe6).fade(0.85));
        pen.oval(-6.0, -6.0, 18.0, 6.0, hex(0xf6fbfc));
        pen.line(&[(12.0, -4.0), (32.0, -7.0)], 5.0, hex(0xef8a34));
        straw_like_topper(pen, -14.0, -8.0);
        return;
    }
    let k = if how.mode == 1 { 0.8 } else { 1.0 };
    if how.mode == 1 {
        pen.oval(0.0, 0.0, 44.0, 7.0, hex(0xb7dbe6).fade(0.7));
    }
    let snow = Paint::across(hex(0xffffff), hex(0xccdde6));
    pen.scale(k, if how.mode == 1 { 0.9 } else { 1.0 });
    pen.oval(0.0, -26.0, 34.0, 28.0, snow);
    pen.oval(0.0, -64.0, 24.0, 21.0, snow);
    let twig = hex(0x6b4c3d);
    pen.line(&[(-20.0, -68.0), (-42.0, -84.0)], 3.4, twig);
    pen.line(&[(20.0, -68.0), (42.0, -78.0)], 3.4, twig);
    for y in [-70.0, -60.0, -30.0] {
        pen.oval(4.0, y, 2.6, 2.6, ink());
    }
    pen.oval(0.0, -92.0, 18.0, 17.0, snow);
    pen.line(&[(-16.0, -80.0), (17.0, -80.0)], 8.0, hex(0xc14b3b));
    pen.line(&[(12.0, -79.0), (18.0, -58.0)], 8.0, hex(0xa83a30));
    pen.oval(-3.0, -96.0, 2.4, 2.8, ink());
    pen.oval(9.0, -96.0, 2.4, 2.8, ink());
    if how.mode != 3 {
        pen.poly(&[(3.0, -93.0), (3.0, -86.0), (24.0, -87.0)], hex(0xef8a34));
    }
    straw_like_topper(pen, 0.0, -106.0);
}

fn straw_like_topper(pen: &mut Pen, x: f32, y: f32) {
    pen.oval(x, y, 20.0, 4.5, ink());
    pen.card(x - 12.0, y - 22.0, 24.0, 22.0, 3.0, ink());
    pen.rect(x - 12.0, y - 8.0, 24.0, 5.0, hex(0xc14b3b));
}

fn fishbowl(pen: &mut Pen, how: Still) {
    pen.card(-30.0, -14.0, 60.0, 14.0, 3.0, hex(0xb9824f));
    pen.rect(-24.0, -10.0, 48.0, 3.0, hex(0x7d5233));
    pen.oval(0.0, -42.0, 30.0, 28.0, hex(0xd9eef2).fade(0.75));
    pen.fill(
        Path::from((-29.0, -48.0))
            .curve((-32.0, -6.0), (32.0, -6.0), (29.0, -48.0))
            .close(),
        hex(0x6fb4cb).fade(0.8),
    );
    pen.oval(0.0, -20.0, 18.0, 4.0, hex(0xe8cf98));
    pen.bend(
        (-12.0, -21.0),
        (-20.0, -32.0),
        (-13.0, -42.0),
        3.0,
        hex(0x4f8f5a),
    );
    if how.mode != 1 {
        let x = (how.t * 1.1).sin() * 11.0;
        let face = if (how.t * 1.1).cos() > 0.0 { 1.0 } else { -1.0 };
        pen.at((x, -36.0 + (how.t * 2.3).sin() * 2.0), |pen| {
            goldfish(pen, face)
        });
    }
    pen.oval(0.0, -68.0, 19.0, 4.0, hex(0xf2fafa));
    pen.oval(0.0, -67.5, 15.0, 2.6, hex(0xa9d2de));
    pen.bend(
        (-21.0, -54.0),
        (-26.0, -42.0),
        (-20.0, -30.0),
        3.0,
        hex(0xffffff).fade(0.7),
    );
}

pub fn goldfish(pen: &mut Pen, face: f32) {
    pen.scale(face, 1.0);
    pen.poly(
        &[(-7.0, 0.0), (-17.0, -7.0), (-15.0, 0.0), (-17.0, 7.0)],
        hex(0xe06a2c),
    );
    pen.oval(0.0, 0.0, 10.0, 7.0, hex(0xf08a3c));
    pen.poly(&[(-3.0, -5.0), (4.0, -5.0), (-2.0, -11.0)], hex(0xe06a2c));
    pen.oval(5.0, -1.5, 1.8, 1.8, ink());
}

fn telescope(pen: &mut Pen) {
    let leg = hex(0x7b563c);
    for x in [-24.0, 2.0, 26.0] {
        pen.line(&[(0.0, -62.0), (x, 2.0)], 5.0, leg);
    }
    pen.oval(0.0, -62.0, 7.0, 7.0, hex(0x4a3a3c));
    pen.at((0.0, -68.0), |pen| {
        pen.turn(-0.42);
        pen.rect(
            -36.0,
            -7.0,
            40.0,
            13.0,
            Paint::down(hex(0xf0cf84), hex(0xb07c30)),
        );
        pen.rect(
            2.0,
            -9.5,
            34.0,
            18.0,
            Paint::down(hex(0x4f7f8a), hex(0x2b4a5a)),
        );
        pen.rect(34.0, -11.5, 8.0, 22.0, hex(BRASS));
        pen.rect(-42.0, -5.0, 8.0, 9.0, hex(0x4a3a3c));
    });
}

fn bell(pen: &mut Pen) {
    let wood = hex(0x7b563c);
    pen.line(&[(-34.0, 2.0), (-34.0, -104.0)], 7.0, wood);
    pen.line(&[(34.0, 2.0), (34.0, -104.0)], 7.0, wood);
    pen.line(&[(-42.0, -104.0), (42.0, -104.0)], 8.0, hex(0x8c6a50));
    pen.line(&[(0.0, -104.0), (0.0, -94.0)], 4.0, ink());
    brass_bell(pen, (0.0, -44.0), 1.0);
}

fn brass_bell(pen: &mut Pen, at: P, k: f32) {
    pen.at(at, |pen| {
        pen.scale(k, k);
        pen.oval(0.0, 6.0, 6.0, 6.0, hex(0x8a5a2c));
        pen.fill(
            Path::from((-24.0, 0.0))
                .curve((-14.0, -10.0), (-20.0, -50.0), (0.0, -50.0))
                .curve((20.0, -50.0), (14.0, -10.0), (24.0, 0.0))
                .close(),
            Paint::across(hex(0xf6d684), hex(0xb07c30)),
        );
        pen.card(-26.0, -4.0, 52.0, 7.0, 3.0, hex(0xc99440));
        pen.line(
            &[(-9.0, -34.0), (-12.0, -12.0)],
            3.0,
            hex(0xffffff).fade(0.5),
        );
    });
}

fn chess(pen: &mut Pen, how: Still) {
    let wood = hex(0x7b563c);
    pen.line(&[(-22.0, 2.0), (-16.0, -34.0)], 5.0, wood);
    pen.line(&[(22.0, 2.0), (16.0, -34.0)], 5.0, wood);
    pen.poly(
        &[(-30.0, -48.0), (30.0, -48.0), (38.0, -36.0), (-38.0, -36.0)],
        hex(0xf3e6c8),
    );
    for row in 0..3 {
        for column in 0..8 {
            if (row + column) % 2 == 0 {
                continue;
            }
            let at = |c: f32, r: f32| {
                let half = 30.0 + 8.0 * r / 3.0;
                (-half + 2.0 * half * c / 8.0, -48.0 + 4.0 * r)
            };
            let (c, r) = (column as f32, row as f32);
            pen.poly(
                &[
                    at(c, r),
                    at(c + 1.0, r),
                    at(c + 1.0, r + 1.0),
                    at(c, r + 1.0),
                ],
                wood,
            );
        }
    }
    pen.rect(-38.0, -36.0, 76.0, 5.0, hex(0x5a3f35));
    let mut piece = |x: f32, tall: f32, colour| {
        pen.poly(
            &[
                (x - 4.0, -42.0),
                (x + 4.0, -42.0),
                (x + 1.6, -42.0 - tall),
                (x - 1.6, -42.0 - tall),
            ],
            colour,
        );
        pen.oval(x, -43.0 - tall, 3.2, 3.2, colour);
    };
    for (x, tall) in [(-26.0, 9.0), (-17.0, 14.0), (-8.0, 9.0)] {
        piece(x, tall, cream());
    }
    for (x, tall) in [(9.0, 9.0), (26.0, 9.0)] {
        piece(x, tall, ink());
    }
    if how.mode != 1 {
        piece(17.0, 16.0, ink());
    }
}

fn bed(pen: &mut Pen) {
    let wood = hex(0x8a5a3c);
    pen.card(-70.0, -62.0, 10.0, 64.0, 4.0, wood);
    pen.card(58.0, -42.0, 9.0, 44.0, 4.0, wood);
    pen.card(-64.0, -30.0, 126.0, 20.0, 4.0, hex(0xf6efe2));
    pen.card(-60.0, -42.0, 38.0, 16.0, 7.0, hex(0xffffff));
    pen.card(
        -24.0,
        -36.0,
        84.0,
        28.0,
        6.0,
        Paint::across(hex(0x6f8fc0), hex(0x48669a)),
    );
    for x in [-8.0, 14.0, 36.0] {
        pen.rect(x, -36.0, 7.0, 28.0, hex(0xf3ead8).fade(0.5));
    }
    pen.rect(-24.0, -36.0, 84.0, 6.0, hex(0xf6efe2));
}

fn door(pen: &mut Pen, how: Still) {
    let frame = hex(0xf1e4cb);
    pen.rect(-34.0, -116.0, 8.0, 118.0, frame);
    pen.rect(26.0, -116.0, 8.0, 118.0, frame);
    pen.rect(-38.0, -122.0, 76.0, 10.0, frame);
    pen.card(-38.0, -2.0, 76.0, 6.0, 2.0, hex(0xa08e78));
    let green = Paint::across(hex(0x3f7f86), hex(0x2a5a62));
    if how.mode == 1 {
        pen.poly(
            &[
                (-26.0, -112.0),
                (-26.0, 0.0),
                (-52.0, 10.0),
                (-52.0, -106.0),
            ],
            green,
        );
        pen.oval(-48.0, -48.0, 3.0, 3.4, hex(BRASS));
        return;
    }
    pen.rect(-26.0, -112.0, 52.0, 112.0, green);
    for (x, y, h) in [
        (-18.0, -102.0, 42.0),
        (4.0, -102.0, 42.0),
        (-18.0, -52.0, 42.0),
        (4.0, -52.0, 42.0),
    ] {
        pen.card(x, y, 14.0, h, 2.0, hex(0x244e56));
    }
    pen.oval(19.0, -54.0, 3.4, 3.4, hex(BRASS));
}

fn mailbox(pen: &mut Pen) {
    let red = Paint::across(hex(0xdd5a48), hex(0x9a2f33));
    pen.card(-24.0, -8.0, 48.0, 10.0, 3.0, ink());
    pen.rect(-20.0, -86.0, 40.0, 80.0, red);
    pen.fill(
        Path::from((-25.0, -84.0))
            .curve((-22.0, -108.0), (22.0, -108.0), (25.0, -84.0))
            .close(),
        red,
    );
    pen.card(-26.0, -87.0, 52.0, 7.0, 3.0, hex(0xb8432f));
    pen.card(-13.0, -72.0, 26.0, 6.0, 2.0, ink());
    pen.card(-12.0, -58.0, 24.0, 18.0, 2.0, cream());
    for y in [-53.0, -48.0, -44.0] {
        pen.rect(-8.0, y, 16.0, 1.6, hex(0x8a7a72));
    }
}

fn piano(pen: &mut Pen) {
    let dark = Paint::across(hex(0x5f4039), hex(0x33221f));
    pen.card(-56.0, -84.0, 112.0, 84.0, 4.0, dark);
    pen.card(-60.0, -90.0, 120.0, 9.0, 3.0, hex(0x6f4c42));
    pen.card(-46.0, -76.0, 92.0, 22.0, 3.0, hex(0x7f5a4c).fade(0.7));
    pen.card(-22.0, -80.0, 44.0, 24.0, 2.0, cream());
    for y in [-74.0, -68.0, -62.0] {
        pen.rect(-18.0, y, 36.0, 1.2, ink().fade(0.5));
    }
    pen.card(-60.0, -46.0, 120.0, 12.0, 2.0, hex(0xfffaf0));
    for index in 0..14 {
        let x = -56.0 + index as f32 * 8.3;
        pen.rect(x, -46.0, 1.0, 12.0, ink().fade(0.35));
        if index % 7 != 2 && index % 7 != 6 {
            pen.rect(x + 5.6, -46.0, 4.6, 7.0, ink());
        }
    }
    pen.rect(-60.0, -34.0, 120.0, 5.0, hex(0x33221f));
    for x in [-50.0, 44.0] {
        pen.rect(x, -29.0, 6.0, 31.0, hex(0x33221f));
    }
}

fn statue(pen: &mut Pen, how: Still) {
    let stone = Paint::across(hex(0xd9d6d0), hex(0x9a959c));
    let shade = hex(0x8b868f);
    pen.card(-36.0, -14.0, 72.0, 16.0, 2.0, shade);
    pen.rect(-29.0, -40.0, 58.0, 27.0, stone);
    pen.card(-33.0, -45.0, 66.0, 7.0, 2.0, hex(0xc3bfc0));
    pen.rect(-14.0, -30.0, 28.0, 8.0, shade.fade(0.5));
    // A gentleman, pointing at nothing in particular.
    pen.poly(
        &[(-14.0, -92.0), (14.0, -92.0), (20.0, -45.0), (-20.0, -45.0)],
        stone,
    );
    pen.line(
        &[(12.0, -86.0), (30.0, -96.0), (44.0, -102.0)],
        9.0,
        hex(0xb3aeb2),
    );
    pen.line(
        &[(-13.0, -86.0), (-24.0, -70.0), (-12.0, -62.0)],
        9.0,
        hex(0xc9c5c4),
    );
    pen.oval(0.0, -106.0, 15.0, 16.0, stone);
    pen.poly(
        &[(12.0, -109.0), (21.0, -101.0), (12.0, -100.0)],
        hex(0xb3aeb2),
    );
    pen.line(&[(3.0, -110.0), (9.0, -110.0)], 2.2, shade);
    pen.bend((3.0, -98.0), (7.0, -96.0), (11.0, -98.0), 2.0, shade);
    match how.mode {
        1 => {
            pen.poly(
                &[
                    (-15.0, -118.0),
                    (-19.0, -138.0),
                    (-7.0, -128.0),
                    (1.0, -142.0),
                    (9.0, -128.0),
                    (19.0, -138.0),
                    (15.0, -118.0),
                ],
                Paint::down(hex(0xf6cf63), hex(0xcf9428)),
            );
            pen.poly(
                &[
                    (-14.0, -92.0),
                    (14.0, -92.0),
                    (-34.0, -42.0),
                    (-40.0, -52.0),
                ],
                hex(0xb8324a),
            );
            for side in [-1.0, 1.0] {
                pen.bend(
                    (8.0, -101.0),
                    (8.0 + side * 8.0, -103.0),
                    (8.0 + side * 13.0, -97.0),
                    4.0,
                    ink(),
                );
            }
        }
        2 => {
            pen.oval(0.0, -122.0, 19.0, 7.0, hex(0x9a7a4e));
            for index in 0..7 {
                let x = -18.0 + index as f32 * 6.0;
                pen.line(&[(x, -120.0), (x + 5.0, -127.0)], 1.8, hex(0xcda864));
            }
        }
        _ => {}
    }
}

fn cake(pen: &mut Pen, how: Still) {
    pen.oval(0.0, -4.0, 46.0, 7.0, hex(0xd5dce0));
    pen.oval(0.0, -6.0, 42.0, 5.0, hex(0xffffff));
    if how.mode == 2 {
        for (x, y) in [(-16.0, -8.0), (4.0, -9.0), (18.0, -7.0)] {
            pen.oval(x, y, 4.0, 2.6, hex(0xe3b98a));
        }
        return;
    }
    let sponge = Paint::across(hex(0xf6d3a0), hex(0xd79f6a));
    pen.card(-34.0, -36.0, 68.0, 30.0, 6.0, sponge);
    pen.card(-34.0, -23.0, 68.0, 5.0, 2.0, hex(0xc9343f));
    pen.card(-24.0, -60.0, 48.0, 26.0, 6.0, sponge);
    let cream = hex(0xfff8ea);
    for (x0, y, many) in [(-34.0, -37.0, 6), (-24.0, -61.0, 4)] {
        pen.card(x0 - 1.0, y - 3.0, many as f32 * 12.0 - 2.0, 9.0, 4.0, cream);
        for index in 0..many {
            pen.oval(x0 + 5.0 + index as f32 * 11.4, y + 5.0, 5.0, 6.0, cream);
        }
    }
    for x in [-14.0, 0.0, 14.0] {
        pen.rect(x - 2.0, -80.0, 4.0, 18.0, hex(0x7fb0c2));
        pen.glow(x, -84.0, 16.0, hex(0xffc464).fade(0.5));
        pen.oval(x, -84.0, 2.6, 5.0, hex(0xffb43c));
    }
    if how.mode == 1 {
        pen.poly(
            &[(12.0, -66.0), (40.0, -70.0), (40.0, -7.0), (12.0, -7.0)],
            hex(0xf3dcb8),
        );
        pen.poly(
            &[(12.0, -66.0), (12.0, -7.0), (20.0, -10.0), (20.0, -62.0)],
            hex(0xe3b98a),
        );
        pen.rect(12.0, -23.0, 8.0, 5.0, hex(0xc9343f));
    }
}

fn balloons(pen: &mut Pen, how: Still) {
    let big = if how.mode == 2 { 1.35 } else { 1.0 };
    pen.card(-9.0, -10.0, 18.0, 11.0, 3.0, hex(0x5b7084));
    let all: [(f32, f32, u32); 6] = [
        (-30.0, -118.0, 0x2f7f86),
        (30.0, -116.0, 0xf3c44f),
        (0.0, -138.0, 0xd6503f),
        (-14.0, -96.0, 0xe59fb2),
        (17.0, -92.0, 0x6f8fc0),
        (0.0, -112.0, 0x86ae66),
    ];
    let shown = if how.mode == 1 { 5 } else { 6 };
    for (index, (x, y, _)) in all.iter().take(shown).enumerate() {
        let sway = (how.t * 1.3 + index as f32).sin() * 3.0;
        pen.bend(
            (0.0, -8.0),
            (x * 0.2, y * 0.5),
            (x * big + sway, y * big + 18.0),
            1.4,
            ink().fade(0.6),
        );
    }
    for (index, (x, y, colour)) in all.iter().take(shown).enumerate() {
        let sway = (how.t * 1.3 + index as f32).sin() * 3.0;
        let (x, y) = (x * big + sway, y * big);
        let colour = hex(*colour);
        pen.poly(
            &[(x - 4.0, y + 22.0), (x + 4.0, y + 22.0), (x, y + 16.0)],
            colour,
        );
        pen.oval(
            x,
            y,
            17.0 * big,
            20.0 * big,
            Paint::across(mix(colour, hex(0xffffff), 0.25), mix(colour, ink(), 0.12)),
        );
        pen.oval_at((x - 6.0, y - 8.0), 3.4, 6.0, 0.4, hex(0xffffff).fade(0.55));
    }
}

fn seesaw(pen: &mut Pen, how: Still) {
    pen.poly(
        &[(-16.0, 1.0), (16.0, 1.0), (0.0, -30.0)],
        Paint::across(hex(0x5b7084), hex(0x3b4a5a)),
    );
    let turn = match how.mode {
        1 => 0.36,
        2 => -0.36,
        _ => -0.04,
    };
    pen.at((0.0, -30.0), |pen| {
        pen.turn(turn);
        pen.card(
            -82.0,
            -5.0,
            164.0,
            9.0,
            4.0,
            Paint::down(hex(0xe06a55), hex(0xb8432f)),
        );
        for x in [-64.0, 64.0] {
            pen.card(x - 13.0, -9.0, 26.0, 5.0, 2.0, hex(0xf3c44f));
        }
        for x in [-46.0, 46.0] {
            pen.line(&[(x, -4.0), (x, -20.0)], 4.0, ink());
            pen.line(&[(x - 6.0, -20.0), (x + 6.0, -20.0)], 4.0, ink());
        }
    });
}

fn drum(pen: &mut Pen) {
    for x in [-22.0, 22.0] {
        pen.line(&[(x, -8.0), (x * 1.3, 2.0)], 5.0, hex(0x7b563c));
    }
    pen.rect(
        -38.0,
        -56.0,
        76.0,
        48.0,
        Paint::across(hex(0xdd5a48), hex(0x9a2f33)),
    );
    pen.oval(0.0, -8.0, 38.0, 7.0, hex(0x9a2f33));
    for index in 0..6 {
        let x = -38.0 + index as f32 * 12.7;
        pen.line(
            &[(x, -50.0), (x + 6.4, -12.0), (x + 12.7, -50.0)],
            2.0,
            hex(0xf3e6c8),
        );
    }
    pen.oval(0.0, -56.0, 40.0, 10.0, hex(0xc99440));
    pen.oval(0.0, -58.0, 38.0, 9.0, hex(0xfbf1dc));
    pen.oval(0.0, -57.0, 26.0, 5.0, hex(0xe6d8bc).fade(0.6));
}

fn egg(pen: &mut Pen, how: Still) {
    let shell = Paint::across(hex(0xfff8ea), hex(0xd3c3b8));
    let spots = [
        (-14.0, -46.0, 6.0),
        (10.0, -30.0, 7.0),
        (13.0, -62.0, 4.5),
        (-8.0, -20.0, 4.0),
        (-4.0, -70.0, 4.0),
    ];
    if how.mode == 3 {
        pen.fill(
            Path::from((-31.0, -30.0))
                .curve((-34.0, 2.0), (34.0, 2.0), (31.0, -30.0))
                .to((22.0, -38.0))
                .to((12.0, -28.0))
                .to((2.0, -40.0))
                .to((-9.0, -28.0))
                .to((-20.0, -39.0))
                .close(),
            shell,
        );
        return;
    }
    if how.mode == 2 {
        let step = (how.t * 10.0).sin() * 5.0;
        for (x, by) in [(-10.0, step), (12.0, -step)] {
            pen.line(
                &[(x, -10.0), (x + by, 0.0), (x + by + 9.0, 1.0)],
                4.0,
                hex(0xeba233),
            );
        }
        pen.shift(0.0, -8.0);
    }
    pen.fill(
        Path::from((0.0, -88.0))
            .curve((22.0, -88.0), (34.0, -46.0), (34.0, -30.0))
            .curve((34.0, 8.0), (-34.0, 8.0), (-34.0, -30.0))
            .curve((-34.0, -46.0), (-22.0, -88.0), (0.0, -88.0))
            .close(),
        shell,
    );
    for (x, y, r) in spots {
        pen.oval(x, y, r, r * 0.9, hex(0x7fb0a8).fade(0.7));
    }
    if how.mode == 1 {
        pen.line(
            &[
                (-28.0, -48.0),
                (-18.0, -56.0),
                (-8.0, -44.0),
                (4.0, -56.0),
                (14.0, -46.0),
                (28.0, -52.0),
            ],
            2.4,
            hex(0x5a4a4a),
        );
    }
    pen.oval_at((-13.0, -62.0), 5.0, 12.0, 0.35, hex(0xffffff).fade(0.7));
}

fn goat(pen: &mut Pen, how: Still) {
    let coat = Paint::across(hex(0xfffdf6), hex(0xd6d0c8));
    let (hoof, horn) = (hex(0x4a3a3c), hex(0xa08e78));
    let belly = if how.mode == 2 { 24.0 } else { 17.0 };
    for x in [-24.0, -14.0, 14.0, 24.0] {
        pen.line(&[(x, -26.0), (x, -3.0)], 6.0, hex(0xe6e0d6));
        pen.line(&[(x, -5.0), (x, 0.0)], 6.4, hoof);
    }
    pen.oval(0.0, -36.0, 34.0, belly, coat);
    pen.line(&[(-32.0, -44.0), (-41.0, -54.0)], 6.0, hex(0xfffdf6));
    let peck = how.pose == Pose::Peck;
    pen.at((28.0, -48.0), |pen| {
        pen.turn(if peck {
            0.9 + (how.t * 12.0).sin() * 0.12
        } else {
            0.0
        });
        pen.line(&[(-4.0, 6.0), (8.0, -14.0)], 15.0, hex(0xf4efe6));
        pen.bend((8.0, -26.0), (-2.0, -46.0), (-14.0, -42.0), 5.0, horn);
        pen.oval_at((2.0, -18.0), 10.0, 4.0, 0.5, hex(0xe6e0d6));
        pen.oval_at((16.0, -18.0), 15.0, 10.0, 0.35, hex(0xfffdf6));
        pen.oval(26.0, -13.0, 5.0, 5.0, hex(0xecc7b8));
        pen.poly(&[(16.0, -8.0), (23.0, -7.0), (18.0, 7.0)], hex(0xd6d0c8));
        pen.oval(14.0, -22.0, 2.6, 2.8, ink());
        if how.mode == 1 {
            pen.line(&[(-2.0, -2.0), (12.0, 2.0)], 4.0, hex(0xc14b3b));
            brass_bell(pen, (6.0, 20.0), 0.42);
        }
        if how.mode == 3 {
            pen.fill(
                Path::from((-6.0, -27.0))
                    .curve((-8.0, -44.0), (18.0, -44.0), (17.0, -25.0))
                    .close(),
                hex(0x2f5f86),
            );
            pen.card(8.0, -29.0, 20.0, 5.0, 2.5, hex(0x1f3f5c));
            pen.oval(7.0, -33.0, 2.6, 2.6, hex(0xf3c44f));
        }
    });
    if how.mode == 3 {
        // The post, over its shoulder.
        pen.line(&[(14.0, -52.0), (-14.0, -34.0)], 3.4, hex(0x6b3f2d));
        pen.card(-26.0, -40.0, 28.0, 21.0, 3.0, hex(0xa4673f));
        pen.card(-20.0, -46.0, 16.0, 10.0, 1.0, hex(0xfffaf0));
        pen.card(-26.0, -38.0, 28.0, 10.0, 3.0, hex(0x8a5230));
        pen.oval(-12.0, -29.0, 2.0, 2.0, hex(BRASS));
    }
}

fn cannon(pen: &mut Pen, how: Still) {
    pen.at((4.0, -34.0), |pen| {
        pen.turn(-0.42);
        pen.poly(
            &[(-36.0, -15.0), (44.0, -11.0), (44.0, 11.0), (-36.0, 15.0)],
            Paint::down(hex(0x5f6b7c), hex(0x2b3040)),
        );
        pen.oval(-36.0, 0.0, 12.0, 15.0, hex(0x3d4658));
        pen.oval(-50.0, 0.0, 5.0, 5.0, hex(0x3d4658));
        for x in [-18.0, 14.0] {
            pen.rect(x, -14.5, 5.0, 29.0, hex(BRASS));
        }
        pen.card(40.0, -14.0, 9.0, 28.0, 3.0, hex(0x3d4658));
        pen.oval(48.0, 0.0, 4.0, 10.0, ink());
        if how.mode == 1 {
            pen.oval(54.0, 0.0, 10.0, 12.0, hex(0xfff8ea));
            pen.oval(63.0, -2.0, 4.0, 4.0, hex(0xc9343f));
        }
    });
    pen.poly(
        &[(-44.0, -8.0), (12.0, -28.0), (18.0, -14.0), (-40.0, 1.0)],
        hex(0x8a5a3c),
    );
    wheel(pen, (6.0, -19.0), 20.0);
}

fn wheel(pen: &mut Pen, at: P, r: f32) {
    let wood = hex(0x9a6b42);
    pen.ring(at.0, at.1, r - 2.5, r - 2.5, 5.0, wood);
    for index in 0..4 {
        let (s, c) = (index as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
        let d = r - 4.0;
        pen.line(
            &[(at.0 - c * d, at.1 - s * d), (at.0 + c * d, at.1 + s * d)],
            3.0,
            wood,
        );
    }
    pen.oval(at.0, at.1, 4.5, 4.5, hex(BRASS));
}

fn trunk(pen: &mut Pen, how: Still) {
    let side = Paint::across(hex(0x9a5f3f), hex(0x643a2c));
    if how.mode == 1 {
        pen.poly(
            &[(-42.0, -44.0), (42.0, -44.0), (48.0, -84.0), (-36.0, -84.0)],
            hex(0x6b3f2d),
        );
        pen.poly(
            &[(-36.0, -48.0), (37.0, -48.0), (42.0, -78.0), (-31.0, -78.0)],
            hex(0xc98b76),
        );
        for (x, y, colour) in [
            (-24.0, -48.0, 0x76589c),
            (-4.0, -54.0, 0xc14b3b),
            (18.0, -49.0, 0x2f8a8a),
        ] {
            pen.oval(x, y, 17.0, 11.0, hex(colour));
        }
        pen.bend(
            (22.0, -52.0),
            (44.0, -58.0),
            (46.0, -32.0),
            7.0,
            hex(0xf3c44f),
        );
    } else {
        pen.fill(
            Path::from((-44.0, -40.0))
                .curve((-44.0, -66.0), (44.0, -66.0), (44.0, -40.0))
                .close(),
            side,
        );
    }
    pen.card(-44.0, -44.0, 88.0, 45.0, 3.0, side);
    for x in [-34.0, 26.0] {
        pen.rect(x, -44.0, 8.0, 45.0, hex(0x4a3a3c));
    }
    pen.rect(-44.0, -44.0, 88.0, 5.0, hex(BRASS));
    pen.card(-7.0, -44.0, 14.0, 15.0, 3.0, hex(BRASS));
    pen.oval(0.0, -36.0, 2.0, 2.6, ink());
}

fn easel(pen: &mut Pen, how: Still) {
    let wood = hex(0xa8794c);
    pen.line(&[(0.0, -112.0), (0.0, -2.0)], 5.0, hex(0x7b563c));
    pen.line(&[(-4.0, -108.0), (-28.0, 2.0)], 5.0, wood);
    pen.line(&[(4.0, -108.0), (28.0, 2.0)], 5.0, wood);
    pen.card(-34.0, -96.0, 68.0, 58.0, 2.0, hex(0xe6d8bc));
    pen.rect(-31.0, -93.0, 62.0, 52.0, hex(0xfffaf0));
    pen.line(&[(-36.0, -36.0), (36.0, -36.0)], 6.0, wood);
    match how.mode {
        1 => {
            pen.rect(-31.0, -93.0, 62.0, 52.0, hex(0xcfe3e0));
            pen.rect(-14.0, -58.0, 28.0, 17.0, hex(0xc98a3d));
            pen.rect(-14.0, -84.0, 28.0, 27.0, hex(0xe8b58e));
            pen.rect(-14.0, -70.0, 28.0, 14.0, hex(0x8a4a2c));
            pen.rect(-17.0, -89.0, 34.0, 9.0, hex(0xb8432f));
            pen.rect(-7.0, -77.0, 3.4, 3.4, ink());
            pen.rect(5.0, -77.0, 3.4, 3.4, ink());
        }
        2 => {
            pen.rect(-31.0, -93.0, 62.0, 22.0, hex(0xa9cfdd));
            pen.rect(-31.0, -71.0, 62.0, 30.0, hex(0x3f86a0));
            for (x, y) in [(-22.0, -64.0), (2.0, -58.0), (-12.0, -50.0), (12.0, -47.0)] {
                pen.line(&[(x, y), (x + 14.0, y)], 1.8, hex(0xffffff).fade(0.6));
            }
        }
        3 => {
            pen.rect(-31.0, -93.0, 62.0, 52.0, hex(0xf3dfb8));
            pen.rect(-13.0, -56.0, 26.0, 15.0, hex(0x2d4f7c));
            pen.oval(0.0, -66.0, 12.0, 13.0, hex(0xedc09c));
            pen.fill(
                Path::from((-20.0, -62.0))
                    .curve((-28.0, -100.0), (28.0, -100.0), (20.0, -62.0))
                    .quad((14.0, -78.0), (0.0, -77.0))
                    .quad((-14.0, -78.0), (-20.0, -62.0))
                    .close(),
                hex(0x5a3326),
            );
            pen.oval(-4.0, -67.0, 1.6, 2.0, ink());
            pen.oval(5.0, -67.0, 1.6, 2.0, ink());
        }
        4 => {
            // With the eyebrows, and with the nose.
            pen.rect(-31.0, -93.0, 62.0, 52.0, hex(0xcfd8c9));
            pen.oval(-4.0, -44.0, 20.0, 12.0, hex(0xfffdf6));
            pen.rect(-31.0, -41.5, 62.0, 4.0, hex(0xe6d8bc));
            pen.oval(-2.0, -66.0, 15.0, 15.0, hex(0xfffdf6));
            pen.poly(&[(9.0, -72.0), (29.0, -62.0), (9.0, -57.0)], hex(0xeba233));
            pen.oval(2.0, -68.0, 2.8, 3.2, ink());
            pen.line(&[(-5.0, -77.0), (8.0, -73.0)], 3.6, ink());
        }
        5 => {
            // Everyone, larger.
            pen.rect(-31.0, -93.0, 62.0, 52.0, hex(0xa9cfdd));
            for (x, y, r, face, hair) in [
                (-18.0, -76.0, 13.0, 0xc98e66, 0xd9d4cc),
                (17.0, -76.0, 13.0, 0xe8b58e, 0xb8432f),
                (-15.0, -54.0, 14.0, 0x8a5a3c, 0x2f2430),
                (15.0, -53.0, 14.0, 0xf3cfae, 0xe9b94e),
            ] {
                pen.oval(x, y - 2.0, r, r * 0.95, hex(hair));
                pen.oval(x, y + 1.5, r * 0.84, r * 0.8, hex(face));
                pen.oval(x - 4.0, y, 1.5, 1.8, ink());
                pen.oval(x + 4.0, y, 1.5, 1.8, ink());
                pen.bend(
                    (x - 3.0, y + 5.0),
                    (x, y + 8.0),
                    (x + 3.0, y + 5.0),
                    1.4,
                    ink(),
                );
            }
        }
        _ => {}
    }
    pen.card(30.0, -42.0, 16.0, 10.0, 4.0, hex(0xc98a4b));
    for (x, colour) in [(34.0, 0xc9343f), (38.0, 0x2f7f86), (42.0, 0xf3c44f)] {
        pen.oval(x, -38.0, 1.7, 1.7, hex(colour));
    }
}

fn tent(pen: &mut Pen, how: Still) {
    let lit = how.mode >= 2;
    let (light, dark) = if lit {
        (hex(0xffe2a0), hex(0xf0b562))
    } else {
        (hex(0xf0a94a), hex(0xcc7433))
    };
    if lit {
        pen.glow(0.0, -40.0, 150.0, hex(0xffc464).fade(0.5));
    }
    pen.line(&[(0.0, -98.0), (-84.0, 4.0)], 1.8, ink().fade(0.5));
    pen.line(&[(0.0, -98.0), (84.0, 4.0)], 1.8, ink().fade(0.5));
    pen.poly(
        &[(0.0, -96.0), (62.0, 0.0), (-62.0, 0.0)],
        Paint::across(light, dark),
    );
    pen.poly(
        &[(0.0, -96.0), (62.0, 0.0), (36.0, 0.0)],
        mix(dark, ink(), 0.12),
    );
    if !lit {
        pen.poly(&[(0.0, -70.0), (19.0, 0.0), (-19.0, 0.0)], hex(0x5a3f45));
        pen.poly(&[(0.0, -70.0), (-19.0, 0.0), (-28.0, 0.0)], hex(0xf6d49a));
        pen.poly(&[(0.0, -70.0), (19.0, 0.0), (28.0, 0.0)], hex(0xf6d49a));
    }
    let shadow = hex(0x5a3a30).fade(0.75);
    match how.mode {
        2 => {
            pen.oval(-4.0, -30.0, 13.0, 12.0, shadow);
            pen.oval_at((-9.0, -50.0), 4.0, 12.0, -0.15, shadow);
            pen.oval_at((2.0, -50.0), 4.0, 12.0, 0.2, shadow);
        }
        3 => {
            pen.oval(-8.0, -32.0, 12.0, 10.0, shadow);
            pen.poly(&[(0.0, -36.0), (20.0, -31.0), (0.0, -26.0)], shadow);
            pen.poly(&[(-16.0, -36.0), (-8.0, -40.0), (-14.0, -52.0)], shadow);
        }
        4 => {
            pen.oval(0.0, -30.0, 22.0, 20.0, shadow);
            for (x, y) in [(-22.0, -52.0), (-7.0, -60.0), (9.0, -60.0), (24.0, -50.0)] {
                pen.line(&[(x * 0.6, -40.0), (x, y)], 5.0, shadow);
            }
            for x in [-9.0, 9.0] {
                pen.oval(x, -34.0, 4.0, 5.0, light);
            }
            pen.poly(
                &[
                    (-12.0, -22.0),
                    (-6.0, -16.0),
                    (0.0, -22.0),
                    (6.0, -16.0),
                    (12.0, -22.0),
                ],
                light,
            );
        }
        5 => {
            // Five heads, one of them with ears.
            for (x, y, r) in [
                (-31.0, -14.0, 9.0),
                (-15.0, -30.0, 10.0),
                (2.0, -22.0, 11.0),
                (17.0, -34.0, 8.0),
                (32.0, -13.0, 8.0),
            ] {
                pen.oval(x, y, r, r, shadow);
                pen.oval(x, y + r + 5.0, r * 1.1, 6.0, shadow);
            }
            for x in [13.0, 21.0] {
                pen.poly(&[(x - 4.0, -38.0), (x + 4.0, -38.0), (x, -50.0)], shadow);
            }
        }
        _ => {}
    }
    pen.poly(
        &[(0.0, -96.0), (0.0, -112.0), (15.0, -106.0), (0.0, -101.0)],
        hex(0x2f7f86),
    );
}

fn signpost(pen: &mut Pen, how: Still) {
    pen.line(&[(0.0, 2.0), (0.0, -122.0)], 7.0, hex(0x7b563c));
    pen.oval(0.0, -124.0, 6.0, 6.0, hex(BRASS));
    let flip = if how.mode == 1 { -1.0 } else { 1.0 };
    for (y, way, colour) in [
        (-114.0, 1.0, 0xc14b3b),
        (-91.0, -1.0, 0x2f7f86),
        (-68.0, 1.0, 0xc98a4b),
    ] {
        pen.at((0.0, y), |pen| {
            pen.scale(way * flip, 1.0);
            pen.turn(0.04);
            pen.poly(
                &[
                    (-16.0, 0.0),
                    (38.0, 0.0),
                    (50.0, 9.0),
                    (38.0, 18.0),
                    (-16.0, 18.0),
                ],
                hex(colour),
            );
            pen.rect(-8.0, 6.0, 30.0, 2.4, cream().fade(0.9));
            pen.rect(-8.0, 11.0, 20.0, 2.4, cream().fade(0.6));
        });
    }
}

fn beehive(pen: &mut Pen) {
    for x in [-22.0, 18.0] {
        pen.rect(x, -8.0, 6.0, 10.0, hex(0x7b563c));
    }
    for (index, y) in [-32.0, -56.0].into_iter().enumerate() {
        let colour = [
            Paint::across(hex(0xfffaf0), hex(0xd3c8bc)),
            Paint::across(hex(0xf6d88a), hex(0xcfa24e)),
        ][index];
        pen.card(-31.0, y, 62.0, 25.0, 2.0, colour);
        pen.rect(-31.0, y + 22.0, 62.0, 3.0, ink().fade(0.15));
        pen.card(-8.0, y + 8.0, 16.0, 4.0, 2.0, hex(0x7b563c));
    }
    pen.poly(
        &[(-38.0, -55.0), (0.0, -78.0), (38.0, -55.0)],
        Paint::across(hex(0xc0504a), hex(0x8f3535)),
    );
    pen.card(-12.0, -14.0, 24.0, 5.0, 2.0, ink());
}

fn rug(pen: &mut Pen, how: Still) {
    let (red, gold) = (hex(0xb8324a), hex(0xf0cf84));
    if how.mode == 1 {
        let wave = |x: f32| (x * 0.06 + how.t * 6.0).sin() * 5.0;
        let mut top = Vec::new();
        for index in 0..=12 {
            let x = -62.0 + index as f32 * 10.33;
            top.push((x, -4.0 + wave(x)));
        }
        let foot = top.iter().rev().map(|(x, y)| (*x, y + 13.0));
        let all: Vec<P> = top.iter().copied().chain(foot).collect();
        pen.poly(&all, Paint::down(red, hex(0x8a2338)));
        let middle: Vec<P> = top.iter().map(|(x, y)| (*x, y + 5.0)).collect();
        pen.line(&middle, 2.6, gold);
        for (x, y) in [top[0], top[12]] {
            for by in [2.0, 6.0, 10.0] {
                pen.line(
                    &[(x, y + by), (x + x.signum() * 8.0, y + by + 1.0)],
                    1.8,
                    gold,
                );
            }
        }
        return;
    }
    pen.poly(
        &[(-54.0, -14.0), (54.0, -14.0), (66.0, 8.0), (-66.0, 8.0)],
        red,
    );
    pen.poly(
        &[(-47.0, -11.0), (47.0, -11.0), (57.0, 5.0), (-57.0, 5.0)],
        gold,
    );
    pen.poly(
        &[(-43.0, -9.0), (43.0, -9.0), (52.0, 3.0), (-52.0, 3.0)],
        hex(0x2b4a6a),
    );
    for x in [-28.0, 0.0, 28.0] {
        pen.poly(
            &[(x - 10.0, -3.0), (x, -8.0), (x + 10.0, -3.0), (x, 2.0)],
            hex(0xd6503f),
        );
        pen.oval(x, -3.0, 3.0, 1.8, gold);
    }
    for index in 0..9 {
        let y = -13.0 + index as f32 * 2.5;
        let edge = 54.0 + (y + 14.0) * 0.55;
        pen.line(&[(edge, y), (edge + 7.0, y + 1.0)], 1.5, gold);
        pen.line(&[(-edge, y), (-edge - 7.0, y + 1.0)], 1.5, gold);
    }
}

fn clock(pen: &mut Pen, how: Still) {
    let wood = Paint::across(hex(0x9a5f3f), hex(0x5a352a));
    pen.card(-26.0, -12.0, 52.0, 14.0, 2.0, hex(0x643a2c));
    pen.rect(-18.0, -84.0, 36.0, 74.0, wood);
    pen.card(-11.0, -76.0, 22.0, 56.0, 2.0, hex(0x33221f));
    let swing = if how.mode == 0 {
        (how.t * 3.0).sin() * 0.16
    } else {
        0.0
    };
    pen.at((0.0, -76.0), |pen| {
        pen.turn(swing);
        pen.line(&[(0.0, 0.0), (0.0, 38.0)], 2.0, hex(BRASS));
        pen.oval(0.0, 40.0, 7.0, 7.0, hex(BRASS));
    });
    pen.card(-25.0, -128.0, 50.0, 48.0, 4.0, wood);
    pen.fill(
        Path::from((-28.0, -126.0))
            .quad((0.0, -152.0), (28.0, -126.0))
            .close(),
        hex(0x7b4a35),
    );
    pen.oval(0.0, -104.0, 19.0, 19.0, hex(BRASS));
    pen.oval(0.0, -104.0, 16.5, 16.5, hex(0xfffaf0));
    for index in 0..12 {
        let (s, c) = (index as f32 * std::f32::consts::TAU / 12.0).sin_cos();
        pen.oval(s * 13.0, -104.0 - c * 13.0, 1.1, 1.1, ink());
    }
    let hour = if how.mode == 1 { 5.0 } else { 0.0 };
    let (s, c) = (hour * std::f32::consts::TAU / 12.0_f32).sin_cos();
    pen.line(&[(0.0, -104.0), (s * 8.0, -104.0 - c * 8.0)], 3.0, ink());
    pen.line(&[(0.0, -104.0), (0.0, -116.0)], 2.0, ink());
    if how.mode == 2 {
        // A pillow, to keep it quiet.
        pen.card(-34.0, -124.0, 68.0, 40.0, 14.0, hex(0xffffff));
        pen.bend(
            (-22.0, -112.0),
            (0.0, -100.0),
            (22.0, -112.0),
            2.0,
            hex(0xc9cfd6),
        );
    }
}

fn pot(pen: &mut Pen, how: Still) {
    for x in [-26.0, -9.0, 10.0, 26.0] {
        pen.line(&[(x - 9.0, 2.0), (x + 9.0, -5.0)], 6.0, hex(0x7b563c));
    }
    if how.mode == 1 {
        let flick = (how.t * 11.0).sin() * 3.0;
        pen.glow(0.0, -10.0, 60.0, hex(0xff9d4a).fade(0.45));
        for (x, h) in [(-18.0, 20.0), (0.0, 26.0), (18.0, 19.0)] {
            pen.poly(
                &[
                    (x - 8.0, -2.0),
                    (x + 8.0, -2.0),
                    (x + flick * 0.4, -h + flick),
                ],
                hex(0xf08a3c),
            );
            pen.poly(
                &[(x - 4.0, -2.0), (x + 4.0, -2.0), (x, -h * 0.55)],
                hex(0xffd37a),
            );
        }
    }
    pen.fill(
        Path::from((-36.0, -50.0))
            .curve((-44.0, -6.0), (44.0, -6.0), (36.0, -50.0))
            .close(),
        Paint::across(hex(0x5f6b7c), hex(0x2b3040)),
    );
    pen.card(-41.0, -56.0, 82.0, 9.0, 4.0, hex(0x6f7b8c));
    pen.oval(0.0, -52.0, 35.0, 4.6, hex(0xe0a04c));
    for (x, colour) in [(-16.0, 0xc9452f), (2.0, 0x86ae66), (17.0, 0xfbe3b4)] {
        pen.oval(x, -53.0, 5.0, 2.6, hex(colour));
    }
    for x in [-42.0, 42.0] {
        pen.ring(x, -42.0, 5.0, 6.0, 3.0, hex(0x3d4658));
    }
    for index in 0..3 {
        let u = (how.t * 0.4 + index as f32 / 3.0) % 1.0;
        let x = -14.0 + index as f32 * 14.0 + (u * 6.0).sin() * 4.0;
        pen.oval(
            x,
            -62.0 - u * 40.0,
            7.0 + u * 5.0,
            6.0 + u * 4.0,
            hex(0xffffff).fade(0.3 * (1.0 - u)),
        );
    }
}

fn bottle(pen: &mut Pen, how: Still) {
    pen.turn(0.34);
    let glass = Paint::across(hex(0xa9dcc8).fade(0.95), hex(0x5a9a8c).fade(0.95));
    pen.card(-15.0, -50.0, 30.0, 50.0, 9.0, glass);
    pen.poly(
        &[(-13.0, -45.0), (13.0, -45.0), (6.0, -62.0), (-6.0, -62.0)],
        glass,
    );
    pen.card(-6.0, -74.0, 12.0, 15.0, 2.0, glass);
    if how.mode != 1 {
        pen.card(-6.5, -80.0, 13.0, 10.0, 2.0, hex(0xb9824f));
        pen.card(-8.0, -40.0, 16.0, 30.0, 6.0, hex(0xfbf1dc));
        pen.rect(-8.0, -28.0, 16.0, 4.0, hex(0xc14b3b));
    }
    pen.rect(-11.0, -42.0, 3.4, 30.0, hex(0xffffff).fade(0.5));
}
