//! What has changed in the harbour for good: a mark is left by a scene,
//! and from the next morning on there is something to see for it.

use crate::cast::{Actor, RESIDENTS};
use crate::play::{Part, Pose, Stage};

/// Something that stands where it does because of what happened.
struct Kept {
    mark: &'static str,
    what: &'static str,
    at: (f32, f32),
    /// How far up it is, and how much nearer it is drawn.
    lift: f32,
    near: f32,
    mode: f32,
}

const fn kept(mark: &'static str, what: &'static str, x: f32, y: f32) -> Kept {
    Kept {
        mark,
        what,
        at: (x, y),
        lift: 0.0,
        near: 0.0,
        mode: 0.0,
    }
}

const KEPT: [Kept; 24] = [
    // The bench they made it up on, at the foot of the steps.
    kept("seat", "seat", 900.0, 690.0),
    // The light on the far shore.
    kept("far", "far", 1190.0, 292.0),
    // The table for early customers.
    kept("table", "table", 1144.0, 541.0),
    kept("trophy", "trophy", 790.0, 704.0),
    kept("chick", "chick", 300.0, 546.0),
    kept("straw", "straw", 60.0, 508.0),
    kept("kite", "redkite", 900.0, 316.0),
    kept("snow", "mini", 736.0, 266.0),
    kept("shop", "shop", 818.0, 500.0),
    kept("mate", "mate", 1366.0, 308.0),
    kept("calf", "calf", 1350.0, 880.0),
    Kept {
        lift: 246.0,
        near: 20.0,
        ..kept("dial", "dial", 1322.0, 716.0)
    },
    Kept {
        near: -60.0,
        ..kept("chalk", "chalk", 644.0, 718.0)
    },
    kept("stall", "stall", 1064.0, 796.0),
    Kept {
        lift: 30.0,
        near: -1.0,
        mode: 2.0,
        ..kept("stall", "crab", 1064.0, 796.0)
    },
    // What the other ending of a story leaves instead.
    kept("berth", "seat", 296.0, 752.0),
    kept("score", "score", 130.0, 526.0),
    kept("palm", "palm", 815.0, 806.0),
    kept("cloud", "cloud", 510.0, 208.0),
    kept("glass", "glass", 1418.0, 314.0),
    Kept {
        near: 20.0,
        lift: 84.0,
        ..kept("cuckoo", "cuckoo", 512.0, 696.0)
    },
    Kept {
        mode: 1.0,
        ..kept("castle", "castle", 742.0, 800.0)
    },
    kept("globe", "globe", 1400.0, 758.0),
    // It wears the postman's cap whenever it is about.
    Kept {
        mode: 3.0,
        ..kept("post", "goat", 0.0, 0.0)
    },
];

/// Someone whose place is another one since.
struct Moved {
    mark: &'static str,
    who: &'static str,
    at: (f32, f32),
    /// Which way they sit there, if they sit.
    sits: Option<f32>,
}

const fn moved(mark: &'static str, who: &'static str, x: f32, y: f32, sits: Option<f32>) -> Moved {
    Moved {
        mark,
        who,
        at: (x, y),
        sits,
    }
}

/// The later in the list of two that hold is the one that counts.
const MOVED: [Moved; 6] = [
    moved("pair", "evan", 876.0, 542.0, None),
    moved("seat", "evan", 877.0, 691.0, Some(1.0)),
    moved("seat", "emma", 923.0, 691.0, Some(-1.0)),
    moved("berth", "evan", 273.0, 753.0, Some(1.0)),
    moved("berth", "emma", 319.0, 753.0, Some(-1.0)),
    moved("table", "jonas", 1190.0, 542.0, Some(-1.0)),
];

fn place(who: usize, marks: &[&str]) -> Option<&'static Moved> {
    MOVED
        .iter()
        .rev()
        .find(|moved| moved.who == RESIDENTS[who].id && marks.contains(&moved.mark))
}

/// Where someone spends the day, since what has happened.
pub fn home(who: usize, marks: &[&str]) -> (f32, f32) {
    place(who, marks).map_or(RESIDENTS[who].home, |moved| moved.at)
}

/// Sets out everything there is to see for `marks`.
pub fn set_out(stage: &mut Stage, marks: &[&str]) {
    for who in 0..RESIDENTS.len() {
        if let Some(way) = place(who, marks).and_then(|moved| moved.sits) {
            let being = &mut stage.beings[who].0;
            being[Part::Pose as usize] = Pose::Sit as u8 as f32;
            being[Part::Near as usize] = 4.0;
            being[Part::Face as usize] = way;
        }
    }
    for kept in KEPT.iter().filter(|kept| marks.contains(&kept.mark)) {
        let actor = Actor::named(kept.what).expect("a test sets out every mark");
        let being = &mut stage.beings[actor.index()].0;
        being[Part::Mode as usize] = kept.mode;
        if actor.as_thing().is_some() {
            continue;
        }
        (being[0], being[1]) = kept.at;
        being[Part::Lift as usize] = kept.lift;
        being[Part::Near as usize] = kept.near;
        being[Part::Show as usize] = 1.0;
    }
    if marks.contains(&"hat") {
        stage.beings[Actor::GULL.index()].0[Part::Mode as usize] = 1.0;
    }
}

/// Ground-level landmarks left by stories that residents may stroll over to see.
pub fn visits(marks: &[&str]) -> Vec<(&'static str, (f32, f32))> {
    KEPT.iter()
        .filter(|kept| {
            marks.contains(&kept.mark)
                && kept.lift < 1.0
                && kept.at.1 >= 480.0
                && kept.what != "seat"
                && kept.what != "crab"
        })
        .map(|kept| (kept.what, kept.at))
        .collect()
}

/// Whether anything is to be seen for `mark`.
#[cfg(test)]
pub fn known(mark: &str) -> bool {
    mark == "hat"
        || KEPT.iter().any(|kept| kept.mark == mark)
        || MOVED.iter().any(|moved| moved.mark == mark)
}
