//! How a chapter of the harbour's life is told when it closes: two to four
//! sentences on what weighed most in it. A turn in the harbour's story
//! comes before a small matter, what the player decided and what came of
//! it before the year's days; what was built and who came or left lie
//! between. Each is told in words written for it (`data/chapters.tsv`), in
//! the order it happened, and never in a way an earlier chapter told it. What
//! has no such words is left out: a chapter is not a list.
//!
//! All of it is read from the record, so the chapter is told the same way
//! whenever it is read again.

use world_core::{Event, Value, World};

/// The most of the harbour's story a chapter tells.
const MOST: usize = 3;
/// The fewest sentences a chapter is told in.
pub(crate) const FEWEST: usize = 2;

/// What kind of thing a chapter tells. Of the year's days and of what the
/// player began, one at most.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Of {
    Story,
    Festival,
    Made,
}

struct Moment {
    of: Of,
    weight: u8,
    at: usize,
    text: String,
}

fn text<'a>(event: &'a Event, key: &str) -> Option<&'a str> {
    match event.payload.get(key) {
        Some(Value::Text(text)) if !text.is_empty() => Some(text),
        _ => None,
    }
}

/// What a moment is worth telling in, and as what.
fn weigh(event: &Event, major: bool) -> (Of, u8) {
    match event.kind.as_str() {
        "festival_held" => (Of::Festival, 2),
        _ if major => (Of::Story, 5),
        "plot_finished" | "drawn_here" | "born" | "retired" | "situation_answered"
        | "situation_lapsed" => (Of::Story, 3),
        _ => (Of::Story, 4),
    }
}

/// How the chapter that `lived` is the record of is told.
pub(crate) fn told(world: &World, lived: &[&Event]) -> String {
    let state = world.state();
    let before = storylets::chapters_ended(world)
        .into_iter()
        .map(|chapter| chapter.summary)
        .collect::<Vec<_>>();
    let used = |line: &str| before.iter().any(|summary| summary.contains(line));
    // The first thing the player ever makes is part of the harbour's story.
    let made_before = lived.first().is_some_and(|first| {
        world
            .events_of_kind(&["built_by_hand"])
            .first()
            .is_some_and(|made| made.id < first.id)
    });
    let mut moments = Vec::<Moment>::new();
    for (at, event) in lived.iter().enumerate() {
        let fresh = crate::written::told(state, event)
            .into_iter()
            .find(|line| !used(line.mark) && !moments.iter().any(|m| m.text.contains(line.mark)));
        if let Some(line) = fresh {
            let (of, weight) = weigh(event, line.major);
            moments.push(Moment {
                of,
                weight,
                at,
                text: line.text,
            });
        } else if event.kind == "built_by_hand" {
            // What the player made is told plainly, when little else was.
            if let Some(told) = text(event, "told").map(|told| format!("{told}.")) {
                let first = !made_before && !moments.iter().any(|m| m.of == Of::Made);
                moments.push(Moment {
                    of: Of::Made,
                    weight: if first { 5 } else { 1 },
                    at,
                    text: told,
                });
            }
        }
    }
    // The weightiest, and of those the latest.
    moments.sort_by_key(|moment| std::cmp::Reverse((moment.weight, moment.at)));
    let mut chosen = Vec::<Moment>::new();
    for moment in moments {
        let room = match moment.of {
            Of::Story => chosen.len() < MOST,
            Of::Festival => chosen.len() <= MOST && !chosen.iter().any(|m| m.of == moment.of),
            Of::Made => {
                (moment.weight > 1 || chosen.len() < FEWEST)
                    && !chosen.iter().any(|m| m.of == moment.of)
            }
        };
        if room {
            chosen.push(moment);
        }
    }
    chosen.sort_by_key(|moment| moment.at);
    let mut lines = chosen
        .into_iter()
        .map(|moment| moment.text)
        .collect::<Vec<_>>();
    // A chapter in which little happened opens on the season it happened in.
    let season = crate::story::season_name(world);
    let vignettes = &crate::written::chapter_lines()[format!("season,{season}").as_str()];
    let from = lived.first().map_or(0, |event| event.world_time);
    let turn = lives::mix(&[from, 239]) as usize % vignettes.len();
    let mut weather = (0..vignettes.len())
        .map(|step| vignettes[(turn + step) % vignettes.len()].text)
        .collect::<Vec<_>>();
    // Whichever was told longest ago, if all have been.
    weather.sort_by_key(|line| {
        before
            .iter()
            .rposition(|summary| summary.contains(line))
            .map_or(0, |at| at + 1)
    });
    for line in weather {
        if lines.len() >= FEWEST {
            break;
        }
        lines.insert(0, line.to_string());
    }
    lines.join(" ")
}
