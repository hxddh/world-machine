//! The little scenes, read from `scenes/*.txt`.
//!
//! ```text
//! # id | things | spot (or -) | who looks up first
//! = title in 中文 / English / 日本語
//! > caption in 中文 / English / 日本語
//! ! takes jam            what the scene uses up (optional)
//! ! leaves hat           what it changes for good (optional)
//! ! after benchlight     the scene it follows from (optional)
//! ! or benchlantern       the scene it is another ending of (optional)
//! ! wish emma umbrella   who hopes for what, until it happens (optional)
//! ? clue in 中文 / English / 日本語, for its page until it is seen (optional)
//! walk sofia 70          one move to a line; the moves are in `play`
//! ```
//!
//! `@ thing` opens the two things people say of it when nothing happens.

use crate::cast::{self, RESIDENTS};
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
    /// Who shows an interest while the thing is still in the hand.
    pub who: Vec<usize>,
    pub title: Words,
    pub caption: Words,
    pub takes: Vec<usize>,
    pub leaves: Option<&'static str>,
    /// The scene that has to have been seen first.
    pub after: Option<&'static str>,
    /// The scene this is another ending of: it has that one's page.
    pub or: Option<&'static str>,
    /// The other ending of the same story, whichever of the two this is.
    /// Only one of them ever happens in a harbour.
    pub other: Option<usize>,
    /// Who hopes for it, and the thing they have in mind.
    pub wish: Option<(usize, usize)>,
    /// What its page says before it is seen.
    pub clue: Option<Words>,
    pub moves: Vec<(usize, &'static str)>,
}

impl Scene {
    /// How particular it is: the more particular of two scenes happens.
    pub fn particular(&self) -> usize {
        self.things.len() * 2
            + usize::from(self.spot.is_some())
            + 8 * usize::from(self.after.is_some())
    }

    /// Who would carry a thing to where it happens: whoever hopes for it, or
    /// else whoever shows an interest.
    pub fn carrier(&self) -> Option<usize> {
        let hopes = self.wish.map(|(who, _)| who);
        hopes.or_else(|| self.who.first().copied())
    }

    /// Whether `thing`, put at `spot` beside `beside`, sets it off.
    pub fn suits(&self, thing: usize, spot: usize, beside: Option<usize>) -> bool {
        self.things.contains(&thing)
            && self.spot.is_none_or(|only| only == spot)
            && self
                .things
                .iter()
                .all(|needed| *needed == thing || Some(*needed) == beside)
    }
}

#[derive(Debug, Default)]
pub struct Book {
    pub scenes: Vec<Scene>,
    pub small_talk: Vec<(usize, Vec<Words>)>,
}

const PAGES: [(&str, &str); 6] = [
    ("one", include_str!("../scenes/one.txt")),
    ("two", include_str!("../scenes/two.txt")),
    ("three", include_str!("../scenes/three.txt")),
    ("four", include_str!("../scenes/four.txt")),
    ("five", include_str!("../scenes/five.txt")),
    ("talk", include_str!("../scenes/talk.txt")),
];

/// Every scene, in the album's order.
pub fn scenes() -> &'static [Scene] {
    &book().scenes
}

pub fn scene(id: &str) -> Option<&'static Scene> {
    scenes().iter().find(|scene| scene.id == id)
}

/// How many pages an album has: two endings of a story have one between them.
pub fn leaves() -> usize {
    scenes().iter().filter(|scene| scene.or.is_none()).count()
}

/// What people say of `thing` when nothing happens.
pub fn small_talk(thing: usize) -> &'static [Words] {
    book()
        .small_talk
        .iter()
        .find(|(of, _)| *of == thing)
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
                    let thing = cast::thing_named(rest)
                        .ok_or_else(|| wrong(format!("no thing called {rest}")))?;
                    book.small_talk.push((thing, Vec::new()));
                    talking = true;
                }
                _ if talking => book
                    .small_talk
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
                        '?' => scene.clue = Some(Words::read(rest).map_err(wrong)?),
                        '!' => match rest.split_once(' ') {
                            Some(("takes", names)) => scene.takes = things(names).map_err(wrong)?,
                            Some(("leaves", mark)) => scene.leaves = Some(mark),
                            Some(("after", id)) => scene.after = Some(id),
                            Some(("or", id)) => scene.or = Some(id),
                            Some(("wish", wish)) => {
                                scene.wish = Some(hope(wish).ok_or_else(|| wrong(wish.into()))?);
                            }
                            _ => return Err(wrong(format!("not `takes` or `leaves`: {rest}"))),
                        },
                        _ => scene.moves.push((number, line)),
                    }
                }
            }
        }
    }
    for index in 0..book.scenes.len() {
        let Some(id) = book.scenes[index].or else {
            continue;
        };
        let first = book.scenes.iter().position(|scene| scene.id == id);
        let first = first.ok_or_else(|| format!("no scene called {id}"))?;
        book.scenes[first].other = Some(index);
        book.scenes[index].other = Some(first);
    }
    Ok(book)
}

fn hope(wish: &str) -> Option<(usize, usize)> {
    let (who, thing) = wish.split_once(' ')?;
    let who = RESIDENTS.iter().position(|resident| resident.id == who)?;
    Some((who, cast::thing_named(thing)?))
}

fn heading(rest: &'static str) -> Result<Scene, String> {
    let parts: Vec<_> = rest.split('|').map(str::trim).collect();
    let [id, needs, spot, who] = parts[..] else {
        return Err(format!("wants `id | things | spot | who`: {rest}"));
    };
    Ok(Scene {
        id,
        things: things(needs)?,
        spot: match spot {
            "-" => None,
            name => Some(cast::spot(name).ok_or_else(|| format!("no spot called {name}"))?),
        },
        who: who
            .split_whitespace()
            .map(|name| {
                cast::RESIDENTS
                    .iter()
                    .position(|who| who.id == name)
                    .ok_or_else(|| format!("nobody called {name}"))
            })
            .collect::<Result<_, _>>()?,
        title: Words::default(),
        caption: Words::default(),
        takes: Vec::new(),
        leaves: None,
        after: None,
        or: None,
        other: None,
        wish: None,
        clue: None,
        moves: Vec::new(),
    })
}

fn things(names: &str) -> Result<Vec<usize>, String> {
    names
        .split_whitespace()
        .map(|name| cast::thing_named(name).ok_or_else(|| format!("no thing called {name}")))
        .collect()
}
