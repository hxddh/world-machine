use crate::{Entity, EntityId, StateChange};
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldState {
    /// Each entity shared between copies of the state until one of them
    /// changes it, so a copy to try something on costs little.
    entities: BTreeMap<EntityId, Arc<Entity>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorldStateError {
    EntityAlreadyExists(EntityId),
    EntityNotFound(EntityId),
}

impl fmt::Display for WorldStateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EntityAlreadyExists(id) => write!(f, "entity already exists: {id}"),
            Self::EntityNotFound(id) => write!(f, "entity not found: {id}"),
        }
    }
}

impl Error for WorldStateError {}

impl WorldState {
    pub fn entity(&self, id: EntityId) -> Option<&Entity> {
        self.entities.get(&id).map(Arc::as_ref)
    }

    pub fn entities(&self) -> impl Iterator<Item = &Entity> {
        self.entities.values().map(Arc::as_ref)
    }

    pub fn seed_entity(&mut self, entity: Entity) -> Result<(), WorldStateError> {
        if self.entities.contains_key(&entity.id) {
            return Err(WorldStateError::EntityAlreadyExists(entity.id));
        }
        self.entities.insert(entity.id, Arc::new(entity));
        Ok(())
    }

    /// Applies every change or none.
    pub(crate) fn apply(&mut self, changes: &[StateChange]) -> Result<(), WorldStateError> {
        let mut next = self.clone();
        for change in changes {
            match change {
                StateChange::CreateEntity(entity) => next.seed_entity(entity.clone())?,
                StateChange::SetComponent { entity, key, value } => {
                    let components = &mut next.changed(*entity)?.components;
                    components.insert(key.clone(), value.clone());
                }
                StateChange::RemoveComponent { entity, key } => {
                    next.changed(*entity)?.components.remove(key);
                }
            }
        }
        *self = next;
        Ok(())
    }

    fn changed(&mut self, id: EntityId) -> Result<&mut Entity, WorldStateError> {
        let entity = self.entities.get_mut(&id);
        let entity = entity.ok_or(WorldStateError::EntityNotFound(id))?;
        Ok(Arc::make_mut(entity))
    }
}
