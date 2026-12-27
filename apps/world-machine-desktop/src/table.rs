//! What a player does with the harbour in front of them, whatever draws it:
//! what is under the finger, where a thing in the hand may go, where the
//! harbour is looked at from, and everything in it that moves.

use crate::game::{Game, Phase};
use crate::text;
use harbour::cast::{Actor, HIGH, SPOTS, THINGS, WIDE};
use harbour::play::{Mood, Part, Shown, Sound};
use harbour::{scenes, Tongue};
use harbour_art::SEA;
use std::sync::OnceLock;
use world_paint::{hex, Colour, Path, Pen, Seg};

/// How far the hand goes before a press is a drag, in the window's points.
const DRAG: f32 = 6.0;
/// The least of the harbour that is looked at at once: what is smaller than
/// this makes it can no longer be made out.
const LEAST: f32 = 740.0;

/// How the harbour sits in the window: all of it, as large as it goes,
/// with more shore at the sides or more sky and sea where there is room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    pub scale: f32,
    /// The harbour's own coordinates at the window's corners.
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub foot: f32,
}

impl Fit {
    pub fn new(width: f32, height: f32) -> Self {
        Self::across(width, height, WIDE, WIDE / 2.0)
    }

    /// As much of it as can still be made out in a window as narrow as a
    /// telephone, around `pan`.
    pub fn part(width: f32, height: f32, pan: f32) -> Self {
        let across = (WIDE * width / height / 1.2).clamp(LEAST, WIDE);
        Self::across(width, height, across, pan)
    }

    fn across(width: f32, height: f32, across: f32, pan: f32) -> Self {
        let scale = (width / across).min(height / HIGH).max(0.05);
        let (wide, high) = (width / scale, height / scale);
        let left = if wide < WIDE {
            (pan - wide / 2.0).clamp(0.0, WIDE - wide)
        } else {
            (WIDE - wide) / 2.0
        };
        // Spare height is mostly sky.
        let top = (HIGH - high) * 0.7;
        Self {
            scale,
            left,
            top,
            right: left + wide,
            foot: top + high,
        }
    }

    /// Whether some of the harbour is out of sight at the sides.
    pub fn narrow(&self) -> bool {
        self.right - self.left < WIDE - 1.0
    }

    /// The same window looking at less of the harbour, `zoom` times as near,
    /// as much around `about` as there is.
    pub fn closer(&self, zoom: f32, about: (f32, f32)) -> Self {
        let wide = (self.right - self.left) / zoom;
        let high = (self.foot - self.top) / zoom;
        let (least, most) = (self.left.min(0.0), self.right.max(WIDE));
        // At no nearer there is no play at all, and rounding must not matter.
        let left = (about.0 - wide / 2.0).min(most - wide).max(least);
        // Heads and what they say want more room than feet.
        let top = (about.1 - high * 0.55).min(self.foot - high).max(self.top);
        // A narrow window goes there from where it is, without a jump.
        let gone = ((zoom - 1.0) / 0.2).clamp(0.0, 1.0);
        let left = self.left + (left - self.left) * gone;
        Self {
            scale: self.scale * zoom,
            left,
            top,
            right: left + wide,
            foot: top + high,
        }
    }

    pub fn on_screen(&self, (x, y): (f32, f32)) -> (f32, f32) {
        ((x - self.left) * self.scale, (y - self.top) * self.scale)
    }

    pub fn in_harbour(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x / self.scale + self.left, y / self.scale + self.top)
    }
}

/// A thing in the hand.
#[derive(Clone, Copy, Debug)]
pub struct Held {
    pub thing: usize,
    /// Where it is, in the harbour.
    pub at: (f32, f32),
    /// Where it was taken, in the window.
    pub pressed: (f32, f32),
    pub down: bool,
    pub dragged: bool,
}

pub struct Table {
    pub game: Game,
    pub held: Option<Held>,
    /// The spot the thing in the hand would go to.
    pub target: Option<usize>,
    /// How near the harbour is looked at, and around where.
    pub zoom: f32,
    pub about: (f32, f32),
    /// The middle of what the tide brings.
    pub middle: f32,
    /// How near a spot a thing has to be let go of.
    pub reach: f32,
    /// Seconds, for whatever sways.
    pub t: f32,
    /// Nothing moves that does not have to.
    pub calm: bool,
    pub music: bool,
    noises: Vec<&'static str>,
}

fn half_and_high(thing: usize) -> (f32, f32) {
    static SIZES: OnceLock<Vec<(f32, f32)>> = OnceLock::new();
    SIZES.get_or_init(|| (0..THINGS.len()).map(harbour_art::size).collect())[thing]
}

/// How large a thing is on its raft: tall ones sit smaller, not to hide
/// the quay.
fn on_raft(thing: usize) -> f32 {
    let (half, high) = half_and_high(thing);
    (88.0 / high).min(66.0 / half).min(1.0)
}

impl Table {
    pub fn new(mut game: Game, calm: bool) -> Self {
        game.calm = calm;
        Self {
            game,
            held: None,
            target: None,
            zoom: 1.0,
            about: (0.0, 0.0),
            middle: 750.0,
            reach: 86.0,
            t: 0.0,
            calm,
            music: false,
            noises: Vec::new(),
        }
    }

    /// Where the raft with today's thing number `index` floats.
    pub fn raft(&self, index: usize, t: f32) -> (f32, f32) {
        let index = index as f32;
        (
            self.middle + (index - 1.0) * 190.0,
            882.0 + (t * 1.5 + index * 2.0).sin() * 3.0,
        )
    }

    /// The names of the noises made since this was last asked.
    pub fn take_noises(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.noises)
    }

    // ---- the hand ----

    pub fn let_go(&mut self) {
        self.held = None;
        self.target = None;
    }

    /// What can be picked up at `at`, the nearest to the front first. A pot of
    /// jam is a few dots high on a telephone, so there is a `least` that a
    /// finger can find; on a raft, as much as for the tallest.
    fn under(&self, (x, y): (f32, f32)) -> Option<usize> {
        let within = |thing: usize, (left, foot): (f32, f32), size: f32, least: f32, below: f32| {
            let (half, high) = half_and_high(thing);
            (x - left).abs() < (half * size).max(30.0) + 10.0
                && y < foot + below
                && y > foot - (high * size).max(least) - 12.0
        };
        for (index, thing) in self.game.harbour().offer().into_iter().enumerate() {
            let (left, foot) = self.raft(index, self.t);
            if (x - left).abs() < 74.0 && y > foot - 14.0 && y < foot + 40.0 {
                return Some(thing);
            }
            if within(thing, (left, foot), on_raft(thing), 88.0, 14.0) {
                return Some(thing);
            }
        }
        let frame = self.game.frame();
        let standing = self.game.harbour().standing().into_iter();
        standing
            .map(|(thing, _)| {
                let being = frame.stage.get(Actor::thing(thing));
                (thing, (being.get(Part::X), being.get(Part::Y)))
            })
            .filter(|(thing, foot)| within(*thing, *foot, 1.0, 56.0, 12.0))
            .max_by(|a, b| a.1 .1.total_cmp(&b.1 .1))
            .map(|(thing, _)| thing)
    }

    /// Where `thing` stands, if it does.
    pub fn stands(&self, thing: usize) -> Option<usize> {
        let standing = self.game.harbour().standing();
        standing
            .into_iter()
            .find(|(other, _)| *other == thing)
            .map(|(_, spot)| spot)
    }

    /// The spots `thing` may go to, from left to right.
    pub fn free(&self, thing: usize) -> Vec<usize> {
        let harbour = self.game.harbour();
        let from = self.stands(thing);
        let mut free: Vec<_> = (0..SPOTS.len())
            .filter(|spot| Some(*spot) != from && harbour.room(*spot, Some(thing)))
            .collect();
        free.sort_by(|a, b| SPOTS[*a].x.total_cmp(&SPOTS[*b].x));
        free
    }

    pub fn aim(&mut self) {
        let Some(held) = self.held else { return };
        let (x, y) = held.at;
        let near = |spot: usize| {
            let spot = &SPOTS[spot];
            // A thing in the hand is held by its middle.
            ((spot.x - x) / 1.5).hypot(spot.y - y - 24.0)
        };
        self.target = self
            .free(held.thing)
            .into_iter()
            .filter(|spot| near(*spot) < self.reach)
            .min_by(|a, b| near(*a).total_cmp(&near(*b)));
    }

    fn pick(&mut self, thing: usize, at: (f32, f32), pressed: (f32, f32), down: bool) {
        self.noises.push("lift");
        self.held = Some(Held {
            thing,
            at,
            pressed,
            down,
            dragged: false,
        });
        self.aim();
    }

    /// Lets go of the thing where it is: at a spot, over the sea, or
    /// nowhere, and then it goes back where it was.
    pub fn drop_here(&mut self) {
        let Some(held) = self.held else { return };
        let target = self.target;
        self.let_go();
        if let Some(spot) = target {
            if let Err(error) = self.game.put(held.thing, spot) {
                eprintln!("world-machine: {error}");
            }
        } else if self.stands(held.thing).is_some() && self.over_sea(&held) {
            self.give_back(held.thing);
        }
    }

    /// Whether what is in the hand would be given back to the sea.
    pub fn over_sea(&self, held: &Held) -> bool {
        held.at.1 > SEA + 24.0
    }

    pub fn give_back(&mut self, thing: usize) {
        self.let_go();
        self.noises.push("wave");
        if let Err(error) = self.game.give_back(thing) {
            eprintln!("world-machine: {error}");
        }
    }

    /// A press on the harbour at `at`, which is `on` in the window; whether
    /// there was anything for it to do.
    pub fn press(&mut self, at: (f32, f32), on: (f32, f32)) -> bool {
        if !self.game.open() {
            // A press anywhere hurries the night along, never a scene.
            let hurries = matches!(self.game.phase(), Phase::Quiet | Phase::Dusk | Phase::Dawn);
            if hurries {
                self.game.go_on();
            }
            return hurries;
        }
        let under = self.under(at);
        let Some(held) = self.held else {
            if let Some(thing) = under {
                self.pick(thing, at, on, true);
            }
            return under.is_some();
        };
        self.held = Some(Held {
            at,
            down: true,
            pressed: on,
            ..held
        });
        self.aim();
        match under.filter(|other| *other != held.thing && self.target.is_none()) {
            Some(other) => self.pick(other, at, on, true),
            None => self.drop_here(),
        }
        true
    }

    /// The hand has gone to `at`, which is `on` in the window. What it holds
    /// is held `lift` above a finger, which would hide it.
    pub fn moved(&mut self, at: (f32, f32), on: (f32, f32), lift: f32) {
        let Some(held) = &mut self.held else { return };
        if held.down && (on.0 - held.pressed.0).hypot(on.1 - held.pressed.1) > DRAG {
            held.dragged = true;
        }
        held.at = (at.0, at.1 - if held.dragged { lift } else { 0.0 });
        self.aim();
    }

    /// The press is over. One that never moved leaves the thing in the hand,
    /// for a second press to put down.
    pub fn lifted(&mut self) {
        let Some(held) = &mut self.held else { return };
        held.down = false;
        if held.dragged {
            self.drop_here();
        }
    }

    /// Takes thing number `index`: the tide's first, then those standing.
    pub fn take_number(&mut self, index: usize) {
        let harbour = self.game.harbour();
        let mut all = harbour.offer();
        all.extend(harbour.standing().iter().map(|(thing, _)| *thing));
        if let Some(thing) = all.get(index) {
            self.take(*thing);
        }
    }

    /// Takes `thing` without a mouse, and points it at the first spot.
    pub fn take(&mut self, thing: usize) {
        if self.game.open() {
            self.pick(thing, (750.0, 900.0), (0.0, 0.0), false);
            self.target = None;
            self.turn_to(1);
        }
    }

    /// The next free spot along, for the thing in the hand.
    pub fn turn_to(&mut self, by: isize) {
        let Some(held) = self.held else { return };
        let free = self.free(held.thing);
        if free.is_empty() {
            return;
        }
        let now = free.iter().position(|spot| Some(*spot) == self.target);
        let next = match now {
            Some(now) => (now as isize + by).rem_euclid(free.len() as isize) as usize,
            None if by > 0 => 0,
            None => free.len() - 1,
        };
        let spot = &SPOTS[free[next]];
        self.target = Some(free[next]);
        self.held = Some(Held {
            at: (spot.x, spot.y - 40.0),
            ..held
        });
    }

    // ---- time ----

    /// Lets `seconds` go by in a window that shows `whole`, and tells what
    /// is heard in them.
    pub fn tick(&mut self, seconds: f32, whole: Fit) -> Vec<Sound> {
        self.t += seconds;
        self.look(seconds, whole);
        let heard = self.game.tick(seconds);
        for sound in &heard {
            if let Sound::Music(on) = sound {
                self.music = *on;
            }
        }
        if !self.game.open() {
            self.let_go();
        }
        heard
    }

    /// Where a scene that is playing is looked at from: how near, and what.
    pub fn aimed(&self, whole: Fit) -> Option<(f32, (f32, f32))> {
        let (x, y, width) = self.game.close().filter(|_| !self.calm)?;
        // A small window has more to gain.
        let most = (1.4 / whole.scale).clamp(1.75, 2.4);
        // And no room to spare for what is around it.
        let around = if whole.narrow() { 1.05 } else { 1.7 };
        let zoom = (whole.right - whole.left) / (width * around);
        Some((zoom.clamp(1.2, most), (x, y)))
    }

    /// Moves in on what is happening, and back out when it is over.
    fn look(&mut self, seconds: f32, whole: Fit) {
        let aimed = self.aimed(whole);
        let step = 1.0 - (-2.6 * seconds).exp();
        if let Some((_, about)) = aimed {
            if self.zoom < 1.02 {
                self.about = about;
            }
            self.about.0 += (about.0 - self.about.0) * step;
            self.about.1 += (about.1 - self.about.1) * step;
        }
        let zoom = aimed.map_or(1.0, |(zoom, _)| zoom);
        self.zoom += (zoom - self.zoom) * step;
        if (self.zoom - zoom).abs() < 0.002 {
            self.zoom = zoom;
        }
    }

    /// How the harbour sits in the window at this moment.
    pub fn view(&self, whole: Fit) -> Fit {
        whole.closer(self.zoom, self.about)
    }

    // ---- what is shown ----

    /// Words over the harbour, when there is something to say.
    pub fn strip(&self, tongue: Tongue) -> Option<&'static str> {
        let harbour = self.game.harbour();
        match self.game.phase() {
            Phase::Quiet if !self.game.lively() => {
                self.game.hint().map(|scene| text::clue(tongue, scene))
            }
            Phase::Morning if harbour.day() == 1 && harbour.season() == 1 => {
                let words = if self.held.is_some() {
                    text::WHERE
                } else if harbour.bottle().is_some() {
                    text::FIRST_BOTTLE
                } else {
                    text::FIRST_DAY
                };
                Some(words.of(tongue))
            }
            Phase::Morning if harbour.bottle().is_some() => Some(text::WASHED_UP.of(tongue)),
            Phase::Last => Some(text::LAST_NIGHT.of(tongue)),
            Phase::Sent(_) if self.game.lively() => Some(text::FROM_A_FRIEND.of(tongue)),
            _ => None,
        }
    }

    /// Everything that moves, in the harbour's own coordinates, from `left`
    /// to `right` and down to `foot`. Nothing is offered while it is
    /// `covered`.
    pub fn moving(&self, (left, right, foot): (f32, f32, f32), covered: bool) -> Pen {
        let mut pen = Pen::new();
        let season = self.game.season();
        let mut frame = self.game.frame();
        let night = frame.stage.night;
        harbour_art::water(&mut pen, night, self.t, left, right, foot);
        let open = self.game.open() && !covered;
        let held = self.held.filter(|_| open);
        if let Some(held) = held {
            for spot in self.free(held.thing) {
                let chosen = self.target == Some(spot);
                let colour = hex(if chosen { 0xd9503f } else { 0xfbf5e6 });
                let beat = 0.72 + 0.22 * (self.t * 5.0).sin();
                let spot = &SPOTS[spot];
                dashes(&mut pen, spot.x, spot.y + 2.0, chosen, colour.fade(beat));
            }
            // It is in the hand, not where it stood.
            let being = &mut frame.stage.beings[Actor::thing(held.thing).index()];
            being.0[Part::Show as usize] = 0.0;
        }
        // What is on people's minds, now and then.
        let mut minds = Vec::new();
        let beat = (self.game.morning() - 1.2).rem_euclid(11.0);
        if open && self.held.is_none() && self.game.morning() > 1.2 && (beat < 7.0 || self.calm) {
            let age = if self.calm {
                1.0
            } else {
                beat.min((7.0 - beat) * 1.2)
            };
            for (who, things) in self.game.minds() {
                let who = Actor::resident(who);
                let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
                minds.push(((x + 10.0, y - 10.0), things, age));
            }
        }
        let ears = held.map_or(Vec::new(), |held| self.ears(held.thing, frame.at));
        frame.moods.extend(ears.iter());
        harbour_art::frame(&mut pen, season, &frame, self.t);
        for (at, things, age) in minds {
            harbour_art::thought(&mut pen, at, &things, age);
        }
        for line in &frame.lines {
            let (who, _) = line.what;
            let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
            pen.poly(
                &[(x - 7.0, y - 13.0), (x + 7.0, y - 13.0), (x, y - 1.0)],
                hex(0xfbf5e6),
            );
        }
        if self.game.open() {
            self.rafts(&mut pen, night);
        }
        if !self.calm {
            harbour_art::air(&mut pen, season, night, self.t, left, right);
        }
        if let Some(held) = held {
            let (_, high) = half_and_high(held.thing);
            let (x, y) = held.at;
            let how = harbour_art::Still {
                t: self.t,
                lift: 40.0,
                night,
                ..Default::default()
            };
            pen.at((x, y + high * 0.5), |pen| {
                pen.turn((self.t * 6.0).sin() * 0.03);
                pen.scale(1.06, 1.06);
                harbour_art::thing(pen, held.thing, how);
            });
        }
        pen
    }

    /// Whoever it would mean something to pricks up their ears.
    fn ears(&self, thing: usize, now: f32) -> Vec<Shown<(Actor, Mood)>> {
        let comes = |spot| self.game.harbour().comes_of(thing, spot);
        let Some((spot, (scene, at))) = self.target.and_then(|spot| Some((spot, comes(spot)?)))
        else {
            return Vec::new();
        };
        let scene = &scenes()[scene];
        let ear = |who: usize, mood: Mood| Shown {
            start: now - 1.0,
            end: now + 9.0,
            what: (Actor::resident(who), mood),
        };
        match scene.carrier() {
            // They have somewhere else in mind for it.
            Some(who) if at != spot => vec![ear(who, Mood::Idea)],
            _ => {
                let near = scene.who.iter().take(2);
                near.map(|who| ear(*who, Mood::Surprise)).collect()
            }
        }
    }

    /// What the tide has brought, afloat.
    fn rafts(&self, pen: &mut Pen, night: f32) {
        for (index, thing) in self.game.harbour().offer().into_iter().enumerate() {
            let (x, y) = self.raft(index, self.t);
            pen.oval(x, y + 14.0, 70.0, 9.0, hex(0x0f3f55).fade(0.4));
            pen.card(x - 56.0, y - 5.0, 112.0, 17.0, 4.0, hex(0xa97f54));
            for plank in 0..4 {
                let x = x - 56.0 + 28.0 * plank as f32;
                pen.rect(x, y - 5.0, 2.0, 17.0, hex(0x4c3530).fade(0.27));
            }
            pen.rect(x - 62.0, y + 11.0, 124.0, 2.5, hex(0xd9eef2).fade(0.66));
            if self.game.harbour().bottle() == Some(thing) {
                // It came with a bottle.
                pen.at((x + 50.0, y - 2.0), |pen| {
                    pen.scale(0.75, 0.75);
                    pen.turn(0.12 + (self.t * 1.3).sin() * 0.06);
                    let bottle = harbour::cast::thing_named("bottle").expect("it is a thing");
                    harbour_art::thing(pen, bottle, harbour_art::Still::default());
                });
            }
            if self.held.is_some_and(|held| held.thing == thing) {
                continue;
            }
            let how = harbour_art::Still {
                t: self.t,
                night,
                ..Default::default()
            };
            pen.at((x, y - 3.0), |pen| {
                let size = on_raft(thing);
                pen.scale(size, size);
                pen.turn((self.t * 1.5 + index as f32 * 2.0).sin() * 0.02);
                harbour_art::thing(pen, thing, how);
            });
        }
    }
}

fn dashes(pen: &mut Pen, x: f32, y: f32, chosen: bool, colour: Colour) {
    let (rx, ry) = if chosen { (66.0, 16.0) } else { (60.0, 14.0) };
    let at = |step: f32| {
        let (s, c) = (step / 48.0 * std::f32::consts::TAU).sin_cos();
        (x + rx * c, y + ry * s)
    };
    let mut path = Path::default();
    for dash in 0..16 {
        let from = dash as f32 * 3.0;
        path.0.push(Seg::Move(at(from)));
        path.0.push(Seg::Line(at(from + 0.9)));
        path.0.push(Seg::Line(at(from + 1.8)));
    }
    pen.stroke(path, if chosen { 4.0 } else { 3.2 }, colour);
}

#[cfg(test)]
mod tests {
    use super::*;
    use harbour::Harbour;

    fn table() -> Table {
        Table::new(Game::new(Harbour::new(3)), true)
    }

    #[test]
    fn the_whole_harbour_is_in_any_window() {
        for (width, height) in [(1280.0, 800.0), (900.0, 900.0), (2200.0, 700.0)] {
            let fit = Fit::new(width, height);
            for corner in [(0.0, 0.0), (WIDE, HIGH)] {
                let at = fit.on_screen(corner);
                assert!(at.0 > -0.5 && at.0 < width + 0.5);
                assert!(at.1 > -0.5 && at.1 < height + 0.5);
                let back = fit.in_harbour(at);
                assert!((back.0 - corner.0).abs() < 0.1 && (back.1 - corner.1).abs() < 0.1);
                // However near, nothing beyond the window's edge is shown.
                let near = fit.closer(1.75, corner);
                assert!(near.left >= fit.left - 0.1 && near.right <= fit.right + 0.1);
                assert!(near.top >= fit.top - 0.1 && near.foot <= fit.foot + 0.1);
                let same = fit.closer(1.0, corner);
                assert!((same.left - fit.left).abs() < 0.1 && (same.top - fit.top).abs() < 0.1);
            }
        }
        // Any size a window can be dragged to.
        for width in (760..2600).step_by(7) {
            for height in [500.0, 777.0, 1131.0] {
                Fit::new(width as f32, height).closer(1.0, (0.0, 0.0));
            }
        }
    }

    #[test]
    fn a_narrow_window_shows_a_part_and_a_wide_one_all_of_it() {
        let whole = Fit::new(1280.0, 800.0);
        assert!(!whole.narrow() && whole.left <= 0.0 && whole.right >= WIDE);
        assert_eq!(Fit::part(1280.0, 800.0, 100.0), whole);
        let phone = Fit::part(390.0, 844.0, 0.0);
        assert!(phone.narrow() && phone.left == 0.0 && phone.right >= LEAST - 1.0);
        assert!((Fit::part(390.0, 844.0, WIDE).right - WIDE).abs() < 0.1);
        let at = (321.0, 456.0);
        for fit in [whole, phone, phone.closer(1.8, (700.0, 600.0))] {
            let back = fit.in_harbour(fit.on_screen(at));
            assert!((back.0 - at.0).abs() < 0.01 && (back.1 - at.1).abs() < 0.01);
        }
        assert_eq!(phone.closer(1.0, (700.0, 600.0)).left, phone.left);
    }

    #[test]
    fn a_thing_is_dragged_from_its_raft_to_a_spot() {
        let mut table = table();
        let thing = table.game.harbour().offer()[1];
        let from = table.raft(1, 0.0);
        assert!(table.press(from, (0.0, 0.0)));
        assert_eq!(table.held.map(|held| held.thing), Some(thing));
        let spot = &SPOTS[4];
        table.moved((spot.x, spot.y - 24.0), (100.0, 0.0), 0.0);
        assert_eq!(table.target, Some(4));
        table.lifted();
        assert!(table.held.is_none() && table.game.harbour().done());
        assert_eq!(table.take_noises(), ["lift"]);
    }

    #[test]
    fn the_smallest_thing_on_a_raft_is_as_easy_to_take_as_the_tallest() {
        let mut small = 0;
        for seed in 0..60 {
            let mut table = Table::new(Game::new(Harbour::new(seed)), true);
            for (index, thing) in table.game.harbour().offer().into_iter().enumerate() {
                let (x, foot) = table.raft(index, 0.0);
                small += usize::from(half_and_high(thing).1 < 60.0);
                for beside in [-36.0, 0.0, 36.0] {
                    table.press((x + beside, foot - 90.0), (0.0, 0.0));
                    assert_eq!(table.held.map(|held| held.thing), Some(thing));
                    table.let_go();
                }
            }
        }
        assert!(small > 0, "nothing small came");
    }

    #[test]
    fn a_press_that_does_not_move_waits_for_a_second_and_the_sky_takes_nothing() {
        let mut table = table();
        assert!(!table.press((700.0, 60.0), (0.0, 0.0)));
        let from = table.raft(0, 0.0);
        table.press(from, (0.0, 0.0));
        table.lifted();
        assert!(table.held.is_some());
        table.press((700.0, 60.0), (0.0, 0.0));
        assert!(table.held.is_none() && table.game.open());
    }

    #[test]
    fn every_spot_can_be_reached_without_a_mouse() {
        let mut table = table();
        table.take_number(0);
        let mut met: Vec<_> = (0..SPOTS.len())
            .filter_map(|_| {
                table.turn_to(1);
                table.target
            })
            .collect();
        met.sort_unstable();
        met.dedup();
        assert_eq!(met.len(), SPOTS.len());
        table.drop_here();
        assert!(table.game.harbour().done());
    }
}
