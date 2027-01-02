//! The album: a page for every scene there is, a photograph on each one
//! that has been seen and a shape on each one that has not.

use harbour::cast::THINGS;
use harbour::play::{perform, Stage, Timeline};
use harbour::{scenes, season, Harbour, Page};
use harbour_art::{photograph, silhouette, Season};
use world_paint::hex;
use world_paint::raster::Pixmap;

/// A picture to be made, with everything it takes to make it.
#[derive(Clone, Debug, PartialEq)]
pub enum Picture {
    Seen(Box<Page>),
    /// Only the shapes of the things it takes.
    Unseen(usize),
}

impl Picture {
    pub fn of(harbour: &Harbour, scene: usize) -> Self {
        harbour
            .page(scene)
            .map_or(Self::Unseen(scene), |page| Self::Seen(Box::new(page)))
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
                photograph(Season::of(season(page.day)), &moment, &photo, width, height)
            }
            Self::Unseen(scene) => {
                let things = &scenes()[*scene].things;
                silhouette(things, hex(0x5b4a4e), width, height)
            }
        }
    }
}

/// How the album is laid out.
pub struct Shelves {
    /// The pages there are, the newest first.
    pub seen: Vec<usize>,
    /// The scenes there is a rumour of: a thing's own together, by whichever
    /// of its things comes first.
    pub unseen: Vec<usize>,
    /// How many come after one of those, and are only counted.
    pub later: usize,
}

impl Shelves {
    pub fn of(harbour: &Harbour) -> Self {
        Self::without(harbour, None)
    }

    /// The album as shown while `game` runs: a scene that is still playing is
    /// not spoiled in the album before it finishes.
    pub fn of_game(game: &crate::game::Game) -> Self {
        Self::without(game.own(), game.unseen_in_flight())
    }

    fn without(harbour: &Harbour, hidden: Option<usize>) -> Self {
        let seen: Vec<_> = harbour
            .pages()
            .iter()
            .rev()
            .map(|page| page.scene)
            .filter(|scene| Some(*scene) != hidden)
            .collect();
        let open = harbour.open();
        let mut unseen: Vec<_> = (0..scenes().len())
            .filter(|scene| {
                (open.contains(scene) || Some(*scene) == hidden) && !seen.contains(scene)
            })
            .collect();
        unseen.sort_by_key(|scene| {
            let things = &scenes()[*scene].things;
            let first = things.iter().min().copied().unwrap_or(THINGS.len());
            (first, things.len(), *scene)
        });
        Self {
            later: scenes().len() - seen.len() - unseen.len(),
            seen,
            unseen,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_shows_a_shape_until_it_is_seen_and_then_its_photograph() {
        let mut harbour = Harbour::new(3);
        let scene = loop {
            let offer = harbour.offer().into_iter();
            let mut all = offer.flat_map(|thing| (0..7).map(move |spot| (thing, spot)));
            let shows = |(thing, spot): &(usize, usize)| harbour.would(*thing, *spot).scene;
            if let Some((thing, spot)) = all.find(|it| shows(it).is_some()) {
                let (scene, ..) = shows(&(thing, spot)).unwrap();
                let before = Picture::of(&harbour, scene);
                assert_eq!(before, Picture::Unseen(scene));
                let shape = before.paint(120, 80);
                let clear = shape.pixels().iter().filter(|dot| dot.alpha() == 0).count();
                assert!(clear > 120 * 80 / 3 && clear < 120 * 80, "{clear}");
                harbour.put(thing, spot).unwrap();
                break scene;
            }
            harbour.put(harbour.offer()[0], 0).unwrap();
            harbour.next_day().unwrap();
        };
        let after = Picture::of(&harbour, scene);
        let photo = after.paint(120, 80);
        assert!(photo.pixels().iter().all(|dot| dot.alpha() == 255));
        assert_eq!(photo, after.paint(120, 80), "the same every time");
    }

    #[test]
    fn every_scene_has_one_place_in_the_album() {
        let mut harbour = Harbour::new(3);
        for day in 0..40 {
            let shelves = Shelves::of(&harbour);
            assert_eq!(shelves.seen.len(), harbour.pages().len());
            let mut all = [shelves.seen.clone(), shelves.unseen].concat();
            all.sort_unstable();
            all.dedup();
            assert_eq!(all.len() + shelves.later, scenes().len());
            let made = harbour.put(harbour.offer()[day % 3], day % 7).unwrap();
            if let Some((scene, ..)) = made.scene {
                assert_eq!(Shelves::of(&harbour).seen[0], scene, "the newest first");
            }
            harbour.next_day().unwrap();
        }
    }
}
