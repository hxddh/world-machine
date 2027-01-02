//! A World as text, and a World from text.
//!
//! What is kept is what the World's record begins with and every event since,
//! with what each changed and what caused it. Reading applies the recorded changes in
//! order; no action, rule or decision runs again. [`keep`] writes a file
//! whole or not at all, and leaves the one before it beside it.

#![forbid(unsafe_code)]

use serde_json::{json, Map, Value as Json};
use std::collections::BTreeMap;
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use world_core::{Entity, EntityId, Event, EventId, StateChange, Value, World, WorldState};

const FORMAT: &str = "world";
const VERSION: i64 = 2;

/// Why a text is not a World.
#[derive(Debug)]
pub struct Unreadable(String);

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

impl std::error::Error for Unreadable {}

type Read<T> = Result<T, Unreadable>;

fn wrong(what: impl fmt::Display) -> Unreadable {
    Unreadable(what.to_string())
}

/// `world` as text.
pub fn write(world: &World) -> String {
    let state = world.baseline_state();
    json!({
        "format": FORMAT,
        "version": VERSION,
        "entities": state.entities().map(entity).collect::<Vec<_>>(),
        "events": world.events().iter().map(event).collect::<Vec<_>>(),
    })
    .to_string()
}

/// The World `text` tells of.
pub fn read(text: &str) -> Read<World> {
    let all: Json = serde_json::from_str(text).map_err(wrong)?;
    if all["format"] != FORMAT || all["version"] != VERSION {
        return Err(wrong("not a World this version can read"));
    }
    let mut state = WorldState::default();
    for each in list(&all, "entities")? {
        state.seed_entity(read_entity(each)?).map_err(wrong)?;
    }
    let events: Vec<Event> = list(&all, "events")?
        .iter()
        .map(read_event)
        .collect::<Read<_>>()?;
    World::from_history(state, events).map_err(wrong)
}

/// Where the text before the last one is.
pub fn before(path: &Path) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".before");
    path.with_file_name(name)
}

/// Writes `text` at `path`: a crash part way leaves the old file, and a
/// good file is never lost to a bad one, because the last is kept beside it.
pub fn keep(path: &Path, text: &str) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".writing");
    let fresh = path.with_file_name(name);
    {
        let mut file = File::create(&fresh)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
    }
    if path.exists() {
        // Keep the previous version aside without ever removing `path` first.
        let backup = before(path);
        let mut backup_tmp = backup.file_name().unwrap_or_default().to_os_string();
        backup_tmp.push(".writing");
        let backup_tmp = backup.with_file_name(backup_tmp);
        fs::copy(path, &backup_tmp)?;
        if let Ok(saved) = File::open(&backup_tmp) {
            let _ = saved.sync_all();
        }
        fs::rename(&backup_tmp, &backup)?;
    }
    fs::rename(&fresh, path)?;
    #[cfg(unix)]
    if let Some(folder) = path.parent() {
        if let Ok(dir) = File::open(folder) {
            let _ = dir.sync_all();
        }
    }
    Ok(())
}

fn value(value: &Value) -> Json {
    match value {
        Value::Bool(yes) => json!(yes),
        Value::Integer(number) => json!(number),
        Value::Text(text) => json!(text),
        Value::List(all) => all.iter().map(self::value).collect(),
    }
}

fn named(all: &BTreeMap<String, Value>) -> Json {
    all.iter()
        .map(|(key, each)| (key.clone(), value(each)))
        .collect::<Map<_, _>>()
        .into()
}

fn entity(entity: &Entity) -> Json {
    json!({ "id": entity.id.0, "kind": entity.kind, "has": named(&entity.components) })
}

fn change(change: &StateChange) -> Json {
    match change {
        StateChange::CreateEntity(new) => json!({ "do": "create", "entity": entity(new) }),
        StateChange::SetComponent {
            entity,
            key,
            value: to,
        } => json!({ "do": "set", "id": entity.0, "key": key, "to": value(to) }),
        StateChange::RemoveComponent { entity, key } => {
            json!({ "do": "clear", "id": entity.0, "key": key })
        }
    }
}

fn event(event: &Event) -> Json {
    json!({
        "id": event.id.0,
        "kind": event.kind,
        "because": event.caused_by.iter().map(|id| id.0).collect::<Vec<_>>(),
        "says": named(&event.payload),
        "changes": event.changes.iter().map(change).collect::<Vec<_>>(),
    })
}

fn list<'a>(of: &'a Json, key: &str) -> Read<&'a Vec<Json>> {
    of[key]
        .as_array()
        .ok_or_else(|| wrong(format!("{key} is not a list")))
}

fn text(of: &Json, key: &str) -> Read<String> {
    of[key]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| wrong(format!("{key} is not text")))
}

fn number(of: &Json, key: &str) -> Read<u64> {
    of[key]
        .as_u64()
        .ok_or_else(|| wrong(format!("{key} is not a number")))
}

fn read_value(from: &Json) -> Read<Value> {
    Ok(match from {
        Json::Bool(yes) => Value::Bool(*yes),
        Json::Number(number) => Value::Integer(
            number
                .as_i64()
                .ok_or_else(|| wrong(format!("{number} is not whole")))?,
        ),
        Json::String(text) => Value::Text(text.clone()),
        Json::Array(all) => Value::List(all.iter().map(read_value).collect::<Read<_>>()?),
        _ => return Err(wrong(format!("{from} is not a value"))),
    })
}

fn read_named(from: &Json) -> Read<BTreeMap<String, Value>> {
    from.as_object()
        .ok_or_else(|| wrong("not a set of names"))?
        .iter()
        .map(|(key, each)| Ok((key.clone(), read_value(each)?)))
        .collect()
}

fn read_entity(from: &Json) -> Read<Entity> {
    let mut entity = Entity::new(EntityId(number(from, "id")?), text(from, "kind")?);
    entity.components = read_named(&from["has"])?;
    Ok(entity)
}

fn read_change(from: &Json) -> Read<StateChange> {
    let id = || number(from, "id");
    let key = || text(from, "key");
    Ok(match text(from, "do")?.as_str() {
        "create" => StateChange::CreateEntity(read_entity(&from["entity"])?),
        "set" => StateChange::SetComponent {
            entity: EntityId(id()?),
            key: key()?,
            value: read_value(&from["to"])?,
        },
        "clear" => StateChange::RemoveComponent {
            entity: EntityId(id()?),
            key: key()?,
        },
        other => return Err(wrong(format!("no such change: {other}"))),
    })
}

fn read_event(from: &Json) -> Read<Event> {
    let cause = |each: &Json| each.as_u64().map(EventId);
    let causes = list(from, "because")?.iter().map(cause);
    Ok(Event {
        id: EventId(number(from, "id")?),
        kind: text(from, "kind")?,
        caused_by: causes
            .collect::<Option<_>>()
            .ok_or_else(|| wrong("a cause is not a number"))?,
        payload: read_named(&from["says"])?,
        changes: list(from, "changes")?
            .iter()
            .map(read_change)
            .collect::<Read<_>>()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_core::{Action, ActionError, ActionRegistry, ActionRequest, EventDraft};

    /// Changes one thing of every kind a World can hold.
    struct Everything;

    impl Action for Everything {
        fn name(&self) -> &'static str {
            "everything"
        }

        fn evaluate(
            &self,
            _: &WorldState,
            request: &ActionRequest,
        ) -> Result<EventDraft, ActionError> {
            let mut draft = EventDraft::new("done");
            draft.payload.clone_from(&request.args);
            let Some(Value::Integer(id)) = request.args.get("new").cloned() else {
                return Err(ActionError::Invalid("new is missing".into()));
            };
            let set = |key: &str, value: Value| StateChange::SetComponent {
                entity: EntityId(1),
                key: key.into(),
                value,
            };
            draft.changes = vec![
                StateChange::CreateEntity(Entity::new(EntityId(id as u64), "stone")),
                set("list", Value::List(vec![1.into(), "two".into()])),
                set("gone", true.into()),
                StateChange::RemoveComponent {
                    entity: EntityId(1),
                    key: "gone".into(),
                },
            ];
            Ok(draft)
        }
    }

    fn world() -> World {
        let mut state = WorldState::default();
        for id in [1, 2] {
            state
                .seed_entity(Entity::new(EntityId(id), "stone").with_component("n", id as i64))
                .unwrap();
        }
        let mut actions = ActionRegistry::new();
        actions.register(Everything).unwrap();
        let mut world = World::new(state);
        let make = |id: i64| ActionRequest::new("everything").arg("new", id);
        let first = world.execute(&actions, &make(3)).unwrap().id;
        world.execute(&actions, &make(4).caused_by(first)).unwrap();
        world
    }

    #[test]
    fn a_world_comes_back_as_it_was_with_all_it_remembers() {
        let world = world();
        let back = read(&write(&world)).unwrap();
        assert_eq!(back, world);
        assert_eq!(back.events()[1].caused_by, [world.events()[0].id]);
    }

    #[test]
    fn what_is_not_a_world_is_refused() {
        let good = write(&world());
        assert!(read("").is_err());
        assert!(read("{}").is_err());
        assert!(read(&good[..good.len() / 2]).is_err());
        assert!(read(&good.replace("\"version\":2", "\"version\":1")).is_err());
        assert!(read(&good.replace("\"do\":\"clear\"", "\"do\":\"burn\"")).is_err());
    }

    #[test]
    fn a_file_is_replaced_whole_and_the_one_before_is_kept() {
        let folder = std::env::temp_dir().join(format!("world-keep-{}", std::process::id()));
        let path = folder.join("a.world");
        keep(&path, "one").unwrap();
        keep(&path, "two").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "two");
        assert_eq!(fs::read_to_string(before(&path)).unwrap(), "one");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 2);
        fs::remove_dir_all(folder).unwrap();
    }
}
