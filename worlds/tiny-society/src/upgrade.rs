//! A harbour begun under an earlier release, played on under this one.
//!
//! What happened stays as it was recorded: a save's Events are replayed as
//! they are, from the seed they were recorded over, which is 1.0's and is
//! pinned (see `tests/releases`). Then one Event is appended,
//! [`UPGRADED`], which says from which rules the harbour came and from
//! which it goes on. Rules that only this release has can ask [`began_in`]
//! rather than guess from what a World happens to hold.

use std::error::Error;
use world_core::{
    Action, ActionError, ActionRegistry, ActionRequest, Event, EventDraft, StateChange, Value,
    World, WorldState,
};
use world_persistence::WorldArchive;

use crate::persistence::{tiny_society_pack_ref, TINY_SOCIETY_PACK_ID, TINY_SOCIETY_PACK_VERSION};
use crate::HARBOR;

/// The Pack versions whose saves this one takes over.
pub const UPGRADES_FROM: [&str; 1] = ["1.0.0"];

/// The kind of Event that says a harbour goes on under newer rules.
pub const UPGRADED: &str = "world_upgraded";

/// On the harbour: the version whose rules it was begun under, when that
/// was not this one's.
const BEGAN_UNDER: &str = "world.began_under";

/// Whether `event` only says the harbour was taken over by newer rules, and
/// so tells nothing that happened there.
pub fn is_upgrade(event: &Event) -> bool {
    event.kind == UPGRADED
}

/// The version whose rules the harbour was begun under.
pub fn began_in(state: &WorldState) -> &str {
    match state
        .entity(HARBOR)
        .and_then(|harbour| harbour.component(BEGAN_UNDER))
    {
        Some(Value::Text(version)) => version,
        _ => TINY_SOCIETY_PACK_VERSION,
    }
}

/// Reads `archive` as this Pack's own if it is one it takes over, and says
/// which version it came from.
pub(crate) fn taken_over(archive: &mut WorldArchive) -> Option<String> {
    if archive.pack.id != TINY_SOCIETY_PACK_ID
        || !UPGRADES_FROM.contains(&archive.pack.version.as_str())
    {
        return None;
    }
    let from = std::mem::replace(&mut archive.pack, tiny_society_pack_ref());
    Some(from.version)
}

/// Appends the Event that takes `world`, restored from a save of version
/// `from`, over to these rules. It follows from the last thing recorded.
pub(crate) fn take_over(
    world: &mut World,
    actions: &ActionRegistry,
    from: String,
) -> Result<(), Box<dyn Error>> {
    let last = world.events().last().map(|event| event.id);
    let request = ActionRequest::new("upgrade_world").arg("from", from);
    match last {
        Some(last) => world.following(last, |world| world.execute(actions, &request).map(drop))?,
        None => world.execute(actions, &request).map(drop)?,
    }
    Ok(())
}

struct Upgrades;

impl Action for Upgrades {
    fn name(&self) -> &'static str {
        "upgrade_world"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let Some(Value::Text(from)) = request.args.get("from") else {
            return Err(ActionError::Invalid("upgraded from which version?".into()));
        };
        if !UPGRADES_FROM.contains(&from.as_str()) {
            return Err(ActionError::Invalid(format!(
                "nothing upgrades from {from}"
            )));
        }
        if began_in(state) != TINY_SOCIETY_PACK_VERSION {
            return Err(ActionError::Invalid("upgraded already".into()));
        }
        let mut draft = EventDraft::new(UPGRADED);
        draft.payload.insert("from".into(), from.clone().into());
        draft
            .payload
            .insert("to".into(), TINY_SOCIETY_PACK_VERSION.into());
        draft.changes.push(StateChange::SetComponent {
            entity: HARBOR,
            key: BEGAN_UNDER.into(),
            value: from.clone().into(),
        });
        Ok(draft)
    }
}

pub(crate) fn register_actions(actions: &mut ActionRegistry) -> Result<(), ActionError> {
    actions.register(Upgrades)
}
