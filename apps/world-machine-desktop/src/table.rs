//! What a player does with the harbour in front of them, whatever draws it:
//! what is under the finger, where a thing in the hand may go, where the
//! harbour is looked at from, and everything in it that moves.

use crate::game::{Game, Phase};
use crate::text;
use harbour::cast::{Actor, HIGH, SPOTS, THINGS, WIDE};
use harbour::play::{Frame, Mood, Part, Pose, Sound, Stage};
use harbour::Tongue;
use std::sync::OnceLock;
use world_paint::{hex, Colour, Path, Pen, Seg};

/// How far the hand goes before a press is a drag, in the window's points.
const DRAG: f32 = 6.0;
/// The least of the harbour that is looked at at once: what is smaller than
/// this makes it can no longer be made out.
const LEAST: f32 = 640.0;
/// The least and the most a narrow window looks at while things happen.
const NARROW: (f32, f32) = (480.0, 860.0);
/// How much nearer than a wide window a narrow one goes to the same thing.
const NEARER: f32 = 0.84;
/// How much nearer than all of it a wide window looks.
pub const NEAR: f32 = 1.6;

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
    /// As much of it as can still be made out in a window as narrow as a
    /// telephone, around `pan`.
    pub fn part(width: f32, height: f32, pan: f32) -> Self {
        let width = if width.is_finite() {
            width.max(1.0)
        } else {
            1.0
        };
        let height = if height.is_finite() {
            height.max(1.0)
        } else {
            1.0
        };
        let across = (WIDE * width / height / 1.2).clamp(LEAST, WIDE);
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

    /// The harbour around `eye` in a window of this size.
    fn seen((width, height): (f32, f32), eye: Eye) -> Self {
        let width = if width.is_finite() {
            width.max(1.0)
        } else {
            1.0
        };
        let height = if height.is_finite() {
            height.max(1.0)
        } else {
            1.0
        };
        let across = eye.across.max(1.0);
        let scale = (width / across).max(1e-4);
        let high = height / scale;
        let left = if across < WIDE {
            (eye.x - across / 2.0).clamp(0.0, WIDE - across)
        } else {
            (WIDE - across) / 2.0
        };
        let top = if high < HIGH {
            (eye.y - high * 0.52).clamp(0.0, HIGH - high)
        } else {
            (HIGH - high) * 0.7
        };
        let top = top + high * eye.low;
        Self {
            scale,
            left,
            top,
            right: left + across,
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

/// Where the harbour is looked at from.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Eye {
    x: f32,
    y: f32,
    /// How much is seen from one side to the other.
    across: f32,
    /// How much of the window is spoken for at its foot.
    low: f32,
}

/// What a finger or a mouse did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Down,
    Moved,
    Up,
    Lost,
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

/// Somebody who has seen where the thing in the hand might go.
#[derive(Clone, Copy, Debug)]
struct Heed {
    who: Actor,
    /// What it is that is held, and where.
    thing: usize,
    spot: usize,
    /// Whether putting `thing` at `spot` leads to an unseen scene.
    scene: bool,
    /// How much they mind, from not at all to 1, and for how long they have.
    much: f32,
    since: f32,
}

pub struct Table {
    pub game: Game,
    pub held: Option<Held>,
    /// The spot the thing in the hand would go to.
    pub target: Option<usize>,
    heeds: Vec<Heed>,
    size: (f32, f32),
    eye: Eye,
    /// Where the middle of a narrow window is, along the harbour.
    pan: f32,
    /// Where the harbour itself was taken hold of, and where it was then.
    grab: Option<(f32, f32)>,
    finger: (f32, f32),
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
        let mut table = Self {
            game,
            held: None,
            target: None,
            heeds: Vec::new(),
            size: (0.0, 0.0),
            eye: Eye {
                x: 0.0,
                y: 0.0,
                across: WIDE,
                low: 0.0,
            },
            pan: 700.0,
            grab: None,
            finger: (0.0, 0.0),
            t: 0.0,
            calm,
            music: false,
            noises: Vec::new(),
        };
        table.resize((1280.0, 800.0));
        table
    }

    // ---- where it is looked at from ----

    /// The window is this large now.
    pub fn resize(&mut self, size: (f32, f32)) {
        if !size.0.is_finite() || !size.1.is_finite() || size.0 < 1.0 || size.1 < 1.0 {
            return;
        }
        if self.size != size {
            self.size = size;
            self.eye = self.rest();
        }
    }

    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    /// How the harbour sits in the window when nothing is happening.
    pub fn whole(&self) -> Fit {
        Fit::part(self.size.0, self.size.1, self.pan)
    }

    /// How it sits in it at this moment.
    pub fn view(&self) -> Fit {
        Fit::seen(self.size, self.eye)
    }

    /// All of the harbour there is ever to be seen, at the scale it is seen
    /// at when nothing happens.
    pub fn around(&self) -> Fit {
        let whole = self.whole();
        let below = if whole.narrow() {
            400.0
        } else {
            HIGH * self.low()
        };
        Fit {
            left: whole.left.min(0.0),
            top: whole.top.min(0.0),
            right: whole.right.max(WIDE),
            foot: whole.foot.max(HIGH) + below,
            ..whole
        }
    }

    /// The largest it is ever shown.
    pub fn nearest(&self) -> f32 {
        let whole = self.whole();
        if whole.narrow() {
            self.size.0 / NARROW.0
        } else {
            whole.scale * NEAR
        }
    }

    /// How much of the window the words after a chain take up.
    fn low(&self) -> f32 {
        if self.whole().narrow() {
            0.17
        } else {
            (150.0 / self.size.1 - 0.1).clamp(0.0, 0.25)
        }
    }

    fn rest(&self) -> Eye {
        let whole = self.whole();
        Eye {
            x: (whole.left + whole.right) / 2.0,
            y: HIGH / 2.0,
            across: whole.right - whole.left,
            low: 0.0,
        }
    }

    fn goal(&self) -> Eye {
        let (rest, narrow) = (self.rest(), self.whole().narrow());
        let done = *self.game.phase() == Phase::Done;
        let low = if done { self.low() } else { 0.0 };
        match self.game.close() {
            // Nothing moves that does not have to, but it has to be in sight.
            Some((x, ..)) if self.calm && narrow => Eye { x, low, ..rest },
            Some((x, y, wide)) if !self.calm => {
                let (least, most) = if narrow {
                    NARROW
                } else {
                    (rest.across / NEAR, rest.across)
                };
                Eye {
                    x,
                    y,
                    across: (if narrow { wide * NEARER } else { wide }).clamp(least, most),
                    low,
                }
            }
            _ => Eye { low, ..rest },
        }
    }

    /// Moves in on what is happening, and back out when it is over.
    fn look(&mut self, seconds: f32) {
        let goal = self.goal();
        let quick = if self.grab.is_some() || self.held.is_some() {
            14.0
        } else if self.whole().narrow() {
            4.6
        } else {
            3.2
        };
        let step = 1.0 - (-quick * seconds).exp();
        let near = |to: f32, from: &mut f32, enough: f32| {
            *from += (to - *from) * step;
            if (to - *from).abs() < enough {
                *from = to;
            }
        };
        near(goal.x, &mut self.eye.x, 0.4);
        near(goal.y, &mut self.eye.y, 0.4);
        near(goal.across, &mut self.eye.across, 0.6);
        near(goal.low, &mut self.eye.low, 0.001);
        if self.game.close().is_some() {
            // A narrow window is where it all was when it is over.
            self.go(self.eye.x);
        }
    }

    /// Whether it is on its way somewhere.
    pub fn moves(&self) -> bool {
        self.eye != self.goal()
    }

    /// Shows another part of the harbour, if it is not all in sight.
    fn go(&mut self, pan: f32) {
        self.pan = pan;
        let whole = self.whole();
        if whole.narrow() {
            self.pan = (whole.left + whole.right) / 2.0;
        }
    }

    /// What the hand holds near an edge brings more of the quay in.
    fn edge(&mut self, seconds: f32) {
        let dragged = self.held.is_some_and(|held| held.down && held.dragged);
        let edge = self.size.0 * 0.16;
        let by = (self.finger.0 - self.size.0 + edge).max(0.0) - (edge - self.finger.0).max(0.0);
        if !dragged || by == 0.0 || !self.whole().narrow() {
            return;
        }
        self.go(self.pan + by / edge * 620.0 * seconds);
        let (x, _) = self.view().in_harbour(self.finger);
        if let Some(held) = &mut self.held {
            held.at.0 = x;
        }
        self.aim();
    }

    /// Where the raft with today's thing number `index` floats.
    pub fn raft(&self, index: usize, t: f32) -> (f32, f32) {
        let view = self.view();
        let middle = if self.whole().narrow() {
            (view.left + view.right) / 2.0
        } else {
            WIDE / 2.0
        };
        let index = index as f32;
        (
            middle + (index - 1.0) * 190.0,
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

    /// What can be picked up at `at`. A pot of jam is a few dots high on a
    /// telephone, so there is as much for a finger to find as for the
    /// tallest.
    fn under(&self, (x, y): (f32, f32)) -> Option<usize> {
        let offer = self.game.harbour().offer().into_iter().enumerate();
        offer
            .map(|(index, thing)| (self.raft(index, self.t), thing))
            .find(|((left, foot), thing)| {
                let (half, _) = half_and_high(*thing);
                let wide = (half * on_raft(*thing) + 10.0).max(74.0);
                (x - left).abs() < wide && y > foot - 112.0 && y < foot + 40.0
            })
            .map(|(_, thing)| thing)
    }

    fn aim(&mut self) {
        let Some(held) = self.held else { return };
        let (x, y) = held.at;
        let near = |spot: usize| {
            let spot = &SPOTS[spot];
            // A thing in the hand is held by its middle.
            ((spot.x - x) / 1.5).hypot(spot.y - y - 24.0)
        };
        // A finger is not as sure of itself as a mouse.
        let reach = if self.whole().narrow() { 106.0 } else { 88.0 };
        self.target = (0..SPOTS.len())
            .filter(|spot| near(*spot) < reach)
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

    /// Lets go of the thing where it is: at a spot, or nowhere, and then it
    /// goes back to its raft.
    pub fn drop_here(&mut self) {
        let Some(held) = self.held else { return };
        let target = self.target;
        self.let_go();
        if let Some(spot) = target {
            if let Err(error) = self.game.put(held.thing, spot) {
                eprintln!("world-machine: {error}");
            }
        }
    }

    /// A finger or a mouse is `on` the window. A finger hides what is under
    /// it, so what it holds is held above it.
    pub fn touch(&mut self, touch: Touch, on: (f32, f32), finger: bool) {
        self.finger = on;
        let view = self.view();
        let at = view.in_harbour(on);
        match touch {
            Touch::Down => {
                if !self.press(at, on) && self.game.open() {
                    self.grab = Some((on.0, self.pan));
                }
            }
            Touch::Moved => {
                if let Some((from, pan)) = self.grab {
                    self.go(pan - (on.0 - from) / view.scale);
                }
                let lift = if finger { 46.0 / view.scale } else { 0.0 };
                self.moved(at, on, lift);
            }
            Touch::Up => {
                self.grab = None;
                self.lifted();
            }
            Touch::Lost => {
                self.grab = None;
                self.let_go();
            }
        }
    }

    /// A press on the harbour at `at`, which is `on` in the window; whether
    /// there was anything for it to do.
    fn press(&mut self, at: (f32, f32), on: (f32, f32)) -> bool {
        if !self.game.open() {
            // A press anywhere hurries the night along, never what happens.
            let hurries = matches!(self.game.phase(), Phase::Dusk | Phase::Dawn);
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
    fn moved(&mut self, at: (f32, f32), on: (f32, f32), lift: f32) {
        let Some(held) = &mut self.held else { return };
        if held.down && (on.0 - held.pressed.0).hypot(on.1 - held.pressed.1) > DRAG {
            held.dragged = true;
        }
        held.at = (at.0, at.1 - if held.dragged { lift } else { 0.0 });
        self.aim();
    }

    /// The press is over. One that never moved leaves the thing in the hand,
    /// for a second press to put down.
    fn lifted(&mut self) {
        let Some(held) = &mut self.held else { return };
        held.down = false;
        if held.dragged {
            self.drop_here();
        }
    }

    /// Takes the tide's thing number `index`.
    pub fn take_number(&mut self, index: usize) {
        if let Some(thing) = self.game.harbour().offer().get(index) {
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

    /// The next spot along, for the thing in the hand.
    pub fn turn_to(&mut self, by: isize) {
        let Some(held) = self.held else { return };
        let mut all: Vec<_> = (0..SPOTS.len()).collect();
        all.sort_by(|a, b| SPOTS[*a].x.total_cmp(&SPOTS[*b].x));
        let now = all.iter().position(|spot| Some(*spot) == self.target);
        let next = match now {
            Some(now) => (now as isize + by).rem_euclid(all.len() as isize) as usize,
            None if by > 0 => 0,
            None => all.len() - 1,
        };
        let spot = &SPOTS[all[next]];
        self.target = Some(all[next]);
        self.held = Some(Held {
            at: (spot.x, spot.y - 40.0),
            ..held
        });
        self.go(spot.x);
    }

    // ---- time ----

    /// Lets `seconds` go by, and tells what is heard in them.
    pub fn tick(&mut self, seconds: f32) -> Vec<Sound> {
        self.t += seconds;
        let heard = self.game.tick(seconds);
        for sound in &heard {
            if let Sound::Music(on) = sound {
                self.music = *on;
            }
        }
        if !self.game.open() {
            self.let_go();
            self.grab = None;
        }
        self.edge(seconds);
        self.look(seconds);
        self.heed(seconds);
        heard
    }

    /// Whoever would be the first to do something about the thing in the
    /// hand where it is held looks up; the last one who did looks away.
    fn heed(&mut self, seconds: f32) {
        let held = self.held.zip(self.target).filter(|_| self.game.open());
        let now = held.and_then(|(held, spot)| {
            let same = |heed: &&Heed| (heed.thing, heed.spot) == (held.thing, spot);
            let known = self
                .heeds
                .iter()
                .find(same)
                .map(|heed| (heed.who, heed.scene));
            let (who, scene) =
                known.or_else(|| self.game.harbour().stirs_detail(held.thing, spot))?;
            Some((who, held.thing, spot, scene))
        });
        if let Some((who, thing, spot, scene)) = now {
            if !self
                .heeds
                .iter()
                .any(|it| (it.who, it.thing, it.spot) == (who, thing, spot))
            {
                self.heeds.retain(|it| it.who != who);
                let (much, since) = (0.0, 0.0);
                self.heeds.push(Heed {
                    who,
                    thing,
                    spot,
                    scene,
                    much,
                    since,
                });
            }
        }
        let calm = self.calm;
        self.heeds.retain_mut(|it| {
            let on = now.is_some_and(|(who, thing, spot, _)| {
                (who, thing, spot) == (it.who, it.thing, it.spot)
            });
            let step = if calm { 1.0 } else { seconds * 5.0 };
            it.much = (it.much + if on { step } else { -step }).clamp(0.0, 1.0);
            it.since += seconds;
            on || it.much > 0.0
        });
    }

    /// They turn to it and lean that way, and that is all: no more is given
    /// away.
    fn lean(&self, stage: &mut Stage) {
        for heed in &self.heeds {
            let being = &mut stage.beings[heed.who.index()];
            let much = heed.much * heed.much * (3.0 - 2.0 * heed.much);
            let aside = SPOTS[heed.spot].x - being.get(Part::X);
            let side = if aside < 0.0 { -1.0 } else { 1.0 };
            let part = |being: &mut harbour::play::Being, part: Part, by: f32| {
                being.0[part as usize] += by * much;
            };
            if heed.who.as_thing().is_some() {
                if !self.calm {
                    part(being, Part::Tilt, (self.t * 24.0).sin() * 0.06);
                }
                continue;
            }
            if aside.abs() > 12.0 {
                being.0[Part::Face as usize] = side;
                part(being, Part::X, side * (aside.abs() * 0.4).min(30.0));
            }
            if being.pose() == Pose::Sit || being.pose() == Pose::Peck {
                being.0[Part::Pose as usize] = 0.0;
            }
            part(being, Part::Tilt, side * 0.14);
            if !self.calm {
                let hop = (heed.since / 0.34).min(1.0) * std::f32::consts::PI;
                part(being, Part::Lift, hop.sin() * 24.0);
            }
        }
    }

    // ---- what is shown ----

    /// Words over the harbour, when there is something to say.
    pub fn strip(&self, tongue: Tongue) -> Option<String> {
        let words = match self.game.phase() {
            Phase::Chain if self.game.count() > 1 => {
                return Some(text::going(tongue, self.game.count()));
            }
            Phase::Chain if self.game.visiting().is_some_and(|(_, ours)| ours.is_none()) => {
                text::FROM_A_FRIEND
            }
            Phase::Morning if self.game.visiting().is_some() => text::YOUR_TURN,
            Phase::Morning if self.game.own().day() == 1 => text::FIRST_DAY,
            Phase::Last => text::LAST_NIGHT,
            _ => return None,
        };
        let asks = self.game.open() && self.held.is_some();
        Some(if asks { text::WHERE } else { words }.of(tongue).into())
    }

    /// Everything that moves, in the harbour's own coordinates, from `left`
    /// to `right` and down to `foot`. Nothing is offered while it is
    /// `covered`.
    pub fn moving(&self, (left, right, foot): (f32, f32, f32), covered: bool) -> Pen {
        let mut pen = Pen::new();
        let season = self.game.season();
        let mut frame = self.game.frame();
        self.lean(&mut frame.stage);
        // Whatever is in the hand, everybody watches it.
        if let Some(held) = self.held.filter(|_| self.game.open()) {
            frame.eyes = Some((held.at.0, held.at.1, None));
            for heed in self.heeds.iter().filter(|it| it.much > 0.5) {
                frame.feelings.retain(|it| it.0 != heed.who);
                frame
                    .feelings
                    .push((heed.who, if heed.scene { Mood::Idea } else { Mood::Wonder }));
            }
        }
        let night = frame.stage.night;
        harbour_art::water(&mut pen, night, self.t, left, right, foot);
        let open = self.game.open() && !covered;
        let held = self.held.filter(|_| open);
        if held.is_some() {
            for (spot, place) in SPOTS.iter().enumerate() {
                let chosen = self.target == Some(spot);
                let colour = hex(if chosen { 0xd9503f } else { 0xfbf5e6 });
                let beat = 0.72 + 0.22 * (self.t * 5.0).sin();
                dashes(&mut pen, place.x, place.y + 2.0, chosen, colour.fade(beat));
            }
        }
        harbour_art::frame(&mut pen, season, &frame, self.t);
        for line in &frame.lines {
            let (who, _) = line.what;
            let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
            pen.poly(
                &[(x - 7.0, y - 13.0), (x + 7.0, y - 13.0), (x, y - 1.0)],
                hex(0xfbf5e6),
            );
        }
        self.ticks(&mut pen, &frame);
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

    /// Three short strokes over the head of whoever has looked up.
    fn ticks(&self, pen: &mut Pen, frame: &Frame<'_>) {
        for heed in &self.heeds {
            // One thing at a time is on anybody's mind.
            if frame.moods.iter().any(|mood| mood.what.0 == heed.who) {
                continue;
            }
            let being = frame.stage.get(heed.who);
            let (x, y) = match heed.who.as_thing() {
                Some(thing) => {
                    let top = being.get(Part::Y) - being.get(Part::Lift);
                    (being.get(Part::X), top - half_and_high(thing).1 - 4.0)
                }
                None => {
                    let (x, y) = harbour_art::mouth(heed.who, being);
                    (x, y - 6.0)
                }
            };
            let much = heed.much;
            for turn in [-0.6_f32, 0.0, 0.6] {
                let (s, c) = turn.sin_cos();
                let at = |far: f32| (x + s * far, y - c * far);
                let mut path = Path::default();
                path.0.push(Seg::Move(at(4.0 + 4.0 * much)));
                path.0.push(Seg::Line(at(4.0 + 17.0 * much)));
                pen.stroke(path.clone(), 8.5, hex(0xfffaf0).fade(much));
                pen.stroke(path, 4.4, hex(0xd9503f).fade(much));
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
    fn the_whole_harbour_is_in_any_wide_window() {
        for size in [(1280.0, 800.0), (1400.0, 900.0), (2200.0, 700.0)] {
            let mut table = table();
            table.resize(size);
            let view = table.view();
            for corner in [(0.0, 0.0), (WIDE, HIGH)] {
                let at = view.on_screen(corner);
                assert!(at.0 > -0.5 && at.0 < size.0 + 0.5);
                assert!(at.1 > -0.5 && at.1 < size.1 + 0.5);
                let back = view.in_harbour(at);
                assert!((back.0 - corner.0).abs() < 0.1 && (back.1 - corner.1).abs() < 0.1);
            }
        }
    }

    #[test]
    fn a_narrow_window_shows_a_part_and_a_wide_one_all_of_it() {
        let whole = Fit::part(1280.0, 800.0, 100.0);
        assert!(!whole.narrow() && whole.left <= 0.0 && whole.right >= WIDE);
        let phone = Fit::part(390.0, 844.0, 0.0);
        assert!(phone.narrow() && phone.left == 0.0 && phone.right >= LEAST - 1.0);
        assert!((Fit::part(390.0, 844.0, WIDE).right - WIDE).abs() < 0.1);
        // Any size a window can be dragged to looks the same at rest,
        // however it is reckoned.
        let mut table = table();
        for width in (380..2600).step_by(7) {
            for height in [390.0, 500.0, 777.0, 1131.0] {
                table.resize((width as f32, height));
                let (view, whole) = (table.view(), table.whole());
                assert!((view.scale - whole.scale).abs() < 0.001);
                assert!((view.left - whole.left).abs() < 0.1, "{width} {height}");
                assert!((view.top - whole.top).abs() < 0.1, "{width} {height}");
            }
        }
    }

    /// The quay is dragged along, and no further than there is.
    #[test]
    fn a_narrow_window_is_dragged_along_the_quay() {
        let mut table = table();
        table.resize((390.0, 844.0));
        table.touch(Touch::Down, (300.0, 40.0), true);
        table.touch(Touch::Moved, (100.0, 40.0), true);
        assert!(table.whole().left > 500.0);
        table.touch(Touch::Moved, (-4000.0, 40.0), true);
        assert!((table.whole().right - WIDE).abs() < 1.0);
        table.touch(Touch::Up, (0.0, 40.0), true);
        for _ in 0..100 {
            table.tick(0.05);
        }
        assert!((table.view().right - WIDE).abs() < 1.0 && !table.moves());
        assert!(table.game.open());
    }

    /// The first who minds looks up, whoever that is, and nothing is
    /// decided by it.
    #[test]
    fn whoever_minds_looks_up_before_it_is_put_down() {
        let (mut minded, mut all) = (0, 0);
        for seed in 0..12 {
            let mut table = Table::new(Game::new(Harbour::new(seed)), false);
            let quiet = table.game.frame().stage;
            for index in 0..3 {
                table.take_number(index);
                for _ in 0..SPOTS.len() {
                    for _ in 0..12 {
                        table.tick(1.0 / 30.0);
                    }
                    let (held, spot) = (table.held.unwrap(), table.target.unwrap());
                    let who = table.game.harbour().stirs(held.thing, spot);
                    all += 1;
                    minded += usize::from(who.is_some());
                    assert_eq!(table.heeds.len(), usize::from(who.is_some()));
                    let mut stage = quiet.clone();
                    table.lean(&mut stage);
                    let same = |who: &Actor| stage.get(*who) == quiet.get(*who);
                    let moved =
                        (0..Actor::COUNT).filter(|it| stage.beings[*it] != quiet.beings[*it]);
                    assert!(moved.count() <= 1);
                    assert!(who.is_none_or(|who| who.as_thing().is_some() || !same(&who)));
                    table.turn_to(1);
                }
                table.let_go();
            }
            for _ in 0..12 {
                table.tick(1.0 / 30.0);
            }
            assert!(table.heeds.is_empty() && table.game.open());
        }
        assert!(minded * 10 > all * 8, "{minded} of {all}");
    }

    /// Everything that happens is in sight while it happens.
    #[test]
    fn a_chain_is_followed_wherever_it_goes() {
        for (size, calm) in [
            ((1280.0, 800.0), false),
            ((390.0, 844.0), false),
            ((390.0, 844.0), true),
        ] {
            for seed in 0..12 {
                let mut table = Table::new(Game::new(Harbour::new(seed)), calm);
                table.resize(size);
                let thing = table.game.harbour().offer()[seed as usize % 3];
                table.game.put(thing, seed as usize % 7).unwrap();
                let (mut out, mut all) = (0, 0);
                while *table.game.phase() == Phase::Chain {
                    table.tick(1.0 / 30.0);
                    let view = table.view();
                    assert!(view.left >= -0.1 || view.right > WIDE);
                    if let Some((x, ..)) = table.game.close() {
                        all += 1;
                        out += usize::from(x < view.left || x > view.right);
                    }
                }
                assert!(out * 10 < all, "{size:?} {seed}: {out} of {all}");
            }
        }
    }

    #[test]
    fn a_thing_is_dragged_from_its_raft_to_a_spot() {
        let mut table = table();
        let thing = table.game.harbour().offer()[1];
        let on = |table: &Table, at| table.view().on_screen(at);
        let from = on(&table, table.raft(1, 0.0));
        table.touch(Touch::Down, from, false);
        assert_eq!(table.held.map(|held| held.thing), Some(thing));
        let spot = &SPOTS[4];
        let to = on(&table, (spot.x, spot.y - 24.0));
        table.touch(Touch::Moved, to, false);
        assert_eq!(table.target, Some(4));
        table.touch(Touch::Up, to, false);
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

    #[test]
    fn degenerate_viewport_stays_finite_and_unseen_scene_raises_idea() {
        let mut table = table();
        for bad in [(0.0, 0.0), (-20.0, 0.0), (f32::NAN, f32::INFINITY)] {
            table.resize(bad);
            let view = table.view();
            assert!(view.scale.is_finite() && view.scale > 0.0);
            assert!(view.left.is_finite() && view.right.is_finite());
            let pt = view.in_harbour((10.0, 10.0));
            assert!(pt.0.is_finite() && pt.1.is_finite());
        }
        table.resize((1200.0, 750.0));

        // Find a day with an unseen scene trigger and verify Heed::scene is true.
        let mut harbour = Harbour::new(3);
        let (index, spot) = loop {
            let offer = harbour.offer();
            if let Some(found) = offer
                .into_iter()
                .enumerate()
                .flat_map(|(idx, t)| (0..SPOTS.len()).map(move |s| (idx, t, s)))
                .find(|&(_, t, s)| harbour.stirs_detail(t, s).is_some_and(|(_, scene)| scene))
            {
                break (found.0, found.2);
            }
            let t = harbour.offer()[0];
            harbour.put(t, 0).unwrap();
            harbour.next_day().unwrap();
        };
        let mut table = Table::new(Game::new(harbour), true);
        table.resize((1200.0, 750.0));
        table.take_number(index);
        while table.target != Some(spot) {
            table.turn_to(1);
        }
        table.tick(0.5);
        assert!(table.heeds.iter().any(|heed| heed.scene));
    }
}
