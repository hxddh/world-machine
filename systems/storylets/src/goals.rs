//! The goals a deck has finished, in the order it finished them.

use crate::{integer, key, progress, Deck};
use std::collections::BTreeMap;
use world_core::{EntityId, EventId, StateChange, Value, World, WorldState};

/// A goal that has all its parts done, and the moment it was finished.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finished {
    pub goal: &'static str,
    /// Its place among the goals finished, from 1; 0 when none was kept
    /// (finished before 2.0).
    pub rank: i64,
    /// The event that put its last part in place, and when; nothing when
    /// the World's history begins after it (a World opened from a
    /// checkpoint).
    pub event: Option<(EventId, u64)>,
}

/// What a goal of `parts` parts, `current` of them done, keeps when it goes
/// one further: its parts done, and once all are, its place among the
/// finished on top of them, so a World opened from a checkpoint, with none
/// of the history that finished them, knows their order too.
pub(crate) fn advanced(state: &WorldState, deck: &Deck, current: i64, parts: i64) -> i64 {
    if current >= parts {
        return current;
    }
    let done = current + 1;
    if done < parts {
        return done;
    }
    let before = deck
        .goals
        .iter()
        .filter(|goal| finished(state, deck, goal.id));
    parts + 1 + before.count() as i64
}

/// The change that puts one more part of a goal in place, for a Pack's own
/// Actions that move a goal on.
pub fn one_further(state: &WorldState, deck: &Deck, goal: &str) -> StateChange {
    let current = integer(state, deck.story, &key("goal", goal)).unwrap_or(0);
    let spec = deck.goals.iter().find(|spec| spec.id == goal);
    let parts = spec.map_or(1, |spec| spec.parts);
    StateChange::SetComponent {
        entity: deck.story,
        key: key("goal", goal).into(),
        value: advanced(state, deck, current, parts).into(),
    }
}

/// The goals finished so far, in the order they were finished: those
/// whose place was not kept first, by when the history says (what it no
/// longer holds before the rest), in the deck's order.
/// Read from the history's index of the story's changes, not by reading
/// every event.
pub fn finished_goals(world: &World, deck: &Deck) -> Vec<Finished> {
    let state = world.state();
    let when = finishing(world, deck);
    let mut done = deck
        .goals
        .iter()
        .filter(|goal| progress(state, deck, goal.id) >= goal.parts)
        .map(|goal| Finished {
            goal: goal.id,
            rank: integer(state, deck.story, &key("goal", goal.id)).unwrap_or(0) - goal.parts,
            event: when.get(goal.id).copied(),
        })
        .collect::<Vec<_>>();
    done.sort_by_key(|finished| (finished.rank, finished.event.map(|(id, _)| id)));
    done
}

/// What has been read of a World's history for [`finishing`], so a World
/// asked again a day later reads only the day's events.
struct Read {
    story: EntityId,
    goals: usize,
    first: Option<EventId>,
    /// How many events had been read, and the last of them.
    events: usize,
    last: Option<world_core::Event>,
    /// How many of the story's changes had been read.
    changes: usize,
    when: BTreeMap<&'static str, (EventId, u64)>,
}

thread_local! {
    static READ: std::cell::RefCell<Option<Read>> = const { std::cell::RefCell::new(None) };
}

/// The event that put each goal's last part in place, and when, from the
/// history's index of the story's changes. What was read before is kept
/// while the history it was read from is still the World's own.
fn finishing(world: &World, deck: &Deck) -> BTreeMap<&'static str, (EventId, u64)> {
    let events = world.events();
    let index = world.history_index();
    let changes = index.changes_of(deck.story);
    READ.with(|read| {
        let mut read = read.borrow_mut();
        let still_ours = read.as_ref().is_some_and(|read| {
            read.story == deck.story
                && read.goals == deck.goals.len()
                && read.first == events.first().map(|event| event.id)
                && read.events <= events.len()
                && read.changes <= changes.len()
                && read.last.as_ref() == read.events.checked_sub(1).map(|at| &events[at])
        });
        if !still_ours {
            *read = Some(Read {
                story: deck.story,
                goals: deck.goals.len(),
                first: events.first().map(|event| event.id),
                events: 0,
                last: None,
                changes: 0,
                when: BTreeMap::new(),
            });
        }
        let read = read.as_mut().expect("just made");
        let parts = deck
            .goals
            .iter()
            .map(|goal| (key("goal", goal.id), goal))
            .collect::<BTreeMap<_, _>>();
        for id in &changes[read.changes..] {
            let Some(event) = world.event(*id) else {
                continue;
            };
            for change in &event.changes {
                let StateChange::SetComponent {
                    entity,
                    key,
                    value: Value::Integer(done),
                } = change
                else {
                    continue;
                };
                if *entity != deck.story {
                    continue;
                }
                if let Some(goal) = parts.get(key.as_str()) {
                    if *done >= goal.parts {
                        read.when
                            .entry(goal.id)
                            .or_insert((event.id, event.world_time));
                    }
                }
            }
        }
        read.changes = changes.len();
        read.events = events.len();
        read.last = events.last().cloned();
        read.when.clone()
    })
}

/// Whether a goal has all its parts done.
pub fn finished(state: &WorldState, deck: &Deck, goal: &str) -> bool {
    deck.goals
        .iter()
        .find(|spec| spec.id == goal)
        .is_some_and(|spec| progress(state, deck, goal) >= spec.parts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Goal;
    use world_core::Entity;

    /// The order goals were finished in is known with none of the history
    /// that finished them, and going past the last part changes nothing.
    #[test]
    fn the_order_of_finishing_is_kept_in_the_world() {
        let story = EntityId::new(1);
        let deck = Deck {
            story,
            goals: ["mill", "well", "oven"]
                .map(|id| Goal { id, parts: 2 })
                .to_vec(),
            ..crate::tests::deck()
        };
        let mut entity = Entity::new(story, "story");
        let standing = |entity: &Entity| {
            let mut state = WorldState::default();
            state.seed_entity(entity.clone()).unwrap();
            state
        };
        for goal in ["oven", "mill"] {
            let mut done = 0;
            for _ in 0..3 {
                done = advanced(&standing(&entity), &deck, done, 2);
                entity = entity.with_component(key("goal", goal), done);
            }
        }
        let world = World::new(standing(&entity));
        let order: Vec<_> = finished_goals(&world, &deck)
            .into_iter()
            .map(|done| (done.goal, done.rank, done.event))
            .collect();
        assert_eq!(order, [("oven", 1, None), ("mill", 2, None)]);
        assert_eq!(progress(world.state(), &deck, "oven"), 2);
    }
}
