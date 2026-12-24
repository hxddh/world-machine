use crate::derived::DerivedViews;
use crate::history::HistoryIndex;
use crate::{
    ActionError, ActionRegistry, ActionRequest, Event, EventId, ScheduleId, Scheduler, StateChange,
    WorldState, WorldStateError,
};
use std::error::Error;
use std::fmt;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, PartialEq)]
pub struct World {
    baseline: WorldState,
    /// Where the history the World keeps starts, when that is not its
    /// baseline: a World opened from a checkpoint with only the events
    /// after it.
    settled: Option<Arc<Settled>>,
    state: WorldState,
    /// Shared between copies until one of them records more, so copying a
    /// long-lived World (to try something on it, or to keep it) costs no
    /// more than a young one.
    events: Arc<Vec<Event>>,
    scheduler: Scheduler,
    next_event_id: u64,
    /// What an event recorded with no cause of its own was caused by, while
    /// [`World::following`] runs. It is not part of where the World
    /// stands: every event records its causes itself, so nothing about it
    /// is saved or replayed, and outside `following` it is always `None`.
    cause_in_force: Option<EventId>,
    index: IndexCache,
    derived: DerivedViews,
}

/// The World's [`HistoryIndex`], read up to date on demand. It is derived
/// from the history alone, so it takes no part in comparing Worlds.
#[derive(Default)]
struct IndexCache(Mutex<Option<Arc<HistoryIndex>>>);

impl IndexCache {
    fn forget(&mut self) {
        *self
            .0
            .get_mut()
            .unwrap_or_else(|poison| poison.into_inner()) = None;
    }
}

impl Clone for IndexCache {
    fn clone(&self) -> Self {
        let cached = self
            .0
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone();
        Self(Mutex::new(cached))
    }
}

impl PartialEq for IndexCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl fmt::Debug for IndexCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IndexCache")
    }
}

/// The state a World's kept history starts from, and the id its first
/// event may take.
#[derive(Clone, Debug, PartialEq)]
struct Settled {
    state: WorldState,
    next_event_id: u64,
}

/// Where a World stands, as far as a view of it can tell (see
/// [`World::standing`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Standing {
    events: usize,
    last_event: Option<EventId>,
    world_time: u64,
    schedule: (u64, usize),
}

/// A view kept by [`World::as_it_stands`], with where the World stood.
struct AsItStands<T> {
    standing: Standing,
    view: Arc<T>,
}

/// Where a World stood, to go back to with [`World::rollback`].
#[derive(Clone, Debug)]
pub struct Checkpoint {
    state: WorldState,
    scheduler: Scheduler,
    events: usize,
    next_event_id: u64,
}

#[derive(Debug)]
pub enum WorldError {
    Action(ActionError),
    State(WorldStateError),
    TimeRegression {
        current: u64,
        requested: u64,
    },
    ScheduleInPast {
        current: u64,
        requested: u64,
    },
    ScheduledActionFailed {
        schedule_id: ScheduleId,
        source: Box<WorldError>,
    },
}

impl fmt::Display for WorldError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Action(error) => error.fmt(f),
            Self::State(error) => error.fmt(f),
            Self::TimeRegression { current, requested } => {
                write!(
                    f,
                    "world time cannot move backwards: {current} -> {requested}"
                )
            }
            Self::ScheduleInPast { current, requested } => {
                write!(
                    f,
                    "cannot schedule action in the past: {requested} < {current}"
                )
            }
            Self::ScheduledActionFailed {
                schedule_id,
                source,
            } => write!(f, "scheduled action {schedule_id} failed: {source}"),
        }
    }
}

impl Error for WorldError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Action(error) => Some(error),
            Self::State(error) => Some(error),
            Self::ScheduledActionFailed { source, .. } => Some(source.as_ref()),
            Self::TimeRegression { .. } | Self::ScheduleInPast { .. } => None,
        }
    }
}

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
    pub fn new(initial_state: WorldState) -> Self {
        Self {
            baseline: initial_state.clone(),
            settled: None,
            state: initial_state,
            events: Arc::new(Vec::new()),
            scheduler: Scheduler::new(),
            next_event_id: 1,
            cause_in_force: None,
            index: IndexCache::default(),
            derived: DerivedViews::default(),
        }
    }

    pub fn state(&self) -> &WorldState {
        &self.state
    }

    pub fn baseline_state(&self) -> &WorldState {
        &self.baseline
    }

    pub fn world_time(&self) -> u64 {
        self.state.world_time()
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn event(&self, id: EventId) -> Option<&Event> {
        // Recorded events carry ascending ids, so a binary search finds one
        // without reading the whole history; a history loaded in some other
        // order still finds it by looking at every event.
        match self.events.binary_search_by_key(&id, |event| event.id) {
            Ok(index) => Some(&self.events[index]),
            Err(_) => self.events.iter().find(|event| event.id == id),
        }
    }

    /// Which events touched each entity and relation, brought up to date
    /// with the events recorded since it was last asked for.
    pub fn history_index(&self) -> Arc<HistoryIndex> {
        let mut cached = self
            .index
            .0
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let start = self.history_start();
        let index = cached.get_or_insert_with(|| Arc::new(HistoryIndex::new(start)));
        if index.covered() > self.events.len() {
            *index = Arc::new(HistoryIndex::new(start));
        }
        if index.covered() < self.events.len() {
            let index = Arc::make_mut(index);
            for event in &self.events[index.covered()..] {
                index.read(event);
            }
        }
        Arc::clone(index)
    }

    /// A view of this World that a reader works out and keeps with it, so
    /// the next reading can bring it up to date instead of starting again:
    /// `update` is given the view as it was last kept, if it was, and
    /// returns the view to keep and read now (the same one, when it still
    /// holds).
    ///
    /// Views are kept one of each type, and only for the reader: they take
    /// no part in comparing Worlds and are never saved or replayed. Since
    /// the World's history only grows, a view of its recorded events stays
    /// true of them; one that reads where the World stands must check it
    /// still does. Going back to a checkpoint forgets every view, since
    /// what was recorded after it may be recorded again differently. A copy
    /// of a World starts with the views it had and keeps its own after; a
    /// World rebuilt from its history, or a sketch of it, starts with none.
    pub fn derived<T: std::any::Any + Send + Sync>(
        &self,
        update: impl FnOnce(Option<Arc<T>>) -> Arc<T>,
    ) -> Arc<T> {
        // Not held while `update` runs, which may read other views.
        let view = update(self.derived.get::<T>());
        self.derived.keep(Arc::clone(&view));
        view
    }

    /// Where the World stands, as far as a view of it can tell: it moves on
    /// with every event recorded, every change of the clock and every
    /// action scheduled or done, and nothing else changes a World.
    pub fn standing(&self) -> Standing {
        Standing {
            events: self.events.len(),
            last_event: self.events.last().map(|event| event.id),
            world_time: self.world_time(),
            schedule: self.scheduler.stamp(),
        }
    }

    /// A view of the World as it stands now, worked out by `make` the first
    /// time it is asked for and kept for as long as the World stands so
    /// (see [`Self::standing`] and [`Self::derived`]), so reading it again
    /// costs nothing. Views are kept one per type: give each view a type of
    /// its own.
    pub fn as_it_stands<T: std::any::Any + Send + Sync>(&self, make: impl FnOnce() -> T) -> Arc<T> {
        let standing = self.standing();
        let kept = self.derived::<AsItStands<T>>(|kept| match kept {
            Some(kept) if kept.standing == standing => kept,
            _ => Arc::new(AsItStands {
                standing,
                view: Arc::new(make()),
            }),
        });
        Arc::clone(&kept.view)
    }

    /// The recorded events of these kinds, oldest first, found through the
    /// history index rather than by reading every event.
    pub fn events_of_kind(&self, kinds: &[&str]) -> Vec<&Event> {
        let index = self.history_index();
        let mut ids = kinds
            .iter()
            .flat_map(|kind| index.of_kind(kind).iter().copied())
            .collect::<Vec<_>>();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().filter_map(|id| self.event(id)).collect()
    }

    pub fn scheduler(&self) -> &Scheduler {
        &self.scheduler
    }

    pub fn schedule_at(
        &mut self,
        world_time: u64,
        request: ActionRequest,
    ) -> Result<ScheduleId, WorldError> {
        if world_time < self.world_time() {
            return Err(WorldError::ScheduleInPast {
                current: self.world_time(),
                requested: world_time,
            });
        }
        Ok(self.scheduler.schedule_at(world_time, request))
    }

    pub fn advance_to(
        &mut self,
        registry: &ActionRegistry,
        world_time: u64,
    ) -> Result<Vec<EventId>, WorldError> {
        if world_time < self.world_time() {
            return Err(WorldError::TimeRegression {
                current: self.world_time(),
                requested: world_time,
            });
        }

        let mut executed = Vec::new();
        while let Some(scheduled) = self.scheduler.next_due(world_time) {
            let previous_time = self.world_time();
            self.state.set_world_time(scheduled.world_time);

            match self.execute(registry, &scheduled.request) {
                Ok(event) => {
                    let event_id = event.id;
                    let completed = self.scheduler.complete(scheduled.id);
                    debug_assert!(completed, "due scheduled action must still be queued");
                    executed.push(event_id);
                }
                Err(error) => {
                    self.state.set_world_time(previous_time);
                    return Err(WorldError::ScheduledActionFailed {
                        schedule_id: scheduled.id,
                        source: Box::new(error),
                    });
                }
            }
        }

        self.state.set_world_time(world_time);
        Ok(executed)
    }

    pub fn execute(
        &mut self,
        registry: &ActionRegistry,
        request: &ActionRequest,
    ) -> Result<&Event, WorldError> {
        let mut draft = registry.evaluate(&self.state, request)?;
        // Ids from RESERVED_ENTITY_IDS up are kept for ids derived from
        // entities; a new entity there could be mistaken for one. Only new
        // Actions are checked: replay applies what was recorded.
        for change in &draft.changes {
            if let StateChange::CreateEntity(entity) = change {
                if entity.id.0 >= crate::RESERVED_ENTITY_IDS {
                    return Err(WorldError::Action(ActionError::Invalid(
                        crate::IdError::Reserved(entity.id).to_string(),
                    )));
                }
            }
        }
        if draft.actor.is_none() {
            draft.actor = request.actor;
        }
        for cause in &request.caused_by {
            if !draft.caused_by.contains(cause) {
                draft.caused_by.push(*cause);
            }
        }
        // A nearer cause, named by the action or its request, comes first;
        // only an event that names none follows the cause in force.
        if draft.caused_by.is_empty() {
            draft.caused_by.extend(self.cause_in_force);
        }

        // What is recorded is kept for as long as the World lives, so it
        // takes only the room it needs.
        draft.payload.settle();
        draft.targets.shrink_to_fit();
        draft.caused_by.shrink_to_fit();
        draft.changes.shrink_to_fit();
        let event = Event {
            id: EventId::new(self.next_event_id),
            kind: draft.kind.into(),
            world_time: self.world_time(),
            actor: draft.actor,
            targets: draft.targets,
            caused_by: draft.caused_by,
            payload: draft.payload,
            changes: draft.changes,
        };

        self.apply_event(&event)?;
        self.next_event_id += 1;
        Arc::make_mut(&mut self.events).push(event);
        Ok(self.events.last().expect("event was just appended"))
    }

    /// Runs `run` with `cause` in force: every event it records that names
    /// no cause of its own (neither its action nor its request says one) is
    /// recorded as caused by `cause`. This is how one event (a day passing,
    /// a player's deed) is recorded as the cause of everything the rules do
    /// because of it, however deep in them the event is recorded. An inner
    /// `following` puts a nearer cause in force until it returns. The outer
    /// cause is back in force however `run` ends, a panic included, so a
    /// caller that catches the panic never records later events under a
    /// cause that no longer applies.
    pub fn following<T>(&mut self, cause: EventId, run: impl FnOnce(&mut Self) -> T) -> T {
        let outer = self.cause_in_force.replace(cause);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(self)));
        self.cause_in_force = outer;
        match result {
            Ok(value) => value,
            Err(panic) => std::panic::resume_unwind(panic),
        }
    }

    /// A copy to try something out on: the same state, schedule and rules,
    /// with only the latest `recent` events of its history, so trying costs
    /// the same however long the World has lived. Rules that read history
    /// see only those events. A sketch is for looking at what would happen;
    /// it is never kept, saved or replayed.
    pub fn sketch(&self, recent: usize) -> Self {
        let start = self.events.len().saturating_sub(recent);
        Self {
            baseline: self.baseline.clone(),
            settled: self.settled.clone(),
            state: self.state.clone(),
            events: Arc::new(self.events[start..].to_vec()),
            scheduler: self.scheduler.clone(),
            next_event_id: self.next_event_id,
            cause_in_force: self.cause_in_force,
            index: IndexCache::default(),
            derived: DerivedViews::default(),
        }
    }

    /// Where the World stands now, to come back to if what follows fails:
    /// cheaper than a copy, since the history is only cut back.
    pub fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            state: self.state.clone(),
            scheduler: self.scheduler.clone(),
            events: self.events.len(),
            next_event_id: self.next_event_id,
        }
    }

    /// Goes back to a checkpoint, forgetting everything recorded since.
    pub fn rollback(&mut self, checkpoint: Checkpoint) {
        self.state = checkpoint.state;
        self.scheduler = checkpoint.scheduler;
        if checkpoint.events < self.events.len() {
            Arc::make_mut(&mut self.events).truncate(checkpoint.events);
        }
        self.next_event_id = checkpoint.next_event_id;
        // Events recorded since may be recorded again differently.
        self.index.forget();
        self.derived.forget();
    }

    pub fn replay(&self) -> Result<Self, WorldError> {
        let mut replayed = self.rebuilt(&self.events)?;
        replayed.state.set_world_time(self.world_time());
        replayed.scheduler = self.scheduler.clone();
        Ok(replayed)
    }

    pub fn fork_after(&self, event_count: usize) -> Result<Self, WorldError> {
        let end = event_count.min(self.events.len());
        self.rebuilt(&self.events[..end])
    }

    /// The state the history the World keeps starts from: its baseline,
    /// or the checkpoint it was opened from.
    fn history_start(&self) -> &WorldState {
        self.settled
            .as_ref()
            .map_or(&self.baseline, |settled| &settled.state)
    }

    /// This World rebuilt from where its kept history starts, with `events`.
    fn rebuilt(&self, events: &[Event]) -> Result<Self, WorldError> {
        let Some(settled) = &self.settled else {
            return Self::from_history(self.baseline.clone(), events);
        };
        let mut world = Self::from_history(settled.state.clone(), events)?;
        world.baseline = self.baseline.clone();
        world.next_event_id = world.next_event_id.max(settled.next_event_id);
        world.settled = Some(Arc::clone(settled));
        Ok(world)
    }

    pub fn from_history(baseline: WorldState, events: &[Event]) -> Result<Self, WorldError> {
        Self::resume(baseline, &[], 0, 0, events.to_vec(), 0)
    }

    /// Rebuilds a World from a checkpoint instead of from its start: the
    /// baseline with `settled` applied is where the World stood after the
    /// events before `events[from]`, whose own changes are not applied
    /// again. `events` is the history the World keeps, all of it or only
    /// what came after the checkpoint (`from` is then 0). The checkpoint's
    /// world time is `settled_time`, and ids carry on from `settled_next_id`. Nothing is decided again: only recorded
    /// changes are applied, so the World is the one its full replay gives
    /// whenever `settled` sums up the events it stands for.
    pub fn resume(
        baseline: WorldState,
        settled: &[StateChange],
        settled_time: u64,
        settled_next_id: u64,
        events: Vec<Event>,
        from: usize,
    ) -> Result<Self, WorldError> {
        let mut world = Self::new(baseline);
        for change in settled {
            world.state.apply_change(change)?;
        }
        if settled_time > world.world_time() {
            world.state.set_world_time(settled_time);
        }
        if from == 0 && (!settled.is_empty() || settled_next_id > 1) {
            // The history kept starts at the checkpoint, so that is where
            // replaying it starts too; the baseline stays what the World
            // began with.
            world.settled = Some(Arc::new(Settled {
                state: world.state.clone(),
                next_event_id: world.next_event_id,
            }));
        }
        world.next_event_id = world.next_event_id.max(settled_next_id);
        for (position, event) in events.iter().enumerate() {
            if position >= from {
                // A world being rebuilt is thrown away whole if any of its
                // history does not apply, so each event can be applied in
                // place rather than on a copy of the state.
                world.apply_recorded(event)?;
            }
            world.next_event_id = world.next_event_id.max(event.id.0 + 1);
        }
        world.events = Arc::new(events);
        Ok(world)
    }

    fn apply_recorded(&mut self, event: &Event) -> Result<(), WorldError> {
        if event.world_time < self.world_time() {
            return Err(WorldError::TimeRegression {
                current: self.world_time(),
                requested: event.world_time,
            });
        }
        self.state.set_world_time(event.world_time);
        for change in &event.changes {
            self.state.apply_change(change)?;
        }
        Ok(())
    }

    fn apply_event(&mut self, event: &Event) -> Result<(), WorldError> {
        if event.world_time < self.world_time() {
            return Err(WorldError::TimeRegression {
                current: self.world_time(),
                requested: event.world_time,
            });
        }
        // All of the event's changes or none of them, without copying the
        // whole state to try them on.
        self.state.apply_all(&event.changes)?;
        self.state.set_world_time(event.world_time);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Action, ActionError, Entity, EntityId, EventDraft, RelationId, StateChange, Value,
    };

    struct TransferUnits;

    impl Action for TransferUnits {
        fn name(&self) -> &'static str {
            "transfer_units"
        }

        fn evaluate(
            &self,
            state: &WorldState,
            request: &ActionRequest,
        ) -> Result<EventDraft, ActionError> {
            let from = match request.args.get("from") {
                Some(Value::Entity(id)) => *id,
                _ => return Err(ActionError::Invalid("missing entity arg: from".into())),
            };
            let to = match request.args.get("to") {
                Some(Value::Entity(id)) => *id,
                _ => return Err(ActionError::Invalid("missing entity arg: to".into())),
            };
            let amount = match request.args.get("amount") {
                Some(Value::Integer(amount)) if *amount > 0 => *amount,
                _ => {
                    return Err(ActionError::Invalid(
                        "amount must be a positive integer".into(),
                    ))
                }
            };

            let read_units = |id: EntityId| -> Result<i64, ActionError> {
                match state
                    .entity(id)
                    .and_then(|entity| entity.component("units"))
                {
                    Some(Value::Integer(value)) => Ok(*value),
                    _ => Err(ActionError::Invalid(format!(
                        "entity {id} has no integer units component"
                    ))),
                }
            };

            let from_units = read_units(from)?;
            let to_units = read_units(to)?;
            if from_units < amount {
                return Err(ActionError::Invalid("insufficient units".into()));
            }

            let mut draft = EventDraft::new("units_transferred");
            draft.targets = vec![from, to];
            draft.payload.insert("amount".into(), amount.into());
            draft.changes = vec![
                StateChange::SetComponent {
                    entity: from,
                    key: "units".into(),
                    value: (from_units - amount).into(),
                },
                StateChange::SetComponent {
                    entity: to,
                    key: "units".into(),
                    value: (to_units + amount).into(),
                },
            ];
            Ok(draft)
        }
    }

    fn baseline() -> WorldState {
        let mut state = WorldState::default();
        state
            .seed_entity(
                Entity::new(EntityId::new(1), "container").with_component("units", 100_i64),
            )
            .unwrap();
        state
            .seed_entity(Entity::new(EntityId::new(2), "container").with_component("units", 20_i64))
            .unwrap();
        state
    }

    fn registry() -> ActionRegistry {
        let mut registry = ActionRegistry::new();
        registry.register(TransferUnits).unwrap();
        registry
    }

    fn transfer(amount: i64) -> ActionRequest {
        ActionRequest::new("transfer_units")
            .arg("from", EntityId::new(1))
            .arg("to", EntityId::new(2))
            .arg("amount", amount)
    }

    #[test]
    fn action_event_state_replay_is_deterministic() {
        let registry = registry();
        let mut world = World::new(baseline());
        world.advance_to(&registry, 42).unwrap();
        let event = world.execute(&registry, &transfer(30)).unwrap().clone();

        assert_eq!(event.kind, "units_transferred");
        assert_eq!(event.world_time, 42);
        assert_eq!(world.events().len(), 1);
        assert_eq!(
            world
                .state()
                .entity(EntityId::new(1))
                .unwrap()
                .component("units"),
            Some(&Value::Integer(70))
        );
        assert_eq!(
            world
                .state()
                .entity(EntityId::new(2))
                .unwrap()
                .component("units"),
            Some(&Value::Integer(50))
        );

        let replayed = world.replay().unwrap();
        assert_eq!(replayed.state(), world.state());
        assert_eq!(replayed.events(), world.events());
        assert_eq!(replayed.scheduler(), world.scheduler());
    }

    #[test]
    fn invalid_action_does_not_mutate_or_append_event() {
        let registry = registry();
        let original = baseline();
        let mut world = World::new(original.clone());
        let result = world.execute(&registry, &transfer(1_000));

        assert!(matches!(
            result,
            Err(WorldError::Action(ActionError::Invalid(_)))
        ));
        assert_eq!(world.state(), &original);
        assert!(world.events().is_empty());
    }

    #[test]
    fn causal_reference_is_preserved() {
        let registry = registry();
        let mut world = World::new(baseline());

        let first = world.execute(&registry, &transfer(10)).unwrap().id;
        let second = world
            .execute(
                &registry,
                &ActionRequest::new("transfer_units")
                    .caused_by(first)
                    .arg("from", EntityId::new(2))
                    .arg("to", EntityId::new(1))
                    .arg("amount", 5_i64),
            )
            .unwrap();

        assert_eq!(second.caused_by, vec![first]);
    }

    #[test]
    fn events_follow_the_cause_in_force_unless_they_name_a_nearer_one() {
        let registry = registry();
        let mut world = World::new(baseline());
        let root = world.execute(&registry, &transfer(1)).unwrap().id;
        let (followed, nearer, inner) = world.following(root, |world| {
            let followed = world.execute(&registry, &transfer(1)).unwrap().id;
            let nearer = world
                .execute(&registry, &transfer(1).caused_by(followed))
                .unwrap()
                .id;
            let inner = world.following(nearer, |world| {
                world.execute(&registry, &transfer(1)).unwrap().id
            });
            (followed, nearer, inner)
        });
        let after = world.execute(&registry, &transfer(1)).unwrap().id;

        let causes = |id| world.event(id).unwrap().caused_by.clone();
        assert_eq!(causes(followed), vec![root]);
        assert_eq!(causes(nearer), vec![followed]);
        assert_eq!(causes(inner), vec![nearer]);
        assert!(causes(after).is_empty(), "the cause ends with `following`");
        // Replay applies what was recorded, causes and all.
        assert_eq!(world.replay().unwrap().events(), world.events());
    }

    #[test]
    fn a_cause_ends_with_following_even_when_its_rules_panic() {
        let registry = registry();
        let mut world = World::new(baseline());
        let root = world.execute(&registry, &transfer(1)).unwrap().id;
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            world.following(root, |_| panic!("a rule went wrong"));
        }));
        assert!(caught.is_err(), "the panic still reaches the caller");
        let after = world.execute(&registry, &transfer(1)).unwrap().id;
        assert!(
            world.event(after).unwrap().caused_by.is_empty(),
            "an event after a caught panic is not recorded under its cause"
        );
    }

    struct BrokenMutation;

    impl Action for BrokenMutation {
        fn name(&self) -> &'static str {
            "broken_mutation"
        }

        fn evaluate(
            &self,
            _state: &WorldState,
            _request: &ActionRequest,
        ) -> Result<EventDraft, ActionError> {
            let mut draft = EventDraft::new("broken");
            draft.changes = vec![
                StateChange::SetComponent {
                    entity: EntityId::new(1),
                    key: "units".into(),
                    value: 0_i64.into(),
                },
                StateChange::SetComponent {
                    entity: EntityId::new(999),
                    key: "units".into(),
                    value: 1_i64.into(),
                },
            ];
            Ok(draft)
        }
    }

    #[test]
    fn event_application_is_atomic() {
        let mut registry = registry();
        registry.register(BrokenMutation).unwrap();
        let original = baseline();
        let mut world = World::new(original.clone());

        let result = world.execute(&registry, &ActionRequest::new("broken_mutation"));

        assert!(matches!(
            result,
            Err(WorldError::State(WorldStateError::EntityNotFound(_)))
        ));
        assert_eq!(world.state(), &original);
        assert!(world.events().is_empty());
    }

    #[test]
    fn fork_replays_only_the_selected_prefix() {
        let registry = registry();
        let mut world = World::new(baseline());

        world.execute(&registry, &transfer(10)).unwrap();
        world.execute(&registry, &transfer(15)).unwrap();

        let fork = world.fork_after(1).unwrap();
        assert_eq!(fork.events().len(), 1);
        assert_eq!(
            fork.state()
                .entity(EntityId::new(1))
                .unwrap()
                .component("units"),
            Some(&Value::Integer(90))
        );
        assert_eq!(
            fork.state()
                .entity(EntityId::new(2))
                .unwrap()
                .component("units"),
            Some(&Value::Integer(30))
        );
    }

    #[test]
    fn scheduled_actions_execute_in_time_then_insertion_order() {
        let registry = registry();
        let mut world = World::new(baseline());

        let first = world.schedule_at(10, transfer(10)).unwrap();
        let second = world.schedule_at(10, transfer(15)).unwrap();
        let third = world.schedule_at(20, transfer(5)).unwrap();

        assert_eq!(
            world
                .scheduler()
                .pending()
                .map(|item| item.id)
                .collect::<Vec<_>>(),
            vec![first, second, third]
        );

        let executed = world.advance_to(&registry, 20).unwrap();
        assert_eq!(executed.len(), 3);
        assert_eq!(
            world
                .events()
                .iter()
                .map(|event| event.world_time)
                .collect::<Vec<_>>(),
            vec![10, 10, 20]
        );
        assert_eq!(
            world
                .events()
                .iter()
                .map(|event| event.payload.get("amount"))
                .collect::<Vec<_>>(),
            vec![
                Some(&Value::Integer(10)),
                Some(&Value::Integer(15)),
                Some(&Value::Integer(5)),
            ]
        );
        assert_eq!(world.world_time(), 20);
        assert_eq!(world.scheduler().pending().count(), 0);
    }

    #[test]
    fn failed_scheduled_action_stays_queued_and_does_not_corrupt_state() {
        let registry = registry();
        let mut world = World::new(baseline());
        let successful = world.schedule_at(10, transfer(10)).unwrap();
        let failing = world.schedule_at(20, transfer(1_000)).unwrap();
        let later = world.schedule_at(30, transfer(5)).unwrap();

        let result = world.advance_to(&registry, 30);

        assert!(matches!(
            result,
            Err(WorldError::ScheduledActionFailed { schedule_id, .. }) if schedule_id == failing
        ));
        assert_eq!(world.events().len(), 1);
        assert_eq!(world.events()[0].world_time, 10);
        assert_eq!(world.world_time(), 10);
        assert!(world.scheduler().get(successful).is_none());
        assert!(world.scheduler().get(failing).is_some());
        assert!(world.scheduler().get(later).is_some());
        assert_eq!(
            world
                .state()
                .entity(EntityId::new(1))
                .unwrap()
                .component("units"),
            Some(&Value::Integer(90))
        );
        assert_eq!(
            world
                .state()
                .entity(EntityId::new(2))
                .unwrap()
                .component("units"),
            Some(&Value::Integer(30))
        );
    }

    #[test]
    fn scheduling_in_the_past_is_rejected_without_queue_mutation() {
        let registry = registry();
        let mut world = World::new(baseline());
        world.advance_to(&registry, 10).unwrap();

        let result = world.schedule_at(9, transfer(1));

        assert!(matches!(result, Err(WorldError::ScheduleInPast { .. })));
        assert_eq!(world.scheduler().pending().count(), 0);
        assert_eq!(world.world_time(), 10);
    }

    #[test]
    fn replay_does_not_reexecute_scheduler_decisions() {
        let registry = registry();
        let mut world = World::new(baseline());
        world.schedule_at(10, transfer(10)).unwrap();
        world.advance_to(&registry, 10).unwrap();
        let pending = world.schedule_at(20, transfer(5)).unwrap();

        let replayed = world.replay().unwrap();

        assert_eq!(replayed.events(), world.events());
        assert_eq!(replayed.state(), world.state());
        assert!(replayed.scheduler().get(pending).is_some());
        assert_eq!(replayed.scheduler().pending().count(), 1);
    }

    struct Count;

    impl Action for Count {
        fn name(&self) -> &'static str {
            "count"
        }

        fn evaluate(
            &self,
            state: &WorldState,
            _request: &ActionRequest,
        ) -> Result<EventDraft, ActionError> {
            let now = match state
                .entity(EntityId::new(1))
                .and_then(|entity| entity.component("count"))
            {
                Some(Value::Integer(count)) => *count,
                _ => 0,
            };
            let mut draft = EventDraft::new("counted");
            draft.changes.push(StateChange::SetComponent {
                entity: EntityId::new(1),
                key: "count".into(),
                value: (now + 1).into(),
            });
            Ok(draft)
        }
    }

    #[test]
    fn a_checkpoint_takes_a_world_back_and_a_sketch_keeps_its_state() {
        let mut state = WorldState::default();
        state
            .seed_entity(Entity::new(EntityId::new(1), "thing").with_component("count", 0_i64))
            .unwrap();
        let mut registry = ActionRegistry::new();
        registry.register(Count).unwrap();
        let mut world = World::new(state);
        let count = ActionRequest::new("count");
        world.execute(&registry, &count).unwrap();
        let before = world.clone();

        let checkpoint = world.checkpoint();
        world.execute(&registry, &count).unwrap();
        assert_ne!(world, before);
        world.rollback(checkpoint);
        assert_eq!(world, before);

        let mut sketch = world.sketch(0);
        assert_eq!(sketch.state(), world.state());
        assert!(sketch.events().is_empty());
        sketch.execute(&registry, &count).unwrap();
        assert_eq!(sketch.events()[0].id, EventId::new(2));
    }

    #[test]
    fn the_history_index_keeps_up_and_forgets_what_a_rollback_undid() {
        let mut world = World::new(baseline());
        let registry = registry();
        world.execute(&registry, &transfer(5)).unwrap();
        assert_eq!(
            world.history_index().changes_of(EntityId::new(1)),
            [EventId::new(1)]
        );
        let checkpoint = world.checkpoint();
        world.execute(&registry, &transfer(5)).unwrap();
        assert_eq!(world.history_index().changes_of(EntityId::new(2)).len(), 2);
        world.rollback(checkpoint);
        assert_eq!(
            world.history_index().changes_of(EntityId::new(2)),
            [EventId::new(1)]
        );
        world.execute(&registry, &transfer(3)).unwrap();
        let fresh = World::from_history(world.baseline_state().clone(), world.events()).unwrap();
        assert_eq!(
            world.history_index().changes_of(EntityId::new(1)),
            fresh.history_index().changes_of(EntityId::new(1))
        );
    }

    #[test]
    fn a_world_resumed_from_a_checkpoint_is_its_full_replay() {
        let registry = registry();
        let mut world = World::new(baseline());
        for amount in [5, 7, 11, 13] {
            world.advance_to(&registry, world.world_time() + 3).unwrap();
            world.execute(&registry, &transfer(amount)).unwrap();
        }
        world.advance_to(&registry, 40).unwrap();
        // The first two events, summed up as their net changes.
        let settled = world.events()[..2]
            .iter()
            .flat_map(|event| event.changes.clone())
            .collect::<Vec<_>>();
        let settled_time = world.events()[1].world_time;

        let mut full = World::resume(
            world.baseline_state().clone(),
            &settled,
            settled_time,
            3,
            world.events().to_vec(),
            2,
        )
        .unwrap();
        full.advance_to(&registry, 40).unwrap();
        assert_eq!(full.state(), world.state());
        assert_eq!(full.events(), world.events());
        assert_eq!(full.baseline_state(), world.baseline_state());

        let mut tail = World::resume(
            world.baseline_state().clone(),
            &settled,
            settled_time,
            3,
            world.events()[2..].to_vec(),
            0,
        )
        .unwrap();
        tail.advance_to(&registry, 40).unwrap();
        assert_eq!(tail.state(), world.state());
        assert_eq!(tail.events(), &world.events()[2..]);
        assert_eq!(tail.baseline_state(), world.baseline_state());
        assert_eq!(tail.fork_after(1).unwrap().events(), &world.events()[2..3]);
        assert_eq!(
            tail.fork_after(0).unwrap().state().entity(EntityId::new(1)),
            world
                .fork_after(2)
                .unwrap()
                .state()
                .entity(EntityId::new(1))
        );
        // Its own replay starts where its history does.
        assert_eq!(tail.replay().unwrap().state(), world.state());
        let next = tail.execute(&registry, &transfer(1)).unwrap();
        assert_eq!(next.id, EventId::new(5));
    }

    #[test]
    fn an_event_that_does_not_apply_leaves_the_state_as_it_was() {
        let mut world = World::new(baseline());
        let before = world.state().clone();
        let relation = crate::Relation::new(
            RelationId::new(7),
            "knows",
            EntityId::new(1),
            EntityId::new(2),
        );
        let event = Event {
            id: EventId::new(1),
            kind: "doomed".into(),
            world_time: 5,
            actor: None,
            targets: Vec::new(),
            caused_by: Vec::new(),
            payload: Default::default(),
            changes: vec![
                StateChange::SetComponent {
                    entity: EntityId::new(1),
                    key: "units".into(),
                    value: 1_i64.into(),
                },
                StateChange::RemoveComponent {
                    entity: EntityId::new(2),
                    key: "units".into(),
                },
                StateChange::CreateRelation(relation),
                StateChange::CreateEntity(Entity::new(EntityId::new(3), "container")),
                StateChange::RemoveEntity(EntityId::new(2)),
                StateChange::SetComponent {
                    entity: EntityId::new(99),
                    key: "units".into(),
                    value: 1_i64.into(),
                },
            ],
        };
        assert!(World::from_history(baseline(), std::slice::from_ref(&event)).is_err());
        assert!(world.apply_event(&event).is_err());
        assert_eq!(world.state(), &before);
    }

    #[test]
    fn events_of_a_kind_are_found_without_reading_the_history() {
        let registry = registry();
        let mut world = World::new(baseline());
        world.execute(&registry, &transfer(5)).unwrap();
        world.execute(&registry, &transfer(6)).unwrap();
        let found = world.events_of_kind(&["units_transferred", "nothing"]);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].id, EventId::new(1));
        assert!(world.events_of_kind(&["nothing"]).is_empty());
        let checkpoint = world.checkpoint();
        world.execute(&registry, &transfer(7)).unwrap();
        assert_eq!(world.events_of_kind(&["units_transferred"]).len(), 3);
        world.rollback(checkpoint);
        assert_eq!(world.events_of_kind(&["units_transferred"]).len(), 2);
    }
}
