//! What becomes of something once it stands: the player turns it to face
//! the other way, paints it, or builds on; and someone living there takes
//! to an arrangement the player made, a seat among flowers or a table under
//! the lanterns, and keeps coming back to it.
//!
//! A Pack says in its [`Alters`] how many paints there are and what an
//! extension costs. A Kit without one has none of this, so a World made
//! under it goes on as it did.

use world_core::{
    Action, ActionError, ActionRegistry, ActionRequest, EntityId, EventDraft, EventId, StateChange,
    Value, World, WorldError, WorldState,
};

use crate::{
    building, by_hand, integer, made, mark, name, period, purse_holds, text, thing, Effect, Kit,
    Verb, SPOT,
};

/// What can be changed about what stands.
#[derive(Clone, Copy, Debug)]
pub struct Alters {
    /// How many paints there are; the Pack knows their colours.
    pub paints: usize,
    /// What building on to a finished work costs from the purse.
    pub extension: i64,
    /// Whether a work is one that can be built on to: a building, not a
    /// bridge.
    pub extends: fn(&WorldState, EntityId) -> bool,
}

/// Set on something the player turned to face the other way.
pub const TURNED: &str = "hands.turned";
/// Which paint the player gave something.
pub const PAINT: &str = "hands.paint";
/// Set on a work the player built on to.
pub const EXTENDED: &str = "hands.extended";
/// Who took to something the player arranged.
pub const FAVOURITE: &str = "hands.favourite";

fn flag(state: &WorldState, id: EntityId, key: &str) -> bool {
    matches!(
        state.entity(id).and_then(|entity| entity.component(key)),
        Some(Value::Bool(true))
    )
}

/// Whether the player turned something round.
pub fn turned(state: &WorldState, id: EntityId) -> bool {
    flag(state, id, TURNED)
}

/// The paint the player gave something, by its place among the paints.
pub fn paint_of(state: &WorldState, id: EntityId) -> Option<usize> {
    integer(state, id, PAINT).and_then(|paint| usize::try_from(paint).ok())
}

/// Whether the player built on to a work.
pub fn extended(state: &WorldState, id: EntityId) -> bool {
    flag(state, id, EXTENDED)
}

/// Who took to something, if anyone who lives there still.
pub fn favourite_of(state: &WorldState, kit: &Kit, id: EntityId) -> Option<EntityId> {
    match state.entity(id)?.component(FAVOURITE)? {
        Value::Entity(who) => (kit.people)(state).contains(who).then_some(*who),
        _ => None,
    }
}

/// Whether something can be turned and painted now: the player made it and
/// it is up.
pub fn alterable(state: &WorldState, kit: &Kit, id: EntityId) -> bool {
    kit.alters.is_some() && made(state).contains(&id) && !building(state, id)
}

/// What building on to a work would cost, if it can be built on to: a
/// finished building, once.
pub fn extension(state: &WorldState, kit: &Kit, id: EntityId) -> Option<i64> {
    let alters = kit.alters?;
    (alterable(state, kit, id)
        && mark::on_a_plot(state, id)
        && !extended(state, id)
        && (alters.extends)(state, id))
    .then_some(alters.extension)
}

/// The request that changes something that stands: `turn`, `paint-<n>` or
/// `extend`.
pub fn alter_request(target: EntityId, change: &str) -> ActionRequest {
    ActionRequest::new("hands_alter")
        .arg("target", Value::Entity(target))
        .arg("change", change)
}

/// The player turns, paints or builds on to something they made.
struct Alter(fn(&WorldState) -> Kit);

impl Action for Alter {
    fn name(&self) -> &'static str {
        "hands_alter"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let kit = (self.0)(state);
        let refuse = |why: &str| ActionError::Invalid(why.to_string());
        let alters = kit.alters.ok_or_else(|| refuse("nothing here changes"))?;
        let target = match request.args.get("target") {
            Some(Value::Entity(id)) if alterable(state, &kit, *id) => *id,
            _ => return Err(refuse("only what you made, once it is up")),
        };
        let change = match request.args.get("change") {
            Some(Value::Text(change)) => change.as_str(),
            _ => return Err(refuse("change what?")),
        };
        // A name the player gave is told as they gave it.
        let what = if mark::named(state, target) {
            name(state, target)
        } else {
            format!("the {}", name(state, target).to_lowercase())
        };
        let mut draft = EventDraft::new("altered");
        draft.targets = vec![target];
        draft.payload.insert("change".into(), change.into());
        let set = |key: &str, value: Value| StateChange::SetComponent {
            entity: target,
            key: key.into(),
            value,
        };
        let told = match change {
            "turn" => {
                draft
                    .changes
                    .push(set(TURNED, (!turned(state, target)).into()));
                format!("You turned {what} round")
            }
            "extend" => {
                let cost =
                    extension(state, &kit, target).ok_or_else(|| refuse("it can't be built on"))?;
                if let (Some(purse), Some(holds)) = (kit.purse, purse_holds(state, &kit)) {
                    if holds < cost {
                        return Err(ActionError::Invalid(format!(
                            "There isn't {cost} in {}",
                            purse.name
                        )));
                    }
                    draft.changes.push(StateChange::SetComponent {
                        entity: purse.entity,
                        key: purse.key.into(),
                        value: (holds - cost).into(),
                    });
                }
                draft.changes.push(set(EXTENDED, true.into()));
                format!("You built on to {what}")
            }
            paint => {
                let paint = paint
                    .strip_prefix("paint-")
                    .and_then(|paint| paint.parse::<usize>().ok())
                    .filter(|paint| *paint < alters.paints)
                    .ok_or_else(|| refuse("no such change"))?;
                if paint_of(state, target) == Some(paint) {
                    return Err(refuse("it is that colour already"));
                }
                draft.changes.push(set(PAINT, (paint as i64).into()));
                format!("You painted {what}")
            }
        };
        draft.payload.insert("told".into(), told.into());
        Ok(draft)
    }
}

/// What a thing is to an arrangement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// Somewhere to sit.
    Seat,
    /// Something to gather by.
    Gathering,
    /// Something growing.
    Green,
}

fn part_of(kit: &Kit, state: &WorldState, id: EntityId) -> Option<Part> {
    let thing = thing(kit, text(state, id, "hands.thing")?)?;
    match (thing.verb, thing.effect) {
        (Verb::Plant, _) => Some(Part::Green),
        (_, Effect::Rest) => Some(Part::Seat),
        (_, Effect::Gather) => Some(Part::Gathering),
        _ => None,
    }
}

/// How near one another, along a place's hundred spots, two things stand
/// to be arranged together.
const TOGETHER: i64 = 14;

/// Two things the player put side by side that nobody has taken to yet,
/// each a different part of an arrangement: a seat and what grows by it.
pub(crate) fn arrangements(state: &WorldState, kit: &Kit) -> Vec<(EntityId, EntityId)> {
    let now = period(state, kit) as i64;
    let standing = by_hand(state)
        .into_iter()
        .filter(|id| {
            state
                .entity(*id)
                .is_some_and(|e| e.component(FAVOURITE).is_none())
        })
        // Noticed the day after, not as it is set down.
        .filter(|id| integer(state, *id, "hands.since").is_some_and(|since| since < now))
        .filter_map(|id| {
            let at = match state.entity(id)?.component("at")? {
                Value::Entity(at) => *at,
                _ => return None,
            };
            Some((part_of(kit, state, id)?, at, integer(state, id, SPOT)?, id))
        })
        .collect::<Vec<_>>();
    let mut found = Vec::new();
    for (index, (part, at, spot, id)) in standing.iter().enumerate() {
        for (other_part, other_at, other_spot, other) in &standing[index + 1..] {
            if part != other_part && at == other_at && (spot - other_spot).abs() <= TOGETHER {
                // What someone sits on or gathers by comes first.
                found.push(if part <= other_part {
                    (*id, *other)
                } else {
                    (*other, *id)
                });
            }
        }
    }
    found
}

/// How taking to an arrangement is told, and what is said, by its parts.
const GARDEN_SEAT: ([&str; 2], [&str; 3]) = (
    [
        "{first} took to the {what} beside the {with}",
        "{first} has made the {what} by the {with} their own",
    ],
    [
        "You put the {what} right by the {with}. Did you know I'd love that?",
        "I moved my mornings to the {what} by the {with}.",
        "The {with} on one side, the sea on the other. I'm never leaving.",
    ],
);
const EVENING_SEAT: ([&str; 2], [&str; 3]) = (
    [
        "{first} sits on the {what} by the {with} most evenings now",
        "{first} found a favourite spot, the {what} by the {with}",
    ],
    [
        "The {what} and the {with}, side by side. Somebody thought about that.",
        "I bring my supper to the {what} by the {with} now.",
        "That corner, with the {what} and the {with}? That's mine. Tell the others.",
    ],
);
const GARDEN_TABLE: ([&str; 2], [&str; 3]) = (
    [
        "{first} started asking people round to the {what} by the {with}",
        "{first} has been looking after the {what} and the {with}",
    ],
    [
        "The {what} looks right with the {with} there. I've been telling everyone.",
        "Come down to the {what} tonight. You can smell the {with}.",
        "I watered the {with} while I was at the {what}. Hope that's all right.",
    ],
);

/// Every line an arrangement can be told or spoken of with, slots and all,
/// for the catalogs.
pub fn arrangement_lines() -> Vec<&'static str> {
    [GARDEN_SEAT, EVENING_SEAT, GARDEN_TABLE]
        .iter()
        .flat_map(|(told, said)| told.iter().chain(said))
        .copied()
        .collect()
}

/// Someone takes to an arrangement.
struct Likes(fn(&WorldState) -> Kit);

impl Action for Likes {
    fn name(&self) -> &'static str {
        "hands_like"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let kit = (self.0)(state);
        let entity = |key: &str| match request.args.get(key) {
            Some(Value::Entity(id)) => Some(*id),
            _ => None,
        };
        let (Some(what), Some(with), Some(who)) = (entity("what"), entity("with"), entity("who"))
        else {
            return Err(ActionError::Invalid("who likes what?".into()));
        };
        if kit.alters.is_none()
            || !arrangements(state, &kit).contains(&(what, with))
            || !(kit.people)(state).contains(&who)
        {
            return Err(ActionError::Invalid("nothing to take to".into()));
        }
        let (told, said) = match (part_of(&kit, state, what), part_of(&kit, state, with)) {
            (Some(Part::Seat), Some(Part::Green)) => GARDEN_SEAT,
            (Some(Part::Seat), _) => EVENING_SEAT,
            _ => GARDEN_TABLE,
        };
        let first = name(state, who)
            .split_whitespace()
            .next()
            .unwrap_or("Someone")
            .to_string();
        let turn = (what.0 + with.0 + who.0) as usize;
        let say = |lines: &[&str]| {
            lines[turn % lines.len()]
                .replace("{first}", &first)
                .replace("{what}", &name(state, what).to_lowercase())
                .replace("{with}", &name(state, with).to_lowercase())
        };
        let mut draft = EventDraft::new("arrangement_liked");
        draft.actor = Some(who);
        draft.targets = vec![what, with];
        draft.payload.insert("told".into(), say(&told).into());
        draft.payload.insert("said".into(), say(&said).into());
        draft.changes = (kit.enjoy)(state, who, Effect::Rest);
        draft
            .changes
            .extend([what, with].map(|thing| StateChange::SetComponent {
                entity: thing,
                key: FAVOURITE.into(),
                value: Value::Entity(who),
            }));
        Ok(draft)
    }
}

pub(crate) fn register(
    registry: &mut ActionRegistry,
    kit: fn(&WorldState) -> Kit,
) -> Result<(), ActionError> {
    registry.register(Alter(kit))?;
    registry.register(Likes(kit))?;
    Ok(())
}

/// One period of the player's arrangements being noticed: at most one is
/// taken to, by someone who has no favourite spot yet, if there is anyone.
pub(crate) fn notice(
    world: &mut World,
    actions: &ActionRegistry,
    kit: &Kit,
) -> Result<Option<EventId>, WorldError> {
    if kit.alters.is_none() {
        return Ok(None);
    }
    let state = world.state();
    let Some((what, with)) = arrangements(state, kit).first().copied() else {
        return Ok(None);
    };
    let people = (kit.people)(state);
    let settled = made(state)
        .into_iter()
        .filter_map(|id| favourite_of(state, kit, id))
        .collect::<Vec<_>>();
    let free = people
        .iter()
        .filter(|who| !settled.contains(who))
        .copied()
        .collect::<Vec<_>>();
    let from = if free.is_empty() { &people } else { &free };
    if from.is_empty() {
        return Ok(None);
    }
    let who =
        from[((what.0 ^ period(state, kit).wrapping_mul(0x9e37)) % from.len() as u64) as usize];
    // It follows from the later of the two being put there.
    let cause = world
        .events()
        .iter()
        .rev()
        .find(|event| {
            matches!(
                event.kind.as_str(),
                "built_by_hand" | "decorated_by_hand" | "planted_by_hand" | "moved_by_hand"
            ) && event.targets.iter().any(|id| *id == what || *id == with)
        })
        .map(|event| event.id);
    let mut request = ActionRequest::new("hands_like")
        .actor(who)
        .arg("what", Value::Entity(what))
        .arg("with", Value::Entity(with))
        .arg("who", Value::Entity(who));
    if let Some(cause) = cause {
        request = request.caused_by(cause);
    }
    Ok(Some(world.execute(actions, &request)?.id))
}
