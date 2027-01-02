//! How the harbour looks. Everything is drawn in the harbour's own frame,
//! [`harbour::cast::WIDE`] by [`harbour::cast::HIGH`], as strokes a window
//! or the rasteriser can paint; nothing here knows what is showing it.

#![forbid(unsafe_code)]

mod creatures;
mod kept;
mod moods;
mod people;
mod place;
mod props;
mod things;
mod weather;

pub use place::{place, Season, SEA};
pub use things::Still;
pub use weather::{air, water};

use harbour::cast::{Actor, THINGS};
use harbour::play::{Being, Frame, Part, Photo};
use world_paint::raster::{draw, draw_on, Pixmap};
use world_paint::{hex, mix, Colour, Op, Pen};

pub(crate) fn ink() -> Colour {
    hex(0x3a3140)
}

/// Bare rock takes the season's light.
pub(crate) fn tone(colour: Colour, season: Season) -> Colour {
    match season {
        Season::Winter => mix(colour, hex(0xffffff), 0.45),
        _ => colour,
    }
}

const DARK: Colour = hex(0x9097cc);
/// People are who it is all about, so the night is kinder to them, and a
/// lamp near by kinder still.
const DUSKY: Colour = hex(0xb4b2dc);
const LAMPLIGHT: Colour = hex(0xffdcae);

/// What gives its own light, which the night does not dim.
fn shines(actor: Actor, being: &Being) -> bool {
    if let Some(prop) = actor.as_prop() {
        return matches!(prop, "moon" | "fireflies" | "beam" | "star" | "far");
    }
    actor
        .as_thing()
        .is_some_and(|thing| match THINGS[thing].id {
            "lantern" => true,
            "tent" => being.mode() >= 2,
            _ => false,
        })
}

/// How high something stands, for whatever is shown over it.
fn height(actor: Actor, being: &Being) -> f32 {
    if let Some(who) = actor.as_resident() {
        return people::crown(who, being);
    }
    let own = if actor == Actor::GULL {
        62.0
    } else if actor == Actor::WHALE {
        return 122.0;
    } else if let Some(thing) = actor.as_thing() {
        match THINGS[thing].id {
            "jam" | "bench" | "bed" | "chess" | "trunk" | "rug" | "tub" | "drum" | "pot" => 74.0,
            "scarecrow" | "snowman" | "door" | "statue" | "clock" => 134.0,
            "balloons" | "ladder" | "umbrella" => 164.0,
            _ => 96.0,
        }
    } else {
        44.0
    };
    own + being.get(Part::Lift)
}

/// Where someone's words come from: just over their head.
pub fn mouth(actor: Actor, being: &Being) -> (f32, f32) {
    (
        being.get(Part::X),
        being.get(Part::Y) - height(actor, being),
    )
}

/// Everyone and everything at a moment, over a place already painted.
/// `t` keeps what breathes and sways going whether or not a scene is on.
pub fn frame(pen: &mut Pen, season: Season, frame: &Frame<'_>, t: f32) {
    let stage = &frame.stage;
    let night = stage.night;
    let mut order: Vec<(f32, Actor)> = Actor::all()
        .filter(|actor| stage.get(*actor).get(Part::Show) > 0.01)
        .map(|actor| {
            let being = stage.get(actor);
            (being.get(Part::Y) + being.get(Part::Near), actor)
        })
        .collect();
    order.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ([left, right], foot) = place::CROWN;
    let mut hides = order.iter().any(|(near, actor)| {
        let x = stage.get(*actor).get(Part::X);
        *near < foot && *near > 500.0 && x > left && x < right
    });
    for (near, actor) in order {
        if hides && near >= foot {
            hides = false;
            leaves(pen, season, night);
        }
        let being = stage.get(actor);
        let dim = night * if shines(actor, being) { 0.0 } else { 1.0 };
        if let Some(who) = actor.as_resident() {
            let lit = place::lit(stage, being.get(Part::X), being.get(Part::Y));
            pen.wash((dim > 0.0).then_some((mix(DUSKY, LAMPLIGHT, lit), dim)));
            let mind = people::Mind::of(actor, frame, t);
            people::person(pen, who, being, t, mind);
            continue;
        }
        pen.wash((dim > 0.0).then_some((DARK, dim)));
        one(pen, actor, being, t, night);
    }
    if hides {
        leaves(pen, season, night);
    }
    pen.wash(None);
    for (who, what) in &frame.strings {
        let (from, to) = (stage.get(*who), stage.get(*what));
        let held = if who.as_resident().is_some() {
            88.0
        } else {
            66.0
        };
        let small = if *who == Actor::resident(6) {
            0.78
        } else {
            1.0
        };
        let a = (
            from.get(Part::X) + 20.0 * from.get(Part::Face) * small,
            from.get(Part::Y) - from.get(Part::Lift) - held * small,
        );
        let b = (to.get(Part::X), to.get(Part::Y) - to.get(Part::Lift) - 44.0);
        let by = ((a.0 + b.0) / 2.0 + 10.0, (a.1 + b.1) / 2.0 + 18.0);
        pen.bend(a, by, b, 1.6, hex(0xffffff).fade(0.9));
    }
    for burst in &frame.bursts {
        // `t` may be any clock, so a burst is timed by the scene's own.
        moods::burst(pen, &burst.what, burst.start, frame.at);
    }
    for mood in &frame.moods {
        let (actor, what) = mood.what;
        let being = stage.get(actor);
        let (x, y) = mouth(actor, being);
        let beside = actor.as_thing().is_none();
        moods::mood(
            pen,
            (x + if beside { 4.0 } else { 0.0 }, y - 12.0),
            what,
            frame.at - mood.start,
            mood.end - frame.at,
        );
    }
}

/// The big tree's leaves again, over whoever is behind them.
fn leaves(pen: &mut Pen, season: Season, night: f32) {
    pen.wash((night > 0.0).then_some((place::NIGHT, night)));
    place::crown(pen, season);
}

/// The gull, the whale, a thing, or whatever else there is but people.
fn one(pen: &mut Pen, actor: Actor, being: &Being, t: f32, night: f32) {
    if actor == Actor::GULL {
        return creatures::gull(pen, being, t);
    }
    if actor == Actor::WHALE {
        return creatures::whale(pen, being, t);
    }
    match actor.as_prop() {
        Some("mate") => return creatures::mate(pen, being, t),
        Some("calf") => return creatures::calf(pen, being, t),
        _ => {}
    }
    let lift = being.get(Part::Lift);
    let how = Still {
        mode: being.mode(),
        pose: being.pose(),
        t,
        lift,
        night,
    };
    pen.at((being.get(Part::X), being.get(Part::Y)), |pen| {
        pen.fade(being.get(Part::Show));
        let k = being.get(Part::Scale);
        if let Some(thing) = actor.as_thing() {
            let wide = match THINGS[thing].id {
                "jam" | "bottle" | "bell" | "signpost" | "kite" => 24.0,
                "rug" => 0.0,
                _ => 50.0,
            };
            if wide > 0.0 && lift < 90.0 {
                let shade = 0.2 * (1.0 - lift / 90.0);
                pen.oval(3.0, 1.0, wide * k, 6.0, ink().fade(shade));
            }
            pen.shift(0.0, -lift);
            pen.turn(being.get(Part::Tilt));
            pen.scale(k * being.get(Part::Face), k);
            things::thing(pen, thing, how);
        } else if let Some(prop) = actor.as_prop() {
            pen.shift(0.0, -lift);
            pen.turn(being.get(Part::Tilt));
            pen.scale(k, k);
            props::prop(pen, prop, how);
        }
    });
}

/// A thing by itself, standing at (0, 0) of the pen's frame.
pub fn thing(pen: &mut Pen, index: usize, how: Still) {
    if THINGS[index].id == "goat" {
        pen.at((0.0, 0.0), |pen| {
            pen.scale(-1.0, 1.0);
            things::thing(pen, index, how);
        });
    } else {
        things::thing(pen, index, how);
    }
}

/// How much room a thing takes, to fit it in a frame: half its width, and
/// its height.
pub fn size(index: usize) -> (f32, f32) {
    let mut pen = Pen::new();
    thing(&mut pen, index, Still::default());
    let (mut half, mut high) = (1.0_f32, 1.0_f32);
    for op in &pen.ops {
        if let Op::Fill { path, .. } | Op::Stroke { path, .. } = op {
            let (left, top, right, _) = path.bounds();
            half = half.max(-left).max(right);
            high = high.max(-top);
        }
    }
    (half, high)
}

/// The shapes of `things` and nothing else: what an album page shows
/// before its scene has been seen.
pub fn silhouette(things: &[usize], colour: Colour, width: u32, height: u32) -> Pixmap {
    let (width, height) = (width.max(1), height.max(1));
    let sizes: Vec<_> = things.iter().map(|thing| size(*thing)).collect();
    let wide: f32 = sizes
        .iter()
        .map(|(half, _)| half * 2.0 + 14.0)
        .sum::<f32>()
        .max(1.0);
    let high = sizes.iter().fold(1.0_f32, |high, (_, h)| high.max(*h));
    let k = (width as f32 * 0.82 / wide)
        .min(height as f32 * 0.7 / high)
        .max(1e-4);
    let mut pen = Pen::new();
    let mut x = -wide / 2.0;
    for (thing_, (half, _)) in things.iter().zip(sizes) {
        x += half + 7.0;
        pen.at((x, 0.0), |pen| thing(pen, *thing_, Still::default()));
        x += half + 7.0;
    }
    pen.ops.retain(|op| !matches!(op, Op::Glow { .. }));
    for op in &mut pen.ops {
        // A silhouette is solid, glass and all.
        if let Op::Fill { paint, .. } = op {
            *paint = colour.into();
        }
        if let Op::Stroke { colour: own, .. } = op {
            *own = colour;
        }
    }
    let corner = (
        -(width as f32) / 2.0 / k,
        -high / 2.0 - height as f32 / 2.0 / k,
    );
    draw(&pen.ops, width, height, k, corner)
}

/// A photograph: the place in its season with the moment in it, around
/// `photo`, `width` by `height` dots.
pub fn photograph(
    season: Season,
    moment: &Frame<'_>,
    photo: &Photo,
    width: u32,
    height: u32,
) -> Pixmap {
    let (width, height) = (width.max(1), height.max(1));
    let night = moment.stage.night > 0.5;
    let mut sheet = ground(season, night, photo, width, height);
    // Nobody is in it by half.
    let (left, top, right, foot) = edges(photo, width, height);
    let mut moment = moment.clone();
    for who in 0..harbour::cast::RESIDENTS.len() {
        let being = &mut moment.stage.beings[who].0;
        let (x, y) = (being[Part::X as usize], being[Part::Y as usize]);
        let y = y - being[Part::Lift as usize];
        let within = x > left + 26.0 && x < right - 26.0 && y - 118.0 > top && y - 40.0 < foot;
        if !within {
            being[Part::Show as usize] = 0.0;
        }
    }
    let gone = |who: Actor| moment.stage.get(who).get(Part::Show) < 0.01;
    let moods = moment.moods.iter().filter(|it| !gone(it.what.0));
    moment.moods = moods.copied().collect();
    let strings = moment
        .strings
        .iter()
        .filter(|it| !gone(it.0) && !gone(it.1));
    moment.strings = strings.copied().collect();
    figures(&mut sheet, season, &moment, photo, 1.0);
    sheet
}

/// The whole harbour as it stands today, painted as a wide keepsake picture.
pub fn postcard(
    season: Season,
    placed: &[(usize, usize)],
    marks: &[&str],
    width: u32,
    height: u32,
) -> Pixmap {
    let (width, height) = (width.max(1), height.max(1));
    let stage = harbour::play::Stage::morning(placed, marks);
    let moment = harbour::play::Timeline::still(stage);
    let frame = moment.at(0.0);
    let photo = Photo {
        at: 0.0,
        x: harbour::cast::WIDE / 2.0,
        y: harbour::cast::HIGH / 2.0,
        width: harbour::cast::WIDE,
    };
    let mut sheet = ground(season, false, &photo, width, height);
    figures(&mut sheet, season, &frame, &photo, 1.0);
    sheet
}

/// The place of a photograph, with nobody in it.
pub fn ground(season: Season, night: bool, photo: &Photo, width: u32, height: u32) -> Pixmap {
    let (width, height) = (width.max(1), height.max(1));
    let (left, top, right, foot) = edges(photo, width, height);
    let mut pen = Pen::new();
    place(
        &mut pen,
        season,
        night,
        left.min(-60.0),
        right.max(harbour::cast::WIDE + 60.0),
        top.min(0.0),
        foot.max(harbour::cast::HIGH),
    );
    let mut sheet = Pixmap::new(width, height).expect("a sheet has a size");
    expose(&mut sheet, pen, photo);
    sheet
}

/// Everyone and everything of `moment`, `t` seconds on, on a photograph's
/// place.
pub fn figures(sheet: &mut Pixmap, season: Season, moment: &Frame<'_>, photo: &Photo, t: f32) {
    let mut pen = Pen::new();
    frame(&mut pen, season, moment, t);
    expose(sheet, pen, photo);
}

fn edges(photo: &Photo, width: u32, height: u32) -> (f32, f32, f32, f32) {
    let half = (
        photo.width / 2.0,
        photo.width * height as f32 / width as f32 / 2.0,
    );
    let (left, top) = (photo.x - half.0, photo.y - half.1);
    (left, top, photo.x + half.0, photo.y + half.1)
}

/// What of `pen` is within the picture, drawn on it.
fn expose(sheet: &mut Pixmap, mut pen: Pen, photo: &Photo) {
    let (left, top, right, foot) = edges(photo, sheet.width(), sheet.height());
    pen.ops.retain(|op| {
        let (l, t, r, b) = match op {
            Op::Fill { path, .. } | Op::Stroke { path, .. } => path.bounds(),
            Op::Glow { x, y, r, .. } => (x - r, y - r, x + r, y + r),
        };
        r > left - 8.0 && l < right + 8.0 && b > top - 8.0 && t < foot + 8.0
    });
    let k = sheet.width() as f32 / photo.width;
    draw_on(sheet, &pen.ops, k, (left, top));
}

#[cfg(test)]
mod tests;
