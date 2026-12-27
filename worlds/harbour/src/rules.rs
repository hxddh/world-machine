//! The harbour as a World: what the tide brought, what was put where, and
//! what came of it, each an event with what caused it.

use crate::cast::{SPOTS, THINGS};
use crate::script::{self, Scene};
use std::fmt;
use world_core::{
    Action, ActionError, ActionRegistry, ActionRequest, Entity, EntityId, Event, EventDraft,
    EventId, StateChange, Value, World, WorldState,
};

/// Days in a season, which is one game.
pub const DAYS: i64 = 28;
/// The seasons in a year.
pub const SEASONS: i64 = 4;
/// Days a thing stands before the tide takes it back.
const STANDS: i64 = 6;
/// Things the tide has to choose from in a season.
const TRAY: usize = 16;

const HARBOUR: EntityId = EntityId(1);
const THING: u64 = 100;
const PAGE: u64 = 1_000;

fn thing_id(thing: usize) -> EntityId {
    EntityId(THING + thing as u64)
}

fn page_id(scene: usize) -> EntityId {
    EntityId(PAGE + scene as u64)
}

/// What a turn was refused for, or a record that cannot be read.
#[derive(Debug)]
pub struct HarbourError(String);

impl fmt::Display for HarbourError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for HarbourError {}

fn refused(error: impl fmt::Display) -> HarbourError {
    HarbourError(error.to_string())
}

/// A thing standing in the harbour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Placed {
    pub thing: usize,
    pub spot: usize,
    pub since: i64,
}

/// A scene someone has seen, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub scene: usize,
    pub season: i64,
    pub day: i64,
    pub spot: usize,
    pub thing: usize,
    /// Everything that stood in the harbour then, in the order it stood.
    pub stood: Vec<(usize, usize)>,
    /// What had changed for good by then.
    pub marks: Vec<String>,
}

/// What came of putting something down.
#[derive(Clone, Debug, PartialEq)]
pub enum Day {
    /// Something new.
    Scene(usize),
    Quiet,
}

pub struct Harbour {
    world: World,
    actions: ActionRegistry,
}

impl Harbour {
    /// A new harbour, on the first day of its first season.
    pub fn new(seed: u64) -> Self {
        let mut state = WorldState::default();
        let mut seeded = |entity| {
            state
                .seed_entity(entity)
                .expect("each is seeded once, below");
        };
        seeded(
            Entity::new(HARBOUR, "harbour")
                .with_component("seed", (seed >> 1) as i64)
                .with_component("season", 0)
                .with_component("day", 0)
                .with_component("done", true)
                .with_component("marks", Value::List(Vec::new()))
                .with_component("tray", Value::List(Vec::new()))
                .with_component("offer", Value::List(Vec::new())),
        );
        for (index, thing) in THINGS.iter().enumerate() {
            seeded(Entity::new(thing_id(index), "thing").with_component("name", thing.id));
        }
        let mut harbour = Self::from_world(World::new(state));
        harbour.begin_season().expect("a new harbour begins");
        harbour
    }

    /// The harbour a record tells of.
    pub fn from_world(world: World) -> Self {
        let mut actions = ActionRegistry::new();
        let added = actions
            .register(BeginSeason)
            .and_then(|()| actions.register(BringTide))
            .and_then(|()| actions.register(WashUp))
            .and_then(|()| actions.register(PutDown))
            .and_then(|()| actions.register(Happen))
            .and_then(|()| actions.register(GiveBack))
            .and_then(|()| actions.register(EndSeason));
        added.expect("each action has its own name");
        Self { world, actions }
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    fn act(&mut self, request: ActionRequest) -> Result<EventId, HarbourError> {
        self.world
            .execute(&self.actions, &request)
            .map(|event| event.id)
            .map_err(refused)
    }

    fn held(&self, key: &str) -> Option<&Value> {
        self.world.state().entity(HARBOUR)?.component(key)
    }

    fn number(&self, key: &str) -> i64 {
        number(self.world.state(), HARBOUR, key).unwrap_or_default()
    }

    /// Which game this is, from 1.
    pub fn season(&self) -> i64 {
        self.number("season")
    }

    pub fn day(&self) -> i64 {
        self.number("day")
    }

    /// Whether today's thing has been put down.
    pub fn done(&self) -> bool {
        self.held("done") == Some(&Value::Bool(true))
    }

    /// Whether the season is over and its picture is showing.
    pub fn over(&self) -> bool {
        self.held("over") == Some(&Value::Bool(true))
    }

    pub fn offer(&self) -> Vec<usize> {
        numbers(self.held("offer"))
    }

    /// Which of the tide's three a friend has sent.
    pub fn bottle(&self) -> Option<usize> {
        self.held("bottle").and_then(integer).map(|it| it as usize)
    }

    /// A friend has put `thing` in the sea. It is one of today's three if
    /// today is still open, or else of the next it can be.
    pub fn wash_up(&mut self, thing: usize) -> Result<(), HarbourError> {
        self.act(ActionRequest::new("wash_up").arg("thing", thing as i64))
            .map(|_| ())
    }

    /// What has changed for good.
    pub fn marks(&self) -> Vec<String> {
        match self.held("marks") {
            Some(Value::List(marks)) => marks.iter().filter_map(text).collect(),
            _ => Vec::new(),
        }
    }

    /// Whether the season is the last of a year.
    pub fn year_ends(&self) -> bool {
        self.season() % SEASONS == 0
    }

    /// Whether there is nothing left to see.
    pub fn full(&self) -> bool {
        full(self.world.state())
    }

    /// Whether the last page there is was seen today, or on the day whose
    /// picture is showing: the story ends with it, whatever day it is.
    pub fn ends(&self) -> bool {
        ends(self.world.state())
    }

    /// Everything standing, the first put down first.
    pub fn placed(&self) -> Vec<Placed> {
        placed(self.world.state())
    }

    pub fn standing(&self) -> Vec<(usize, usize)> {
        self.placed()
            .iter()
            .map(|placed| (placed.thing, placed.spot))
            .collect()
    }

    pub fn room(&self, spot: usize, but: Option<usize>) -> bool {
        self.placed()
            .iter()
            .filter(|placed| placed.spot == spot && Some(placed.thing) != but)
            .count()
            < 2
    }

    pub fn seen(&self, scene: usize) -> bool {
        self.world.state().entity(page_id(scene)).is_some()
    }

    /// Whether a scene is over and done with: it has been seen, or its story
    /// has ended the other way.
    pub fn told(&self, scene: usize) -> bool {
        told(self.world.state(), scene)
    }

    /// Every page of the album, by scene.
    pub fn pages(&self) -> Vec<Page> {
        self.world
            .history_index()
            .of_kind("scene_seen")
            .iter()
            .filter_map(|id| page(self.world.event(*id)?))
            .collect()
    }

    /// Whether every scene it has seen is one there is, and is where it was:
    /// not so for a harbour from a version with other scenes.
    pub fn is_whole(&self) -> bool {
        let pages = self.pages();
        pages.len() == self.world.history_index().of_kind("scene_seen").len()
            && pages.iter().all(|page| self.seen(page.scene))
    }

    /// Why a page is in the album: the days its things were put down.
    pub fn because(&self, scene: usize) -> Vec<(usize, i64)> {
        let index = self.world.history_index();
        let Some(event) = index
            .of_kind("scene_seen")
            .iter()
            .filter_map(|id| self.world.event(*id))
            .find(|event| page(event).is_some_and(|page| page.scene == scene))
        else {
            return Vec::new();
        };
        event
            .caused_by
            .iter()
            .filter_map(|id| {
                let cause = self.world.event(*id)?;
                let thing = said(cause, "thing")? as usize;
                Some((thing, said(cause, "day")?))
            })
            .collect()
    }

    /// Whether a scene has not been seen, and what it follows from has been
    /// for a day.
    pub fn awaits(&self, scene: usize) -> bool {
        self.awaits_on(scene, self.season(), self.day())
    }

    fn awaits_on(&self, scene: usize, season: i64, day: i64) -> bool {
        !self.told(scene)
            && follows(
                self.world.state(),
                &script::scenes()[scene],
                season * DAYS + day,
            )
    }

    /// What people hope for: who, which things, and the scene they would
    /// make. What already stands is not thought of, unless it all does; and
    /// nobody hopes for what there is no room for.
    pub fn wishes(&self) -> Vec<(usize, Vec<usize>, usize)> {
        let standing = self.standing();
        let stands = |thing: &usize| standing.iter().any(|(other, _)| other == thing);
        self.wishes_on(self.season(), self.day())
            .into_iter()
            .filter_map(|(who, thing, index)| {
                let scene = &script::scenes()[index];
                let mut things: Vec<usize> = scene.things.clone();
                things.retain(|thing| !stands(thing));
                if things.is_empty() {
                    things.push(thing);
                }
                let room = match things[..] {
                    [thing] => self
                        .set_at(scene, thing)
                        .map_or(scene.spot.is_none(), |at| self.room(at, Some(thing))),
                    _ => true,
                };
                room.then_some((who, things, index))
            })
            .collect()
    }

    fn wishes_on(&self, season: i64, day: i64) -> Vec<(usize, usize, usize)> {
        script::scenes()
            .iter()
            .enumerate()
            .filter(|(index, _)| self.awaits_on(*index, season, day))
            .filter_map(|(index, scene)| scene.wish.map(|(who, thing)| (who, thing, index)))
            .collect()
    }

    /// The scene `thing` would set off at `spot`: one not seen yet if there
    /// is one, the most particular first.
    pub fn would(&self, thing: usize, spot: usize) -> Option<usize> {
        let beside = self
            .placed()
            .iter()
            .find(|placed| placed.spot == spot && placed.thing != thing)
            .map(|placed| placed.thing);
        script::scenes()
            .iter()
            .enumerate()
            .filter(|(index, scene)| scene.suits(thing, spot, beside) && self.awaits(*index))
            .max_by_key(|(index, scene)| (scene.particular(), std::cmp::Reverse(*index)))
            .map(|(index, _)| index)
    }

    /// Where someone who hopes for `thing` takes it, from `spot`, where
    /// nothing would come of it: the scene, and its spot. After a year
    /// everyone knows their way about, and hoping is not needed.
    pub fn wanted_at(&self, thing: usize, spot: usize) -> Option<(usize, usize)> {
        let known = |scene: &Scene| self.season() > SEASONS && scene.carrier().is_some();
        self.taken_to(thing, spot, |scene| scene.wish.is_some())
            .or_else(|| self.taken_to(thing, spot, known))
    }

    fn taken_to(
        &self,
        thing: usize,
        from: usize,
        by: impl Fn(&Scene) -> bool,
    ) -> Option<(usize, usize)> {
        let scenes = script::scenes();
        let at = |index: usize| {
            let scene = &scenes[index];
            let fits = by(scene) && scene.things.contains(&thing) && self.awaits(index);
            let spot = fits.then(|| self.set_at(scene, thing))??;
            self.room(spot, Some(thing)).then_some((index, spot))
        };
        let (index, spot) = (0..scenes.len()).find_map(at)?;
        // Of two endings, the one that is nearer to where it was left.
        let far = |spot: usize| {
            let (a, b) = (&SPOTS[from], &SPOTS[spot]);
            (a.x - b.x).hypot(a.y - b.y)
        };
        let other = scenes[index].other.and_then(at);
        Some(
            other
                .filter(|(_, other)| far(*other) < far(spot))
                .unwrap_or((index, spot)),
        )
    }

    /// Where `thing` has to be for `scene`, as everything stands: beside what
    /// it goes with, or at the scene's own spot.
    fn set_at(&self, scene: &Scene, thing: usize) -> Option<usize> {
        match scene.things.iter().find(|other| **other != thing) {
            Some(other) => {
                let placed = self.placed();
                let at = placed.iter().find(|placed| placed.thing == *other)?.spot;
                scene.spot.is_none_or(|only| only == at).then_some(at)
            }
            None => scene.spot,
        }
    }

    /// What comes of putting `thing` down at `spot`, and where: there, or
    /// where someone carries it.
    pub fn comes_of(&self, thing: usize, spot: usize) -> Option<(usize, usize)> {
        self.would(thing, spot)
            .map(|scene| (scene, spot))
            .or_else(|| self.wanted_at(thing, spot).filter(|(_, at)| *at != spot))
    }

    /// Puts `thing` down at `spot`: today's one thing.
    pub fn put(&mut self, thing: usize, spot: usize) -> Result<Day, HarbourError> {
        if !self.room(spot, Some(thing)) || self.standing().contains(&(thing, spot)) {
            return Err(refused("it cannot be put there"));
        }
        let meant = spot;
        let comes = self.comes_of(thing, spot);
        let spot = comes.map_or(spot, |(_, at)| at);
        let beside = self
            .placed()
            .iter()
            .find(|placed| placed.spot == spot && placed.thing != thing)
            .map(|placed| placed.thing);
        let mut request = ActionRequest::new("put_down")
            .arg("thing", thing as i64)
            .arg("spot", spot as i64)
            .arg("meant", meant as i64);
        if let Some(tide) = self.world.history_index().of_kind("tide_came").last() {
            request = request.caused_by(*tide);
        }
        let down = self.act(request)?;
        let Some((scene, _)) = comes else {
            return Ok(Day::Quiet);
        };
        let mut request = ActionRequest::new("happen")
            .arg("scene", scene as i64)
            .arg("thing", thing as i64)
            .arg("spot", spot as i64)
            .caused_by(down);
        if let Some(earlier) = beside
            .filter(|beside| script::scenes()[scene].things.contains(beside))
            .and_then(|beside| self.put_down(beside))
        {
            request = request.caused_by(earlier);
        }
        self.act(request)?;
        Ok(Day::Scene(scene))
    }

    /// The event that put `thing` where it stands.
    fn put_down(&self, thing: usize) -> Option<EventId> {
        self.world
            .history_index()
            .of_kind("put_down")
            .iter()
            .rev()
            .copied()
            .find(|id| {
                self.world.event(*id).and_then(|event| said(event, "thing")) == Some(thing as i64)
            })
    }

    /// Gives a standing thing back to the sea. It costs no day.
    pub fn give_back(&mut self, thing: usize) -> Result<(), HarbourError> {
        self.act(ActionRequest::new("give_back").arg("thing", thing as i64))
            .map(|_| ())
    }

    /// The next morning, or the end of the season.
    pub fn next_day(&mut self) -> Result<(), HarbourError> {
        if self.day() >= DAYS || self.ends() {
            return self.act(ActionRequest::new("end_season")).map(|_| ());
        }
        let day = self.day() + 1;
        self.tide(day)
    }

    /// A new season, with other things in it.
    pub fn begin_season(&mut self) -> Result<(), HarbourError> {
        let season = self.season() + 1;
        let tray = self.tray(season);
        self.act(
            ActionRequest::new("begin_season")
                .arg("season", season)
                .arg("tray", list(&tray)),
        )?;
        self.tide(1)
    }

    fn tide(&mut self, day: i64) -> Result<(), HarbourError> {
        let offer = self.next_offer(day);
        let mut request = ActionRequest::new("bring_tide")
            .arg("day", day)
            .arg("offer", list(&offer));
        if let Some(last) = self.world.events().last() {
            request = request.caused_by(last.id);
        }
        self.act(request).map(|_| ())
    }

    fn dice(&self, season: i64, day: i64) -> Dice {
        let seed = self.number("seed") as u64;
        Dice(seed ^ (season as u64) << 32 ^ (day as u64) << 8)
    }

    /// The things of a season: those with the most still to show, and for
    /// each thing one it does something with.
    fn tray(&self, season: i64) -> Vec<usize> {
        let mut dice = self.dice(season, 0);
        let scenes = script::scenes();
        let unseen: Vec<&Scene> = scenes
            .iter()
            .enumerate()
            .filter(|(index, _)| !self.told(*index))
            .map(|(_, scene)| scene)
            .collect();
        // The fewer are left, the surer both halves of one come together.
        let rare = 6.0 / unseen.len().max(1) as f32;
        let last = numbers(self.held("tray"));
        let mut tray: Vec<usize> = Vec::new();
        while tray.len() < TRAY.min(THINGS.len()) {
            let score = |thing: usize, dice: &mut Dice| {
                let mut score = dice.unit() * 3.0;
                for scene in &unseen {
                    if !scene.things.contains(&thing) {
                        continue;
                    }
                    let whole = scene
                        .things
                        .iter()
                        .all(|other| *other == thing || tray.contains(other));
                    score += if whole { 1.2 } else { 0.15 } + rare;
                }
                if last.contains(&thing) {
                    score -= 1.5;
                }
                score
            };
            let best = (0..THINGS.len())
                .filter(|thing| !tray.contains(thing))
                .map(|thing| (score(thing, &mut dice), thing))
                .max_by(|a, b| a.0.total_cmp(&b.0));
            match best {
                Some((_, thing)) => tray.push(thing),
                None => break,
            }
        }
        tray
    }

    /// Three of the season's things that are not standing, those with
    /// something new to show first, and not all of yesterday's again.
    fn next_offer(&self, day: i64) -> Vec<usize> {
        let mut dice = self.dice(self.season(), day);
        let standing: Vec<usize> = self
            .placed()
            .iter()
            .filter(|placed| day - placed.since < STANDS)
            .map(|placed| placed.thing)
            .collect();
        let last = self.offer();
        // What someone hopes for comes sooner, whether or not it is one of
        // the season's.
        let hoped: Vec<usize> = self
            .wishes_on(self.season(), day)
            .iter()
            .flat_map(|(_, _, scene)| script::scenes()[*scene].things.clone())
            .collect();
        let mut things = numbers(self.held("tray"));
        things.extend(
            hoped
                .iter()
                .filter(|thing| !things.contains(thing))
                .copied()
                .collect::<Vec<_>>(),
        );
        things.sort_unstable();
        things.dedup();
        let mut free: Vec<(f32, usize)> = things
            .into_iter()
            .filter(|thing| !standing.contains(thing))
            .map(|thing| {
                let new = (0..SPOTS.len())
                    .filter(|spot| self.room(*spot, None))
                    .filter_map(|spot| self.would(thing, spot))
                    .map(|scene| script::scenes()[scene].particular())
                    .max()
                    .unwrap_or(0);
                let stale = if last.contains(&thing) { 0.5 } else { 0.0 };
                // Best of all is what would make someone's wish come true today.
                let hoped = match (self.wanted_at(thing, 0), hoped.contains(&thing)) {
                    (Some(_), _) => 2.2,
                    (_, true) => 0.8,
                    _ => 0.0,
                };
                (
                    dice.unit() + (new as f32).min(4.0) * 0.3 + hoped - stale,
                    thing,
                )
            })
            .collect();
        free.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut offer: Vec<usize> = free.into_iter().take(3).map(|(_, thing)| thing).collect();
        // While there is anything left to see, one of the three shows it.
        let shows = |thing: &usize| {
            self.wanted_at(*thing, 0).is_some()
                || (0..SPOTS.len())
                    .any(|spot| self.room(spot, None) && self.would(*thing, spot).is_some())
        };
        if !offer.iter().any(shows) {
            let from = (dice.unit() * THINGS.len() as f32) as usize;
            let other = (0..THINGS.len())
                .map(|step| (from + step) % THINGS.len())
                .find(|thing| !standing.contains(thing) && shows(thing));
            if let (Some(other), Some(last)) = (other, offer.last_mut()) {
                *last = other;
            } else {
                // Or else what goes with something still to come.
                let mut halves: Vec<usize> = script::scenes()
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| self.awaits_on(*index, self.season(), day))
                    .flat_map(|(_, scene)| scene.things.clone())
                    .filter(|thing| !standing.contains(thing) && !offer.contains(thing))
                    .collect();
                halves.sort_unstable();
                halves.dedup();
                for (place, thing) in offer.iter_mut().rev().zip(halves) {
                    *place = thing;
                }
            }
        }
        // What a friend sent and the tide has not brought yet.
        let sent = self.held("sent").and_then(integer).map(|it| it as usize);
        if let Some(sent) = sent.filter(|sent| !standing.contains(sent)) {
            put_among(&mut offer, sent);
        }
        offer
    }

    /// Something still to be seen, for someone to wonder about aloud: one
    /// of `thing`'s, if it has any.
    pub fn hint(&self, thing: usize) -> Option<usize> {
        let tray = numbers(self.held("tray"));
        let mut left: Vec<usize> = (0..script::scenes().len())
            .filter(|index| self.awaits(*index))
            .filter(|index| {
                script::scenes()[*index]
                    .things
                    .iter()
                    .all(|thing| tray.contains(thing))
            })
            .collect();
        left.sort_by_key(|index| {
            let scene = &script::scenes()[*index];
            (!scene.things.contains(&thing), scene.particular())
        });
        left.first().copied()
    }
}

/// A run of numbers that is the same for the same start.
struct Dice(u64);

impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }
}

fn text(value: &Value) -> Option<String> {
    match value {
        Value::Text(text) => Some(text.clone()),
        _ => None,
    }
}

fn integer(value: &Value) -> Option<i64> {
    match value {
        Value::Integer(number) => Some(*number),
        _ => None,
    }
}

fn numbers(value: Option<&Value>) -> Vec<usize> {
    match value {
        Some(Value::List(all)) => all
            .iter()
            .filter_map(integer)
            .map(|number| number as usize)
            .collect(),
        _ => Vec::new(),
    }
}

fn list(all: &[usize]) -> Value {
    Value::List(
        all.iter()
            .map(|number| Value::Integer(*number as i64))
            .collect(),
    )
}

fn number(state: &WorldState, entity: EntityId, key: &str) -> Option<i64> {
    state.entity(entity)?.component(key).and_then(integer)
}

fn said(event: &Event, key: &str) -> Option<i64> {
    event.payload.get(key).and_then(integer)
}

fn page(event: &Event) -> Option<Page> {
    let stood = numbers(event.payload.get("stood"));
    Some(Page {
        // By name: a later version may keep its scenes in another order.
        scene: match event.payload.get("name")? {
            Value::Text(name) => script::scenes().iter().position(|scene| scene.id == name)?,
            _ => return None,
        },
        season: said(event, "season")?,
        day: said(event, "day")?,
        spot: said(event, "spot")? as usize,
        thing: said(event, "thing")? as usize,
        stood: stood
            .as_chunks()
            .0
            .iter()
            .map(|[thing, spot]| (*thing, *spot))
            .collect(),
        marks: match event.payload.get("marks") {
            Some(Value::List(marks)) => marks.iter().filter_map(text).collect(),
            _ => Vec::new(),
        },
    })
}

fn placed(state: &WorldState) -> Vec<Placed> {
    let mut found: Vec<(i64, Placed)> = (0..THINGS.len())
        .filter_map(|thing| {
            let id = thing_id(thing);
            Some((
                number(state, id, "order")?,
                Placed {
                    thing,
                    spot: number(state, id, "spot")? as usize,
                    since: number(state, id, "since")?,
                },
            ))
        })
        .collect();
    found.sort_by_key(|(order, _)| *order);
    found.into_iter().map(|(_, placed)| placed).collect()
}

fn invalid(what: impl Into<String>) -> ActionError {
    ActionError::Invalid(what.into())
}

fn asked(request: &ActionRequest, key: &str) -> Result<i64, ActionError> {
    request
        .args
        .get(key)
        .and_then(integer)
        .ok_or_else(|| invalid(format!("{key} is missing")))
}

fn within(value: i64, many: usize, what: &str) -> Result<usize, ActionError> {
    usize::try_from(value)
        .ok()
        .filter(|value| *value < many)
        .ok_or_else(|| invalid(format!("no such {what}")))
}

fn set(entity: EntityId, key: &str, value: impl Into<Value>) -> StateChange {
    StateChange::SetComponent {
        entity,
        key: key.into(),
        value: value.into(),
    }
}

/// Whether what `scene` follows from has been seen, and slept on.
fn follows(state: &WorldState, scene: &Scene, when: i64) -> bool {
    scene.after.is_none_or(|before| {
        script::scenes()
            .iter()
            .position(|other| other.id == before)
            .map(page_id)
            .and_then(|page| {
                Some(number(state, page, "season")? * DAYS + number(state, page, "day")?)
            })
            .is_some_and(|seen| when - seen >= 2)
    })
}

fn told(state: &WorldState, scene: usize) -> bool {
    let seen = |scene: usize| state.entity(page_id(scene)).is_some();
    seen(scene) || script::scenes()[scene].other.is_some_and(seen)
}

fn full(state: &WorldState) -> bool {
    (0..script::scenes().len()).all(|scene| told(state, scene))
}

fn ends(state: &WorldState) -> bool {
    let at = |entity, key| number(state, entity, key);
    let today = (at(HARBOUR, "season"), at(HARBOUR, "day"));
    full(state)
        && (0..script::scenes().len())
            .map(page_id)
            .any(|page| (at(page, "season"), at(page, "day")) == today)
}

/// Makes `thing` one of the tide's three: in the middle, where it takes the
/// place of neither what is hoped for nor what shows something new.
fn put_among(offer: &mut [usize], thing: usize) {
    if !offer.contains(&thing) {
        if let Some(middle) = offer.get_mut(1) {
            *middle = thing;
        }
    }
}

/// `thing` is no longer standing anywhere.
fn lift(thing: usize) -> [StateChange; 3] {
    ["spot", "since", "order"].map(|key| StateChange::RemoveComponent {
        entity: thing_id(thing),
        key: key.into(),
    })
}

fn draft(kind: &str, request: &ActionRequest) -> EventDraft {
    let mut draft = EventDraft::new(kind);
    draft.caused_by.clone_from(&request.caused_by);
    draft
}

fn flag(state: &WorldState, key: &str) -> bool {
    state
        .entity(HARBOUR)
        .and_then(|harbour| harbour.component(key))
        == Some(&Value::Bool(true))
}

struct BeginSeason;

impl Action for BeginSeason {
    fn name(&self) -> &'static str {
        "begin_season"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let season = asked(request, "season")?;
        if number(state, HARBOUR, "season") != Some(season - 1) {
            return Err(invalid("seasons come in order"));
        }
        if season > 1 && !flag(state, "over") {
            return Err(invalid("this season is not over"));
        }
        let tray = request.args.get("tray").cloned().unwrap_or(Value::Null);
        if numbers(Some(&tray)).len() < 6 {
            return Err(invalid("a season needs things"));
        }
        let mut event = draft("season_began", request);
        event.payload.insert("season".into(), season.into());
        event.changes = vec![
            set(HARBOUR, "season", season),
            set(HARBOUR, "day", 0),
            set(HARBOUR, "over", false),
            set(HARBOUR, "done", true),
            set(HARBOUR, "tray", tray),
        ];
        for standing in placed(state) {
            event.changes.extend(lift(standing.thing));
        }
        Ok(event)
    }
}

struct BringTide;

impl Action for BringTide {
    fn name(&self) -> &'static str {
        "bring_tide"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let day = asked(request, "day")?;
        if number(state, HARBOUR, "day") != Some(day - 1) || day > DAYS {
            return Err(invalid("days come in order"));
        }
        if !flag(state, "done") {
            return Err(invalid("today is not done"));
        }
        let offer = request.args.get("offer").cloned().unwrap_or(Value::Null);
        if numbers(Some(&offer)).is_empty() {
            return Err(invalid("the tide brings something"));
        }
        let mut event = draft("tide_came", request);
        event.payload.insert("day".into(), day.into());
        event.payload.insert("offer".into(), offer.clone());
        event.changes = vec![
            set(HARBOUR, "day", day),
            set(HARBOUR, "done", false),
            set(HARBOUR, "offer", offer),
        ];
        // What a friend sent is here for a day.
        let gone = |key: &str| StateChange::RemoveComponent {
            entity: HARBOUR,
            key: key.into(),
        };
        if number(state, HARBOUR, "bottle").is_some() {
            event.changes.push(gone("bottle"));
        }
        if let Some(sent) = number(state, HARBOUR, "sent") {
            if numbers(event.payload.get("offer")).contains(&(sent as usize)) {
                event.changes.push(gone("sent"));
                event.changes.push(set(HARBOUR, "bottle", sent));
            }
        }
        for old in placed(state) {
            if day - old.since >= STANDS {
                event.changes.extend(lift(old.thing));
            }
        }
        Ok(event)
    }
}

struct WashUp;

impl Action for WashUp {
    fn name(&self) -> &'static str {
        "wash_up"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let thing = within(asked(request, "thing")?, THINGS.len(), "thing")?;
        let mut event = draft("washed_up", request);
        event.targets = vec![thing_id(thing)];
        event.payload.insert("thing".into(), (thing as i64).into());
        let stands = placed(state).iter().any(|placed| placed.thing == thing);
        if !flag(state, "done") && !flag(state, "over") && !stands {
            let harbour = state.entity(HARBOUR);
            let mut offer = numbers(harbour.and_then(|harbour| harbour.component("offer")));
            put_among(&mut offer, thing);
            event.changes = vec![
                set(HARBOUR, "bottle", thing as i64),
                set(HARBOUR, "offer", list(&offer)),
            ];
        } else {
            event.changes = vec![set(HARBOUR, "sent", thing as i64)];
        }
        Ok(event)
    }
}

struct PutDown;

impl Action for PutDown {
    fn name(&self) -> &'static str {
        "put_down"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let thing = within(asked(request, "thing")?, THINGS.len(), "thing")?;
        let spot = within(asked(request, "spot")?, SPOTS.len(), "spot")?;
        // Where it was let go of, before anyone carried it off.
        let meant = within(asked(request, "meant")?, SPOTS.len(), "spot")?;
        if flag(state, "done") || flag(state, "over") {
            return Err(invalid("today's thing is already down"));
        }
        let standing = placed(state);
        let offer = numbers(
            state
                .entity(HARBOUR)
                .and_then(|harbour| harbour.component("offer")),
        );
        let before = standing.iter().find(|placed| placed.thing == thing);
        if before.is_none() && !offer.contains(&thing) {
            return Err(invalid("the tide did not bring that today"));
        }
        if before.is_some_and(|before| before.spot == spot) {
            return Err(invalid("it stands there already"));
        }
        let here = standing
            .iter()
            .filter(|placed| placed.spot == spot && placed.thing != thing)
            .count();
        if here >= 2 {
            return Err(invalid("there is no room there"));
        }
        let day = number(state, HARBOUR, "day").unwrap_or_default();
        let order = standing
            .iter()
            .filter_map(|placed| number(state, thing_id(placed.thing), "order"))
            .max()
            .unwrap_or_default();
        let mut event = draft("put_down", request);
        event.targets = vec![thing_id(thing)];
        for (key, value) in [
            ("thing", thing as i64),
            ("spot", spot as i64),
            ("meant", meant as i64),
            ("day", day),
        ] {
            event.payload.insert(key.into(), value.into());
        }
        event.changes = vec![
            set(thing_id(thing), "spot", spot as i64),
            set(thing_id(thing), "since", day),
            set(thing_id(thing), "order", order + 1),
            set(HARBOUR, "done", true),
        ];
        Ok(event)
    }
}

struct Happen;

impl Action for Happen {
    fn name(&self) -> &'static str {
        "happen"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let index = within(asked(request, "scene")?, script::scenes().len(), "scene")?;
        let thing = within(asked(request, "thing")?, THINGS.len(), "thing")?;
        let spot = within(asked(request, "spot")?, SPOTS.len(), "spot")?;
        let scene = &script::scenes()[index];
        let standing = placed(state);
        if told(state, index) {
            return Err(invalid("that has been seen"));
        }
        let when = number(state, HARBOUR, "season").unwrap_or_default() * DAYS
            + number(state, HARBOUR, "day").unwrap_or_default();
        if !follows(state, scene, when) {
            return Err(invalid("something else comes first"));
        }
        let beside = standing
            .iter()
            .find(|placed| placed.spot == spot && placed.thing != thing)
            .map(|placed| placed.thing);
        let stands = standing
            .iter()
            .any(|placed| placed.thing == thing && placed.spot == spot);
        if !stands || !scene.suits(thing, spot, beside) {
            return Err(invalid("what it needs is not there"));
        }
        let harbour = state.entity(HARBOUR).ok_or_else(|| invalid("no harbour"))?;
        let marks = match harbour.component("marks") {
            Some(Value::List(marks)) => marks.clone(),
            _ => Vec::new(),
        };
        let stood: Vec<usize> = standing
            .iter()
            .flat_map(|placed| [placed.thing, placed.spot])
            .collect();
        let day = number(state, HARBOUR, "day").unwrap_or_default();
        let season = number(state, HARBOUR, "season").unwrap_or_default();
        let mut event = draft("scene_seen", request);
        for (key, value) in [
            ("scene", index as i64),
            ("thing", thing as i64),
            ("spot", spot as i64),
            ("day", day),
            ("season", season),
        ] {
            event.payload.insert(key.into(), value.into());
        }
        event.payload.insert("name".into(), scene.id.into());
        event.payload.insert("stood".into(), list(&stood));
        event
            .payload
            .insert("marks".into(), Value::List(marks.clone()));
        event.changes = vec![StateChange::CreateEntity(
            Entity::new(page_id(index), "page")
                .with_component("scene", scene.id)
                .with_component("season", season)
                .with_component("day", day),
        )];
        for used in &scene.takes {
            event.changes.extend(lift(*used));
        }
        if let Some(mark) = scene.leaves {
            let mark = Value::from(mark);
            if !marks.contains(&mark) {
                let mut marks = marks;
                marks.push(mark);
                event
                    .changes
                    .push(set(HARBOUR, "marks", Value::List(marks)));
            }
        }
        Ok(event)
    }
}

struct GiveBack;

impl Action for GiveBack {
    fn name(&self) -> &'static str {
        "give_back"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let thing = within(asked(request, "thing")?, THINGS.len(), "thing")?;
        if !placed(state).iter().any(|placed| placed.thing == thing) {
            return Err(invalid("it is not standing anywhere"));
        }
        let mut event = draft("given_back", request);
        event.targets = vec![thing_id(thing)];
        event.payload.insert("thing".into(), (thing as i64).into());
        event.changes = lift(thing).to_vec();
        Ok(event)
    }
}

struct EndSeason;

impl Action for EndSeason {
    fn name(&self) -> &'static str {
        "end_season"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let last = number(state, HARBOUR, "day") == Some(DAYS) || ends(state);
        if !last || !flag(state, "done") {
            return Err(invalid("the season has days left"));
        }
        if flag(state, "over") {
            return Err(invalid("the season is over"));
        }
        let mut event = draft("season_ended", request);
        event.payload.insert(
            "season".into(),
            number(state, HARBOUR, "season").unwrap_or_default().into(),
        );
        event.changes = vec![
            set(HARBOUR, "over", true),
            set(HARBOUR, "offer", Value::List(Vec::new())),
        ];
        Ok(event)
    }
}
