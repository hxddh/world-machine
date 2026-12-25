//! Thirty sittings without a repeat (1.0 P4): a new harbour played as a
//! player plays it, its first sitting and twenty-nine more, one a day, as
//! the host's sitting ledger gives them. Every morning card brings
//! something new: no letter, nothing looked after and no find is ever told
//! twice; what is looked after moves round the harbour; letters come now and
//! then, each about something that happened, and no two begin alike.

use std::collections::{BTreeMap, BTreeSet};
use tiny_society::TinySocietyBranch;
use world_observer::{SittingLedger, FIRST_SITTING_DAYS};
use world_projection::{CommandRole, Morning, SelectionId, SITTING_BEGINS_COMMAND};

/// The sittings played: the first, and twenty-nine more.
const SITTINGS: i64 = 30;

/// What a player does with a day: answers what they are asked, every
/// third day makes something with their own hands, then lets the day
/// pass by its own card.
fn play_day(branch: &mut TinySocietyBranch, day: u64) {
    let snapshot = branch.projection_snapshot();
    if let Some(answer) = snapshot.commands.iter().find(|command| {
        command.question.is_some()
            && command.unavailable.is_none()
            && command.role != Some(CommandRole::PassesTime)
    }) {
        let _ = branch.invoke_projection_command(&answer.id.clone());
    }
    if day.is_multiple_of(3) {
        let snapshot = branch.projection_snapshot();
        let deeds = snapshot
            .commands
            .iter()
            .filter(|command| {
                command.unavailable.is_none()
                    && command.role != Some(CommandRole::PassesTime)
                    && command
                        .hand
                        .as_ref()
                        .is_some_and(|hand| hand.verb != "Undo" && hand.verb != "Suggest")
            })
            .collect::<Vec<_>>();
        if !deeds.is_empty() {
            let deed = deeds[(day as usize / 3) % deeds.len()].id.clone();
            let _ = branch.invoke_projection_command(&deed);
        }
    }
    let pass = branch
        .projection_snapshot()
        .commands
        .into_iter()
        .find(|command| command.role == Some(CommandRole::PassesTime))
        .expect("the day's card");
    branch.invoke_projection_command(&pass.id).unwrap();
}

/// Every morning card of the sittings, in order, with how many finds the
/// book held after each; and the World as they left it.
fn sittings() -> (Vec<(Morning, usize)>, TinySocietyBranch) {
    let mut ledger = SittingLedger::default();
    let mut branch = TinySocietyBranch::new_world().unwrap();
    let mut mornings = Vec::new();
    let mut day = 0;
    let read = |branch: &TinySocietyBranch, mornings: &mut Vec<(Morning, usize)>| {
        let snapshot = branch.projection_snapshot();
        let finds = snapshot
            .book
            .iter()
            .filter(|entry| entry.shelf == ritual::FINDS_SHELF && entry.found)
            .count();
        mornings.push((snapshot.morning.expect("this day's morning"), finds));
    };
    for today in 900..900 + SITTINGS {
        let sitting = ledger.sit(today);
        assert!(sitting.new);
        let came = branch
            .invoke_projection_command(SITTING_BEGINS_COMMAND)
            .is_ok();
        assert_eq!(came, today > 900, "a morning every sitting but the first");
        if came {
            read(&branch, &mut mornings);
        }
        for left in (0..sitting.left).rev() {
            day += 1;
            play_day(&mut branch, day);
            ledger.spend_day(today);
            // The first sitting's later days open on their mornings as
            // they come.
            if today == 900 && left > 0 {
                read(&branch, &mut mornings);
            }
        }
    }
    (mornings, branch)
}

fn first_sentence(note: &str) -> &str {
    note.split_inclusive(['.', '!', '?'])
        .next()
        .unwrap_or(note)
        .trim()
}

fn last_sentence(note: &str) -> &str {
    note.trim_end_matches(['.', '!', '?'])
        .rsplit(['.', '!', '?'])
        .next()
        .unwrap_or(note)
        .trim()
}

#[test]
fn thirty_sittings_bring_something_new_every_morning_and_never_a_line_twice() {
    let (mornings, branch) = sittings();
    let world = branch.world();
    assert_eq!(
        mornings.len() as i64,
        i64::from(FIRST_SITTING_DAYS) - 1 + SITTINGS - 1,
        "a morning each later day of the first sitting, and each later sitting"
    );

    // Something new every sitting: a find the book never had, and
    // something looked after.
    for (n, (morning, finds)) in mornings.iter().enumerate() {
        assert!(morning.find.is_some(), "morning {n} found nothing");
        assert!(morning.tended.is_some(), "morning {n} looked after nothing");
        assert_eq!(*finds, n + 1, "morning {n}: the book grows by one");
    }

    // No line of any morning card, verbatim, twice.
    let lines = mornings
        .iter()
        .flat_map(|(morning, _)| {
            morning
                .letter
                .iter()
                .map(|letter| letter.note.clone())
                .chain(morning.tended.iter().map(|tended| tended.line.clone()))
                .chain(morning.find.iter().map(|find| find.line.clone()))
        })
        .collect::<Vec<_>>();
    let mut seen = BTreeSet::new();
    let twice = lines
        .iter()
        .filter(|line| !seen.insert(line.as_str()))
        .collect::<Vec<_>>();
    assert!(twice.is_empty(), "told twice: {twice:#?}");

    // What is looked after moves round the harbour: never the same thing
    // two mornings running, nor anything more than one morning in four;
    // the player's things and the harbour's places both have their turn.
    let tended = mornings
        .iter()
        .filter_map(|(morning, _)| morning.tended.as_ref()?.about)
        .collect::<Vec<_>>();
    assert_eq!(tended.len(), mornings.len());
    for two in tended.windows(2) {
        assert_ne!(two[0], two[1], "the same thing two mornings running");
    }
    let mut times = BTreeMap::<SelectionId, usize>::new();
    for about in &tended {
        *times.entry(*about).or_default() += 1;
    }
    let most = times.values().max().copied().unwrap_or(0);
    assert!(
        most * 4 <= tended.len(),
        "one thing {most} times: {times:?}"
    );
    assert!(
        times.len() >= 10,
        "only {} things looked after",
        times.len()
    );
    let theirs = mornings
        .iter()
        .filter(|(morning, _)| {
            morning
                .tended
                .as_ref()
                .is_some_and(|tended| tended.line.contains(" your "))
        })
        .count();
    assert!(
        theirs * 4 >= mornings.len() && theirs * 4 <= mornings.len() * 3,
        "{theirs} of {} about the player's things",
        mornings.len()
    );

    // The finds turn up all round the harbour.
    let places = mornings
        .iter()
        .filter_map(|(morning, _)| morning.find.as_ref()?.about)
        .collect::<BTreeSet<_>>();
    assert!(places.len() >= 4, "finds only at {places:?}");

    // Letters come now and then, with the morning or in the day, each
    // naming what it is about as its cause, and no two begin or end alike.
    // Ten ticks a day, and up to three days a sitting.
    let days = (world.world_time() / 10) as usize;
    let letters = world
        .events_of_kind(&["letter_written"])
        .into_iter()
        .collect::<Vec<_>>();
    assert!(
        letters.len() >= 2 && letters.len() * 8 <= days + 8,
        "{} letters in {days} days",
        letters.len()
    );
    for letter in &letters {
        let causes = &letter.caused_by;
        assert!(
            !causes.is_empty() && causes.iter().all(|cause| world.event(*cause).is_some()),
            "a letter about nothing: {letter:?}"
        );
    }
    let alike = |sentence: fn(&str) -> &str| {
        letters
            .iter()
            .map(|letter| match letter.payload.get("said") {
                Some(world_core::Value::Text(said)) => sentence(said),
                _ => "",
            })
            .collect::<BTreeSet<_>>()
            .len()
    };
    assert_eq!(alike(first_sentence), letters.len(), "{letters:#?}");
    assert_eq!(alike(last_sentence), letters.len(), "{letters:#?}");
    println!(
        "{} mornings: {} letters; {} things looked after, \
         {theirs} mornings the player's; {} distinct lines",
        mornings.len(),
        letters.len(),
        times.len(),
        seen.len()
    );
}
