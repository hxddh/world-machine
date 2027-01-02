use crate::cast::{spot, thing_named, Actor, RESIDENTS, SPOTS, THINGS, WIDE};
use crate::chain::{chain, room, trail, Deed};
use crate::marks;
use crate::play::{gathered, pastime, perform, Part, Stage, Timeline};
use crate::rules::{season, Harbour, Invite, DAYS};
use crate::script::{scenes, small_talk, talk};
use std::collections::BTreeSet;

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
        assert!(!scene.clue.en.is_empty(), "{} has no clue", scene.id);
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

/// Somebody who puts things anywhere, or looks for what is still to be seen.
fn live(harbour: &mut Harbour, days: usize, careful: bool) {
    for _ in 0..days {
        let turn = harbour.day() as usize;
        let offer = harbour.offer();
        let all = |thing: usize| (0..SPOTS.len()).map(move |spot| (thing, spot));
        let new = |(thing, spot): &(usize, usize)| {
            let scene = harbour.would(*thing, *spot).scene;
            scene.is_some_and(|(scene, ..)| scenes()[scene].choosy())
        };
        let found = if careful {
            offer.iter().flat_map(|thing| all(*thing)).find(new)
        } else {
            None
        };
        let any = (offer[turn % 3], turn * 5 % SPOTS.len());
        let (thing, spot) = found.unwrap_or(any);
        harbour.put(thing, spot).unwrap();
        harbour.next_day().unwrap();
    }
}

/// A chain is what the game is: most days something sets off something
/// else, few days nothing happens at all, and nothing goes on for ever.
#[test]
fn a_thing_put_down_anywhere_sets_off_a_few_more() {
    let (mut days, mut links, mut quiet, mut long) = (0, 0, 0, 0);
    let mut told = BTreeSet::new();
    for seed in 0..8 {
        let mut harbour = Harbour::new(seed);
        for turn in 0..60 {
            let (thing, spot) = (harbour.offer()[turn % 3], (turn * 5 + seed as usize) % 7);
            let made = harbour.put(thing, spot).unwrap();
            for spot in 0..SPOTS.len() {
                let here = made.board.iter().filter(|(_, at)| *at == spot);
                assert!(here.count() <= room(spot));
            }
            let many = made.links.len() - 1;
            assert_eq!(harbour.standing(), made.board);
            days += 1;
            links += many;
            quiet += usize::from(many == 0 && made.scene.is_none());
            long += usize::from(many > 12);
            told.insert(format!("{:?}", trail(&made.links)));
            harbour.next_day().unwrap();
        }
    }
    assert!((2 * days..5 * days).contains(&links), "{links} in {days}");
    assert!(quiet * 20 < days, "{quiet} quiet of {days}");
    assert!(long * 20 < days, "{long} long of {days}");
    assert!(told.len() * 2 > days, "{} kinds of {days}", told.len());
}

/// Where a thing goes makes a difference, and so does what stands there.
#[test]
fn what_comes_of_it_depends_on_where_and_on_what_is_there() {
    let (mut other, mut empty, mut all) = (0, 0, 0);
    for seed in 0..40 {
        let harbour = Harbour::new(seed);
        for thing in harbour.offer() {
            let ways: BTreeSet<_> = (0..SPOTS.len())
                .map(|spot| format!("{:?}", trail(&harbour.would(thing, spot).links)))
                .collect();
            other += usize::from(ways.len() > 2);
            all += 1;
            let alone = chain(&[], thing, 3, &[]);
            let here = chain(&harbour.standing(), thing, 3, &[]);
            empty += usize::from(trail(&alone.links) != trail(&here.links));
        }
    }
    assert!(
        other * 4 > all * 3 && empty * 4 > all,
        "{other} {empty} {all}"
    );
}

#[test]
fn everything_a_thing_can_do_happens_and_everyone_has_a_part() {
    let mut deeds = BTreeSet::new();
    let mut who = BTreeSet::new();
    for seed in 0..12 {
        let mut harbour = Harbour::new(seed);
        for turn in 0..80 {
            let made = harbour
                .put(harbour.offer()[turn % 3], turn * 3 % 7)
                .unwrap();
            deeds.extend(made.links.iter().map(|link| link.deed.id()));
            who.extend(trail(&made.links));
            harbour.next_day().unwrap();
        }
    }
    let all: BTreeSet<_> = Deed::ALL.iter().map(|(_, id)| *id).collect();
    assert_eq!(deeds, all);
    assert!(who.contains(&Actor::GULL));
    for (index, resident) in RESIDENTS.iter().enumerate() {
        assert!(who.contains(&Actor::resident(index)), "{}", resident.id);
    }
    for (index, thing) in THINGS.iter().enumerate() {
        assert!(who.contains(&Actor::thing(index)), "{}", thing.id);
    }
}

#[test]
fn whoever_has_a_part_has_more_than_one_thing_to_say() {
    let said = include_str!("play/chain.rs");
    let words = include_str!("../scenes/chain.txt");
    let mut lines = 0;
    for of in words.lines().filter_map(|line| line.strip_prefix("@ ")) {
        assert!(talk(of).len() >= 3, "{of}");
        lines += talk(of).len();
        let does = of.split_once(' ').map_or(of, |(_, does)| does);
        assert!(said.contains(does), "nobody ever says {of}");
    }
    assert!(lines > 130, "{lines}");
}

/// A scene that can be brought about by hand is: what it needs is not
/// carried off first.
#[test]
fn a_thing_put_where_its_scene_is_stays_for_it() {
    for (index, scene) in scenes().iter().enumerate() {
        let (last, before) = scene.things.split_last().unwrap();
        let set = |at: usize| before.iter().map(|thing| (*thing, at)).collect::<Vec<_>>();
        // Where it does not matter where, there are places it is let be.
        let all = 0..SPOTS.len();
        let at = scene.spot.or(all.rev().find(|at| {
            let made = chain(&set(*at), *last, *at, &[index]);
            made.scene.is_some()
        }));
        let at = at.unwrap_or_else(|| panic!("{} never happens", scene.id));
        let board = set(at);
        let made = chain(&board, *last, at, &[index]);
        assert_eq!(made.scene.map(|it| it.0), Some(index), "{}", scene.id);
        for taken in &scene.takes {
            assert!(made.board.iter().all(|(thing, _)| thing != taken));
        }
        // And knowing only that it came to this, it comes to it again.
        let all: Vec<_> = (0..scenes().len()).collect();
        if let Some((found, ..)) = chain(&board, *last, at, &all).scene {
            let whole = chain(&board, *last, at, &all);
            assert_eq!(whole, chain(&board, *last, at, &[found]), "{}", scene.id);
        }
    }
}

#[test]
fn what_happened_is_recorded_with_why_and_plays_back_without_deciding_again() {
    let mut harbour = Harbour::new(11);
    let mut links = 0;
    for turn in 0..60 {
        live(&mut harbour, 1, true);
        harbour.put(harbour.offer()[turn % 3], turn % 7).unwrap();
        let world = harbour.world();
        assert_eq!(world.replay().unwrap().state(), world.state());
        for event in world.events() {
            match event.kind.as_str() {
                "tide_came" | "put_down" => assert!(event.caused_by.is_empty()),
                _ => {
                    links += 1;
                    let [cause] = event.caused_by[..] else {
                        panic!("{event:?}");
                    };
                    assert!(cause < event.id);
                    assert_ne!(world.event(cause).unwrap().kind, "tide_came");
                }
            }
        }
        harbour.next_day().unwrap();
    }
    assert!(links > 150, "{links}");
    assert!(harbour.is_whole() && harbour.pages().len() > 30);
    for page in harbour.pages() {
        let scene = &scenes()[page.scene];
        assert_eq!(harbour.page(page.scene).as_ref(), Some(&page));
        assert!(harbour.began(page.scene).is_some(), "{}", scene.id);
        // The page alone says enough to play the scene again.
        let marks: Vec<&str> = page.marks.iter().map(String::as_str).collect();
        let start = Stage::morning(&page.stood, &marks);
        perform(scene, page.spot, page.thing, start, &page.stood).unwrap();
    }
}

/// The record is of one try at one day, however many there have been; the
/// album stays, in the order it was seen.
#[test]
fn a_harbour_remembers_its_album_and_forgets_its_days() {
    let mut harbour = Harbour::new(6);
    let mut seen = Vec::new();
    for turn in 0..90 {
        for spot in 0..3 {
            let (thing, spot) = (harbour.offer()[turn % 3], (turn + spot) % 7);
            let made = harbour.put(thing, spot).unwrap();
            if let Some((scene, ..)) = made.scene {
                seen.push((scene, harbour.day()));
                assert_eq!(harbour.began(scene), Some(thing));
            }
            assert!(harbour.world().events().len() <= made.links.len() + 2);
            harbour.take_back().unwrap();
            assert_eq!(harbour.world().events().len(), 1);
            assert!(harbour.invite().is_none());
        }
        live(&mut harbour, 1, false);
        let new = harbour.pages().into_iter().skip(seen.len());
        seen.extend(new.map(|page| (page.scene, page.day)));
        assert_eq!(harbour.world().events().len(), 1);
    }
    let pages = harbour.pages().into_iter();
    assert_eq!(pages.map(|it| (it.scene, it.day)).collect::<Vec<_>>(), seen);
}

fn reopened(harbour: &Harbour) -> Harbour {
    let kept = world_persistence::write(harbour.world());
    let harbour = Harbour::from_world(world_persistence::read(&kept).unwrap());
    assert!(harbour.is_whole());
    harbour
}

/// Closed and opened again at any moment, it goes on just the same.
#[test]
fn a_harbour_that_was_kept_goes_on_as_if_it_never_was() {
    let (mut one, mut other) = (Harbour::new(8), Harbour::new(8));
    for turn in 0..80 {
        for at in [turn % 7, (turn + 2) % 7] {
            let thing = one.offer()[turn % 3];
            assert_eq!(one.put(thing, at).unwrap(), other.put(thing, at).unwrap());
            other = reopened(&other);
            assert_eq!(one.invite(), other.invite());
            if at == turn % 7 {
                one.take_back().unwrap();
                other.take_back().unwrap();
                other = reopened(&other);
            }
        }
        one.next_day().unwrap();
        other.next_day().unwrap();
        assert_eq!(one.world(), other.world());
        assert_eq!(one.pages(), other.pages());
    }
}

#[test]
fn a_save_is_as_large_as_its_album_not_as_its_years() {
    let size = |harbour: &Harbour| world_persistence::write(harbour.world()).len();
    let mut harbour = Harbour::new(3);
    let mut full = 0;
    while harbour.day() <= 1000 {
        for spot in 0..3 {
            harbour.put(harbour.offer()[spot], spot).unwrap();
            harbour.take_back().unwrap();
        }
        let looks = !harbour.full();
        live(&mut harbour, 1, looks);
        assert!(size(&harbour) < 200_000, "{}", size(&harbour));
        if harbour.full() && full == 0 {
            full = size(&harbour);
        }
    }
    assert!(full > 0 && size(&harbour) < full + 2_000, "{full}");
}

/// A harbour from another version is known for one, whatever it lacks.
#[test]
fn a_harbour_of_another_kind_is_not_whole() {
    let mut harbour = Harbour::new(3);
    live(&mut harbour, 20, true);
    let kept = world_persistence::write(harbour.world());
    let whole = |kept: &str| {
        let world = world_persistence::read(kept).ok();
        world.is_some_and(|world| Harbour::from_world(world).is_whole())
    };
    assert!(whole(&kept));
    for (one, other) in [
        ("\"version\":2", "\"version\":1"),
        ("\"began\"", "\"begun\""),
        ("\"stood\":[", "\"stood\":[99,99,"),
        ("\"drum\"", "\"trumpet\""),
        ("\"offer\",\"to\":[", "\"offer\",\"to\":[99,"),
        ("\"kind\":\"harbour\"", "\"kind\":\"harbour\",\"id\":7"),
    ] {
        let spoiled = kept.replace(one, other);
        assert!(spoiled != kept && !whole(&spoiled), "{other}");
    }
    assert!(!Harbour::from_world(world_core::World::new(Default::default())).is_whole());
}

#[test]
fn the_rules_refuse_what_the_window_should_not_ask() {
    let mut harbour = Harbour::new(5);
    let offer = harbour.offer();
    let other = (0..THINGS.len()).find(|thing| !offer.contains(thing));
    assert!(harbour.put(other.unwrap(), 0).is_err(), "it did not come");
    assert!(harbour.next_day().is_err(), "today is not done");
    assert!(harbour.take_back().is_err(), "nothing is down");
    assert!(harbour.invite().is_none());
    harbour.put(offer[0], 2).unwrap();
    assert!(harbour.put(offer[1], 3).is_err(), "one thing a day");
}

/// The same morning as often as one likes: what was seen stays seen, and
/// everything else is as it was.
#[test]
fn a_day_can_be_had_again() {
    let mut harbour = Harbour::new(9);
    live(&mut harbour, 12, false);
    let (morning, offer) = (harbour.standing(), harbour.offer());
    assert_eq!(harbour.morning(), morning);
    for thing in offer.clone() {
        for spot in 0..SPOTS.len() {
            let pages = harbour.pages().len();
            let made = harbour.put(thing, spot).unwrap();
            harbour.take_back().unwrap();
            assert_eq!(
                (harbour.standing(), harbour.offer()),
                (morning.clone(), offer.clone())
            );
            assert_eq!(
                harbour.pages().len(),
                pages + usize::from(made.scene.is_some())
            );
            assert!(!harbour.done() && harbour.day() == 13);
        }
    }
    harbour.put(offer[0], 1).unwrap();
    harbour.next_day().unwrap();
    assert_eq!(
        harbour.world().replay().unwrap().state(),
        harbour.world().state()
    );
}

/// A friend who is sent a morning sees what happened in it, link by link,
/// and can put something down in the same one.
#[test]
fn a_morning_can_be_sent_to_a_friend() {
    let mut harbour = Harbour::new(4);
    for turn in 0..40 {
        let made = harbour.put(harbour.offer()[turn % 3], turn % 7).unwrap();
        let sent = harbour.invite().unwrap();
        assert_eq!(sent.scene, made.scene.map(|it| it.0));
        let name = sent.name();
        assert!(name.len() < 60, "{name}");
        assert_eq!(Invite::read(&name), Some(sent.clone()), "{name}");
        let mut there = Harbour::visit(&sent);
        assert_eq!(
            (there.standing(), there.offer()),
            (sent.board.clone(), sent.offer.clone())
        );
        assert_eq!(there.put(sent.thing, sent.spot).unwrap(), made, "{name}");
        there.take_back().unwrap();
        let other = sent.offer[(turn + 1) % 3];
        there.put(other, 3).unwrap();
        assert_eq!(there.invite().unwrap().board, sent.board);
        harbour.next_day().unwrap();
    }
    let not = [
        "",
        "1",
        "1....",
        "1.a1.bcd.b2",
        "0.a1.bcd.b2.",
        "1.a1.bcd.a2.",
        "1.a9.bcd.b2.",
        "1.a1a2.bcd.b2.",
        "1.a1.bbd.b2.",
        "1.a1.bcd.b2.nothing",
        "1.a1e1f1g1.bcd.b2.",
        "x.a1.bcd.b2.",
        "1.a.bcd.b2.",
        "1.\u{e9}1.bcd.b2.",
    ];
    for name in not {
        assert_eq!(Invite::read(name), None, "{name}");
    }
}

/// A story is told in order, a night between one part and the next.
#[test]
fn what_follows_from_a_scene_waits_for_it_and_for_a_night() {
    let named = |id: &str| scenes().iter().position(|scene| scene.id == id).unwrap();
    for before in scenes().iter().filter_map(|scene| scene.after) {
        named(before);
    }
    let (first, second) = (named("benchlight"), named("benchumbrella"));
    let (bench, light) = (thing_named("bench").unwrap(), spot("light").unwrap());
    let mut harbour = (0..)
        .map(Harbour::new)
        .find(|harbour| harbour.offer().contains(&bench))
        .unwrap();
    assert!(harbour.open().contains(&first) && !harbour.open().contains(&second));
    harbour.put(bench, light).unwrap();
    assert!(harbour.seen(first));
    assert!(!harbour.open().contains(&second));
    harbour.next_day().unwrap();
    assert!(harbour.open().contains(&second) && !harbour.open().contains(&first));
}

/// There is much to see at first, and more all year; whoever looks at the
/// clues has seen everything before the second year is out.
#[test]
fn the_album_fills_and_that_is_an_end_but_not_the_last_day() {
    for seed in 0..2 {
        let mut careless = Harbour::new(seed);
        live(&mut careless, 28, false);
        assert!(careless.pages().len() >= 20, "{}", careless.pages().len());
        let mut harbour = Harbour::new(seed);
        while !harbour.full() {
            let left: Vec<_> = (0..scenes().len())
                .filter(|it| !harbour.seen(*it))
                .collect();
            let left = left.iter().map(|it| scenes()[*it].id);
            assert!(harbour.day() < 500, "{:?}", left.collect::<Vec<_>>());
            assert!(!harbour.ends());
            live(&mut harbour, 1, true);
        }
        assert!(harbour.day() > 100 && harbour.pages().len() == scenes().len());
        live(&mut harbour, 3, false);
        assert!(harbour.full() && !harbour.ends() && harbour.offer().len() == 3);
    }
}

#[test]
fn the_tide_brings_different_things_and_the_seasons_turn() {
    let mut harbour = Harbour::new(3);
    let mut met = BTreeSet::new();
    for day in 1..=60 {
        assert_eq!(
            (harbour.day(), season(harbour.day())),
            (day, (day - 1) / DAYS + 1)
        );
        let offer = harbour.offer();
        assert_eq!(offer.iter().collect::<BTreeSet<_>>().len(), 3);
        met.extend(offer);
        live(&mut harbour, 1, false);
    }
    assert!(met.len() >= 33, "{}", met.len());
}

#[test]
fn full_board_invite_is_refused_and_full_board_chain_terminates() {
    assert_eq!(
        Invite::read("10.00102131415262728393a3b4c4d4e5f5g5h6i6j6.klm.k1."),
        None
    );
    let mut full = Vec::new();
    let mut thing = 0;
    for spot in 0..SPOTS.len() {
        for _ in 0..room(spot) {
            full.push((thing, spot));
            thing += 1;
        }
    }
    let made = chain(&full, thing, 1, &[]);
    assert!(!made.links.is_empty());
}

#[test]
fn last_night_plays_its_opening_music_and_pastime_visits_marks() {
    let timeline = crate::play::last_night(&[], &[]);
    let heard: Vec<_> = timeline.heard(0.0, 0.05).collect();
    assert!(heard.contains(&crate::play::Sound::Music(true)));
    assert!(!timeline
        .heard(0.05, 0.1)
        .any(|s| s == crate::play::Sound::Music(true)));

    let all_marks: Vec<_> = scenes().iter().filter_map(|scene| scene.leaves).collect();
    let morning = Stage::morning(&[(0, 3)], &all_marks);
    for season in 1..=4_u8 {
        for turn in 0..18_u64 {
            let idle =
                crate::play::pastime_in(morning.clone(), turn, &[(0, 3)], &all_marks, season);
            assert!((2.0..16.0).contains(&idle.length), "{season}/{turn}");
            let end = idle.at(idle.length + 0.01).stage;
            for (before, after) in morning.beings.iter().zip(&end.beings) {
                for (a, b) in before.0.iter().zip(&after.0) {
                    assert!(
                        (a - b).abs() < 0.01,
                        "{season}/{turn}: {before:?} {after:?}"
                    );
                }
            }
        }
    }
}
