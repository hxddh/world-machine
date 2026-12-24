use crate::{Entity, EntityId, EventId, Name, Payload, Relation, RelationId, Value};

#[derive(Clone, Debug, PartialEq)]
pub enum StateChange {
    CreateEntity(Entity),
    RemoveEntity(EntityId),
    SetComponent {
        entity: EntityId,
        key: Name,
        value: Value,
    },
    RemoveComponent {
        entity: EntityId,
        key: Name,
    },
    CreateRelation(Relation),
    RemoveRelation(RelationId),
    SetRelationProperty {
        relation: RelationId,
        key: Name,
        value: Value,
    },
    RemoveRelationProperty {
        relation: RelationId,
        key: Name,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub id: EventId,
    pub kind: Name,
    pub world_time: u64,
    pub actor: Option<EntityId>,
    pub targets: Vec<EntityId>,
    pub caused_by: Vec<EventId>,
    pub payload: Payload,
    pub changes: Vec<StateChange>,
}
