use crate::cast::{spot, thing_named, Actor, RESIDENTS, SPOTS, THINGS, WIDE};
use crate::marks;
use crate::play::{fetched, gathered, pastime, perform, shrug, Part, Stage, Timeline};
use crate::rules::{Day, Harbour, DAYS, SEASONS};
use crate::script::{leaves, scenes, small_talk};
use std::collections::BTreeSet;

/// Everything a scene needs, standing at `spot`, the last just put down.
fn set(scene: usize, spot: usize) -> Vec<(usize, usize)> {
    scenes()[scene]
        .things
        .iter()
        .map(|thing| (*thing, spot))
        .collect()
}

fn play(scene: usize, spot: usize) -> Result<Timeline, String> {
    let placed = set(scene, spot);
    let dropped = placed.last().expect("a scene needs a thing").0;
    perform(
        &scenes()[scene],
        spot,
        dropped,
        Stage::morning(&placed, &[]),
        &placed,
    )
}

fn every() -> impl Iterator<Item = (usize, usize)> {
    scenes().iter().enumerate().flat_map(|(index, scene)| {
        (0..SPOTS.len())
            .filter(move |spot| scene.spot.is_none_or(|only| only == *spot))
            .map(move |spot| (index, spot))
    })
}

#[test]
fn every_scene_has_its_own_name() {
    let ids: BTreeSet<_> = scenes().iter().map(|scene| scene.id).collect();
    assert_eq!(ids.len(), scenes().len());
    let titles: BTreeSet<_> = scenes().iter().map(|scene| scene.title.zh).collect();
    assert_eq!(titles.len(), scenes().len());
    for scene in scenes() {
        assert!(!scene.caption.en.is_empty(), "{}", scene.id);
        assert!(!scene.who.is_empty(), "{}", scene.id);
        assert!(scene.clue.is_some(), "{} has no clue", scene.id);
    }
}

#[test]
fn every_thing_does_something_anywhere_and_something_with_another() {
    for (index, thing) in THINGS.iter().enumerate() {
        let of: Vec<_> = scenes()
            .iter()
            .filter(|scene| scene.things.contains(&index))
            .collect();
        assert!(
            of.iter()
                .any(|scene| scene.things.len() == 1 && scene.spot.is_none()),
            "{} does nothing by itself",
            thing.id
        );
        assert!(
            of.iter().any(|scene| scene.things.len() == 2),
            "{} goes with nothing",
            thing.id
        );
        assert_eq!(small_talk(index).len(), 2, "{}", thing.id);
    }
}

#[test]
fn every_scene_plays_wherever_it_can_happen() {
    let mut wrong = Vec::new();
    for (scene, spot) in every() {
        let name = format!("{} at {}", scenes()[scene].id, SPOTS[spot].id);
        match play(scene, spot) {
            Err(error) => wrong.push(format!("{name}: {error}")),
            Ok(timeline) => {
                if !(3.0..=19.0).contains(&timeline.length) {
                    wrong.push(format!("{name}: lasts {:.1} s", timeline.length));
                }
                if timeline.photo.at > timeline.length {
                    wrong.push(format!("{name}: is photographed after it ends"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn whatever_a_scene_uses_up_is_gone_at_its_end_and_nothing_else_is() {
    let mut wrong = Vec::new();
    for (index, spot) in every() {
        let scene = &scenes()[index];
        let Ok(timeline) = play(index, spot) else {
            continue; // told by the test above
        };
        let end = timeline.at(timeline.length).stage;
        for thing in &scene.things {
            let there = end.get(Actor::thing(*thing)).get(Part::Show) > 0.5;
            if there == scene.takes.contains(thing) {
                wrong.push(format!(
                    "{} at {}: {} {}",
                    scene.id,
                    SPOTS[spot].id,
                    THINGS[*thing].id,
                    if there {
                        "is used up but still there"
                    } else {
                        "is gone but not used up"
                    }
                ));
            }
        }
        for (who, resident) in RESIDENTS.iter().enumerate() {
            if end.get(Actor::resident(who)).get(Part::Show) < 0.5 {
                wrong.push(format!("{}: {} never comes back", scene.id, resident.id));
            }
        }
    }
    wrong.sort();
    wrong.dedup();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The one who speaks is in the harbour to be heard, and nobody says more
/// than a scene has room for.
#[test]
fn a_scene_is_acted_more_than_it_is_told() {
    let mut wrong = Vec::new();
    for index in 0..scenes().len() {
        let spot = scenes()[index].spot.unwrap_or(3);
        let Ok(timeline) = play(index, spot) else {
            continue;
        };
        if timeline.lines.len() > 3 {
            wrong.push(format!("{} says too much", scenes()[index].id));
        }
        for line in &timeline.lines {
            let (who, words) = line.what;
            let being = *timeline.at(line.start + 0.1).stage.get(who);
            if being.get(Part::Show) < 0.5 {
                wrong.push(format!(
                    "{}: nobody is there to say {}",
                    scenes()[index].id,
                    words.en
                ));
            }
            let x = being.get(Part::X);
            if !(20.0..=WIDE - 20.0).contains(&x) {
                wrong.push(format!("{}: speaks from out of sight", scenes()[index].id));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_moment_is_the_same_whenever_it_is_read() {
    let timeline = play(0, 5).unwrap();
    let later = timeline.at(6.0).stage;
    let _ = timeline.at(1.0);
    assert_eq!(timeline.at(6.0).stage, later);
}

/// Plays one season by itself, always with the most particular scene.
fn season(harbour: &mut Harbour, careful: bool) -> usize {
    let before = harbour.pages().len();
    let mut turn = 0;
    while !harbour.over() {
        let mut choices = Vec::new();
        for thing in harbour.offer() {
            for spot in 0..SPOTS.len() {
                if harbour.room(spot, None) {
                    let good = harbour
                        .would(thing, spot)
                        .map_or(0, |scene| scenes()[scene].particular());
                    choices.push((good, thing, spot));
                }
            }
        }
        turn += 1;
        let (_, thing, spot) = if careful {
            *choices.iter().max_by_key(|choice| choice.0).unwrap()
        } else {
            choices[(turn * 7) % choices.len()]
        };
        harbour.put(thing, spot).unwrap();
        harbour.next_day().unwrap();
    }
    harbour.pages().len() - before
}

#[test]
fn a_season_is_twenty_eight_days_and_most_of_them_show_something_new() {
    for seed in 0..12 {
        let mut harbour = Harbour::new(seed);
        // Someone who puts things down anywhere at all.
        let found = season(&mut harbour, false);
        assert!(harbour.over() && harbour.day() == DAYS);
        assert!(
            found >= 14,
            "seed {seed}: only {found} new scenes in a season"
        );
    }
}

#[test]
fn everything_can_be_seen_in_the_end() {
    let mut harbour = Harbour::new(7);
    let mut seasons = 0;
    while !harbour.full() {
        seasons += 1;
        assert!(
            seasons <= 12,
            "after {seasons} seasons {} are still unseen: {:?}",
            leaves() - harbour.pages().len(),
            (0..scenes().len())
                .filter(|index| !harbour.told(*index))
                .map(|index| scenes()[index].id)
                .collect::<Vec<_>>()
        );
        season(&mut harbour, true);
        harbour.begin_season().unwrap();
    }
}

#[test]
fn seasons_bring_different_things() {
    let mut harbour = Harbour::new(3);
    let mut offered = Vec::new();
    for _ in 0..2 {
        let mut these = BTreeSet::new();
        while !harbour.over() {
            these.extend(harbour.offer());
            let thing = harbour.offer()[0];
            let spot = (0..SPOTS.len())
                .find(|spot| harbour.room(*spot, None))
                .unwrap();
            harbour.put(thing, spot).unwrap();
            harbour.next_day().unwrap();
        }
        offered.push(these);
        harbour.begin_season().unwrap();
    }
    assert!(offered[1].difference(&offered[0]).count() >= 6);
}

#[test]
fn what_happened_is_recorded_with_why_and_plays_back_without_deciding_again() {
    let mut harbour = Harbour::new(11);
    season(&mut harbour, true);
    let world = harbour.world();
    let again = world.replay().unwrap();
    assert_eq!(again.state(), world.state());
    let harbour = Harbour::from_world(again);
    let mut pairs = 0;
    for page in harbour.pages() {
        let because = harbour.because(page.scene);
        let scene = &scenes()[page.scene];
        assert!(!because.is_empty(), "{} has no cause", scene.id);
        for (thing, day) in &because {
            assert!(
                scene.things.contains(thing) && *day <= page.day,
                "{}",
                scene.id
            );
        }
        if scene.things.len() == 2 {
            pairs += 1;
            assert_eq!(because.len(), 2, "{}: both things are why", scene.id);
        }
        // The page alone says enough to play the scene again.
        let marks: Vec<&str> = page.marks.iter().map(String::as_str).collect();
        perform(
            scene,
            page.spot,
            page.thing,
            Stage::morning(&page.stood, &marks),
            &page.stood,
        )
        .unwrap();
    }
    assert!(pairs > 3);
}

#[test]
fn the_rules_refuse_what_the_window_should_not_ask() {
    let mut harbour = Harbour::new(5);
    let offer = harbour.offer();
    let other = (0..THINGS.len())
        .find(|thing| !offer.contains(thing))
        .unwrap();
    assert!(harbour.put(other, 0).is_err(), "the tide did not bring it");
    assert!(harbour.next_day().is_err(), "today is not done");
    assert!(harbour.give_back(offer[0]).is_err(), "it is not standing");
    harbour.put(offer[0], 2).unwrap();
    assert!(harbour.put(offer[1], 3).is_err(), "one thing a day");
    assert!(harbour.begin_season().is_err(), "this one is not over");
}

#[test]
fn a_quiet_day_still_has_someone_in_it() {
    let placed = [(0, 1)];
    let line = small_talk(0)[0];
    let timeline = shrug(0, 1, Stage::morning(&placed, &[]), &placed, line, 2);
    assert_eq!(timeline.lines.len(), 1);
    assert!(timeline.length < 7.0);
}

#[test]
fn a_thing_given_back_makes_room_and_costs_no_day() {
    let mut harbour = Harbour::new(9);
    let thing = harbour.offer()[0];
    let day = harbour.put(thing, 4).unwrap();
    harbour.next_day().unwrap();
    if harbour.standing().contains(&(thing, 4)) {
        let before = harbour.day();
        harbour.give_back(thing).unwrap();
        assert!(harbour.standing().is_empty());
        assert_eq!(harbour.day(), before);
    } else {
        assert!(matches!(day, Day::Scene(_)));
    }
}

#[test]
fn whatever_they_do_to_pass_the_time_they_are_back_where_they_were() {
    let morning = Stage::morning(&[(0, 3)], &[]);
    for turn in 0..40 {
        let idle = pastime(morning.clone(), turn, &[]);
        assert!(
            (2.0..16.0).contains(&idle.length),
            "{turn}: {}",
            idle.length
        );
        let end = idle.at(idle.length + 0.01).stage;
        for (before, after) in morning.beings.iter().zip(&end.beings) {
            for (a, b) in before.0.iter().zip(&after.0) {
                assert!((a - b).abs() < 0.01, "{turn}: {before:?} {after:?}");
            }
        }
    }
}

/// A story is told in order, a night between one part and the next, and
/// whoever hopes for something is given it by what they hope for.
#[test]
fn what_follows_from_a_scene_waits_for_it_and_for_a_night() {
    let named = |id: &str| scenes().iter().position(|scene| scene.id == id).unwrap();
    for scene in scenes() {
        if let Some(before) = scene.after {
            named(before);
        }
        if let Some((who, thing)) = scene.wish {
            assert!(scene.things.contains(&thing), "{}", scene.id);
            assert!(scene.who.contains(&who), "{}", scene.id);
            assert!(scene.clue.is_some(), "{}", scene.id);
        }
    }
    let (first, second) = (named("benchlight"), named("benchumbrella"));
    let (bench, light) = (thing_named("bench").unwrap(), spot("light").unwrap());
    let mut harbour = Harbour::new(2);
    assert!(harbour.awaits(first) && !harbour.awaits(second));
    assert!(matches!(harbour.put(bench, light).unwrap(), Day::Scene(scene) if scene == first));
    harbour.next_day().unwrap();
    assert!(!harbour.awaits(second));
    let other = harbour.offer()[0];
    harbour.put(other, 6).unwrap();
    harbour.next_day().unwrap();
    assert!(harbour.awaits(second));
    let umbrella = thing_named("umbrella").unwrap();
    assert!(harbour.wishes().contains(&(1, vec![umbrella], second)));
}

#[test]
fn whatever_a_story_leaves_is_there_to_be_seen() {
    let all: Vec<_> = scenes().iter().filter_map(|scene| scene.leaves).collect();
    assert!(all.len() >= 12, "{all:?}");
    for mark in &all {
        assert!(marks::known(mark), "{mark} changes nothing");
    }
    // All of it together, on a morning and in the picture of the year.
    for stage in [Stage::morning(&[], &all), gathered(&[], &all)] {
        for (index, resident) in RESIDENTS.iter().enumerate() {
            let x = stage.get(Actor::resident(index)).get(Part::X);
            assert!((20.0..WIDE - 20.0).contains(&x), "{}", resident.id);
        }
    }
}

/// Whoever hopes for something takes it from wherever it was left to where
/// it is wanted, and that is what is recorded.
#[test]
fn whoever_hopes_for_a_thing_carries_it_where_they_want_it() {
    let mut carried = 0;
    for seed in 0..6 {
        let mut harbour = Harbour::new(seed);
        for turn in 0..60 {
            if harbour.over() {
                harbour.begin_season().unwrap();
            }
            let thing = harbour.offer()[turn % 3];
            let spot = (0..SPOTS.len())
                .map(|spot| (spot + turn) % SPOTS.len())
                .find(|spot| harbour.room(*spot, None))
                .unwrap();
            let expected = harbour.comes_of(thing, spot);
            let start = Stage::morning(&harbour.standing(), &[]);
            let day = harbour.put(thing, spot).unwrap();
            assert_eq!(
                day,
                expected.map_or(Day::Quiet, |(scene, _)| Day::Scene(scene))
            );
            if let Some((index, at)) = expected.filter(|(_, at)| *at != spot) {
                carried += 1;
                assert!(
                    harbour.standing().contains(&(thing, at)) || !scenes()[index].takes.is_empty()
                );
                let page = harbour.pages().pop().unwrap();
                assert_eq!((page.scene, page.spot), (index, at));
                let scene = &scenes()[index];
                let told = fetched(scene, spot, at, thing, start, &page.stood)
                    .unwrap_or_else(|error| panic!("{error}"));
                assert!(told.begins > 1.0 && told.begins < 9.0, "{}", told.begins);
                assert!(told.photo.at > told.begins && told.length < 28.0);
            }
            harbour.next_day().unwrap();
        }
    }
    assert!(carried > 12, "{carried}");
}

/// Nobody has to be told there are stories: someone who puts things down
/// anywhere comes to the end of some within a year.
#[test]
fn a_careless_year_still_reaches_the_end_of_some_stories() {
    let followed: Vec<_> = scenes().iter().filter_map(|scene| scene.after).collect();
    let last = |scene: usize| {
        let scene = &scenes()[scene];
        scene.after.is_some() && !followed.contains(&scene.id)
    };
    for seed in 0..6 {
        let mut harbour = Harbour::new(seed);
        for part in 0..SEASONS {
            if part > 0 {
                harbour.begin_season().unwrap();
            }
            season(&mut harbour, false);
        }
        assert!(harbour.year_ends());
        let ended = harbour
            .pages()
            .iter()
            .filter(|page| last(page.scene))
            .count();
        assert!(ended >= 5, "seed {seed}: {ended}");
    }
}

/// Someone who looks at the clues has seen everything before the second year
/// is out. The story ends that day, and the harbour is still there after it.
#[test]
fn the_album_is_full_within_two_years_and_that_is_the_end() {
    for seed in 0..4 {
        let mut harbour = Harbour::new(seed);
        let mut quiet = 0;
        while !harbour.over() || !harbour.ends() {
            assert!(harbour.season() <= 2 * SEASONS, "seed {seed}");
            if harbour.over() {
                harbour.begin_season().unwrap();
            }
            let standing = harbour.standing();
            let choices: Vec<_> = harbour
                .offer()
                .into_iter()
                .chain(standing.iter().map(|(thing, _)| *thing))
                .flat_map(|thing| (0..SPOTS.len()).map(move |spot| (thing, spot)))
                .filter(|(thing, spot)| {
                    harbour.room(*spot, Some(*thing)) && !standing.contains(&(*thing, *spot))
                })
                .collect();
            let wanted = |(thing, spot): &&(usize, usize)| {
                scenes().iter().enumerate().any(|(index, scene)| {
                    let set = |(other, at): &(usize, usize)| {
                        other == thing && scene.spot.is_none_or(|only| only == *at)
                    };
                    scene.things.contains(thing)
                        && scene.spot.is_none_or(|only| only == *spot)
                        && harbour.awaits(index)
                        && !standing.iter().any(set)
                })
            };
            let (thing, spot) = choices
                .iter()
                .find(|(thing, spot)| harbour.comes_of(*thing, *spot).is_some())
                .or_else(|| choices.iter().find(wanted))
                .copied()
                .unwrap_or(choices[0]);
            quiet += usize::from(harbour.put(thing, spot).unwrap() == Day::Quiet);
            assert_eq!(harbour.ends(), harbour.full());
            harbour.next_day().unwrap();
        }
        assert_eq!(harbour.pages().len(), leaves());
        assert!(harbour.season() > SEASONS && quiet < 45, "{quiet}");
        harbour.begin_season().unwrap();
        assert!(harbour.full() && !harbour.ends());
        assert_eq!((harbour.day(), harbour.offer().len()), (1, 3));
        season(&mut harbour, false);
        assert!(harbour.over() && !harbour.ends(), "a season like any other");
    }
}

/// Two endings of a story ask the same of whoever tells it but the place,
/// and leave something else behind.
#[test]
fn a_story_with_two_endings_ends_one_way() {
    let mut forks = 0;
    for (index, scene) in scenes().iter().enumerate() {
        let Some(other) = scene.or.and(scene.other) else {
            continue;
        };
        forks += 1;
        let first = &scenes()[other];
        assert!(index >= leaves(), "{} moves what a save knows", scene.id);
        assert_eq!(first.other, Some(index), "{}", scene.id);
        assert_eq!((&scene.things, scene.after), (&first.things, first.after));
        assert_eq!((scene.wish, &scene.takes), (first.wish, &first.takes));
        assert!(scene.spot.is_some() && scene.spot != first.spot);
        assert!(scene.leaves.is_some() && first.leaves.is_some());
        assert_ne!(scene.leaves, first.leaves, "{}", scene.id);
        // What comes next must not depend on how it ended.
        let followed = |id| scenes().iter().any(|scene| scene.after == Some(id));
        assert!(!followed(scene.id) && !followed(first.id), "{}", scene.id);
    }
    assert_eq!((forks, leaves()), (8, scenes().len() - 8));

    let mut endings = BTreeSet::new();
    for seed in 0..4 {
        let mut harbour = Harbour::new(seed);
        for part in 0..2 * SEASONS {
            if part > 0 {
                harbour.begin_season().unwrap();
            }
            season(&mut harbour, true);
        }
        for page in harbour.pages() {
            let scene = &scenes()[page.scene];
            assert!(scene.other.is_none_or(|other| !harbour.seen(other)));
        }
        endings.insert(harbour.marks());
    }
    assert!(endings.len() > 1, "every harbour ends the same");
}

/// A thing left between the two places goes to the nearer one.
#[test]
fn whoever_carries_it_goes_to_the_nearer_ending() {
    let door = thing_named("door").unwrap();
    let mut both = BTreeSet::new();
    for seed in 0..12 {
        let mut harbour = Harbour::new(seed);
        for _ in 0..8 * DAYS {
            if harbour.over() {
                harbour.begin_season().unwrap();
            }
            let doors = [("bakery", "beach"), ("roof", "tree")];
            for (left, taken) in doors {
                let Some((scene, at)) = harbour.wanted_at(door, spot(left).unwrap()) else {
                    continue;
                };
                if scenes()[scene].other.is_some() && harbour.room(spot(taken).unwrap(), None) {
                    assert_eq!(at, spot(taken).unwrap(), "from {left}");
                    both.insert(taken);
                }
            }
            let offer = harbour.offer();
            let choices = offer
                .iter()
                .flat_map(|thing| (0..SPOTS.len()).map(move |spot| (*thing, spot)))
                .filter(|(thing, spot)| harbour.room(*spot, Some(*thing)))
                .collect::<Vec<_>>();
            let comes = |(thing, spot): &&(usize, usize)| {
                *thing != door && harbour.comes_of(*thing, *spot).is_some()
            };
            let (thing, at) = *choices.iter().find(comes).unwrap_or(&choices[0]);
            harbour.put(thing, at).unwrap();
            harbour.next_day().unwrap();
        }
    }
    assert_eq!(both.len(), 2, "{both:?}");
}

/// What is on someone's mind can be had, and put where it comes true.
#[test]
fn nobody_hopes_for_what_cannot_come_true() {
    let mut last = 0;
    for seed in 0..10 {
        let mut harbour = Harbour::new(seed);
        for turn in 0..4 * DAYS as usize {
            if harbour.over() {
                harbour.begin_season().unwrap();
            }
            for (_, things, index) in harbour.wishes() {
                let scene = &scenes()[index];
                assert!(things.iter().all(|thing| scene.things.contains(thing)));
                let [thing] = things[..] else { continue };
                let stands = |other: &usize| harbour.standing().iter().any(|(it, _)| it == other);
                if stands(&thing) {
                    continue;
                }
                // The place it is wanted at, or the wisher takes it there.
                let comes = (0..SPOTS.len())
                    .filter(|spot| harbour.room(*spot, Some(thing)))
                    .any(|spot| {
                        harbour.comes_of(thing, spot).is_some_and(|(scene, _)| {
                            scene == index || scenes()[scene].particular() > 9
                        })
                    });
                assert!(comes, "seed {seed}: {}", scene.id);
                last += 1;
            }
            let offer = harbour.offer();
            let choices = offer
                .iter()
                .flat_map(|thing| (0..SPOTS.len()).map(move |spot| (*thing, spot)))
                .filter(|(thing, spot)| harbour.room(*spot, Some(*thing)))
                .collect::<Vec<_>>();
            let (thing, at) = choices[turn * 7 % choices.len()];
            harbour.put(thing, at).unwrap();
            harbour.next_day().unwrap();
        }
    }
    assert!(last > 500, "{last}");
}

/// What a friend sent is one of today's three, or of tomorrow's if today's
/// is down; and it comes once.
#[test]
fn what_a_friend_sent_comes_with_the_tide() {
    let mut harbour = Harbour::new(4);
    let away = |harbour: &Harbour| {
        (0..THINGS.len())
            .find(|thing| {
                !harbour.offer().contains(thing)
                    && !harbour.standing().iter().any(|it| it.0 == *thing)
            })
            .unwrap()
    };
    let sent = away(&harbour);
    harbour.wash_up(sent).unwrap();
    assert!(harbour.offer().contains(&sent) && harbour.offer().len() == 3);
    let kept = harbour.offer()[0];
    harbour.put(kept, 2).unwrap();
    let next = away(&harbour);
    assert_eq!(harbour.bottle(), Some(sent));
    harbour.next_day().unwrap();
    assert_eq!(harbour.bottle(), None);
    let thing = harbour.offer()[0];
    harbour.put(thing, 3).unwrap();
    harbour.wash_up(next).unwrap();
    assert_eq!(harbour.bottle(), None, "today is over");
    harbour.next_day().unwrap();
    if !harbour.standing().iter().any(|(thing, _)| *thing == next) {
        assert!(harbour.offer().contains(&next));
        assert_eq!(harbour.bottle(), Some(next));
    }
    assert!(harbour.wash_up(THINGS.len()).is_err());
    assert_eq!(
        harbour.world().replay().unwrap().state(),
        harbour.world().state()
    );
}

/// Whoever puts anything anywhere mostly sees something new, all year.
#[test]
fn a_careless_year_is_seldom_quiet() {
    let mut quiet = 0;
    let seeds = 12;
    for seed in 0..seeds {
        let mut harbour = Harbour::new(seed);
        for turn in 0..(SEASONS * DAYS) as usize {
            if harbour.over() {
                harbour.begin_season().unwrap();
            }
            let choices: Vec<_> = harbour
                .offer()
                .into_iter()
                .flat_map(|thing| (0..SPOTS.len()).map(move |spot| (thing, spot)))
                .filter(|(thing, spot)| harbour.room(*spot, Some(*thing)))
                .collect();
            let (thing, spot) = choices[(turn * 7 + seed as usize) % choices.len()];
            quiet += usize::from(harbour.put(thing, spot).unwrap() == Day::Quiet);
            harbour.next_day().unwrap();
        }
    }
    let days = seeds as usize * (SEASONS * DAYS) as usize;
    assert!(quiet * 100 < days * 18, "{quiet} of {days}");
}
