//! What one thing put down sets off. Everyone acts at most once and every
//! thing goes off at most once, so it always comes to rest.
//!
//! Only what happens is decided here, link by link, each with the one that
//! caused it: [`crate::rules`] makes events of them, and `play::chain` shows
//! how it looks.

use crate::cast::{spot, thing_named, Actor, RESIDENTS, SPOTS, THINGS};
use crate::script::scenes;
use std::collections::VecDeque;

/// The things standing, and where, the first put down first.
pub type Board = [(usize, usize)];

/// What is done in one link of a chain.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Deed {
    /// The player's own.
    Put,
    /// Someone carries a thing to where they want it.
    Carry,
    /// Someone makes themselves comfortable with it.
    Rest,
    /// Mia tries what it does.
    Play,
    /// The gull has it.
    Steal,
    /// It is thrown, shot, butted or bounced through the air.
    Fly,
    /// It comes down on somebody, and that is the end of it.
    Splat,
    /// It goes up to the roof by balloon or by kite.
    Rise,
    /// It is eaten.
    Eat,
    /// The goat runs to it.
    Run,
    /// It is pushed out, tips over or rolls away.
    Roll,
    /// It rings, or plays.
    Ring,
    /// The bees come out after somebody.
    Sting,
    /// Somebody gets wet, painted or dressed up.
    Daub,
    /// Mara sends the goat away.
    Shoo,
}

impl Deed {
    pub const ALL: [(Self, &'static str); 15] = [
        (Self::Put, "put"),
        (Self::Carry, "carry"),
        (Self::Rest, "rest"),
        (Self::Play, "play"),
        (Self::Steal, "steal"),
        (Self::Fly, "fly"),
        (Self::Splat, "splat"),
        (Self::Rise, "rise"),
        (Self::Eat, "eat"),
        (Self::Run, "run"),
        (Self::Roll, "roll"),
        (Self::Ring, "ring"),
        (Self::Sting, "sting"),
        (Self::Daub, "daub"),
        (Self::Shoo, "shoo"),
    ];

    pub fn id(self) -> &'static str {
        Self::ALL[self as usize].1
    }

    pub fn named(id: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .find(|(_, name)| *name == id)
            .map(|(deed, _)| *deed)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Link {
    pub deed: Deed,
    /// Who or what does it.
    pub by: Actor,
    /// What it is done to.
    pub thing: usize,
    /// Where that was.
    pub from: usize,
    /// Where it is after, if it still is.
    pub to: Option<usize>,
    /// Who it happens to, or who catches it.
    pub whom: Option<Actor>,
    /// Which link set it off.
    pub cause: usize,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Put,
    /// It came down hard.
    Crash,
    Loud,
    Stolen,
    Eaten,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Put,
    Carried(usize),
    Flung,
    Pushed,
}

const EVAN: usize = 0;
const EMMA: usize = 1;
const LEO: usize = 2;
const NOAH: usize = 3;
const MARA: usize = 4;
const SOFIA: usize = 5;
const MIA: usize = 6;
const JONAS: usize = 7;
const GULL: usize = 8;

pub const ROOF: usize = 0;
const PUB: usize = 1;
const BAKERY: usize = 2;
const LIGHT: usize = 5;
const PIER: usize = 6;

pub fn food(thing: usize) -> bool {
    matches!(THINGS[thing].id, "cake" | "pot" | "jam" | "egg")
}

/// What makes a noise as soon as it is down.
fn loud(thing: usize) -> bool {
    matches!(THINGS[thing].id, "drum" | "gramophone" | "clock")
}

/// Where someone wants a thing they care for.
fn wants(who: usize, thing: usize) -> Option<usize> {
    let to = match (who, THINGS[thing].id) {
        (EVAN, "bed" | "tent" | "bench" | "ladder" | "door" | "signpost") | (NOAH, "chess") => {
            "tree"
        }
        (EMMA, "umbrella" | "snowman") => "beach",
        (EMMA, "mailbox") | (MARA, "cake" | "pot" | "jam" | "egg" | "scarecrow") => "bakery",
        (EMMA, "lantern")
        | (JONAS, "fishbowl" | "goat" | "beehive" | "cannon" | "tub" | "bottle") => "pier",
        (SOFIA, "mirror" | "statue" | "telescope" | "easel" | "rug") => "light",
        _ => return None,
    };
    spot(to)
}

/// What is sat or lain down with once it is where it is wanted.
fn restful(thing: usize) -> bool {
    matches!(THINGS[thing].id, "bed" | "tent" | "bench" | "chess")
}

fn far(from: (f32, f32), to: usize) -> f32 {
    (SPOTS[to].x - from.0).hypot((SPOTS[to].y - from.1) * 1.3)
}

/// The other spots, the nearest first.
fn near(from: usize) -> Vec<usize> {
    let at = (SPOTS[from].x, SPOTS[from].y);
    let mut all: Vec<usize> = (0..SPOTS.len()).filter(|other| *other != from).collect();
    all.sort_by(|a, b| far(at, *a).total_cmp(&far(at, *b)));
    all
}

/// The nearest on the ground.
fn next_to(from: usize) -> usize {
    let mut all = near(from).into_iter();
    all.find(|to| *to != ROOF).expect("there are others")
}

/// Whether the goat can run from one to the other.
fn level(spot: usize) -> u8 {
    match spot {
        ROOF => 0,
        PUB | BAKERY => 1,
        _ => 2,
    }
}

/// All that came of it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Chain {
    /// The first is the putting down.
    pub links: Vec<Link>,
    /// What stands where when it has come to rest.
    pub board: Vec<(usize, usize)>,
    /// The scene it comes to, where, and the thing that brought it about.
    pub scene: Option<(usize, usize, usize)>,
}

struct Run<'a> {
    /// The scenes that may be come to.
    open: &'a [usize],
    scene: Option<(usize, usize, usize)>,
    links: Vec<Link>,
    board: Vec<(usize, usize)>,
    acted: [bool; 9],
    spent: Vec<usize>,
    /// Where everyone is, more or less.
    people: [(f32, f32); 8],
    queue: VecDeque<(Kind, usize, usize, usize)>,
}

/// `thing` put down at `spot` among what stands. A chain that brings about one
/// of the `open` scenes leaves what it takes where it is, and ends with it.
pub fn chain(board: &Board, thing: usize, spot: usize, open: &[usize]) -> Chain {
    let mut run = Run {
        open,
        scene: None,
        links: Vec::new(),
        board: board.to_vec(),
        acted: [false; 9],
        spent: Vec::new(),
        people: RESIDENTS.map(|who| who.home),
        queue: VecDeque::new(),
    };
    let first = run.link(
        Deed::Put,
        Actor::thing(thing),
        thing,
        spot,
        Some(spot),
        None,
        0,
    );
    run.arrive(thing, spot, How::Put, first);
    while let Some((kind, thing, spot, cause)) = run.queue.pop_front() {
        if run.at(thing) == Some(spot) && !run.held(thing) {
            run.respond(kind, thing, spot, cause);
        }
    }
    let alone = |thing: usize| {
        let at = run.at(thing)?;
        let of = |scene: &&usize| {
            let scene = &scenes()[**scene];
            scene.things == [thing] && scene.spot.is_none()
        };
        Some((*open.iter().find(of)?, at, thing))
    };
    let scene = run
        .scene
        .or_else(|| run.links.iter().find_map(|link| alone(link.thing)));
    let mut board = run.board;
    if let Some((scene, ..)) = scene {
        board.retain(|(thing, _)| !scenes()[scene].takes.contains(thing));
    }
    Chain {
        links: run.links,
        board,
        scene,
    }
}

/// Who and what took part, in turn.
pub fn trail(links: &[Link]) -> Vec<Actor> {
    let mut trail: Vec<Actor> = Vec::new();
    for link in links {
        for who in [Some(link.by), link.whom].into_iter().flatten() {
            if trail.last() != Some(&who) {
                trail.push(who);
            }
        }
    }
    trail
}

impl Run<'_> {
    /// Whether a scene is waiting for it to stay where it is.
    fn held(&self, thing: usize) -> bool {
        self.scene
            .is_some_and(|(scene, ..)| scenes()[scene].things.contains(&thing))
    }

    /// Whether `thing` at `spot` brings about something in particular.
    fn brings(&mut self, thing: usize, spot: usize) {
        let fits = |scene: &&usize| {
            let scene = &scenes()[**scene];
            (scene.spot.is_some() || scene.things.len() > 1)
                && scene.spot.is_none_or(|only| only == spot)
                && scene.things.contains(&thing)
                && scene.things.iter().all(|it| self.at(*it) == Some(spot))
        };
        let best = self.open.iter().filter(fits);
        let best = best.max_by_key(|scene| scenes()[**scene].particular());
        self.scene = best.map(|scene| (*scene, spot, thing));
    }

    fn at(&self, thing: usize) -> Option<usize> {
        let mut all = self.board.iter();
        all.find(|(other, _)| *other == thing).map(|(_, at)| *at)
    }

    fn other(&self, thing: usize, spot: usize) -> Option<usize> {
        let mut all = self.board.iter();
        all.find(|(other, at)| *at == spot && *other != thing)
            .map(|(other, _)| *other)
    }

    /// Who makes way for `thing`: the first there that no scene waits for.
    fn pushed(&self, thing: usize, spot: usize) -> Option<usize> {
        let mut all = self.board.iter();
        all.find(|(other, at)| *at == spot && *other != thing && !self.held(*other))
            .map(|(other, _)| *other)
    }

    fn many(&self, spot: usize) -> usize {
        self.board.iter().filter(|(_, at)| *at == spot).count()
    }

    fn spend(&mut self, thing: usize) -> bool {
        let fresh = !self.spent.contains(&thing);
        if fresh {
            self.spent.push(thing);
        }
        fresh
    }

    #[allow(clippy::too_many_arguments)]
    fn link(
        &mut self,
        deed: Deed,
        by: Actor,
        thing: usize,
        from: usize,
        to: Option<usize>,
        whom: Option<Actor>,
        cause: usize,
    ) -> usize {
        self.links.push(Link {
            deed,
            by,
            thing,
            from,
            to,
            whom,
            cause,
        });
        self.board
            .retain(|(other, _)| *other != thing || to == Some(from));
        if let Some(to) = to.filter(|to| *to != from || deed == Deed::Put) {
            self.board.retain(|(other, _)| *other != thing);
            self.board.push((thing, to));
        }
        self.links.len() - 1
    }

    /// `thing` has come to `spot`.
    fn arrive(&mut self, thing: usize, spot: usize, how: How, cause: usize) {
        let kind = if how == How::Flung {
            Kind::Crash
        } else {
            Kind::Put
        };
        self.queue.push_back((kind, thing, spot, cause));
        while self.many(spot) > 2 {
            // Two fit: the one that was there first makes way.
            let old = self.pushed(thing, spot).unwrap_or(thing);
            let to = near(spot)
                .into_iter()
                .find(|to| *to != ROOF && self.many(*to) < 2)
                .unwrap_or(ROOF);
            self.roll(old, to, cause);
        }
        if self.at(thing) != Some(spot) {
            return;
        }
        if loud(thing) && !matches!(how, How::Carried(_)) && self.spend(thing) {
            self.ring(thing, spot, cause);
        }
        if self.scene.is_none() {
            self.brings(thing, spot);
        }
        if !self.held(thing) {
            self.temper(thing, spot, how, cause);
        }
    }

    fn roll(&mut self, thing: usize, to: usize, cause: usize) {
        let from = self.at(thing).expect("it stands");
        let it = self.link(
            Deed::Roll,
            Actor::thing(thing),
            thing,
            from,
            Some(to),
            None,
            cause,
        );
        self.arrive(thing, to, How::Pushed, it);
    }

    fn ring(&mut self, thing: usize, spot: usize, cause: usize) {
        let it = self.link(
            Deed::Ring,
            Actor::thing(thing),
            thing,
            spot,
            Some(spot),
            None,
            cause,
        );
        self.queue.push_back((Kind::Loud, thing, spot, it));
    }

    /// What `thing` does to what is there already, or that to it.
    fn temper(&mut self, thing: usize, spot: usize, how: How, cause: usize) {
        let Some(other) = self.other(thing, spot).filter(|it| !self.held(*it)) else {
            return;
        };
        let hard = matches!(how, How::Flung | How::Pushed);
        for (it, prey) in [(other, thing), (thing, other)] {
            let there = it == other;
            let by = Actor::thing(it);
            match THINGS[it].id {
                "goat" => {
                    if !self.spend(it) {
                        continue;
                    }
                    if edible(prey) {
                        let meal = self.link(Deed::Eat, by, prey, spot, None, None, cause);
                        self.queue.push_back((Kind::Eaten, it, spot, meal));
                    } else {
                        self.fly(by, prey, next_to(spot), cause);
                    }
                    return;
                }
                "seesaw" if there && self.spend(it) => {
                    return self.fly(by, prey, near(spot)[1], cause);
                }
                "cannon" if there && self.spend(it) => {
                    return self.fire(by, it, prey, spot, cause);
                }
                "bed" | "tent" | "umbrella" if there && how == How::Flung && self.spend(it) => {
                    let on = near(spot).into_iter().nth(2).expect("there are others");
                    return self.fly(by, prey, on, cause);
                }
                "balloons" | "kite" if spot != ROOF && self.spend(it) => {
                    return self.rise(it, Some(prey), None, cause);
                }
                "rug" if there && self.spend(it) => {
                    let away =
                        self.link(Deed::Roll, by, prey, spot, Some(next_to(spot)), None, cause);
                    return self.arrive(prey, next_to(spot), How::Pushed, away);
                }
                "snowman" | "egg" | "bottle" if there && self.spend(it) => {
                    return self.roll(it, next_to(spot), cause);
                }
                "ladder" | "statue" | "door" | "scarecrow" if there && hard && self.spend(it) => {
                    return self.roll(it, next_to(spot), cause);
                }
                "signpost" if there => {
                    if let How::Carried(who) = how {
                        if self.spend(it) {
                            // It says it belongs further on.
                            let who = Actor::resident(who);
                            return self.carry(who, prey, near(spot)[1], cause);
                        }
                    }
                }
                "beehive" if self.spend(it) => {
                    let whom = match how {
                        How::Carried(who) => who,
                        _ => self.nearest(spot),
                    };
                    self.acted[whom] = true;
                    self.link(
                        Deed::Sting,
                        by,
                        it,
                        spot,
                        Some(spot),
                        Some(Actor::resident(whom)),
                        cause,
                    );
                    self.people[whom] = (SPOTS[4].x, SPOTS[4].y);
                }
                "drum" | "bell" | "clock" | "piano" if there && hard && self.spend(it) => {
                    self.ring(it, spot, cause);
                }
                "tub" | "easel" if there && hard && self.spend(it) => {
                    self.daub(it, spot, self.nearest(spot), cause);
                }
                "trunk" if there => {
                    if let How::Carried(who) = how {
                        if self.spend(it) {
                            self.daub(it, spot, who, cause);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    fn daub(&mut self, thing: usize, spot: usize, whom: usize, cause: usize) {
        self.link(
            Deed::Daub,
            Actor::thing(thing),
            thing,
            spot,
            Some(spot),
            Some(Actor::resident(whom)),
            cause,
        );
    }

    fn fire(&mut self, by: Actor, cannon: usize, prey: usize, spot: usize, cause: usize) {
        let shot = self.links.len();
        self.queue.push_back((Kind::Loud, cannon, spot, shot));
        let to = *near(spot).last().expect("there are others");
        self.fly(by, prey, to, cause);
    }

    /// `prey` goes through the air to `to`, unless somebody has it first.
    fn fly(&mut self, by: Actor, prey: usize, to: usize, cause: usize) {
        let from = self.at(prey).expect("it stands");
        if food(prey) && !self.acted[GULL] && to != LIGHT {
            self.acted[GULL] = true;
            let it = self.link(
                Deed::Fly,
                by,
                prey,
                from,
                Some(LIGHT),
                Some(Actor::GULL),
                cause,
            );
            self.arrive(prey, LIGHT, How::Pushed, it);
            return self.missed(prey, it);
        }
        let catcher = match THINGS[prey].id {
            "mirror" => Some(SOFIA),
            "fishbowl" => Some(JONAS),
            "egg" => Some(MARA),
            _ => None,
        };
        if let Some((who, home)) = catcher
            .filter(|who| !self.acted[*who])
            .and_then(|who| Some((who, wants(who, prey)?)))
            .filter(|(_, home)| *home != to)
        {
            let who = Actor::resident(who);
            let it = self.link(Deed::Fly, by, prey, from, Some(to), Some(who), cause);
            return self.carry(who, prey, home, it);
        }
        if matches!(THINGS[prey].id, "cake" | "jam") {
            let it = self.link(Deed::Fly, by, prey, from, Some(to), None, cause);
            let whom = Some(Actor::resident(self.nearest(to)));
            self.link(Deed::Splat, Actor::thing(prey), prey, to, None, whom, it);
            return;
        }
        let it = self.link(Deed::Fly, by, prey, from, Some(to), None, cause);
        self.arrive(prey, to, How::Flung, it);
    }

    /// What the gull has is missed.
    fn missed(&mut self, prey: usize, cause: usize) {
        if let Some(it) = self
            .queue
            .iter_mut()
            .find(|(kind, thing, ..)| *thing == prey && *kind == Kind::Put)
        {
            (it.0, it.3) = (Kind::Stolen, cause);
        }
    }

    fn nearest(&self, spot: usize) -> usize {
        let away = |who: &usize| far(self.people[*who], spot);
        (0..RESIDENTS.len())
            .min_by(|a, b| away(a).total_cmp(&away(b)))
            .expect("somebody lives here")
    }

    fn rise(&mut self, lifter: usize, prey: Option<usize>, rider: Option<Actor>, cause: usize) {
        let from = self.at(lifter).expect("it stands");
        let by = Actor::thing(lifter);
        let mut it = cause;
        if let Some(prey) = prey {
            it = self.link(Deed::Rise, by, prey, from, Some(ROOF), rider, cause);
        }
        // It goes up as one, and comes down one after the other.
        let up = self.link(Deed::Rise, by, lifter, from, Some(ROOF), rider, it);
        if let Some(prey) = prey {
            self.arrive(prey, ROOF, How::Pushed, it);
        }
        if self.at(lifter) == Some(ROOF) {
            self.arrive(lifter, ROOF, How::Pushed, up);
        }
    }

    fn carry(&mut self, who: Actor, thing: usize, to: usize, cause: usize) {
        let from = self.at(thing).expect("it stands");
        let index = who.index();
        self.acted[index] = true;
        self.people[index] = (SPOTS[to].x, SPOTS[to].y);
        let it = self.link(Deed::Carry, who, thing, from, Some(to), None, cause);
        self.arrive(thing, to, How::Carried(index), it);
    }

    // ---- who does something about it ----

    fn respond(&mut self, kind: Kind, thing: usize, spot: usize, cause: usize) {
        let new = matches!(kind, Kind::Put | Kind::Crash);
        if new && food(thing) && spot != LIGHT && !self.acted[GULL] {
            // Nobody has told it what the scarecrow is made of.
            let scared = self
                .other(thing, spot)
                .is_some_and(|it| THINGS[it].id == "scarecrow");
            if !scared {
                self.acted[GULL] = true;
                let it = self.link(
                    Deed::Steal,
                    Actor::GULL,
                    thing,
                    spot,
                    Some(LIGHT),
                    None,
                    cause,
                );
                self.arrive(thing, LIGHT, How::Pushed, it);
                return self.missed(thing, it);
            }
        }
        if new && (edible(thing) || THINGS[thing].id == "mirror") {
            // It knows a cake, and another goat, from anywhere on its level.
            let goat = thing_named("goat").expect("a thing");
            if let Some(from) = self
                .at(goat)
                .filter(|from| *from != spot && !self.held(goat))
            {
                if level(from) == level(spot) && !self.spent.contains(&goat) {
                    let by = Actor::thing(goat);
                    let it = self.link(Deed::Run, by, goat, from, Some(spot), None, cause);
                    return self.arrive(goat, spot, How::Pushed, it);
                }
            }
        }
        let mut near: Vec<usize> = (0..RESIDENTS.len())
            .filter(|who| !self.acted[*who])
            .collect();
        near.sort_by(|a, b| far(self.people[*a], spot).total_cmp(&far(self.people[*b], spot)));
        for who in near {
            if self.act(who, kind, thing, spot, cause) {
                return;
            }
        }
    }

    fn act(&mut self, index: usize, kind: Kind, thing: usize, spot: usize, cause: usize) -> bool {
        let who = Actor::resident(index);
        let id = THINGS[thing].id;
        let new = matches!(kind, Kind::Put | Kind::Crash);
        if index == MARA && kind == Kind::Eaten {
            self.acted[index] = true;
            self.people[index] = (SPOTS[spot].x, SPOTS[spot].y);
            let to = next_to(spot);
            let it = self.link(Deed::Shoo, who, thing, spot, Some(to), None, cause);
            // Being chased, it is in no better a temper.
            self.spent.retain(|it| *it != thing);
            self.arrive(thing, to, How::Pushed, it);
            return true;
        }
        if index == MIA && new && !self.spent.contains(&thing) && toy(thing, spot) {
            self.acted[index] = true;
            self.people[index] = (SPOTS[spot].x, SPOTS[spot].y);
            self.plays(who, thing, spot, cause);
            return true;
        }
        let missed = kind == Kind::Stolen && index == MARA;
        if new || missed {
            if let Some(to) = wants(index, thing) {
                if to != spot {
                    self.carry(who, thing, to, cause);
                }
                if restful(thing) && self.at(thing) == Some(to) {
                    self.acted[index] = true;
                    let last = self.links.len() - 1;
                    let from = if to == spot { cause } else { last };
                    self.people[index] = (SPOTS[to].x, SPOTS[to].y);
                    self.link(Deed::Rest, who, thing, to, Some(to), None, from);
                    return true;
                }
                return to != spot;
            }
        }
        let to = match index {
            LEO if kind == Kind::Loud => PIER,
            SOFIA if kind == Kind::Loud && matches!(id, "gramophone" | "piano") => LIGHT,
            NOAH if new && matches!(spot, PUB | BAKERY) && !food(thing) => next_to(spot),
            EVAN if kind == Kind::Crash && !food(thing) && id != "goat" => 3,
            EMMA if matches!(kind, Kind::Loud | Kind::Crash) => {
                let Some(other) = self.other(thing, spot) else {
                    return false;
                };
                if THINGS[other].id == "goat" || self.held(other) {
                    return false;
                }
                self.carry(who, other, next_to(spot), cause);
                return true;
            }
            _ => return false,
        };
        if to == spot {
            return false;
        }
        self.carry(who, thing, to, cause);
        true
    }

    fn plays(&mut self, who: Actor, thing: usize, spot: usize, cause: usize) {
        self.spend(thing);
        let id = THINGS[thing].id;
        let other = self.other(thing, spot).filter(|it| !self.held(*it));
        // Alone on it, up she goes herself.
        let flies = id == "seesaw" && other.is_none();
        let whom = flies.then_some(who);
        let it = self.link(Deed::Play, who, thing, spot, Some(spot), whom, cause);
        match (id, other) {
            ("seesaw", Some(other)) => self.fly(Actor::thing(thing), other, near(spot)[1], it),
            ("seesaw", None) => self.people[MIA] = (SPOTS[ROOF].x, SPOTS[ROOF].y),
            ("cannon", Some(other)) => self.fire(Actor::thing(thing), thing, other, spot, it),
            ("balloons" | "kite", other) => {
                self.people[MIA] = (SPOTS[ROOF].x, SPOTS[ROOF].y);
                self.rise(thing, other, Some(who), it);
            }
            ("trunk", _) => {}
            _ => self.queue.push_back((Kind::Loud, thing, spot, it)),
        }
    }
}

/// What the goat takes for food.
fn edible(thing: usize) -> bool {
    matches!(
        THINGS[thing].id,
        "cake" | "pot" | "jam" | "scarecrow" | "rug"
    )
}

/// What Mia cannot leave alone.
fn toy(thing: usize, spot: usize) -> bool {
    match THINGS[thing].id {
        "seesaw" | "cannon" | "drum" | "bell" | "piano" | "trunk" => true,
        "balloons" | "kite" => spot != ROOF,
        _ => false,
    }
}
