//! The album: a page for every scene there is, a photograph on each one
//! that has been seen and a shape on each one that has not.

use harbour::cast::THINGS;
use harbour::play::{gathered, last_night, perform, Stage, Timeline};
use harbour::{scenes, Harbour, Page};
use harbour_art::{photograph, silhouette, Season};
use world_paint::hex;
use world_paint::raster::Pixmap;

/// A picture to be made, with everything it takes to make it.
#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Seen(Box<Page>),
    /// Only the shapes of the things it takes.
    Unseen(usize),
    /// The whole harbour at the end of a season, and everyone in it at the
    /// end of a year, or of it all.
    Season {
        season: i64,
        year: bool,
        last: bool,
        standing: Vec<(usize, usize)>,
        marks: Vec<String>,
    },
}

impl Picture {
    pub fn of(harbour: &Harbour, scene: usize) -> Self {
        harbour
            .pages()
            .into_iter()
            .find(|page| page.scene == scene)
            .map_or(Self::Unseen(scene), |page| Self::Seen(Box::new(page)))
    }

    pub fn season(harbour: &Harbour) -> Self {
        Self::Season {
            season: harbour.season(),
            year: harbour.year_ends(),
            last: harbour.ends(),
            standing: harbour.standing(),
            marks: harbour.marks(),
        }
    }

    /// Paints it `width` by `height` dots. This takes a while.
    pub fn paint(&self, width: u32, height: u32) -> Pixmap {
        match self {
            Self::Seen(page) => {
                let marks: Vec<_> = page.marks.iter().map(String::as_str).collect();
                let start = Stage::morning(&page.stood, &marks);
                let scene = &scenes()[page.scene];
                let played = perform(scene, page.spot, page.thing, start.clone(), &page.stood)
                    .unwrap_or_else(|_| Timeline::still(start));
                let photo = played.photo;
                let moment = played.at(photo.at);
                photograph(Season::of(page.season), &moment, &photo, width, height)
            }
            Self::Unseen(scene) => {
                let things = &scenes()[*scene].things;
                silhouette(things, hex(0x5b4a4e), width, height)
            }
            Self::Season {
                season,
                year,
                last,
                standing,
                marks,
            } => {
                let marks: Vec<_> = marks.iter().map(String::as_str).collect();
                let played = if *last {
                    last_night(standing, &marks)
                } else if *year {
                    Timeline::still(gathered(standing, &marks))
                } else {
                    Timeline::still(Stage::morning(standing, &marks))
                };
                let photo = played.photo;
                let moment = played.at(photo.at);
                photograph(Season::of(*season), &moment, &photo, width, height)
            }
        }
    }
}

/// The scenes in the order the album shows them: a thing's own together,
/// by whichever of its things comes first. A story with two endings has a
/// page for the one that came about.
pub fn order(harbour: &Harbour) -> Vec<usize> {
    let mut all: Vec<_> = (0..scenes().len())
        .filter(|scene| match scenes()[*scene].other {
            Some(other) if harbour.seen(other) => false,
            Some(_) => harbour.seen(*scene) || scenes()[*scene].or.is_none(),
            None => true,
        })
        .collect();
    all.sort_by_key(|scene| {
        let things = &scenes()[*scene].things;
        let first = things.iter().min().copied().unwrap_or(THINGS.len());
        // In the same place whichever way it ended.
        let place = scenes()[*scene]
            .other
            .map_or(*scene, |other| other.min(*scene));
        (first, things.len(), place)
    });
    all
}

/// How many pages the last `seasons` have added, this one with them.
pub fn new_in(harbour: &Harbour, seasons: i64) -> usize {
    let since = harbour.season() - seasons;
    harbour
        .pages()
        .iter()
        .filter(|page| page.season > since)
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_shows_a_shape_until_it_is_seen_and_then_its_photograph() {
        let mut harbour = Harbour::new(3);
        let (thing, spot, scene) = harbour
            .offer()
            .into_iter()
            .find_map(|thing| {
                (0..7).find_map(|spot| Some((thing, spot, harbour.would(thing, spot)?)))
            })
            .unwrap();
        let before = Picture::of(&harbour, scene);
        assert_eq!(before, Picture::Unseen(scene));
        let shape = before.paint(120, 80);
        let clear = shape.pixels().iter().filter(|dot| dot.alpha() == 0).count();
        assert!(clear > 120 * 80 / 3 && clear < 120 * 80, "{clear}");
        harbour.put(thing, spot).unwrap();
        let after = Picture::of(&harbour, scene);
        let photo = after.paint(120, 80);
        assert!(photo.pixels().iter().all(|dot| dot.alpha() == 255));
        assert_eq!(photo, after.paint(120, 80), "the same every time");
        assert_eq!(new_in(&harbour, 1), 1);
    }

    #[test]
    fn every_scene_has_one_place_in_the_album() {
        let named = |id: &str| scenes().iter().position(|scene| scene.id == id).unwrap();
        let (one, two) = (named("chessagain"), named("chesspub"));
        let before = order(&Harbour::new(3));
        assert_eq!(before.len(), harbour::leaves());
        assert!(before.contains(&one) && !before.contains(&two));
        // Whichever ending came about has the page, in the same place.
        let mut harbour = Harbour::new(3);
        for day in 0..200 {
            if harbour.over() {
                harbour.begin_season().unwrap();
            }
            let choices: Vec<_> = harbour
                .offer()
                .into_iter()
                .flat_map(|thing| (0..7).map(move |spot| (thing, (spot + day) % 7)))
                .filter(|(thing, spot)| harbour.room(*spot, Some(*thing)))
                .collect();
            let comes = |(thing, spot): &&(usize, usize)| harbour.comes_of(*thing, *spot).is_some();
            let (thing, spot) = *choices.iter().find(comes).unwrap_or(&choices[0]);
            harbour.put(thing, spot).unwrap();
            harbour.next_day().unwrap();
        }
        let after = order(&harbour);
        assert_eq!(after.len(), harbour::leaves());
        let pages = harbour.pages();
        assert!(pages.iter().all(|page| after.contains(&page.scene)));
        assert!(pages.iter().any(|page| scenes()[page.scene].or.is_some()));
        for (one, two) in before.iter().zip(&after) {
            assert!(one == two || scenes()[*one].other == Some(*two));
        }
    }
}
