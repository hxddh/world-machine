use crate::{
    ActionError, ActionRegistry, ActionRequest, Event, EventId, WorldState, WorldStateError,
};
use std::collections::BTreeSet;
use std::error::Error;
use std::fmt;

/// A state, and the events that made it from the one the record begins with.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    baseline: WorldState,
    state: WorldState,
    events: Vec<Event>,
}

#[derive(Debug)]
pub enum WorldError {
    Action(ActionError),
    State(WorldStateError),
    History(String),
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Action(error) => error.fmt(f),
            Self::State(error) => error.fmt(f),
            Self::History(error) => f.write_str(error),
        }
    }
}

impl Error for WorldError {}

impl From<ActionError> for WorldError {
    fn from(value: ActionError) -> Self {
        Self::Action(value)
    }
}

impl From<WorldStateError> for WorldError {
    fn from(value: WorldStateError) -> Self {
        Self::State(value)
    }
}

impl World {
    pub fn new(baseline: WorldState) -> Self {
        Self {
            state: baseline.clone(),
            baseline,
            events: Vec::new(),
        }
    }

    /// The World that `events` make of `baseline`. Nothing is decided
    /// again: only the recorded changes are applied.
    pub fn from_history(baseline: WorldState, events: Vec<Event>) -> Result<Self, WorldError> {
        let mut world = Self::new(baseline);
        let mut seen = BTreeSet::new();
        for event in &events {
            if event.id.0 == 0 {
                return Err(WorldError::History("event id 0 is not valid".into()));
            }
            if !seen.insert(event.id) {
                return Err(WorldError::History(format!(
                    "duplicate event id {}",
                    event.id.0
                )));
            }
            for cause in &event.caused_by {
                if *cause == event.id || !seen.contains(cause) {
                    return Err(WorldError::History(format!(
                        "event {} refers to unknown cause {}",
                        event.id.0, cause.0
                    )));
                }
            }
            world.state.apply(&event.changes)?;
        }
        world.events = events;
        Ok(world)
    }

    pub fn replay(&self) -> Result<Self, WorldError> {
        Self::from_history(self.baseline.clone(), self.events.clone())
    }

    pub fn state(&self) -> &WorldState {
        &self.state
    }

    /// The state the record begins with.
    pub fn baseline_state(&self) -> &WorldState {
        &self.baseline
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn event(&self, id: EventId) -> Option<&Event> {
        self.events.iter().find(|event| event.id == id)
    }

    /// Has `request` checked, and records what comes of it.
    pub fn execute(
        &mut self,
        registry: &ActionRegistry,
        request: &ActionRequest,
    ) -> Result<&Event, WorldError> {
        let next_id = match self.events.last() {
            Some(last) => last
                .id
                .0
                .checked_add(1)
                .ok_or_else(|| WorldError::History("event id overflow".into()))?,
            None => 1,
        };
        for cause in &request.caused_by {
            if self.event(*cause).is_none() {
                return Err(WorldError::History(format!(
                    "action refers to unknown cause {}",
                    cause.0
                )));
            }
        }
        let draft = registry.evaluate(&self.state, request)?;
        self.state.apply(&draft.changes)?;
        self.events.push(Event {
            id: EventId(next_id),
            kind: draft.kind,
            caused_by: request.caused_by.clone(),
            payload: draft.payload,
            changes: draft.changes,
        });
        Ok(self.events.last().expect("event was just appended"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Action, Entity, EntityId, EventDraft, StateChange, Value};

    /// Moves `amount` from one stone to `to`.
    struct Give;

    fn units(state: &WorldState, id: i64) -> i64 {
        let stone = state.entity(EntityId(id as u64));
        match stone.and_then(|stone| stone.component("units")) {
            Some(Value::Integer(units)) => *units,
            _ => 0,
        }
    }

    impl Action for Give {
        fn name(&self) -> &'static str {
            "give"
        }

        fn evaluate(
            &self,
            state: &WorldState,
            request: &ActionRequest,
        ) -> Result<EventDraft, ActionError> {
            let (Some(Value::Integer(to)), Some(Value::Integer(amount))) =
                (request.args.get("to"), request.args.get("amount"))
            else {
                return Err(ActionError::Invalid("to whom, and how much?".into()));
            };
            if units(state, 1) < *amount {
                return Err(ActionError::Invalid("there is not so much".into()));
            }
            let set = |id: i64, value: i64| StateChange::SetComponent {
                entity: EntityId(id as u64),
                key: "units".into(),
                value: value.into(),
            };
            let mut draft = EventDraft::new("given");
            draft.payload.insert("amount".into(), (*amount).into());
            draft.changes = vec![
                set(1, units(state, 1) - amount),
                set(*to, units(state, *to) + amount),
            ];
            Ok(draft)
        }
    }

    fn world() -> (World, ActionRegistry) {
        let mut state = WorldState::default();
        for (id, units) in [(1, 100_i64), (2, 20)] {
            let stone = Entity::new(EntityId(id), "stone").with_component("units", units);
            state.seed_entity(stone).unwrap();
        }
        let mut actions = ActionRegistry::new();
        actions.register(Give).unwrap();
        (World::new(state), actions)
    }

    fn give(to: i64, amount: i64) -> ActionRequest {
        ActionRequest::new("give")
            .arg("to", to)
            .arg("amount", amount)
    }

    #[test]
    fn what_is_recorded_makes_the_same_state_again() {
        let (mut world, actions) = world();
        let first = world.execute(&actions, &give(2, 30)).unwrap().id;
        let second = give(2, 5).caused_by(first);
        let second = world.execute(&actions, &second).unwrap().id;
        assert_eq!(world.event(second).unwrap().caused_by, [first]);
        assert_eq!((units(world.state(), 1), units(world.state(), 2)), (65, 55));
        assert_eq!(world.replay().unwrap(), world);
        assert_eq!(units(world.baseline_state(), 1), 100);
    }

    #[test]
    fn what_is_refused_or_does_not_apply_changes_nothing() {
        let (mut world, actions) = world();
        let before = world.clone();
        let refused = world.execute(&actions, &give(2, 1_000));
        assert!(matches!(refused, Err(WorldError::Action(_))));
        assert_eq!(world, before);
        // There is no third, and the first keeps what it had.
        let broken = world.execute(&actions, &give(3, 1));
        assert!(matches!(broken, Err(WorldError::State(_))));
        assert_eq!(world, before);
        assert!(world
            .execute(&actions, &ActionRequest::new("take"))
            .is_err());
    }

    #[test]
    fn broken_history_ids_and_causes_are_refused() {
        let (world, actions) = world();
        let baseline = world.baseline_state().clone();
        let event = |id: u64, caused_by: Vec<EventId>| Event {
            id: EventId(id),
            kind: "given".into(),
            caused_by,
            payload: Default::default(),
            changes: Vec::new(),
        };
        assert!(World::from_history(baseline.clone(), vec![event(0, vec![])]).is_err());
        assert!(
            World::from_history(baseline.clone(), vec![event(1, vec![]), event(1, vec![])])
                .is_err()
        );
        assert!(
            World::from_history(baseline.clone(), vec![event(1, vec![EventId(1)])]).is_err()
        );
        assert!(
            World::from_history(baseline.clone(), vec![event(1, vec![EventId(9)])]).is_err()
        );
        let mut at_max = World::from_history(baseline, vec![event(u64::MAX, vec![])]).unwrap();
        assert!(at_max.execute(&actions, &give(2, 1)).is_err());
        let (mut fresh, actions) = self::world();
        assert!(fresh
            .execute(&actions, &give(2, 1).caused_by(EventId(99)))
            .is_err());
    }
}
