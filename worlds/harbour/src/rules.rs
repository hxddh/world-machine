//! The harbour as a World: what the tide brought, what was put where, and
//! everything it set off, each an event with what caused it.
//!
//! The record is of today. What came before it is how things stand, the
//! album among them, so a harbour is no larger for its years.

use crate::cast::{Actor, Thing, SPOTS, THINGS};
use crate::chain::{chain, room, Chain, Deed};
use crate::script::{self, scenes};
use std::fmt;
use world_core::{
    Action, ActionError, ActionRegistry, ActionRequest, Entity, EntityId, Event, EventDraft,
    EventId, StateChange, Value, World, WorldState,
};

/// Days before the season turns.
pub const DAYS: i64 = 14;
/// Days a thing stands before the tide takes it back.
const STANDS: i64 = 7;
/// How many things there are to begin with, for the first one to set off.
const FIRST: usize = 4;
/// How far a thing put down should reach, on the whole: the tide brings
/// what comes near it.
const REACH: f32 = 4.0;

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

/// A scene someone has seen, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub scene: usize,
    pub day: i64,
    pub spot: usize,
    /// The thing that brought it about.
    pub thing: usize,
    /// Everything that stood in the harbour then, in the order it stood.
    pub stood: Vec<(usize, usize)>,
    /// What had changed for good by then.
    pub marks: Vec<String>,
}

/// One morning of a harbour and what was done with it, for somebody else to
/// see and to try for themselves.
#[derive(Clone, Debug, PartialEq)]
pub struct Invite {
    pub day: i64,
    /// What stood where before anything was put down.
    pub board: Vec<(usize, usize)>,
    pub offer: Vec<usize>,
    pub thing: usize,
    pub spot: usize,
    /// The scene it came to.
    pub scene: Option<usize>,
}

impl Invite {
    /// As it goes in an address.
    pub fn name(&self) -> String {
        let letter = |thing: usize| char::from_digit(thing as u32, 36).expect("one of 36");
        let place = |(thing, spot): &(usize, usize)| format!("{}{spot}", letter(*thing));
        let board: String = self.board.iter().map(place).collect();
        let offer: String = self.offer.iter().map(|thing| letter(*thing)).collect();
        let put = place(&(self.thing, self.spot));
        let scene = self.scene.map_or("", |scene| scenes()[scene].id);
        format!("{}.{board}.{offer}.{put}.{scene}", self.day)
    }

    pub fn read(name: &str) -> Option<Self> {
        let parts: Vec<&str> = name.split('.').collect();
        let [day, board, offer, put, scene] = parts[..] else {
            return None;
        };
        let letter = |c: char| {
            let thing = c.to_digit(36)? as usize;
            (thing < THINGS.len()).then_some(thing)
        };
        let places = |text: &str| -> Option<Vec<(usize, usize)>> {
            let all: Vec<char> = text.chars().collect();
            let (pairs, rest) = all.as_chunks::<2>();
            let place = |[thing, spot]: &[char; 2]| {
                let spot = spot.to_digit(10)? as usize;
                Some((letter(*thing)?, Some(spot).filter(|it| *it < SPOTS.len())?))
            };
            rest.is_empty().then_some(())?;
            pairs.iter().map(place).collect()
        };
        let board = places(board)?;
        let offer: Vec<usize> = offer.chars().map(letter).collect::<Option<_>>()?;
        let [(thing, spot)] = places(put)?[..] else {
            return None;
        };
        let mut all: Vec<usize> = board.iter().map(|(thing, _)| *thing).collect();
        all.extend(&offer);
        all.sort_unstable();
        let once = all.windows(2).all(|two| two[0] != two[1]);
        let fits = |spot| board.iter().filter(|(_, at)| *at == spot).count() <= room(spot);
        let total_room: usize = (0..SPOTS.len()).map(room).sum();
        let sound =
            once && (0..SPOTS.len()).all(fits) && board.len() < total_room && offer.len() == 3;
        (sound && offer.contains(&thing)).then_some(())?;
        Some(Self {
            day: day.parse().ok().filter(|day| (1..100_000).contains(day))?,
            board,
            offer,
            thing,
            spot,
            scene: match scene {
                "" => None,
                id => Some(scenes().iter().position(|scene| scene.id == id)?),
            },
        })
    }
}

pub struct Harbour {
    world: World,
    actions: ActionRegistry,
}

impl Harbour {
    /// A harbour nobody has been to, on its first morning.
    pub fn new(seed: u64) -> Self {
        let mut dice = Dice(seed ^ 0x5eed);
        let mut board: Vec<(usize, usize)> = Vec::new();
        while board.len() < FIRST {
            let thing = dice.below(THINGS.len());
            // The roof is kept for whatever gets up there.
            let spot = 1 + dice.below(SPOTS.len() - 1);
            if board.iter().all(|it| it.0 != thing && it.1 != spot) {
                board.push((thing, spot));
            }
        }
        let mut harbour = Self::from_world(World::new(baseline(seed, 0, &board)));
        harbour.next_day().expect("a new harbour begins");
        harbour
    }

    /// The morning somebody else had, to be tried. Nothing in it is kept.
    pub fn visit(invite: &Invite) -> Self {
        let mut state = baseline(0, invite.day - 1, &invite.board);
        let only = invite.scene.map_or(-1, |scene| scene as i64);
        let guest = Entity::new(EntityId(2), "guest").with_component("only", only);
        state.seed_entity(guest).expect("it is seeded once");
        let mut harbour = Self::from_world(World::new(state));
        harbour
            .tide(invite.day, &invite.offer)
            .expect("an invitation is read before it is taken up");
        harbour
    }

    /// The harbour a record tells of.
    pub fn from_world(world: World) -> Self {
        let mut actions = ActionRegistry::new();
        let added = actions
            .register(BringTide)
            .and_then(|()| actions.register(PutDown))
            .and_then(|()| actions.register(SetOff))
            .and_then(|()| actions.register(Happen))
            .and_then(|()| actions.register(TakeBack));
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

    /// The first is 1, and there is no last.
    pub fn day(&self) -> i64 {
        self.number("day")
    }

    /// Whether today's thing has been put down.
    pub fn done(&self) -> bool {
        self.held("done") == Some(&Value::Bool(true))
    }

    pub fn offer(&self) -> Vec<usize> {
        numbers(self.held("offer"))
    }

    /// What has changed for good.
    pub fn marks(&self) -> Vec<String> {
        marks(self.world.state())
    }

    /// Everything standing, the first put down first.
    pub fn standing(&self) -> Vec<(usize, usize)> {
        let all = placed(self.world.state());
        all.iter().map(|it| (it.thing, it.spot)).collect()
    }

    /// What stood before today's thing was put down.
    pub fn morning(&self) -> Vec<(usize, usize)> {
        let all = morning(self.world.state());
        all.iter().map(|it| (it.thing, it.spot)).collect()
    }

    pub fn seen(&self, scene: usize) -> bool {
        self.world.state().entity(page_id(scene)).is_some()
    }

    /// Whether there is nothing left to see.
    pub fn full(&self) -> bool {
        (0..scenes().len()).all(|scene| self.seen(scene))
    }

    /// Whether the last page there is was seen today.
    pub fn ends(&self) -> bool {
        let today = self.day();
        let of = |scene| number(self.world.state(), page_id(scene), "day");
        self.full() && (0..scenes().len()).any(|scene| of(scene) == Some(today))
    }

    /// The scenes that may be come to today.
    pub fn open(&self) -> Vec<usize> {
        let state = self.world.state();
        let only = number(state, EntityId(2), "only");
        (0..scenes().len())
            .filter(|scene| match only {
                Some(only) => only == *scene as i64 && !self.seen(*scene),
                None => awaits(state, *scene),
            })
            .collect()
    }

    /// What would come of `thing` at `spot`.
    pub fn would(&self, thing: usize, spot: usize) -> Chain {
        chain(&self.standing(), thing, spot, &self.open())
    }

    /// Who would be the first to do something about `thing` at `spot`. No
    /// more than that is told before it is put down.
    pub fn stirs(&self, thing: usize, spot: usize) -> Option<Actor> {
        self.stirs_detail(thing, spot).map(|(who, _)| who)
    }

    /// Like [`Self::stirs`], and whether putting `thing` at `spot` leads to
    /// an unseen scene.
    pub fn stirs_detail(&self, thing: usize, spot: usize) -> Option<(Actor, bool)> {
        let made = self.would(thing, spot);
        let itself = Actor::thing(thing);
        let first = made.links[1..].iter().find_map(|link| {
            let alive = link.by.as_thing().is_none();
            let who = if alive { Some(link.by) } else { link.whom };
            who.or(Some(link.by)).filter(|who| *who != itself)
        });
        let who = first.or_else(|| {
            let (scene, ..) = made.scene?;
            let mut words = scenes()[scene]
                .moves
                .iter()
                .flat_map(|(_, line)| line.split(|c: char| !c.is_ascii_alphanumeric()));
            words.find_map(|word| {
                Actor::named(word).filter(|who| who.as_resident().is_some() || *who == Actor::GULL)
            })
        })?;
        Some((who, made.scene.is_some()))
    }

    /// Every page of the album, in the order they were seen.
    pub fn pages(&self) -> Vec<Page> {
        let state = self.world.state();
        let mut all: Vec<_> = pages(state).filter_map(page).collect();
        all.sort_by_cached_key(|page| number(state, page_id(page.scene), "order"));
        all
    }

    /// The page of `scene`, once it has been seen.
    pub fn page(&self, scene: usize) -> Option<Page> {
        page(self.world.state().entity(page_id(scene))?)
    }

    /// Whether everything in it is something there is: not so for a harbour
    /// from a version with other scenes or other things.
    pub fn is_whole(&self) -> bool {
        let state = self.world.state();
        let known = |(index, thing): (usize, &Thing)| {
            let name = state.entity(thing_id(index))?.component("name");
            name.and_then(text).filter(|name| name == thing.id)
        };
        let offer = self.offer();
        let morning = self.morning();
        let unique_offer = offer.len() == 3
            && offer[0] != offer[1]
            && offer[0] != offer[2]
            && offer[1] != offer[2]
            && offer.iter().all(|thing| *thing < THINGS.len())
            && offer
                .iter()
                .all(|thing| morning.iter().all(|(stood, _)| stood != thing));
        THINGS.iter().enumerate().all(|it| known(it).is_some())
            && (1..=1_000_000_000).contains(&self.day())
            && unique_offer
            && sound(&self.standing())
            && sound(&morning)
            && pages(state).all(|it| page(it).is_some())
    }

    /// The thing a page began with: what was put down, before everything
    /// that came of it brought the page about.
    pub fn began(&self, scene: usize) -> Option<usize> {
        number(self.world.state(), page_id(scene), "began").map(|thing| thing as usize)
    }

    /// Today as somebody else could try it, once something is down.
    pub fn invite(&self) -> Option<Invite> {
        let of = |kind: &str| self.world.events().iter().find(|event| event.kind == kind);
        let put = of("put_down")?;
        Some(Invite {
            day: self.day(),
            board: self.morning(),
            offer: self.offer(),
            thing: said(put, "thing")? as usize,
            spot: said(put, "spot")? as usize,
            scene: of("scene_seen")
                .and_then(|seen| said(seen, "scene"))
                .map(|scene| scene as usize),
        })
    }

    /// Puts `thing` down at `spot`, and lets everything happen that comes
    /// of it.
    pub fn put(&mut self, thing: usize, spot: usize) -> Result<Chain, HarbourError> {
        let made = self.would(thing.min(THINGS.len() - 1), spot.min(SPOTS.len() - 1));
        let before = self.world.clone();
        let kept = self.keep(thing, spot, &made);
        if kept.is_err() {
            self.world = before;
        }
        kept.map(|()| made)
    }

    fn keep(&mut self, thing: usize, spot: usize, made: &Chain) -> Result<(), HarbourError> {
        let put = ActionRequest::new("put_down")
            .arg("thing", thing as i64)
            .arg("spot", spot as i64);
        let mut events = vec![self.act(put)?];
        for link in &made.links[1..] {
            let mut request = ActionRequest::new("set_off")
                .arg("deed", link.deed.id())
                .arg("by", i64::from(link.by.0))
                .arg("thing", link.thing as i64)
                .arg("from", link.from as i64)
                .caused_by(events[link.cause]);
            if let Some(to) = link.to {
                request = request.arg("to", to as i64);
            }
            if let Some(whom) = link.whom {
                request = request.arg("whom", i64::from(whom.0));
            }
            events.push(self.act(request)?);
        }
        if let Some((scene, spot, thing)) = made.scene {
            let last = made.links.iter().rposition(|link| link.thing == thing);
            let request = ActionRequest::new("happen")
                .arg("scene", scene as i64)
                .arg("spot", spot as i64)
                .arg("thing", thing as i64)
                .arg("began", made.links[0].thing as i64)
                .caused_by(events[last.unwrap_or_default()]);
            self.act(request)?;
        }
        Ok(())
    }

    /// Has today again, as it was before anything was put down. What was
    /// seen has been seen.
    pub fn take_back(&mut self) -> Result<(), HarbourError> {
        self.begin(ActionRequest::new("take_back"))
    }

    /// Lets the night go by.
    pub fn next_day(&mut self) -> Result<(), HarbourError> {
        let day = self.day() + 1;
        let offer = self.next_offer(day);
        self.tide(day, &offer)
    }

    fn tide(&mut self, day: i64, offer: &[usize]) -> Result<(), HarbourError> {
        let request = ActionRequest::new("bring_tide")
            .arg("day", day)
            .arg("offer", list(offer));
        self.begin(request)
    }

    /// Begins the record again with `request`: what led up to it is from now
    /// on only how things stand.
    fn begin(&mut self, request: ActionRequest) -> Result<(), HarbourError> {
        let mut world = World::new(self.world.state().clone());
        world.execute(&self.actions, &request).map_err(refused)?;
        self.world = world;
        Ok(())
    }

    /// The tide is kind: of all it could bring it brings what sets off
    /// something wherever it is put, and what there is still to see.
    fn next_offer(&self, day: i64) -> Vec<usize> {
        let seed = self.number("seed") as u64;
        let mut dice = Dice(seed ^ (day as u64).wrapping_mul(0x9e37_79b9));
        let state = self.world.state();
        let standing = placed(state).into_iter();
        let board: Vec<_> = standing
            .filter(|it| day - it.since < STANDS)
            .map(|it| (it.thing, it.spot))
            .collect();
        let open: Vec<usize> = (0..scenes().len())
            .filter(|scene| !self.seen(*scene) && follows(state, *scene, day))
            .collect();
        // The fewer there are still to see, the more it brings what they take.
        let wants = |thing: usize| {
            let some = open
                .iter()
                .filter(|it| scenes()[**it].things.contains(&thing));
            let base = some.count() as f32 / open.len().max(1) as f32;
            let boost = if open.len() <= 20 { 1.6 } else { 1.0 };
            // If a partner for an unseen two-thing scene is already standing,
            // give the missing piece a gentle nudge before the tide takes it.
            let paired = open.iter().any(|it| {
                let things = &scenes()[*it].things;
                things.len() == 2
                    && things.contains(&thing)
                    && things
                        .iter()
                        .all(|need| *need == thing || board.iter().any(|(stood, _)| stood == need))
            });
            let pair = if paired && open.len() <= 30 {
                1.25
            } else {
                0.0
            };
            base * boost + pair
        };
        let before = self.offer();
        let mut all: Vec<(f32, usize)> = (0..THINGS.len())
            .filter(|thing| board.iter().all(|(other, _)| other != thing))
            .map(|thing| {
                let (mut links, mut new, mut fun) = (0, 0, 0);
                for spot in 0..SPOTS.len() {
                    let made = chain(&board, thing, spot, &open);
                    links += made.links.len() - 1;
                    fun += usize::from(made.links.iter().any(|it| it.deed.silly()));
                    let scene = made.scene.map(|(scene, ..)| &scenes()[scene]);
                    new += usize::from(scene.is_some_and(script::Scene::choosy));
                }
                let many = SPOTS.len() as f32;
                let good = 1.5 * new as f32 / many + 0.6 * fun as f32 / many
                    - 0.3 * (links as f32 / many - REACH).abs();
                let again = if before.contains(&thing) { 0.7 } else { 0.0 };
                // Everything has its turn, however little comes of it.
                let turn = (thing as u64 * 5 + seed) % 12 == day as u64 % 12;
                let due = if turn { 1.2 } else { 0.0 };
                (1.5 * dice.unit() + good + wants(thing) + due - again, thing)
            })
            .collect();
        all.sort_by(|a, b| b.0.total_cmp(&a.0));
        all.truncate(3);
        all.into_iter().map(|(_, thing)| thing).collect()
    }
}

/// Which season a day is in, from 1.
pub fn season(day: i64) -> i64 {
    (day - 1).max(0) / DAYS + 1
}

/// A harbour before the tide of the day after `day`.
fn baseline(seed: u64, day: i64, board: &[(usize, usize)]) -> WorldState {
    let mut state = WorldState::default();
    let mut seeded = |entity| {
        state
            .seed_entity(entity)
            .expect("each is seeded once, below");
    };
    seeded(
        Entity::new(HARBOUR, "harbour")
            .with_component("seed", (seed >> 1) as i64)
            .with_component("day", day)
            .with_component("done", true)
            .with_component("marks", Value::List(Vec::new()))
            .with_component("morning", Value::List(Vec::new()))
            .with_component("offer", Value::List(Vec::new())),
    );
    for (index, thing) in THINGS.iter().enumerate() {
        let mut entity = Entity::new(thing_id(index), "thing").with_component("name", thing.id);
        if let Some(order) = board.iter().position(|(thing, _)| *thing == index) {
            entity = entity
                .with_component("spot", board[order].1 as i64)
                // Not all of them go on one day.
                .with_component("since", day - 3 + order as i64 % 4)
                .with_component("order", order as i64);
        }
        seeded(entity);
    }
    state
}

/// A thing standing in the harbour.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Placed {
    thing: usize,
    spot: usize,
    since: i64,
}

fn placed(state: &WorldState) -> Vec<Placed> {
    let mut all: Vec<(i64, Placed)> = (0..THINGS.len())
        .filter_map(|thing| {
            let of = |key| number(state, thing_id(thing), key);
            let (spot, since) = (of("spot")? as usize, of("since")?);
            Some((of("order")?, Placed { thing, spot, since }))
        })
        .collect();
    all.sort_by_key(|(order, _)| *order);
    all.into_iter().map(|(_, placed)| placed).collect()
}

fn morning(state: &WorldState) -> Vec<Placed> {
    let held = state.entity(HARBOUR).and_then(|it| it.component("morning"));
    let Some(Value::List(all)) = held else {
        return Vec::new();
    };
    let all: Vec<i64> = all.iter().filter_map(integer).collect();
    let (each, _) = all.as_chunks::<3>();
    each.iter()
        .map(|[thing, spot, since]| Placed {
            thing: *thing as usize,
            spot: *spot as usize,
            since: *since,
        })
        .collect()
}

fn marks(state: &WorldState) -> Vec<String> {
    texts(state.entity(HARBOUR).and_then(|it| it.component("marks")))
}

/// Whether every one is a thing there is, at a spot there is.
fn sound(all: &[(usize, usize)]) -> bool {
    let mut all = all.iter();
    all.all(|(thing, spot)| *thing < THINGS.len() && *spot < SPOTS.len())
}

fn pages(state: &WorldState) -> impl Iterator<Item = &Entity> {
    state.entities().filter(|entity| entity.kind == "page")
}

fn page(entity: &Entity) -> Option<Page> {
    let scene = entity.id.0.checked_sub(PAGE)? as usize;
    let of = |key| entity.component(key).and_then(integer);
    let name = entity.component("scene").and_then(text)?;
    (scenes().get(scene)?.id == name).then_some(())?;
    let stood = numbers(entity.component("stood"));
    let stood = stood.as_chunks::<2>().0.iter();
    let page = Page {
        scene,
        day: of("day")?,
        spot: of("spot")? as usize,
        thing: of("thing")? as usize,
        stood: stood.map(|[thing, spot]| (*thing, *spot)).collect(),
        marks: texts(entity.component("marks")),
    };
    let here = [(page.thing, page.spot), (of("began")? as usize, page.spot)];
    (sound(&here) && sound(&page.stood)).then_some(page)
}

/// Numbers nobody can foresee and anyone can have again.
struct Dice(u64);

impl Dice {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn below(&mut self, many: usize) -> usize {
        ((self.unit() * many as f32) as usize).min(many - 1)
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

fn texts(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::List(all)) => all.iter().filter_map(text).collect(),
        _ => Vec::new(),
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
    let numbers = all.iter().map(|number| Value::Integer(*number as i64));
    Value::List(numbers.collect())
}

fn number(state: &WorldState, entity: EntityId, key: &str) -> Option<i64> {
    state.entity(entity)?.component(key).and_then(integer)
}

fn said(event: &Event, key: &str) -> Option<i64> {
    event.payload.get(key).and_then(integer)
}

fn invalid(why: impl Into<String>) -> ActionError {
    ActionError::Invalid(why.into())
}

fn asked(request: &ActionRequest, key: &str) -> Result<i64, ActionError> {
    let value = request.args.get(key).and_then(integer);
    value.ok_or_else(|| invalid(format!("{key} is missing")))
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

/// `thing` stands at `spot`, the last to have come there.
fn stand(state: &WorldState, thing: usize, spot: usize, since: i64) -> [StateChange; 3] {
    let of = |other: usize| number(state, thing_id(other), "order");
    let last = (0..THINGS.len()).filter_map(of).max().unwrap_or_default();
    [
        set(thing_id(thing), "spot", spot as i64),
        set(thing_id(thing), "since", since),
        set(thing_id(thing), "order", last + 1),
    ]
}

/// `thing` is no longer standing anywhere.
fn lift(thing: usize) -> [StateChange; 3] {
    ["spot", "since", "order"].map(|key| StateChange::RemoveComponent {
        entity: thing_id(thing),
        key: key.into(),
    })
}

/// Whether what `scene` follows from has been seen, and slept on.
fn follows(state: &WorldState, scene: usize, day: i64) -> bool {
    scenes()[scene].after.is_none_or(|before| {
        let before = scenes().iter().position(|other| other.id == before);
        before
            .and_then(|before| number(state, page_id(before), "day"))
            .is_some_and(|seen| day > seen)
    })
}

/// Whether `scene` is still to be seen, and could be today.
fn awaits(state: &WorldState, scene: usize) -> bool {
    let today = number(state, HARBOUR, "day").unwrap_or_default();
    state.entity(page_id(scene)).is_none() && follows(state, scene, today)
}

fn done(state: &WorldState) -> bool {
    let harbour = state.entity(HARBOUR);
    harbour.and_then(|harbour| harbour.component("done")) == Some(&Value::Bool(true))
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
        if number(state, HARBOUR, "day") != Some(day - 1) {
            return Err(invalid("days come in order"));
        }
        if !done(state) {
            return Err(invalid("today is not done"));
        }
        let offer = numbers(request.args.get("offer"));
        let stands = |thing: &usize| number(state, thing_id(*thing), "spot").is_some();
        if offer.is_empty() || offer.iter().any(|thing| *thing >= THINGS.len()) {
            return Err(invalid("the tide brings something"));
        }
        let mut event = EventDraft::new("tide_came");
        event.payload.insert("day".into(), day.into());
        event.payload.insert("offer".into(), list(&offer));
        let (mut stay, mut gone) = (Vec::new(), Vec::new());
        for it in placed(state) {
            if day - it.since < STANDS {
                stay.extend([it.thing as i64, it.spot as i64, it.since]);
            } else {
                gone.push(it.thing);
            }
        }
        if offer.iter().any(|it| stands(it) && !gone.contains(it)) {
            return Err(invalid("that is here already"));
        }
        event.changes = vec![
            set(HARBOUR, "day", day),
            set(HARBOUR, "done", false),
            set(HARBOUR, "offer", list(&offer)),
            set(
                HARBOUR,
                "morning",
                Value::List(stay.into_iter().map(Value::Integer).collect()),
            ),
        ];
        event.changes.extend(gone.into_iter().flat_map(lift));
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
        if done(state) {
            return Err(invalid("today's thing is already down"));
        }
        let harbour = state.entity(HARBOUR);
        if !numbers(harbour.and_then(|it| it.component("offer"))).contains(&thing) {
            return Err(invalid("the tide did not bring that today"));
        }
        let day = number(state, HARBOUR, "day").unwrap_or_default();
        let mut event = EventDraft::new("put_down");
        event.payload.insert("thing".into(), (thing as i64).into());
        event.payload.insert("spot".into(), (spot as i64).into());
        event.changes = stand(state, thing, spot, day).to_vec();
        event.changes.push(set(HARBOUR, "done", true));
        Ok(event)
    }
}

/// One link of a chain: somebody or something does something to a thing.
struct SetOff;

impl Action for SetOff {
    fn name(&self) -> &'static str {
        "set_off"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let deed = request.args.get("deed").and_then(text);
        let deed = deed.and_then(|deed| Deed::named(&deed));
        let deed = deed.ok_or_else(|| invalid("nobody can do that"))?;
        let by = within(asked(request, "by")?, Actor::COUNT, "one")?;
        let thing = within(asked(request, "thing")?, THINGS.len(), "thing")?;
        let from = within(asked(request, "from")?, SPOTS.len(), "spot")?;
        if !done(state) || request.caused_by.is_empty() {
            return Err(invalid("nothing has set it off"));
        }
        if number(state, thing_id(thing), "spot") != Some(from as i64) {
            return Err(invalid("it is not there"));
        }
        let mut event = EventDraft::new("set_off");
        event.payload.insert("deed".into(), deed.id().into());
        for (key, value) in [("by", by), ("thing", thing), ("from", from)] {
            event.payload.insert(key.into(), (value as i64).into());
        }
        if request.args.contains_key("whom") {
            let whom = within(asked(request, "whom")?, Actor::COUNT, "one")?;
            event.payload.insert("whom".into(), (whom as i64).into());
        }
        if request.args.contains_key("to") {
            let to = within(asked(request, "to")?, SPOTS.len(), "spot")?;
            event.payload.insert("to".into(), (to as i64).into());
            if to != from {
                let since = number(state, thing_id(thing), "since").unwrap_or_default();
                event.changes.extend(stand(state, thing, to, since));
            }
        } else {
            event.changes.extend(lift(thing));
        }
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
        let index = within(asked(request, "scene")?, scenes().len(), "scene")?;
        let thing = within(asked(request, "thing")?, THINGS.len(), "thing")?;
        let began = within(asked(request, "began")?, THINGS.len(), "thing")?;
        let spot = within(asked(request, "spot")?, SPOTS.len(), "spot")?;
        let scene = &scenes()[index];
        let today = number(state, HARBOUR, "day").unwrap_or_default();
        if state.entity(page_id(index)).is_some() {
            return Err(invalid("that has been seen"));
        }
        // Somebody else's harbour has a past that is not told here.
        let guest = state.entity(EntityId(2)).is_some();
        if !guest && !follows(state, index, today) {
            return Err(invalid("something else comes first"));
        }
        let standing = placed(state);
        let stands = |thing: &usize| {
            standing
                .iter()
                .any(|it| (it.thing, it.spot) == (*thing, spot))
        };
        let there = scene.things.contains(&thing) && scene.things.iter().all(stands);
        if !there || scene.spot.is_some_and(|only| only != spot) {
            return Err(invalid("what it needs is not there"));
        }
        let mut marks: Vec<Value> = marks(state).into_iter().map(Value::Text).collect();
        let stood: Vec<usize> = standing.iter().flat_map(|it| [it.thing, it.spot]).collect();
        let mut event = EventDraft::new("scene_seen");
        event.payload.insert("scene".into(), (index as i64).into());
        // All it takes to show it again, whatever becomes of the record.
        let page = Entity::new(page_id(index), "page")
            .with_component("scene", scene.id)
            .with_component("order", pages(state).count() as i64)
            .with_component("day", today)
            .with_component("spot", spot as i64)
            .with_component("thing", thing as i64)
            .with_component("began", began as i64)
            .with_component("stood", list(&stood))
            .with_component("marks", Value::List(marks.clone()));
        event.changes = vec![StateChange::CreateEntity(page)];
        for used in &scene.takes {
            event.changes.extend(lift(*used));
        }
        if let Some(mark) = scene.leaves.map(Value::from) {
            if !marks.contains(&mark) {
                marks.push(mark);
                let marks = Value::List(marks);
                event.changes.push(set(HARBOUR, "marks", marks));
            }
        }
        Ok(event)
    }
}

struct TakeBack;

impl Action for TakeBack {
    fn name(&self) -> &'static str {
        "take_back"
    }

    fn evaluate(&self, state: &WorldState, _: &ActionRequest) -> Result<EventDraft, ActionError> {
        if !done(state) {
            return Err(invalid("nothing is down yet"));
        }
        let mut event = EventDraft::new("taken_back");
        event.changes = vec![set(HARBOUR, "done", false)];
        for it in placed(state) {
            event.changes.extend(lift(it.thing));
        }
        for (order, it) in morning(state).into_iter().enumerate() {
            let id = thing_id(it.thing);
            event.changes.extend([
                set(id, "spot", it.spot as i64),
                set(id, "since", it.since),
                set(id, "order", order as i64),
            ]);
        }
        Ok(event)
    }
}
