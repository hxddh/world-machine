//! A page put in the sea: an address that says which story it was, where it
//! happened and in what season. Whoever opens it is shown that, and the
//! tide brings them the thing it came of.

use crate::text;
use harbour::cast::{spot, SPOTS};
use harbour::{scenes, Page, SEASONS};

/// What comes after the `#` of the address.
pub fn name(page: &Page) -> String {
    let (scene, spot) = (scenes()[page.scene].id, SPOTS[page.spot].id);
    format!("{scene}.{spot}.{}", (page.season - 1) % SEASONS + 1)
}

pub fn address(page: &Page) -> String {
    format!("https://{}#{}", text::PAGE, name(page))
}

/// The page a name tells of, in a harbour with nothing else in it.
pub fn read(name: &str) -> Option<Page> {
    let mut parts = name.split('.');
    let (id, place, season) = (parts.next()?, parts.next()?, parts.next()?);
    let index = scenes().iter().position(|scene| scene.id == id)?;
    let scene = &scenes()[index];
    let spot = spot(place).filter(|spot| scene.spot.is_none_or(|only| only == *spot))?;
    let season = season.parse().ok()?;
    ((1..=SEASONS).contains(&season) && parts.next().is_none()).then(|| Page {
        scene: index,
        season,
        day: 1,
        spot,
        thing: scene.things[scene.things.len() - 1],
        stood: scene.things.iter().map(|thing| (*thing, spot)).collect(),
        marks: Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::{Game, Phase};
    use harbour::Harbour;

    /// Every page can be sent, is shown to its end, and waits to be read.
    #[test]
    fn every_page_can_be_put_in_the_sea_and_opened() {
        for (index, scene) in scenes().iter().enumerate() {
            let at = scene.spot.unwrap_or(index % SPOTS.len());
            let sent = format!("{}.{}.{}", scene.id, SPOTS[at].id, index % 4 + 1);
            let page = read(&sent).unwrap_or_else(|| panic!("{sent}"));
            assert_eq!(name(&page), sent);
            let mut game = Game::new(Harbour::new(3));
            let thing = page.thing;
            game.open_bottle(page);
            assert_eq!(*game.phase(), Phase::Sent(index), "{sent}");
            assert!(!game.read_out());
            for _ in 0..400 {
                game.tick(0.1);
            }
            assert!(game.read_out());
            assert!(game.harbour().pages().is_empty(), "it is not their page");
            game.go_on();
            assert!(game.open());
            assert_eq!(game.harbour().bottle(), Some(thing));
        }
    }

    #[test]
    fn what_is_not_a_page_opens_nothing() {
        for name in [
            "",
            "bench",
            "benchlight.light",
            "benchlight.roof.1",
            "benchlight.light.5",
            "benchlight.light.1.1",
            "nothing.light.1",
        ] {
            assert_eq!(read(name), None, "{name}");
        }
    }
}
