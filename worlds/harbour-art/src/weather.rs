//! What moves whether or not anyone is looking: cloud, smoke, light on the
//! water, and whatever the season lets fall.

use crate::{Season, SEA};
use harbour::cast::WIDE;
use world_paint::{hex, mix, Pen};

fn salt(index: usize, n: f32) -> f32 {
    ((index as f32 * n).sin() * 43_758.547).rem_euclid(1.0)
}

/// Clouds, chimney smoke, and petals, leaves or snow in the air.
pub fn air(pen: &mut Pen, season: Season, night: f32, t: f32, left: f32, right: f32) {
    let wide = (right - left + 400.0).max(1.0);
    let cloud = mix(hex(0xffffff), hex(0x6470a8), night);
    for index in 0..5 {
        let speed = 5.0 + index as f32 * 1.6;
        let x = left - 200.0 + (salt(index, 12.9) * wide + t * speed).rem_euclid(wide);
        let y = 44.0 + salt(index, 78.2) * 84.0;
        let k = 0.7 + salt(index, 39.4) * 0.7;
        pen.at((x, y), |pen| {
            pen.fade(0.62 - night * 0.3);
            pen.scale(k, k);
            for (cx, cy, rx, ry) in [
                (-46.0, 4.0, 34.0, 13.0),
                (0.0, -6.0, 40.0, 21.0),
                (40.0, 2.0, 36.0, 15.0),
                (0.0, 8.0, 74.0, 10.0),
            ] {
                pen.oval(cx, cy, rx, ry, cloud);
            }
        });
    }
    let smoke = mix(hex(0xffffff), hex(0x8a90b8), night);
    for (x, y) in [(169.0, 250.0), (1030.0, 270.0)] {
        for index in 0..5 {
            let u = (t * 0.14 + index as f32 / 5.0).fract();
            pen.oval(
                x + u * 34.0 + (u * 7.0 + t * 0.4).sin() * 5.0,
                y - u * 86.0,
                7.0 + u * 13.0,
                6.0 + u * 10.0,
                smoke.fade(0.4 * (1.0 - u)),
            );
        }
    }
    let (many, colour, fall) = match season {
        Season::Spring => (16, hex(0xf6c3ce), 26.0),
        Season::Autumn => (14, hex(0xe08f3c), 34.0),
        Season::Winter => (46, hex(0xffffff), 40.0),
        Season::Summer => return,
    };
    for index in 0..many {
        let speed = fall * (0.7 + salt(index, 4.1) * 0.6);
        let y = (salt(index, 9.7) * 900.0 + t * speed).rem_euclid(900.0);
        let x = left
            + (salt(index, 3.3) * (right - left)
                + (t * 0.6 + index as f32).sin() * 30.0
                + y * 0.18)
                .rem_euclid(right - left);
        pen.at((x, y), |pen| {
            if season == Season::Winter {
                let r = 1.6 + salt(index, 7.7) * 2.0;
                pen.oval(0.0, 0.0, r, r, colour.fade(0.85));
            } else {
                pen.turn(t * 1.4 + index as f32);
                pen.oval(0.0, 0.0, 5.0, 2.6, colour.fade(0.9));
            }
        });
    }
}

/// Light on the sea, and the lighthouse's beam on a night with nothing
/// else to look at.
pub fn water(pen: &mut Pen, night: f32, t: f32, left: f32, right: f32, foot: f32) {
    let shine = mix(hex(0xffffff), hex(0x9fb4e8), night);
    let many = ((right - left) / 34.0) as usize;
    for index in 0..many {
        let y = SEA + 24.0 + salt(index, 5.3) * (foot.max(940.0) - SEA - 34.0);
        let x = left + salt(index, 8.8) * (right - left) + (t * 0.5 + index as f32).sin() * 12.0;
        let a = 0.10 + 0.24 * (t * 1.1 + index as f32 * 2.0).sin().max(0.0);
        let long = 10.0 + salt(index, 2.2) * 26.0;
        pen.line(&[(x, y), (x + long, y)], 2.0, shine.fade(a));
    }
    if left > WIDE {
        return;
    }
    // The edge of the sea on the sand.
    let lap = (t * 0.9).sin() * 3.0;
    pen.bend(
        (716.0, 834.0 + lap),
        (890.0, 858.0 + lap),
        (1088.0, 834.0 + lap),
        3.0,
        hex(0xffffff).fade(0.5 - night * 0.25),
    );
}
