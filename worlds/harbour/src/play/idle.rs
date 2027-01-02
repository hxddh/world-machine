//! Quiet moments between days: residents use standing things, visit landmarks
//! left by past stories, and react subtly to the turn of the seasons.

use super::*;

/// Something small to do while nothing is happening, aware of permanent story
/// `marks` and the current `season` (1 = spring .. 4 = winter). Everyone ends
/// where they began.
pub fn pastime_in(
    from: Stage,
    turn: u64,
    placed: &[(usize, usize)],
    marks: &[&str],
    season: u8,
) -> Timeline {
    let landmarks = marks::visits(marks);
    if !landmarks.is_empty() && turn % 6 == 3 {
        let (what, at) = landmarks[(turn / 6) as usize % landmarks.len()];
        if let Some(timeline) = visit_mark(from.clone(), what, at, turn) {
            return timeline;
        }
    }
    if !placed.is_empty() && !turn.is_multiple_of(3) {
        let (thing, spot) = placed[(turn / 2) as usize % placed.len()];
        return use_of(from, thing, spot, turn, season);
    }
    let mut hand = Hand::new(from, 0);
    // Whoever has a seat of their own keeps it.
    let who = (0..RESIDENTS.len())
        .map(|next| Actor::resident((turn as usize * 5 + next) % RESIDENTS.len()))
        .find(|who| hand.stage.get(*who).pose() == Pose::Stand)
        .unwrap_or(Actor::GULL);
    let (x, y) = (hand.stage.x(who), hand.stage.y(who));
    let face = hand.stage.get(who).get(Part::Face);
    let (pose, near) = (
        hand.stage.get(who).get(Part::Pose),
        hand.stage.get(who).get(Part::Near),
    );
    match turn % 5 {
        0 | 3 => {
            let away = if turn.is_multiple_of(2) { 64.0 } else { -58.0 };
            let target = (x + away).clamp(60.0, WIDE - 60.0);
            hand.walk(who, target, y, 110.0);
            // Subtle seasonal flavour during a stroll.
            match season {
                1 => {
                    hand.burst(target, y - 96.0, 2, 6);
                    hand.mood(who, Mood::Note, 1.4);
                }
                3 => {
                    hand.mood(who, Mood::Wonder, 1.3);
                    if let Some((windy, _)) = placed
                        .iter()
                        .copied()
                        .find(|(t, _)| matches!(THINGS[*t].id, "kite" | "balloons" | "umbrella"))
                    {
                        hand.made.wobbles.push(Wobble {
                            who: Actor::thing(windy),
                            part: Part::Tilt,
                            start: hand.now,
                            end: hand.now + 1.2,
                            amount: 0.08,
                            speed: 10.0,
                        });
                    }
                }
                4 => {
                    hand.burst(target + face * 14.0, y - 82.0, 1, 5);
                    hand.made.wobbles.push(Wobble {
                        who,
                        part: Part::X,
                        start: hand.now,
                        end: hand.now + 0.5,
                        amount: 2.5,
                        speed: 36.0,
                    });
                }
                _ => {
                    hand.mood(who, Mood::Love, 1.2);
                }
            }
            hand.now += 1.6;
            hand.look(who, x);
            hand.now += 0.9;
            hand.walk(who, x, y, 110.0);
        }
        1 => {
            hand.set(who, Part::Pose, Pose::Sit as u8 as f32);
            hand.now += if season == 2 { 5.4 } else { 4.8 };
            hand.set(who, Part::Pose, 0.0);
        }
        2 => {
            hand.fly((PERCH.0 - 330.0, 190.0), 300.0, true);
            hand.fly((PERCH.0 - 560.0, 250.0), 300.0, true);
            hand.fly(PERCH, 300.0, false);
            hand.set(Actor::GULL, Part::Face, -1.0);
        }
        _ => {
            hand.look(who, x - face);
            hand.now += 1.2;
            let mood = if season == 3 {
                Mood::Wonder
            } else {
                Mood::Note
            };
            hand.mood(who, mood, 1.5);
            hand.now += 1.5;
        }
    }
    hand.set(who, Part::Face, face);
    hand.set(who, Part::Pose, pose);
    hand.set(who, Part::Near, near);
    hand.set(Actor::GULL, Part::Near, 0.0);
    let end = hand.now;
    hand.made.finish(end)
}

/// Someone nearby strolls over to look at a landmark left by a finished story,
/// then returns to where they started.
fn visit_mark(from: Stage, what: &str, (mx, my): (f32, f32), turn: u64) -> Option<Timeline> {
    let mut hand = Hand::new(from, 0);
    let mut near: Vec<Actor> = (0..RESIDENTS.len())
        .map(Actor::resident)
        .filter(|who| hand.stage.get(*who).pose() == Pose::Stand)
        .collect();
    near.sort_by(|a, b| {
        let far = |who: &Actor| (hand.stage.x(*who) - mx).hypot((hand.stage.y(*who) - my) * 2.0);
        far(a).total_cmp(&far(b))
    });
    let who = *near.get(turn as usize % near.len().clamp(1, 3))?;
    let before = *hand.stage.get(who);
    let side = if before.get(Part::X) < mx { -1.0 } else { 1.0 };
    let stop_x = (mx + side * 66.0).clamp(50.0, WIDE - 50.0);
    hand.walk(who, stop_x, my + 4.0, 175.0);
    hand.set(who, Part::Face, -side);
    let mood = match what {
        "stall" | "shop" | "chick" => Mood::Love,
        "chalk" | "globe" | "score" => Mood::Idea,
        "trophy" | "palm" | "castle" => Mood::Note,
        _ => Mood::Wonder,
    };
    if what == "stall" {
        if let Some(crab) = Actor::named("crab") {
            hand.made.wobbles.push(Wobble {
                who: crab,
                part: Part::X,
                start: hand.now,
                end: hand.now + 1.0,
                amount: 3.0,
                speed: 18.0,
            });
        }
    }
    hand.mood(who, mood, 1.8);
    hand.now += 2.2;
    hand.walk(who, before.get(Part::X), before.get(Part::Y), 175.0);
    hand.set(who, Part::Face, before.get(Part::Face));
    hand.set(who, Part::Pose, before.get(Part::Pose));
    hand.set(who, Part::Near, before.get(Part::Near));
    let end = hand.now;
    (2.0..15.5)
        .contains(&end)
        .then(|| hand.made.finish(end))
}

/// Someone who is near goes and does what one does with `thing`, and goes
/// home again.
fn use_of(from: Stage, thing: usize, spot: usize, turn: u64, season: u8) -> Timeline {
    let mut hand = Hand::new(from, spot);
    let actor = Actor::thing(thing);
    let (x, y) = (hand.stage.x(actor), hand.at.y);
    let mut near: Vec<Actor> = (0..RESIDENTS.len())
        .map(Actor::resident)
        .filter(|who| hand.stage.get(*who).pose() == Pose::Stand)
        .collect();
    near.sort_by(|a, b| {
        let far = |who: &Actor| (hand.stage.x(*who) - x).hypot((hand.stage.y(*who) - y) * 2.0);
        far(a).total_cmp(&far(b))
    });
    let Some(who) = near.get(turn as usize % near.len().clamp(1, 3)).copied() else {
        return hand.made;
    };
    let before = *hand.stage.get(who);
    let side = if before.get(Part::X) < x { -1.0 } else { 1.0 };
    let id = THINGS[thing].id;
    let on = matches!(id, "bench" | "bed" | "tub" | "trunk" | "rug" | "seesaw");
    let beside = if on { 0.0 } else { side * 62.0 };
    hand.walk(who, x + beside, y + if on { 1.0 } else { 5.0 }, 190.0);
    hand.set(who, Part::Face, -side);
    let (sound, mood, long) = match id {
        "bed" => (Some("snore"), Mood::Asleep, 4.5),
        "bench" | "trunk" | "rug" | "seesaw" => (None, Mood::Note, 4.0),
        "tub" if season == 4 => (Some("splash"), Mood::Surprise, 2.4),
        "tub" => (Some("splash"), Mood::Note, 4.0),
        "bell" => (Some("bell"), Mood::Surprise, 1.4),
        "drum" => (Some("drum"), Mood::Note, 1.8),
        "piano" => (Some("piano"), Mood::Note, 2.6),
        "clock" => (Some("tick"), Mood::Wonder, 2.0),
        "goat" => (Some("bleat"), Mood::Love, 2.2),
        "beehive" => (Some("buzz"), Mood::Surprise, 1.2),
        "cake" | "pot" | "jam" => (None, Mood::Love, 2.2),
        "chess" | "telescope" | "bottle" | "signpost" => (None, Mood::Wonder, 3.0),
        "mirror" | "statue" | "easel" | "gramophone" => (None, Mood::Idea, 2.4),
        _ => (None, Mood::Wonder, 2.2),
    };
    if on {
        let pose = if id == "bed" { Pose::Sleep } else { Pose::Sit };
        hand.set(who, Part::Pose, pose as u8 as f32);
        hand.set(who, Part::Near, 4.0);
    } else if sound.is_some() {
        hand.set(who, Part::Pose, Pose::Reach as u8 as f32);
        hand.made.wobbles.push(Wobble {
            who: actor,
            part: Part::Tilt,
            start: hand.now,
            end: hand.now + 0.8,
            amount: 0.05,
            speed: 14.0,
        });
    }
    if let Some(sound) = sound {
        hand.hear(Sound::Once(sound));
    }
    hand.mood(who, mood, long * 0.7);
    hand.now += long;
    hand.walk(who, before.get(Part::X), before.get(Part::Y), 190.0);
    hand.set(who, Part::Face, before.get(Part::Face));
    hand.set(who, Part::Pose, before.get(Part::Pose));
    hand.set(who, Part::Near, before.get(Part::Near));
    let end = hand.now;
    hand.made.finish(end)
}
