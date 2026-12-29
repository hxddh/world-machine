//! Where a scene's photograph is taken from.

use super::{level, Part, Photo, Timeline};
use crate::cast::{Actor, RESIDENTS, THINGS};
use crate::Scene;

/// How wide a photograph is for its height, in the album and on its own.
const PORTRAIT: f32 = 1.2;
const LANDSCAPE: f32 = 1.6;
const BETWEEN: f32 = 1.4;
/// The least of the harbour there is in a photograph, from side to side.
const CLOSEST: f32 = 380.0;

impl Timeline {
    /// The photograph, closed in on those it is about: nobody's head cut
    /// off, and no more paving than there has to be.
    pub(super) fn framed(&self, scene: &Scene) -> Photo {
        let photo = self.photo;
        let moment = self.at(photo.at);
        let (half, high) = (photo.width / 2.0, photo.width / PORTRAIT / 2.0);
        let named = |actor: &Actor| {
            let part = actor.as_thing().map(|it| scene.things.contains(&it));
            part.unwrap_or_else(|| scene.names(*actor))
        };
        let (mut left, mut right) = (f32::MAX, f32::MIN);
        let (mut top, mut foot) = (f32::MAX, f32::MIN);
        for actor in Actor::all().filter(named) {
            let being = moment.stage.get(actor);
            let (x, y) = (being.get(Part::X), being.get(Part::Y));
            let stands = y - being.get(Part::Lift);
            let near = (x - photo.x).abs() < half && (stands - 60.0 - photo.y).abs() < high;
            if being.get(Part::Show) < 0.5 || !near {
                continue;
            }
            let (wide, tall) = bulk(actor);
            let feels = moment.moods.iter().any(|it| it.what.0 == actor);
            left = left.min(x - wide);
            right = right.max(x + wide);
            top = top.min(stands - tall - if feels { 52.0 } else { 0.0 });
            foot = foot.max(stands + if actor == Actor::WHALE { 34.0 } else { 0.0 });
        }
        if left > right {
            return photo;
        }
        // On the upper street what is below is only the lamps and the hats
        // of those on the quay.
        let below = [120.0, 15.0, 50.0][level(foot) as usize];
        let wide = right - left + 76.0;
        // The middle is where it is for a page of either shape.
        let tall = (foot + below + 14.0 - top) / (0.5 / BETWEEN + 0.5 / LANDSCAPE);
        let width = wide.max(tall).max(CLOSEST).min(photo.width * 1.12);
        Photo {
            x: (left + right) / 2.0,
            y: foot + below - width / BETWEEN / 2.0,
            width,
            ..photo
        }
    }
}

/// About how much room somebody or something takes in a photograph: to
/// either side, and up.
fn bulk(actor: Actor) -> (f32, f32) {
    if let Some(who) = actor.as_resident() {
        let hat = RESIDENTS[who].id == "mara";
        return (34.0, if hat { 168.0 } else { 146.0 });
    }
    match actor.as_thing().map(|it| THINGS[it].id) {
        Some("umbrella") => (98.0, 176.0),
        Some("ladder" | "balloons" | "clock" | "tent") => (60.0, 165.0),
        Some("bed" | "tub" | "piano" | "bench" | "seesaw") => (74.0, 100.0),
        Some("jam" | "cake" | "bottle" | "fishbowl") => (34.0, 84.0),
        Some(_) => (52.0, 128.0),
        None if actor == Actor::WHALE => (150.0, 130.0),
        None => (36.0, 64.0),
    }
}
