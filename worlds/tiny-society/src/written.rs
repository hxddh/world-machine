//! The harbour's letters and the lines its chapters are told in, written by
//! hand and kept as data (`data/letters.tsv`, `data/chapters.tsv`), each
//! under the name of what it tells: an event of the harbour's story, one of
//! the year's days and how it went, something the player made. Nothing here
//! is put together from parts: what has no words of its own is not told.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use world_core::{EntityId, Event, Value, World, WorldState};

const LETTERS: &str = include_str!("../data/letters.tsv");
const CHAPTERS: &str = include_str!("../data/chapters.tsv");

/// The rows of a table, less its comments.
fn rows(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    table
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| line.split('\t').collect())
}

/// The harbour's own people, who ask for things and write letters.
const PEOPLE: [(&str, EntityId); 10] = [
    ("Jonas", crate::JONAS),
    ("Mara", crate::MARA),
    ("Leo", crate::LEO),
    ("Emma", crate::EMMA),
    ("Mia", crate::MIA),
    ("Noah", crate::NOAH),
    ("Evan", crate::EVAN),
    ("Sofia", crate::SOFIA),
    ("Ada", crate::story::ADA),
    ("Ivo", crate::story::IVO),
];

fn writer(name: &str) -> EntityId {
    PEOPLE
        .iter()
        .find(|(known, _)| *known == name)
        .map(|(_, id)| *id)
        .unwrap_or_else(|| panic!("nobody called {name} writes letters"))
}

/// Whether `line` speaks of `who` by name, so they would not say it
/// themselves.
pub(crate) fn names_them(line: &str, who: EntityId) -> bool {
    line.contains("{name}")
        || PEOPLE.iter().any(|(name, id)| {
            *id == who
                && line
                    .split(|c: char| !c.is_alphanumeric())
                    .any(|word| word == *name)
        })
}

/// Every letter, by what it is about.
pub(crate) fn letters() -> &'static BTreeMap<&'static str, lives::Written> {
    static ALL: OnceLock<BTreeMap<&'static str, lives::Written>> = OnceLock::new();
    ALL.get_or_init(|| {
        rows(LETTERS)
            .map(|row| {
                let letter = lives::Written {
                    from: writer(row[1]),
                    after: row[2].parse().expect("days"),
                    parting: row[3] == "parting",
                    text: row[4],
                };
                (row[0], letter)
            })
            .collect()
    })
}

/// One way a chapter tells something.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    /// Whether it is a turn in the harbour's story.
    pub major: bool,
    pub text: &'static str,
}

/// A line with its people named.
pub(crate) struct Told {
    pub major: bool,
    /// The longest stretch of it that names nobody, which knows it again
    /// whoever it is told of.
    pub mark: &'static str,
    pub text: String,
}

/// Every line a chapter can be told in, by what it tells.
pub(crate) fn chapter_lines() -> &'static BTreeMap<&'static str, Vec<Line>> {
    static ALL: OnceLock<BTreeMap<&'static str, Vec<Line>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = BTreeMap::<_, Vec<Line>>::new();
        for row in rows(CHAPTERS) {
            all.entry(row[0]).or_default().push(Line {
                major: row[1] == "major",
                text: row[2],
            });
        }
        all
    })
}

/// The names an event can be written under, the closest first.
fn names(event: &Event) -> Vec<String> {
    let kind = event.kind.as_str();
    let part = |key: &str| match event.payload.get(key) {
        Some(Value::Text(text)) => text.as_str(),
        _ => "",
    };
    let mut names = vec![match kind {
        "plot_finished" => format!("{kind},{}", part("work")),
        "festival_held" => format!("{kind},{},{}", part("festival"), part("turnout")),
        _ => lives::about(event),
    }];
    if kind == "festival_held" {
        names.push(format!("{kind},{}", part("festival")));
    }
    // The same thing done with everyone's help, or a little differently.
    if let Some(alone) = kind.strip_suffix("_together") {
        names.push(alone.to_string());
    }
    if let Some(work) = kind.strip_suffix("_in_use") {
        names.push(format!("{work}_opened"));
    }
    if kind.starts_with("own_") {
        for done in ["_helped", "_by_hand", "_went_on"] {
            if let Some(work) = kind.strip_suffix(done) {
                names.push(format!("{work}_made"));
            }
        }
    }
    names
}

/// What an event is written under in `table`, or its closest name.
fn under<T>(table: &BTreeMap<&'static str, T>, event: &Event) -> String {
    let names = names(event);
    names
        .iter()
        .find(|name| table.contains_key(name.as_str()))
        .unwrap_or(&names[0])
        .clone()
}

/// What a letter about this event is kept under.
pub(crate) fn about(event: &Event) -> String {
    under(letters(), event)
}

/// Whether what this event is about is over: one of the harbour's own
/// works is only written of once it stands, after its last part, not at
/// its first.
pub(crate) fn settled(world: &World, event: &Event) -> bool {
    if !event.kind.as_str().starts_with("own_") {
        return true;
    }
    let part = |event: &Event| {
        let kind = event.kind.as_str();
        ["_helped", "_by_hand", "_went_on", "_together"]
            .iter()
            .any(|done| kind.contains(done))
            .then(|| {
                crate::story::OWN_WORKS
                    .iter()
                    .find(|work| kind.starts_with(work.id))
            })
            .flatten()
            .map(|work| work.id)
    };
    let Some(work) = part(event) else {
        return true;
    };
    let events = world.events();
    let after = events.partition_point(|other| other.id <= event.id);
    storylets::finished(world.state(), crate::story::deck(), work)
        && !events[after..]
            .iter()
            .any(|other| part(other) == Some(work))
}

/// The ways a chapter can tell this event, its people named; none if it
/// has no words of its own.
pub(crate) fn told(state: &WorldState, event: &Event) -> Vec<Told> {
    let lines = chapter_lines();
    let Some(lines) = lines.get(under(lines, event).as_str()) else {
        return Vec::new();
    };
    let words = lives::words_of(state, event);
    lines
        .iter()
        .map(|line| Told {
            major: line.major,
            mark: line
                .text
                .split(['{', '}'])
                .max_by_key(|part| part.len())
                .unwrap_or(line.text),
            text: words
                .iter()
                .fold(line.text.to_string(), |text, (slot, word)| {
                    text.replace(&format!("{{{slot}}}"), word)
                }),
        })
        .filter(|line| !line.text.contains('{'))
        .collect()
}
