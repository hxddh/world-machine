//! Letters and chapters read as if a person wrote them: no letter quotes
//! the words on a card, none is news of who is friends with whom read off
//! a list, and no one way of putting a thing, its names blanked, carries
//! more than a few of them. Two seasons of a player who answers run every
//! time; 400 days of one who answers, one who turns everything down and
//! one who is never there run nightly:
//! `cargo test --release -p tiny-society --test written_by_hand -- --ignored`.

use std::collections::{BTreeMap, BTreeSet};
use tiny_society::TinySocietyBranch;
use world_core::Value;
use world_projection::CommandRole;

/// Who plays.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Player {
    /// Gives the first answer to every question, and makes something
    /// every third day.
    Answers,
    /// Gives the last, which is most often no.
    Refuses,
    Absent,
}

/// What was written over some days, and the words it must not repeat.
struct Written {
    days: u64,
    /// Each letter, and the day it was written.
    letters: Vec<(u64, String)>,
    chapters: Vec<String>,
    /// Every answer the player was offered, as its card said it.
    labels: BTreeSet<String>,
    /// Everyone's and everything's name, the longest first.
    names: Vec<String>,
}

fn play(player: Player, days: u64) -> Written {
    let mut branch = TinySocietyBranch::new_world().unwrap();
    let mut labels = BTreeSet::new();
    for day in 1..=days {
        let snapshot = branch.projection_snapshot();
        let answers = snapshot
            .commands
            .iter()
            .filter(|command| {
                command.question.is_some()
                    && command.unavailable.is_none()
                    && command.role != Some(CommandRole::PassesTime)
            })
            .collect::<Vec<_>>();
        labels.extend(answers.iter().map(|answer| answer.title.clone()));
        let first = answers.first().and_then(|answer| answer.question.as_ref());
        let answer = match player {
            Player::Answers => answers.first(),
            Player::Refuses => answers
                .iter()
                .rev()
                .find(|answer| answer.question.as_ref().map(|q| &q.id) == first.map(|q| &q.id)),
            Player::Absent => None,
        };
        if let Some(answer) = answer {
            let _ = branch.invoke_projection_command(&answer.id.clone());
        }
        if player != Player::Absent && day % 3 == 0 {
            let snapshot = branch.projection_snapshot();
            let plot = snapshot
                .canvas
                .plots
                .iter()
                .flat_map(|plot| &plot.offers)
                .find(|offer| offer.unavailable.is_none())
                .map(|offer| offer.command.clone());
            let deed = plot.or_else(|| {
                snapshot
                    .commands
                    .iter()
                    .find(|command| {
                        command.unavailable.is_none()
                            && command
                                .hand
                                .as_ref()
                                .is_some_and(|hand| hand.verb != "Undo")
                    })
                    .map(|command| command.id.clone())
            });
            if let Some(deed) = deed {
                let _ = branch.invoke_projection_command(&deed);
            }
        }
        branch
            .invoke_projection_command("tiny-society.let-day-pass")
            .unwrap();
    }
    let world = branch.world();
    let mut names = world
        .state()
        .entities()
        .filter_map(|entity| match entity.component("name") {
            Some(Value::Text(name)) => Some(name.clone()),
            _ => None,
        })
        .flat_map(|name| {
            let first = name.split(' ').next().unwrap_or(&name).to_string();
            // "Ada the traveller" is Ada, "Harbour Bakery" the bakery.
            let person = name.contains(" the ") || !name.contains(' ');
            let mut all = vec![name.to_lowercase(), name];
            all.extend(person.then_some(first));
            all
        })
        .filter(|name| name.len() > 2)
        .collect::<Vec<_>>();
    names.sort_by_key(|name| std::cmp::Reverse(name.len()));
    names.dedup();
    let written = |event: &world_core::Event| {
        let Some(Value::Text(said)) = event.payload.get("said") else {
            panic!("a letter with nothing in it");
        };
        (event.world_time / 10, said.clone())
    };
    Written {
        days,
        letters: world
            .events()
            .iter()
            .filter(|event| event.kind == "letter_written")
            .map(written)
            .collect(),
        chapters: branch
            .projection_snapshot()
            .chapters
            .into_iter()
            .map(|chapter| chapter.summary)
            .collect(),
        labels,
        names,
    }
}

fn sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut start = 0;
    for (at, _) in text.match_indices(['.', '!', '?']) {
        if text[at + 1..].starts_with(' ') || at + 1 == text.len() {
            sentences.push(text[start..=at].trim().to_string());
            start = at + 1;
        }
    }
    sentences
}

/// A sentence with whatever could be put in or taken out of it blanked:
/// names, places, things and what is quoted.
fn shape(sentence: &str, names: &[String]) -> String {
    let mut shape = String::new();
    for (index, part) in sentence.split(['“', '”']).enumerate() {
        shape.push_str(if index % 2 == 1 { "_" } else { part });
    }
    for name in names {
        shape = shape.replace(name.as_str(), "_");
    }
    shape
}

/// Whether a sentence is news of two people read off a list, or of
/// someone writing or minding, with nothing of who, where or over what.
fn bulletin(sentence: &str) -> bool {
    [
        "became firm friends",
        "became friends",
        "fell out",
        "drifted apart",
        "made it up",
        "got together",
        "parted",
        "wrote to you",
        "hasn't forgotten being let down",
    ]
    .iter()
    .any(|bulletin| {
        sentence
            .trim_end_matches(['.', '!'])
            .split(", ")
            .next()
            .is_some_and(|start| start.ends_with(bulletin))
    })
}

/// How many of `texts` each shape of sentence is in, the most first.
fn shares<'a>(texts: impl Iterator<Item = &'a String>, names: &[String]) -> Vec<(usize, String)> {
    let mut shapes = BTreeMap::<String, usize>::new();
    for text in texts {
        let in_it = sentences(text)
            .iter()
            .map(|sentence| shape(sentence, names))
            .collect::<BTreeSet<_>>();
        for shape in in_it {
            *shapes.entry(shape).or_default() += 1;
        }
    }
    let mut shapes = shapes
        .into_iter()
        .map(|(shape, times)| (times, shape))
        .collect::<Vec<_>>();
    shapes.sort_by_key(|(times, _)| std::cmp::Reverse(*times));
    shapes
}

/// Everything wrong with what was written, for one player.
fn wrong(player: Player, written: &Written) -> Vec<String> {
    let mut wrong = Vec::new();
    let letters = written.letters.len();
    let told = written
        .chapters
        .iter()
        .flat_map(|summary| sentences(summary))
        .collect::<Vec<_>>();

    // The words on a card are not what anyone writes.
    let quoting = written
        .letters
        .iter()
        .map(|(_, letter)| letter)
        .filter(|letter| {
            written.labels.iter().any(|label| {
                letter.contains(&format!("“{label}”"))
                    || (label.split(' ').count() > 1 && letter.contains(label.as_str()))
            })
        })
        .collect::<Vec<_>>();
    if let Some(first) = quoting.first() {
        wrong.push(format!(
            "{} of {letters} letters quote a card, as {first:?}",
            quoting.len()
        ));
    }

    // Letters are few, and never close on each other.
    let most = written.days as usize / 8 + 1;
    if letters > most {
        wrong.push(format!("{letters} letters, more than {most}"));
    }
    for two in written.letters.windows(2) {
        if two[1].0 < two[0].0 + 8 {
            wrong.push(format!("letters on days {} and {}", two[0].0, two[1].0));
            break;
        }
    }

    // No way of putting a thing carries more than one in twenty of them.
    let few = |of: usize| (of / 20).max(1);
    let in_letters = shares(
        written.letters.iter().map(|(_, letter)| letter),
        &written.names,
    );
    let in_chapters = shares(told.iter(), &written.names);
    for (what, of, shapes) in [
        ("letters", letters, &in_letters),
        ("chapter sentences", told.len(), &in_chapters),
    ] {
        for (times, shape) in shapes.iter().filter(|(times, _)| *times > few(of)).take(3) {
            wrong.push(format!("{times} of {of} {what} say {shape:?}"));
        }
    }

    // Who is friends with whom is not news by itself.
    let in_letters = written
        .letters
        .iter()
        .filter(|(_, letter)| sentences(letter).iter().any(|sentence| bulletin(sentence)))
        .count();
    let in_chapters = told.iter().filter(|sentence| bulletin(sentence)).count();
    if in_letters * 10 >= letters.max(1) {
        wrong.push(format!("{in_letters} of {letters} letters are bulletins"));
    }
    if in_chapters * 10 >= told.len().max(1) {
        wrong.push(format!(
            "{in_chapters} of {} chapter sentences are bulletins",
            told.len()
        ));
    }

    // A chapter is two to four sentences' worth of what mattered.
    for summary in &written.chapters {
        let lines = sentences(summary).len();
        if !(2..=6).contains(&lines) || summary.split_whitespace().count() > 110 {
            wrong.push(format!("a chapter of {lines} sentences: {summary}"));
            break;
        }
    }
    println!(
        "{player:?}, {} days: {letters} letters ({} quote a card, {in_letters} bulletins); \
         {} chapters of {} sentences ({in_chapters} bulletins)",
        written.days,
        quoting.len(),
        written.chapters.len(),
        told.len(),
    );
    wrong
}

#[test]
fn two_seasons_of_letters_and_chapters_read_as_written() {
    let written = play(Player::Answers, 60);
    assert!(written.letters.len() >= 4, "{:#?}", written.letters);
    let wrong = wrong(Player::Answers, &written);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
#[ignore]
fn four_hundred_days_of_letters_and_chapters_read_as_written() {
    let mut all = Vec::new();
    for (player, fewest) in [
        (Player::Answers, 30),
        (Player::Refuses, 30),
        (Player::Absent, 8),
    ] {
        let written = play(player, 400);
        if written.letters.len() < fewest {
            all.push(format!(
                "{player:?}: only {} letters",
                written.letters.len()
            ));
        }
        for wrong in wrong(player, &written) {
            all.push(format!("{player:?}: {wrong}"));
        }
    }
    assert!(all.is_empty(), "{all:#?}");
}
