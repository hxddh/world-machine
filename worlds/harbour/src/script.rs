//! The little scenes, read from `scenes/*.txt`.
//!
//! ```text
//! # id | things | spot (or -)
//! = title in 中文 / English / 日本語
//! > caption in 中文 / English / 日本語
//! ! takes jam            what the scene uses up (optional)
//! ! leaves hat           what it changes for good (optional)
//! ! after benchlight     the scene it follows from (optional)
//! ? clue in 中文 / English / 日本語, for its page until it is seen
//! walk sofia 70          one move to a line; the moves are in `play`
//! ```
//!
//! `@ thing` opens the two things people say of it when nothing happens, and
//! `@ who does` what they say when they have a part in a chain.

use crate::cast;
use crate::Words;
use std::sync::OnceLock;

/// Something that happens when the right things stand in the right place.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene {
    pub id: &'static str,
    /// Which things, by their place in [`crate::THINGS`]: one or two.
    pub things: Vec<usize>,
    /// The one spot it happens at, if it is choosy.
    pub spot: Option<usize>,
    pub title: Words,
    pub caption: Words,
    pub takes: Vec<usize>,
    pub leaves: Option<&'static str>,
    /// The scene that has to have been seen first.
    pub after: Option<&'static str>,
    /// What its page says before it is seen.
    pub clue: Words,
    pub moves: Vec<(usize, &'static str)>,
}

impl Scene {
    /// How particular it is: the more particular of two scenes happens.
    pub fn particular(&self) -> usize {
        self.things.len() * 2
            + usize::from(self.spot.is_some())
            + 8 * usize::from(self.after.is_some())
    }

    /// Whether it wants more than one thing just anywhere.
    pub fn choosy(&self) -> bool {
        self.spot.is_some() || self.things.len() > 1
    }

    /// Whether `actor` does anything in it.
    pub fn names(&self, actor: cast::Actor) -> bool {
        let gull = actor == cast::Actor::GULL;
        self.moves.iter().any(|(_, line)| {
            let mut words = line.split(|c: char| !c.is_ascii_alphanumeric());
            words.any(|word| {
                cast::Actor::named(word) == Some(actor) || gull && matches!(word, "fly" | "peck")
            })
        })
    }
}

#[derive(Debug, Default)]
pub struct Book {
    pub scenes: Vec<Scene>,
    /// What is said of a thing, or by whoever does something in a chain.
    pub talk: Vec<(&'static str, Vec<Words>)>,
}

const PAGES: [(&str, &str); 7] = [
    ("one", include_str!("../scenes/one.txt")),
    ("two", include_str!("../scenes/two.txt")),
    ("three", include_str!("../scenes/three.txt")),
    ("four", include_str!("../scenes/four.txt")),
    ("five", include_str!("../scenes/five.txt")),
    ("talk", include_str!("../scenes/talk.txt")),
    ("chain", include_str!("../scenes/chain.txt")),
];

/// Every scene, in the album's order.
pub fn scenes() -> &'static [Scene] {
    &book().scenes
}

pub fn scene(id: &str) -> Option<&'static Scene> {
    scenes().iter().find(|scene| scene.id == id)
}

/// What people say of `thing` when nothing happens.
pub fn small_talk(thing: usize) -> &'static [Words] {
    talk(cast::THINGS[thing].id)
}

/// What is said of a thing, or by whoever does something in a chain.
pub fn talk(of: &str) -> &'static [Words] {
    let mut all = book().talk.iter();
    all.find(|(name, _)| *name == of)
        .map(|(_, lines)| lines.as_slice())
        .unwrap_or_default()
}

fn book() -> &'static Book {
    static BOOK: OnceLock<Book> = OnceLock::new();
    // The scenes are part of the program, and a test reads every one.
    BOOK.get_or_init(|| read(&PAGES).unwrap_or_else(|error| panic!("{error}")))
}

pub fn read(pages: &[(&str, &'static str)]) -> Result<Book, String> {
    let mut book = Book::default();
    for (page, text) in pages {
        let mut talking = false;
        for (index, line) in text.lines().enumerate() {
            let line = line.trim();
            let number = index + 1;
            let wrong = |what: String| format!("{page}.txt:{number}: {what}");
            let Some(mark) = line.chars().next() else {
                continue;
            };
            let rest = line[mark.len_utf8()..].trim();
            match mark {
                '/' => {}
                '@' => {
                    book.talk.push((rest, Vec::new()));
                    talking = true;
                }
                _ if talking => book
                    .talk
                    .last_mut()
                    .expect("opened by @")
                    .1
                    .push(Words::read(line).map_err(wrong)?),
                '#' => book.scenes.push(heading(rest).map_err(wrong)?),
                _ => {
                    let scene = book
                        .scenes
                        .last_mut()
                        .ok_or_else(|| wrong("a move before any scene".into()))?;
                    match mark {
                        '=' => scene.title = Words::read(rest).map_err(wrong)?,
                        '>' => scene.caption = Words::read(rest).map_err(wrong)?,
                        '?' => scene.clue = Words::read(rest).map_err(wrong)?,
                        '!' => match rest.split_once(' ') {
                            Some(("takes", names)) => scene.takes = things(names).map_err(wrong)?,
                            Some(("leaves", mark)) => scene.leaves = Some(mark),
                            Some(("after", id)) => scene.after = Some(id),
                            _ => return Err(wrong(format!("not `takes` or `leaves`: {rest}"))),
                        },
                        _ => scene.moves.push((number, line)),
                    }
                }
            }
        }
    }
    Ok(book)
}

fn heading(rest: &'static str) -> Result<Scene, String> {
    let parts: Vec<_> = rest.split('|').map(str::trim).collect();
    let [id, needs, spot] = parts[..] else {
        return Err(format!("wants `id | things | spot`: {rest}"));
    };
    Ok(Scene {
        id,
        things: things(needs)?,
        spot: match spot {
            "-" => None,
            name => Some(cast::spot(name).ok_or_else(|| format!("no spot called {name}"))?),
        },
        title: Words::default(),
        caption: Words::default(),
        takes: Vec::new(),
        leaves: None,
        after: None,
        clue: Words::default(),
        moves: Vec::new(),
    })
}

fn things(names: &str) -> Result<Vec<usize>, String> {
    names
        .split_whitespace()
        .map(|name| cast::thing_named(name).ok_or_else(|| format!("no thing called {name}")))
        .collect()
}
