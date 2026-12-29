use crate::{Entity, EntityId, EventId, Value};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum StateChange {
    CreateEntity(Entity),
    SetComponent {
        entity: EntityId,
        key: String,
        value: Value,
    },
    RemoveComponent {
        entity: EntityId,
        key: String,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub id: EventId,
    pub kind: String,
    pub caused_by: Vec<EventId>,
    /// What it says beside its changes.
    pub payload: BTreeMap<String, Value>,
    pub changes: Vec<StateChange>,
}
