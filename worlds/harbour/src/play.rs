//! A scene as it plays: every move with its beginning and end, worked out
//! before it starts, so any moment of it can be read, drawn, photographed
//! or played again.
//!
//! The moves, one to a line. `a ; b` does one after the other, `a | b`
//! both at once, and a move beginning `~` goes on while the next begins.
//! A place across is so far from the spot (`-90`), from someone
//! (`leo+40`), or on the harbour itself (`=520`); a height likewise.
//!
//! ```text
//! walk WHO ACROSS [HEIGHT] [run|slow]    sit WHO ACROSS [left|right]
//! pose WHO POSE         look WHO ACROSS|left|right     mode WHO MODE
//! say WHO 中文 / English / 日本語          mood WHO MOOD [SECONDS]
//! wait SECONDS          fly ACROSS HEIGHT [stay|slow]  peck SECONDS
//! to WHO x=.. y=.. lift=.. tilt=.. scale=.. show=.. SECONDS [in|out|even]
//! put WHAT ACROSS [HEIGHT]   drop WHAT   wobble WHO tilt|x|y AMOUNT SPEED SECONDS
//! carry WHO WHAT        release WHAT     string WHO WHAT [cut]
//! night | dusk | day    puff ACROSS HEIGHT COLOUR [HOW MANY]
//! splash ACROSS HEIGHT  sound NAME       music on|off
//! snap ACROSS HEIGHT WIDTH
//! ```

use crate::cast::{self, Actor, RESIDENTS, SPOTS, THINGS, WIDE};
use crate::marks;
use crate::{Scene, Words};

mod chain;
pub use chain::act_out;

/// What about an actor a scene can move.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Part {
    X,
    Y,
    /// How far off the ground.
    Lift,
    Tilt,
    /// 1 to the right, -1 to the left.
    Face,
    Scale,
    /// 0 is not there at all.
    Show,
    Pose,
    Mode,
    Walking,
    Talking,
    /// Drawn this much nearer than where it stands.
    Near,
}

const PARTS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Being(pub [f32; PARTS]);

impl Being {
    pub fn get(&self, part: Part) -> f32 {
        self.0[part as usize]
    }

    pub fn pose(&self) -> Pose {
        Pose::ALL[(self.get(Part::Pose) as usize).min(Pose::ALL.len() - 1)]
    }

    pub fn mode(&self) -> u8 {
        self.get(Part::Mode) as u8
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pose {
    Stand,
    Sit,
    Sleep,
    Dance,
    Cheer,
    Up,
    Reach,
    Lie,
    Fly,
    Peck,
    Sad,
}

impl Pose {
    pub const ALL: [Self; 11] = [
        Self::Stand,
        Self::Sit,
        Self::Sleep,
        Self::Dance,
        Self::Cheer,
        Self::Up,
        Self::Reach,
        Self::Lie,
        Self::Fly,
        Self::Peck,
        Self::Sad,
    ];

    fn named(name: &str) -> Option<Self> {
        const NAMES: [&str; 11] = [
            "stand", "sit", "sleep", "dance", "cheer", "up", "reach", "lie", "fly", "peck", "sad",
        ];
        let at = NAMES.iter().position(|known| *known == name)?;
        Some(Self::ALL[at])
    }
}

/// What someone has on, or what state a thing is in. A thing's modes are
/// numbers with a meaning of its own (`art` says which).
pub const LOOKS: [&str; 12] = [
    "plain",
    "splat",
    "crown",
    "moustache",
    "wig",
    "soot",
    "hat",
    "paint",
    "cap",
    "goggles",
    "sheet",
    "cream",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mood {
    Surprise,
    Wonder,
    Love,
    Cross,
    Note,
    Asleep,
    Idea,
}

impl Mood {
    fn named(name: &str) -> Option<Self> {
        Some(match name {
            "!" => Self::Surprise,
            "?" => Self::Wonder,
            "heart" => Self::Love,
            "cross" => Self::Cross,
            "note" => Self::Note,
            "zz" => Self::Asleep,
            "idea" => Self::Idea,
            _ => return None,
        })
    }
}

pub const COLOURS: [&str; 9] = [
    "dust", "red", "water", "straw", "flour", "smoke", "gold", "leaf", "snow",
];

pub const SOUNDS: [&str; 20] = [
    "thud", "splash", "squawk", "boom", "bell", "drum", "piano", "click", "whale", "bleat", "pop",
    "crash", "creak", "tick", "chime", "whoosh", "buzz", "sneeze", "snore", "horn",
];

/// Everyone and everything, at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct Stage {
    pub beings: Vec<Being>,
    /// 0 at noon, 1 at night.
    pub night: f32,
}

impl Stage {
    /// The harbour on a quiet morning, with `placed` things (thing, spot)
    /// standing in it.
    pub fn morning(placed: &[(usize, usize)], marks: &[&str]) -> Self {
        let gone = Being([0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        let mut stage = Self {
            beings: vec![gone; Actor::COUNT],
            night: 0.0,
        };
        for (index, who) in RESIDENTS.iter().enumerate() {
            let being = &mut stage.beings[index].0;
            (being[0], being[1]) = marks::home(index, marks);
            being[Part::Show as usize] = 1.0;
            being[Part::Face as usize] = if who.home.0 < WIDE / 2.0 { 1.0 } else { -1.0 };
        }
        let gull = &mut stage.beings[Actor::GULL.index()].0;
        (gull[0], gull[1]) = PERCH;
        gull[Part::Face as usize] = -1.0;
        gull[Part::Show as usize] = 1.0;
        let whale = &mut stage.beings[Actor::WHALE.index()].0;
        (whale[0], whale[1]) = (520.0, 850.0);
        for (thing, spot) in placed {
            let being = &mut stage.beings[Actor::thing(*thing).index()].0;
            (being[0], being[1]) = stands(*thing, *spot, placed);
            being[Part::Show as usize] = 1.0;
            if THINGS[*thing].id == "goat" {
                // It looks inland, where the food is.
                being[Part::Face as usize] = -1.0;
            }
        }
        marks::set_out(&mut stage, marks);
        stage
    }

    pub fn get(&self, who: Actor) -> &Being {
        &self.beings[who.index()]
    }

    fn x(&self, who: Actor) -> f32 {
        self.get(who).get(Part::X)
    }

    fn y(&self, who: Actor) -> f32 {
        self.get(who).get(Part::Y)
    }
}

/// The top of the lighthouse, which is the gull's.
pub const PERCH: (f32, f32) = (1322.0, 214.0);

/// Where a thing stands at its spot: in the middle alone, to one side when
/// there are two, and the third a little in front.
pub fn stands(thing: usize, spot: usize, placed: &[(usize, usize)]) -> (f32, f32) {
    let Spot { x, y } = Spot::of(spot);
    let here: Vec<_> = placed.iter().filter(|(_, at)| *at == spot).collect();
    let place = here.iter().position(|(which, _)| *which == thing);
    let (side, front) = match (here.len(), place) {
        (2, Some(0)) => (-GAP, 0.0),
        (2, Some(_)) => (GAP, 0.0),
        (3.., Some(0)) => (-WIDER, -4.0),
        (3.., Some(1)) => (WIDER, -4.0),
        (3.., _) => (0.0, 10.0),
        _ => (0.0, 0.0),
    };
    (x + side, y + front)
}

const GAP: f32 = 58.0;
const WIDER: f32 = 96.0;

/// Where everything at a spot goes for `scene`: those it is about as it
/// likes them, and the rest out of its way.
fn posed(scene: &Scene, here: &[usize]) -> Vec<(usize, f32)> {
    let mut away = [-WIDER - 40.0, WIDER + 40.0].into_iter().cycle();
    let both = scene.things.len() == 2;
    let place = |(index, thing): (usize, &usize)| {
        let part = scene.things.iter().position(|it| it == thing);
        let x = match (part, here.len()) {
            (Some(0), _) if both => -GAP,
            (Some(_), _) if both => GAP,
            (_, 2) if !both => [-GAP, GAP][index],
            (Some(_), _) => 0.0,
            (None, _) => away.next().unwrap_or_default(),
        };
        (*thing, x)
    };
    here.iter().enumerate().map(place).collect()
}

struct Spot {
    x: f32,
    y: f32,
}

impl Spot {
    fn of(index: usize) -> Self {
        Self {
            x: SPOTS[index].x,
            y: SPOTS[index].y,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Ease {
    Both,
    Even,
    In,
    Out,
}

impl Ease {
    fn at(self, u: f32) -> f32 {
        match self {
            Self::Both => u * u * (3.0 - 2.0 * u),
            Self::Even => u,
            Self::In => u * u,
            Self::Out => 1.0 - (1.0 - u) * (1.0 - u),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Move {
    who: Actor,
    part: Part,
    start: f32,
    end: f32,
    from: f32,
    to: f32,
    ease: Ease,
}

impl Move {
    fn at(&self, t: f32) -> f32 {
        let u = if self.end <= self.start {
            1.0
        } else {
            ((t - self.start) / (self.end - self.start)).min(1.0)
        };
        self.from + (self.to - self.from) * self.ease.at(u)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Wobble {
    who: Actor,
    part: Part,
    start: f32,
    end: f32,
    amount: f32,
    speed: f32,
}

/// Something shown for a while.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown<T> {
    pub start: f32,
    pub end: f32,
    pub what: T,
}

impl<T> Shown<T> {
    fn on(&self, t: f32) -> bool {
        self.start <= t && t < self.end
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub x: f32,
    pub y: f32,
    pub colour: usize,
    pub many: u32,
}

/// Seconds a feeling stays on a face once the sign of it has gone.
const LINGERS: f32 = 1.4;

/// Seconds a burst takes to fall.
pub const BURST: f32 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Photo {
    pub at: f32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
}

/// From when, what is looked at: its middle, and how wide it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub at: f32,
    pub x: f32,
    pub y: f32,
    pub width: f32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sound {
    Once(&'static str),
    Music(bool),
    /// Someone says a line this many syllables long.
    Speak(Actor, u8),
}

/// A scene from beginning to end.
#[derive(Clone, Debug, PartialEq)]
pub struct Timeline {
    start: Stage,
    moves: Vec<Move>,
    wobbles: Vec<Wobble>,
    nights: Vec<(f32, f32, f32, f32)>,
    carried: Vec<Shown<(Actor, Actor)>>,
    strings: Vec<Shown<(Actor, Actor)>>,
    pub lines: Vec<Shown<(Actor, Words)>>,
    pub moods: Vec<Shown<(Actor, Mood)>>,
    pub bursts: Vec<Shown<Burst>>,
    pub sounds: Vec<(f32, Sound)>,
    pub photo: Photo,
    /// What is looked at, and from when, in a chain.
    pub aims: Vec<Aim>,
    /// When each link of a chain begins.
    pub links: Vec<f32>,
    /// When the scene itself begins, if something led to it.
    pub begins: f32,
    pub length: f32,
}

/// One moment of a timeline.
#[derive(Clone, Debug)]
pub struct Frame<'a> {
    /// Seconds into the scene.
    pub at: f32,
    pub stage: Stage,
    pub lines: Vec<&'a Shown<(Actor, Words)>>,
    pub moods: Vec<&'a Shown<(Actor, Mood)>>,
    pub bursts: Vec<&'a Shown<Burst>>,
    /// Who holds which kite's string.
    pub strings: Vec<(Actor, Actor)>,
    /// What shows on their faces, which outlasts the sign over their heads.
    pub feelings: Vec<(Actor, Mood)>,
    /// Where everybody looks, and at whom, if it is somebody.
    pub eyes: Option<(f32, f32, Option<Actor>)>,
}

impl Timeline {
    /// Nothing happening.
    pub fn still(stage: Stage) -> Self {
        Self {
            start: stage,
            moves: Vec::new(),
            wobbles: Vec::new(),
            nights: Vec::new(),
            carried: Vec::new(),
            strings: Vec::new(),
            lines: Vec::new(),
            moods: Vec::new(),
            bursts: Vec::new(),
            sounds: Vec::new(),
            photo: Photo {
                at: 0.0,
                x: WIDE / 2.0,
                y: cast::HIGH / 2.0,
                width: WIDE,
            },
            aims: Vec::new(),
            links: Vec::new(),
            begins: 0.0,
            length: 0.0,
        }
    }

    pub fn at(&self, t: f32) -> Frame<'_> {
        let mut stage = self.start.clone();
        for step in &self.moves {
            if step.start > t {
                break;
            }
            stage.beings[step.who.index()].0[step.part as usize] = step.at(t);
        }
        for wobble in &self.wobbles {
            if wobble.start <= t && t < wobble.end {
                let long = wobble.end - wobble.start;
                let left = ((wobble.end - t) / long.min(0.5)).min(1.0);
                stage.beings[wobble.who.index()].0[wobble.part as usize] +=
                    wobble.amount * left * ((t - wobble.start) * wobble.speed).sin();
            }
        }
        for (start, end, from, to) in &self.nights {
            if *start <= t {
                let u = ((t - start) / (end - start).max(0.01)).min(1.0);
                stage.night = from + (to - from) * u;
            }
        }
        for held in self.carried.iter().filter(|held| held.on(t)) {
            let (who, what) = held.what;
            let by = *stage.get(who);
            let shown = by.get(Part::Show);
            let face = by.get(Part::Face);
            let (x, up) = match who {
                // In its claws on the way, in its beak once it stands.
                Actor::GULL if by.pose() == Pose::Fly => (26.0, -20.0),
                Actor::GULL => (40.0, 16.0),
                _ => (26.0, 44.0),
            };
            let thing = &mut stage.beings[what.index()].0;
            thing[0] = by.get(Part::X) + x * face;
            thing[1] = by.get(Part::Y);
            thing[2] = by.get(Part::Lift) + up;
            thing[Part::Near as usize] = by.get(Part::Near) + 2.0;
            thing[Part::Show as usize] *= shown;
        }
        let eyes = self.eyes(t, &stage);
        Frame {
            at: t,
            stage,
            feelings: self.feelings(t),
            eyes,
            lines: self.lines.iter().filter(|line| line.on(t)).collect(),
            moods: self.moods.iter().filter(|mood| mood.on(t)).collect(),
            bursts: self.bursts.iter().filter(|burst| burst.on(t)).collect(),
            strings: self
                .strings
                .iter()
                .filter(|string| string.on(t))
                .map(|string| string.what)
                .collect(),
        }
    }

    fn feelings(&self, t: f32) -> Vec<(Actor, Mood)> {
        let mut all: Vec<(Actor, Mood, f32)> = Vec::new();
        for mood in &self.moods {
            // Nobody is asleep for longer than it says.
            let after = if mood.what.1 == Mood::Asleep {
                0.0
            } else {
                LINGERS
            };
            if mood.start <= t && t < mood.end + after {
                all.retain(|it| it.0 != mood.what.0 || it.2 > mood.start);
                if all.iter().all(|it| it.0 != mood.what.0) {
                    all.push((mood.what.0, mood.what.1, mood.start));
                }
            }
        }
        all.into_iter().map(|(who, mood, _)| (who, mood)).collect()
    }

    /// Whoever speaks is looked at, or else whoever has just felt something,
    /// or else what is going on.
    fn eyes(&self, t: f32, stage: &Stage) -> Option<(f32, f32, Option<Actor>)> {
        let last = |all: &mut dyn Iterator<Item = (f32, Actor)>| {
            all.max_by(|a, b| a.0.total_cmp(&b.0)).map(|it| it.1)
        };
        let says = self.lines.iter().filter(|it| it.on(t));
        let feels = self.moods.iter().filter(|it| it.on(t));
        let moves = self.moves.iter().filter(|it| {
            let moving = matches!(it.part, Part::X | Part::Y | Part::Lift);
            moving && it.start <= t && t < it.end + 0.6
        });
        let who = last(&mut says.map(|it| (it.start, it.what.0)))
            .or_else(|| last(&mut feels.map(|it| (it.start, it.what.0))))
            .or_else(|| last(&mut moves.map(|it| (it.start, it.who))))?;
        let being = stage.get(who);
        let (x, y) = (being.get(Part::X), being.get(Part::Y));
        Some((x, y - being.get(Part::Lift) - 60.0, Some(who)))
    }

    /// What is heard after `from` and by `to`.
    pub fn heard(&self, from: f32, to: f32) -> impl Iterator<Item = Sound> + '_ {
        self.sounds
            .iter()
            .filter(move |(at, _)| from < *at && *at <= to)
            .map(|(_, sound)| *sound)
    }

    /// The photograph, closed in on those it is about: nobody's head cut
    /// off, and no more paving than there has to be.
    fn framed(&self, scene: &Scene) -> Photo {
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

    fn finish(mut self, end: f32) -> Self {
        // Each is read in the order it begins; what is written first of two
        // that begin together is done first.
        self.moves.sort_by(|a, b| a.start.total_cmp(&b.start));
        self.sounds.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.length = end;
        self
    }
}

/// `scene` at `spot`, begun from `start`, with `dropped` just put down.
/// `placed` is everything standing, in the order it stands.
pub fn perform(
    scene: &Scene,
    spot: usize,
    dropped: usize,
    start: Stage,
    placed: &[(usize, usize)],
) -> Result<Timeline, String> {
    Hand::new(start, spot).act(scene, dropped, placed)
}

/// From wherever everyone was left to a new morning.
pub fn dawn(from: Stage, placed: &[(usize, usize)], marks: &[&str]) -> Timeline {
    let morning = Stage::morning(placed, marks);
    let mut start = from;
    // What the tide took in the night is gone; what a scene moved is back.
    for actor in Actor::all().filter(|actor| actor.as_resident().is_none()) {
        let to = morning.beings[actor.index()];
        if actor == Actor::GULL {
            start.beings[actor.index()].0[Part::Mode as usize] = to.get(Part::Mode);
            continue;
        }
        start.beings[actor.index()] = to;
    }
    for index in 0..RESIDENTS.len() {
        let being = &mut start.beings[index].0;
        let (x, y, face) = (being[0], being[1], being[Part::Face as usize]);
        *being = morning.beings[index].0;
        (being[0], being[1], being[Part::Face as usize]) = (x, y, face);
    }
    let night = start.night;
    let mut hand = Hand::new(start, 0);
    hand.made.nights.push((0.0, 0.8, night, 0.0));
    let mut end = 0.8_f32;
    for index in 0..RESIDENTS.len() {
        hand.now = 0.0;
        let who = Actor::resident(index);
        let (x, y) = marks::home(index, marks);
        hand.walk(who, x, y, 420.0);
        let face = morning.beings[index].get(Part::Face);
        hand.set(who, Part::Face, face);
        for part in [Part::Pose, Part::Near] {
            hand.set(who, part, morning.beings[index].get(part));
        }
        end = end.max(hand.now);
    }
    hand.now = 0.0;
    hand.fly(PERCH, 620.0, false);
    hand.set(Actor::GULL, Part::Face, -1.0);
    end = end.max(hand.now);
    hand.made.finish(end)
}

/// Everyone together on the quay, for the picture at the end of a year.
pub fn gathered(placed: &[(usize, usize)], marks: &[&str]) -> Stage {
    let mut stage = Stage::morning(placed, marks);
    let rows = [
        ["noah", "jonas", "mara", "evan"],
        ["leo", "mia", "sofia", "emma"],
    ];
    for (row, names) in rows.iter().enumerate() {
        for (index, name) in names.iter().enumerate() {
            let who = Actor::named(name).expect("someone who lives here");
            let being = &mut stage.beings[who.index()].0;
            let left = if row == 0 { 676.0 } else { 640.0 };
            being[Part::X as usize] = left + index as f32 * 72.0;
            being[Part::Y as usize] = [700.0, 744.0][row];
            being[Part::Face as usize] = if index < 2 { 1.0 } else { -1.0 };
            being[Part::Near as usize] = 0.0;
            let pose = match *name {
                "mia" | "evan" => Pose::Cheer,
                _ => Pose::Stand,
            };
            being[Part::Pose as usize] = pose as u8 as f32;
        }
    }
    // The gull has found the highest place there is.
    let noah = *stage.get(Actor::named("noah").expect("someone who lives here"));
    let gull = &mut stage.beings[Actor::GULL.index()].0;
    gull[Part::X as usize] = noah.get(Part::X);
    gull[Part::Y as usize] = noah.get(Part::Y);
    gull[Part::Lift as usize] = 122.0;
    gull[Part::Near as usize] = 1.0;
    gull[Part::Face as usize] = 1.0;
    stage
}

/// The night the album is full: nobody goes home, and there are fireworks.
pub fn last_night(placed: &[(usize, usize)], marks: &[&str]) -> Timeline {
    let mut stage = gathered(placed, marks);
    stage.night = 1.0;
    let mut hand = Hand::new(stage, 0);
    hand.hear(Sound::Music(true));
    hand.now = 1.0;
    let rockets = [
        (330.0, 150.0, "gold"),
        (1010.0, 120.0, "red"),
        (620.0, 90.0, "water"),
        (1180.0, 190.0, "gold"),
        (230.0, 220.0, "leaf"),
        (820.0, 130.0, "red"),
        (480.0, 170.0, "gold"),
        (1100.0, 100.0, "leaf"),
        (700.0, 180.0, "water"),
        (380.0, 110.0, "red"),
        (930.0, 90.0, "gold"),
    ];
    for (index, (x, y, colour)) in rockets.into_iter().enumerate() {
        let colour = COLOURS.iter().position(|name| *name == colour);
        hand.burst(x, y, colour.unwrap_or_default(), 90);
        hand.hear(Sound::Once("pop"));
        // The picture is of the end of it, when they come thick and fast.
        hand.now += if index < 5 { 0.8 } else { 0.24 };
    }
    for (name, mood) in [
        ("mara", Mood::Love),
        ("jonas", Mood::Love),
        ("mia", Mood::Note),
    ] {
        hand.mood(
            Actor::named(name).expect("someone who lives here"),
            mood,
            2.0,
        );
    }
    let end = hand.now;
    hand.made.photo.at = end;
    hand.made.finish(end)
}

/// Something small to do while nothing is happening: someone strolls a few
/// steps and back, sits for a while, or the gull goes for a look. Everyone
/// ends where they began.
pub fn pastime(from: Stage, turn: u64, placed: &[(usize, usize)]) -> Timeline {
    if !placed.is_empty() && !turn.is_multiple_of(3) {
        let (thing, spot) = placed[(turn / 2) as usize % placed.len()];
        return use_of(from, thing, spot, turn);
    }
    let mut hand = Hand::new(from, 0);
    // Whoever has a seat of their own keeps it.
    let who = (0..RESIDENTS.len())
        .map(|next| Actor::resident((turn as usize * 5 + next) % RESIDENTS.len()))
        .find(|who| hand.stage.get(*who).pose() == Pose::Stand)
        .unwrap_or(Actor::GULL);
    let (x, y) = (hand.stage.x(who), hand.stage.y(who));
    let face = hand.stage.get(who).get(Part::Face);
    let (pose, near) = (
        hand.stage.get(who).get(Part::Pose),
        hand.stage.get(who).get(Part::Near),
    );
    match turn % 5 {
        0 | 3 => {
            let away = if turn.is_multiple_of(2) { 64.0 } else { -58.0 };
            hand.walk(who, x + away, y, 110.0);
            hand.now += 1.6;
            hand.look(who, x);
            hand.now += 0.9;
            hand.walk(who, x, y, 110.0);
        }
        1 => {
            hand.set(who, Part::Pose, Pose::Sit as u8 as f32);
            hand.now += 5.0;
            hand.set(who, Part::Pose, 0.0);
        }
        2 => {
            hand.fly((PERCH.0 - 330.0, 190.0), 300.0, true);
            hand.fly((PERCH.0 - 560.0, 250.0), 300.0, true);
            hand.fly(PERCH, 300.0, false);
            hand.set(Actor::GULL, Part::Face, -1.0);
        }
        _ => {
            hand.look(who, x - face);
            hand.now += 1.2;
            hand.mood(who, Mood::Note, 1.5);
            hand.now += 1.5;
        }
    }
    hand.set(who, Part::Face, face);
    hand.set(who, Part::Pose, pose);
    hand.set(who, Part::Near, near);
    hand.set(Actor::GULL, Part::Near, 0.0);
    let end = hand.now;
    hand.made.finish(end)
}

/// Someone who is near goes and does what one does with `thing`, and goes
/// home again.
fn use_of(from: Stage, thing: usize, spot: usize, turn: u64) -> Timeline {
    let mut hand = Hand::new(from, spot);
    let actor = Actor::thing(thing);
    let (x, y) = (hand.stage.x(actor), hand.at.y);
    let mut near: Vec<Actor> = (0..RESIDENTS.len())
        .map(Actor::resident)
        .filter(|who| hand.stage.get(*who).pose() == Pose::Stand)
        .collect();
    near.sort_by(|a, b| {
        let far = |who: &Actor| (hand.stage.x(*who) - x).hypot((hand.stage.y(*who) - y) * 2.0);
        far(a).total_cmp(&far(b))
    });
    let Some(who) = near.get(turn as usize % 3).copied() else {
        return hand.made;
    };
    let before = *hand.stage.get(who);
    let side = if before.get(Part::X) < x { -1.0 } else { 1.0 };
    let id = THINGS[thing].id;
    let on = matches!(id, "bench" | "bed" | "tub" | "trunk" | "rug" | "seesaw");
    let beside = if on { 0.0 } else { side * 62.0 };
    hand.walk(who, x + beside, y + if on { 1.0 } else { 5.0 }, 190.0);
    hand.set(who, Part::Face, -side);
    let (sound, mood, long) = match id {
        "bed" => (Some("snore"), Mood::Asleep, 4.5),
        "bench" | "trunk" | "rug" | "seesaw" => (None, Mood::Note, 4.0),
        "tub" => (Some("splash"), Mood::Note, 4.0),
        "bell" => (Some("bell"), Mood::Surprise, 1.4),
        "drum" => (Some("drum"), Mood::Note, 1.8),
        "piano" => (Some("piano"), Mood::Note, 2.6),
        "clock" => (Some("tick"), Mood::Wonder, 2.0),
        "goat" => (Some("bleat"), Mood::Love, 2.2),
        "beehive" => (Some("buzz"), Mood::Surprise, 1.2),
        "cake" | "pot" | "jam" => (None, Mood::Love, 2.2),
        "chess" | "telescope" | "bottle" | "signpost" => (None, Mood::Wonder, 3.0),
        "mirror" | "statue" | "easel" | "gramophone" => (None, Mood::Idea, 2.4),
        _ => (None, Mood::Wonder, 2.2),
    };
    if on {
        let pose = if id == "bed" { Pose::Sleep } else { Pose::Sit };
        hand.set(who, Part::Pose, pose as u8 as f32);
        hand.set(who, Part::Near, 4.0);
    } else if sound.is_some() {
        hand.set(who, Part::Pose, Pose::Reach as u8 as f32);
        hand.made.wobbles.push(Wobble {
            who: actor,
            part: Part::Tilt,
            start: hand.now,
            end: hand.now + 0.8,
            amount: 0.05,
            speed: 14.0,
        });
    }
    if let Some(sound) = sound {
        hand.hear(Sound::Once(sound));
    }
    hand.mood(who, mood, long * 0.7);
    hand.now += long;
    hand.walk(who, before.get(Part::X), before.get(Part::Y), 190.0);
    hand.set(who, Part::Face, before.get(Part::Face));
    let end = hand.now;
    hand.made.finish(end)
}

/// Writes a timeline, with a clock and the stage as it will be.
struct Hand {
    made: Timeline,
    stage: Stage,
    now: f32,
    spot: usize,
    at: Spot,
}

/// How wide a photograph is for its height, in the album and on its own.
const PORTRAIT: f32 = 1.2;
const LANDSCAPE: f32 = 1.6;
const BETWEEN: f32 = 1.4;
/// The least of the harbour there is in a photograph, from side to side.
const CLOSEST: f32 = 380.0;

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

/// Roof, upper street, lower quay.
fn level(y: f32) -> u8 {
    match y {
        y if y < 330.0 => 0,
        y if y < 610.0 => 1,
        _ => 2,
    }
}

const STAIRS: [(f32, f32); 2] = [(772.0, 566.0), (772.0, 652.0)];
const DOOR: (f32, f32) = (660.0, 508.0);
const HATCH: (f32, f32) = (716.0, 264.0);

impl Hand {
    fn new(start: Stage, spot: usize) -> Self {
        Self {
            made: Timeline::still(start.clone()),
            stage: start,
            now: 0.0,
            spot,
            at: Spot::of(spot),
        }
    }

    /// The whole of a scene, from the moment its thing lands.
    fn act(
        mut self,
        scene: &Scene,
        dropped: usize,
        placed: &[(usize, usize)],
    ) -> Result<Timeline, String> {
        self.set_down(dropped, scene, placed);
        self.make_room(scene);
        for (number, line) in &scene.moves {
            self.line(line)
                .map_err(|error| format!("{}, line {number}: {error}: {line}", scene.id))?;
        }
        if self.made.photo.at == 0.0 {
            return Err(format!("{}: takes no photo", scene.id));
        }
        let end = self.now;
        let mut made = self.made.finish(end + 0.6);
        made.photo = made.framed(scene);
        Ok(made)
    }

    /// The thing lands, and moves up if it has to share.
    fn set_down(&mut self, thing: usize, scene: &Scene, placed: &[(usize, usize)]) {
        let who = Actor::thing(thing);
        let here: Vec<_> = placed
            .iter()
            .filter(|(_, at)| *at == self.spot)
            .map(|(thing, _)| *thing)
            .collect();
        for (each, x) in posed(scene, &here) {
            let actor = Actor::thing(each);
            let x = self.at.x + x;
            if each == thing {
                self.set(actor, Part::X, x);
            } else {
                self.tween(actor, Part::X, x, 0.35, Ease::Both);
            }
            self.set(actor, Part::Y, self.at.y);
        }
        self.set(who, Part::Show, 1.0);
        self.set(who, Part::Lift, 70.0);
        self.tween(who, Part::Lift, 0.0, 0.26, Ease::In);
        self.now += 0.26;
        self.hear(Sound::Once("thud"));
        let (x, y) = (self.stage.x(who), self.at.y);
        self.burst(x, y, 0, 8);
        self.now += 0.35;
    }

    /// Those with no part in it step out of the picture.
    fn make_room(&mut self, scene: &Scene) {
        let (mut left, mut right) = (0.0, 0.0);
        let begun = self.now;
        for index in 0..RESIDENTS.len() {
            let who = Actor::resident(index);
            let (x, y) = (self.stage.x(who), self.stage.y(who));
            if scene.names(who) || level(y) != level(self.at.y) || (x - self.at.x).abs() > 250.0 {
                continue;
            }
            self.now = begun;
            let away = if x < self.at.x && self.at.x > 330.0 || self.at.x > 1100.0 {
                left += 54.0;
                self.at.x - 226.0 - left
            } else {
                right += 54.0;
                self.at.x + 226.0 + right
            };
            self.walk(who, away, y.min(742.0), 300.0);
            self.look(who, self.at.x);
        }
        self.now = begun + 0.35;
    }

    fn line(&mut self, line: &'static str) -> Result<(), String> {
        let begun = self.now;
        let mut end = begun;
        for branch in line.split(" | ") {
            self.now = begun;
            for step in branch.split(" ; ") {
                let step = step.trim();
                let begun = self.now;
                self.step(step.strip_prefix('~').unwrap_or(step))?;
                if step.starts_with('~') {
                    self.now = begun;
                }
            }
            end = end.max(self.now);
        }
        self.now = end;
        Ok(())
    }

    fn step(&mut self, step: &'static str) -> Result<(), String> {
        let (verb, rest) = step.split_once(' ').unwrap_or((step, ""));
        let words: Vec<&'static str> = rest.split_whitespace().collect();
        let word = |index: usize| {
            words
                .get(index)
                .copied()
                .ok_or_else(|| format!("{verb} wants more"))
        };
        let who = || {
            let name = word(0)?;
            Actor::named(name).ok_or_else(|| format!("nobody called {name}"))
        };
        let number = |index: usize, or: f32| match words.get(index) {
            None => Ok(or),
            Some(text) => text
                .parse::<f32>()
                .map_err(|_| format!("not a number: {text}")),
        };
        match verb {
            "walk" => {
                let who = who()?;
                let x = self.place(word(1)?, Part::X)?;
                let mut y = self.at.y + 4.0;
                let mut speed = 340.0;
                for extra in &words[2..] {
                    match *extra {
                        "run" => speed = 520.0,
                        "slow" => speed = 150.0,
                        height => y = self.place(height, Part::Y)?,
                    }
                }
                self.walk(who, x, y, speed);
            }
            "sit" => {
                let who = who()?;
                let x = self.place(word(1)?, Part::X)?;
                self.walk(who, x, self.at.y + 1.0, 340.0);
                match words.get(2) {
                    Some(&"left") => self.set(who, Part::Face, -1.0),
                    Some(&"right") => self.set(who, Part::Face, 1.0),
                    Some(other) => return Err(format!("left or right, not {other}")),
                    None => {}
                }
                self.set(who, Part::Pose, Pose::Sit as u8 as f32);
                self.set(who, Part::Near, 4.0);
                self.now += 0.2;
            }
            "pose" => {
                let who = who()?;
                let pose = Pose::named(word(1)?).ok_or("no such pose")?;
                self.set(who, Part::Pose, pose as u8 as f32);
                if pose == Pose::Stand {
                    self.set(who, Part::Near, 0.0);
                }
            }
            "look" => {
                let who = who()?;
                match word(1)? {
                    "left" => self.set(who, Part::Face, -1.0),
                    "right" => self.set(who, Part::Face, 1.0),
                    place => {
                        let x = self.place(place, Part::X)?;
                        self.look(who, x);
                    }
                }
            }
            "mode" => {
                let who = who()?;
                let name = word(1)?;
                let mode = match name.parse::<f32>() {
                    Ok(mode) => mode,
                    Err(_) => LOOKS
                        .iter()
                        .position(|look| *look == name)
                        .ok_or_else(|| format!("no look called {name}"))?
                        as f32,
                };
                self.set(who, Part::Mode, mode);
            }
            "say" => {
                let who = who()?;
                let (_, line) = rest.split_once(' ').ok_or("says nothing")?;
                self.say(who, Words::read(line)?);
            }
            "mood" => {
                let who = who()?;
                let mood = Mood::named(word(1)?).ok_or("no such mood")?;
                self.mood(who, mood, number(2, 1.4)?);
            }
            "wait" => self.now += number(0, 1.0)?,
            "fly" => {
                let to = match word(0)? {
                    "home" => PERCH,
                    x => (self.place(x, Part::X)?, self.place(word(1)?, Part::Y)?),
                };
                let stays = words.contains(&"stay");
                let speed = if words.contains(&"slow") {
                    240.0
                } else {
                    520.0
                };
                self.fly(to, speed, stays);
            }
            "peck" => {
                let gull = Actor::GULL;
                self.set(gull, Part::Pose, Pose::Peck as u8 as f32);
                self.now += number(0, 0.8)?;
                self.set(gull, Part::Pose, 0.0);
            }
            "to" => {
                let who = who()?;
                let mut ease = Ease::Both;
                let mut seconds = 0.0;
                let mut goals = Vec::new();
                for extra in &words[1..] {
                    if let Some((part, value)) = extra.split_once('=') {
                        let part = match part {
                            "x" => Part::X,
                            "y" => Part::Y,
                            "lift" => Part::Lift,
                            "tilt" => Part::Tilt,
                            "scale" => Part::Scale,
                            "show" => Part::Show,
                            "near" => Part::Near,
                            other => return Err(format!("cannot move {other}")),
                        };
                        let value = match part {
                            Part::X | Part::Y => self.place(value, part)?,
                            _ => value
                                .parse()
                                .map_err(|_| format!("not a number: {value}"))?,
                        };
                        goals.push((part, value));
                    } else {
                        match *extra {
                            "in" => ease = Ease::In,
                            "out" => ease = Ease::Out,
                            "even" => ease = Ease::Even,
                            time => {
                                seconds =
                                    time.parse().map_err(|_| format!("not a time: {time}"))?;
                            }
                        }
                    }
                }
                for (part, value) in goals {
                    self.tween(who, part, value, seconds, ease);
                }
                self.now += seconds;
            }
            "put" => {
                let who = who()?;
                let x = self.place(word(1)?, Part::X)?;
                let y = match words.get(2) {
                    Some(height) => self.place(height, Part::Y)?,
                    None => self.at.y,
                };
                for (part, value) in [
                    (Part::X, x),
                    (Part::Y, y),
                    (Part::Lift, 0.0),
                    (Part::Tilt, 0.0),
                    (Part::Scale, 1.0),
                    (Part::Mode, 0.0),
                    (Part::Show, 1.0),
                ] {
                    self.set(who, part, value);
                }
            }
            "drop" => {
                let who = who()?;
                self.release(who);
                self.set(who, Part::Show, 0.0);
            }
            "wobble" => {
                let who = who()?;
                let part = match word(1)? {
                    "tilt" => Part::Tilt,
                    "x" => Part::X,
                    "y" => Part::Lift,
                    other => return Err(format!("cannot wobble {other}")),
                };
                let seconds = number(4, 1.0)?;
                self.made.wobbles.push(Wobble {
                    who,
                    part,
                    start: self.now,
                    end: self.now + seconds,
                    amount: number(2, 0.0)?,
                    speed: number(3, 0.0)?,
                });
            }
            "carry" => {
                let name = word(1)?;
                let what = Actor::named(name).ok_or_else(|| format!("nothing called {name}"))?;
                self.set(what, Part::Show, 1.0);
                self.made.carried.push(Shown {
                    start: self.now,
                    end: f32::MAX,
                    what: (who()?, what),
                });
            }
            "release" => {
                let what = who()?;
                self.release(what);
            }
            "string" => {
                let name = word(1)?;
                let what = Actor::named(name).ok_or_else(|| format!("nothing called {name}"))?;
                if words.get(2) == Some(&"cut") {
                    for string in &mut self.made.strings {
                        if string.what.1 == what && string.end == f32::MAX {
                            string.end = self.now;
                        }
                    }
                } else {
                    self.made.strings.push(Shown {
                        start: self.now,
                        end: f32::MAX,
                        what: (who()?, what),
                    });
                }
            }
            "night" | "dusk" | "day" => {
                let to = match verb {
                    "night" => 1.0,
                    "dusk" => 0.55,
                    _ => 0.0,
                };
                self.made
                    .nights
                    .push((self.now, self.now + 1.2, self.stage.night, to));
                self.stage.night = to;
                self.now += 1.2;
            }
            "puff" | "splash" => {
                let x = self.place(word(0)?, Part::X)?;
                let y = self.place(word(1)?, Part::Y)?;
                let (colour, many) = if verb == "splash" {
                    self.hear(Sound::Once("splash"));
                    ("water", 22.0)
                } else {
                    (word(2)?, number(3, 14.0)?)
                };
                let colour = COLOURS
                    .iter()
                    .position(|known| *known == colour)
                    .ok_or_else(|| format!("no colour called {colour}"))?;
                self.burst(x, y, colour, many as u32);
            }
            "sound" => {
                let name = word(0)?;
                let known = SOUNDS
                    .iter()
                    .find(|known| **known == name)
                    .ok_or_else(|| format!("no sound called {name}"))?;
                self.hear(Sound::Once(known));
            }
            "music" => self.hear(Sound::Music(word(0)? == "on")),
            "snap" => {
                self.made.photo = Photo {
                    at: self.now.max(0.01),
                    x: self.place(word(0)?, Part::X)?,
                    y: self.place(word(1)?, Part::Y)?,
                    width: number(2, 400.0)?,
                };
                self.hear(Sound::Once("click"));
                self.now += 0.25;
            }
            other => return Err(format!("no such move: {other}")),
        }
        Ok(())
    }

    /// The roof is narrow: people stand closer together on it.
    fn across(&self, by: f32) -> f32 {
        if level(self.at.y) != 0 {
            return (self.at.x + by).clamp(36.0, WIDE - 36.0);
        }
        let far = by.abs();
        let near = if far > 70.0 {
            70.0 + (far - 70.0) * 0.5
        } else {
            far
        };
        self.at.x + near.min(126.0) * by.signum()
    }

    fn place(&self, text: &str, part: Part) -> Result<f32, String> {
        let wrong = || format!("not a place: {text}");
        if let Some(at) = text.strip_prefix('=') {
            return at.parse().map_err(|_| wrong());
        }
        if text.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') {
            let by: f32 = text.parse().map_err(|_| wrong())?;
            return Ok(match part {
                Part::X => self.across(by),
                _ => self.at.y + by,
            });
        }
        let split = text.find(['+', '-']).unwrap_or(text.len());
        let (name, by) = text.split_at(split);
        let who = Actor::named(name).ok_or_else(|| format!("nobody called {name}"))?;
        let by: f32 = if by.is_empty() {
            0.0
        } else {
            by.parse().map_err(|_| wrong())?
        };
        Ok(match part {
            Part::X if level(self.at.y) == 0 => {
                // Beside someone on the roof is still on the roof.
                (self.stage.x(who) + by).clamp(self.at.x - 126.0, self.at.x + 126.0)
            }
            Part::X => (self.stage.x(who) + by).clamp(36.0, WIDE - 36.0),
            _ => self.stage.y(who) + by,
        })
    }

    /// When everything that has begun is over.
    fn over(&self) -> f32 {
        let moves = self.made.moves.iter().map(|step| step.end);
        moves.fold(self.now, f32::max)
    }

    fn set(&mut self, who: Actor, part: Part, to: f32) {
        self.tween(who, part, to, 0.0, Ease::Even);
    }

    fn tween(&mut self, who: Actor, part: Part, to: f32, seconds: f32, ease: Ease) {
        let held = &mut self.stage.beings[who.index()].0[part as usize];
        let mut from = std::mem::replace(held, to);
        // One that is still going is taken from wherever it has got to.
        let last = self
            .made
            .moves
            .iter()
            .rev()
            .find(|step| step.who == who && step.part == part);
        if let Some(last) = last.filter(|last| last.start <= self.now && self.now < last.end) {
            from = last.at(self.now);
        }
        self.made.moves.push(Move {
            who,
            part,
            start: self.now,
            end: self.now + seconds,
            from,
            to,
            ease,
        });
    }

    fn look(&mut self, who: Actor, x: f32) {
        let to = if x > self.stage.x(who) { 1.0 } else { -1.0 };
        self.set(who, Part::Face, to);
    }

    fn walk(&mut self, who: Actor, x: f32, y: f32, speed: f32) {
        let (mut from_x, mut from_y) = (self.stage.x(who), self.stage.y(who));
        let (from, to) = (level(from_y), level(y));
        let mut way = Vec::new();
        if from != to {
            if from == 0 {
                way.push(Some(HATCH));
                way.push(None);
            }
            if from == 2 {
                way.extend([Some(STAIRS[1]), Some(STAIRS[0])]);
            }
            if from != 2 && to == 2 {
                way.extend([Some(STAIRS[0]), Some(STAIRS[1])]);
            }
            if to == 0 {
                way.push(Some(DOOR));
                way.push(None);
            }
        }
        way.push(Some((x, y)));
        let mut long = 0.0;
        let (mut last_x, mut last_y) = (from_x, from_y);
        for stop in way.iter().flatten() {
            if (stop.1 - last_y).abs() < 200.0 {
                long += (stop.0 - last_x).hypot(stop.1 - last_y);
            }
            (last_x, last_y) = *stop;
        }
        // However far they come from, nobody is waited for long.
        let speed = speed.max(long / if speed < 200.0 { 4.0 } else { 2.0 });
        self.set(who, Part::Pose, 0.0);
        self.set(who, Part::Lift, 0.0);
        self.set(who, Part::Near, 0.0);
        self.set(who, Part::Tilt, 0.0);
        self.set(who, Part::Walking, 1.0);
        for stop in way {
            let Some((x, y)) = stop else {
                // In at one door and out at the other.
                self.tween(who, Part::Show, 0.0, 0.15, Ease::Even);
                self.now += 0.15;
                let (x, y) = if from == 0 { DOOR } else { HATCH };
                self.set(who, Part::X, x);
                self.set(who, Part::Y, y);
                self.tween(who, Part::Show, 1.0, 0.15, Ease::Even);
                self.now += 0.15;
                (from_x, from_y) = (x, y);
                continue;
            };
            let far = (x - from_x).hypot(y - from_y);
            if far < 2.0 {
                continue;
            }
            if (x - from_x).abs() > 2.0 {
                self.set(who, Part::Face, if x > from_x { 1.0 } else { -1.0 });
            }
            let seconds = far / speed;
            self.tween(who, Part::X, x, seconds, Ease::Even);
            self.tween(who, Part::Y, y, seconds, Ease::Even);
            self.now += seconds;
            (from_x, from_y) = (x, y);
        }
        self.set(who, Part::Walking, 0.0);
    }

    fn fly(&mut self, (x, y): (f32, f32), speed: f32, stays: bool) {
        let gull = Actor::GULL;
        let (from_x, from_y) = (self.stage.x(gull), self.stage.y(gull));
        let y = y.max(60.0);
        let seconds = ((x - from_x).hypot(y - from_y) / speed).clamp(0.4, 1.7);
        self.set(gull, Part::Pose, Pose::Fly as u8 as f32);
        self.set(gull, Part::Near, 300.0);
        if (x - from_x).abs() > 4.0 {
            self.set(gull, Part::Face, if x > from_x { 1.0 } else { -1.0 });
        }
        self.tween(gull, Part::X, x, seconds, Ease::Both);
        self.tween(gull, Part::Y, y, seconds, Ease::Both);
        self.now += seconds;
        if !stays {
            self.set(gull, Part::Pose, 0.0);
            self.set(gull, Part::Near, 6.0);
        }
    }

    fn release(&mut self, what: Actor) {
        let now = self.now;
        let mut from = None;
        for held in &mut self.made.carried {
            if held.what.1 == what && held.end == f32::MAX {
                held.end = now;
                from = Some(held.what.0);
            }
        }
        let Some(who) = from else { return };
        // It is let go of where it was held.
        let by = *self.stage.get(who);
        let up = if who == Actor::GULL { -20.0 } else { 44.0 };
        self.set(what, Part::X, by.get(Part::X) + 26.0 * by.get(Part::Face));
        self.set(what, Part::Y, by.get(Part::Y));
        self.set(what, Part::Lift, by.get(Part::Lift) + up);
        self.set(what, Part::Near, 0.0);
    }

    fn say(&mut self, who: Actor, words: Words) {
        // Long enough to read in whichever language it is said.
        let read = (words.zh.chars().count() as f32 * 0.12)
            .max(words.en.chars().count() as f32 * 0.048)
            .max(words.ja.chars().count() as f32 * 0.085);
        let seconds = 0.9 + read;
        let syllables = words.zh.chars().filter(|c| c.is_alphabetic()).count();
        self.hear(Sound::Speak(who, syllables.clamp(1, 12) as u8));
        self.set(who, Part::Talking, 1.0);
        self.made.lines.push(Shown {
            start: self.now,
            end: self.now + seconds,
            what: (who, words),
        });
        self.now += seconds;
        self.set(who, Part::Talking, 0.0);
    }

    fn mood(&mut self, who: Actor, mood: Mood, seconds: f32) {
        self.made.moods.push(Shown {
            start: self.now,
            end: self.now + seconds,
            what: (who, mood),
        });
    }

    fn burst(&mut self, x: f32, y: f32, colour: usize, many: u32) {
        self.made.bursts.push(Shown {
            start: self.now,
            end: self.now + BURST,
            what: Burst { x, y, colour, many },
        });
    }

    fn hear(&mut self, sound: Sound) {
        self.made.sounds.push((self.now, sound));
    }
}
