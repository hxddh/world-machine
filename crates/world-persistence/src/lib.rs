#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fmt;
use world_core::{
    ActionRegistry, ActionRequest, Entity, EntityId, Event, EventId, Relation, RelationId,
    StateChange, Value, World, WorldError, WorldState,
};

pub const WORLD_ARCHIVE_FORMAT: &str = "world-machine";
/// The archive version of World Machine 1.0: an archive in memory, and in
/// the tagged encoding a Pack process is handed. World Machine 1.0 starts
/// its own save format: versions 1 and 2 were the v0.x previews', and an
/// archive of either is refused ([`PersistenceError::PreviewVersion`]), as
/// is one newer than this World Machine knows
/// ([`PersistenceError::NewerVersion`]). See docs/SAVES.md.
pub const WORLD_ARCHIVE_VERSION: u32 = 3;
/// The version a World file says when its archive is written in the
/// compact encoding (described in `compact.rs`), as World Machine 1.0
/// writes every World file. The archive it holds is the same archive, so
/// it reads back as [`WORLD_ARCHIVE_VERSION`].
pub const WORLD_ARCHIVE_COMPACT_VERSION: u32 = 4;

/// How an archive's `format_version` stands to this World Machine's.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FormatAge {
    /// Written by a v0.x preview (versions below 1.0's), never opened.
    Preview,
    /// This World Machine's own, in either encoding.
    Current,
    /// Written by a newer World Machine, never opened.
    Newer,
}

impl FormatAge {
    /// The age of an archive that says `format_version`.
    pub fn of(format_version: u64) -> Self {
        if format_version < u64::from(WORLD_ARCHIVE_VERSION) {
            Self::Preview
        } else if format_version <= u64::from(WORLD_ARCHIVE_COMPACT_VERSION) {
            Self::Current
        } else {
            Self::Newer
        }
    }

    /// The error that refuses an archive of this age, if any.
    fn refusal(self, format_version: u64) -> Option<PersistenceError> {
        let version = u32::try_from(format_version).unwrap_or(u32::MAX);
        match self {
            Self::Preview => Some(PersistenceError::PreviewVersion(version)),
            Self::Current => None,
            Self::Newer => Some(PersistenceError::NewerVersion(version)),
        }
    }
}

mod compact;
mod fast;
mod history;
mod read;
use compact::{CompactChanges, CompactEvents, Keys};
pub use history::{ArchiveHead, CompactHistory, HistoryMark};

/// An archive read with its history as the JSON writes it: the archive, the
/// raw JSON of a named field beside it, and the history to write on from
/// when it is written as World Machine writes a compact archive.
pub type KeptArchive = (
    WorldArchive,
    Option<Box<serde_json::value::RawValue>>,
    Option<CompactHistory>,
);

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorldPackRef {
    pub id: String,
    pub version: String,
}

impl WorldPackRef {
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorldArchive {
    pub format: String,
    pub format_version: u32,
    pub pack: WorldPackRef,
    pub world_time: u64,
    pub events: Vec<ArchivedEvent>,
    pub pending: Vec<ArchivedScheduledAction>,
    /// Where the World stood after the events before `events`, or after
    /// the first of them: restoring starts from it, and an archive that
    /// keeps only the events after it (a World code's) opens only with it.
    /// A World capturing itself leaves it out; its file and its code carry
    /// it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<ArchivedCheckpoint>,
}

impl WorldArchive {
    pub fn capture(pack: WorldPackRef, world: &World) -> Result<Self, PersistenceError> {
        validate_pack(&pack)?;
        Ok(Self {
            format: WORLD_ARCHIVE_FORMAT.into(),
            format_version: WORLD_ARCHIVE_VERSION,
            pack,
            world_time: world.world_time(),
            events: world.events().iter().map(ArchivedEvent::from).collect(),
            pending: world
                .scheduler()
                .pending()
                .map(ArchivedScheduledAction::from)
                .collect(),
            checkpoint: None,
        })
    }

    pub fn to_json_pretty(&self) -> Result<String, PersistenceError> {
        self.validate_header()?;
        serde_json::to_string_pretty(self).map_err(PersistenceError::Json)
    }

    /// Reads an archive written in either encoding.
    pub fn from_json(json: &str) -> Result<Self, PersistenceError> {
        Self::from_json_slice(json.as_bytes())
    }

    /// Reads an archive written in either encoding from its JSON text, as
    /// [`Self::from_json_value`] reads it from a parsed JSON value. A compact
    /// archive as World Machine writes it is read straight into the archive,
    /// without the cost of the value.
    pub fn from_json_slice(json: &[u8]) -> Result<Self, PersistenceError> {
        Ok(read::archive_from_slice(json, None)?.0)
    }

    /// [`Self::from_json_slice`], also handing back the raw JSON of the
    /// top-level field `extra` when there is one, such as a World
    /// document's own metadata alongside its archive.
    pub fn from_json_slice_with(
        json: &[u8],
        extra: &str,
    ) -> Result<(Self, Option<Box<serde_json::value::RawValue>>), PersistenceError> {
        read::archive_from_slice(json, Some(extra))
    }

    /// [`Self::from_json_slice_with`], also handing back the history as the
    /// JSON writes it, to write on from as the World records more; `None`
    /// when it is not written as World Machine writes a compact archive.
    pub fn from_json_slice_kept(json: &[u8], extra: &str) -> Result<KeptArchive, PersistenceError> {
        read::archive_kept(json, Some(extra))
    }

    /// What the archive says about its World beside its history.
    pub fn head(&self) -> ArchiveHead<'_> {
        ArchiveHead {
            pack: &self.pack,
            world_time: self.world_time,
            pending: &self.pending,
        }
    }

    /// The archive of the events a World recorded after its first `from`,
    /// with where it stands and what it has pending: what a World saved
    /// after every change writes after what it wrote before.
    pub fn capture_since(
        pack: WorldPackRef,
        world: &World,
        from: usize,
    ) -> Result<Self, PersistenceError> {
        validate_pack(&pack)?;
        let events = world.events();
        Ok(Self {
            format: WORLD_ARCHIVE_FORMAT.into(),
            format_version: WORLD_ARCHIVE_VERSION,
            pack,
            world_time: world.world_time(),
            events: events[from.min(events.len())..]
                .iter()
                .map(ArchivedEvent::from)
                .collect(),
            pending: world
                .scheduler()
                .pending()
                .map(ArchivedScheduledAction::from)
                .collect(),
            checkpoint: None,
        })
    }

    pub fn restore(
        &self,
        expected_pack: &WorldPackRef,
        baseline: WorldState,
    ) -> Result<World, PersistenceError> {
        let start = self.start(expected_pack)?;
        let events = self.events.iter().map(Event::from).collect::<Vec<_>>();
        self.resume(start, baseline, events)
    }

    /// [`Self::restore`], taking the archive: its history becomes the
    /// World's rather than being copied into it, each event let go of as
    /// the World takes it, so opening a long history holds it once in
    /// memory rather than twice, and does not free one copy after.
    pub fn into_world(
        mut self,
        expected_pack: &WorldPackRef,
        baseline: WorldState,
    ) -> Result<World, PersistenceError> {
        let start = self.start(expected_pack)?;
        let events = std::mem::take(&mut self.events)
            .into_iter()
            .map(Event::from)
            .collect::<Vec<_>>();
        self.resume(start, baseline, events)
    }

    /// Where restoring starts: checks the archive can be restored for the
    /// Pack, and reads its checkpoint, while its events are still here.
    fn start(&self, expected_pack: &WorldPackRef) -> Result<Start, PersistenceError> {
        self.validate_header()?;
        validate_pack(expected_pack)?;
        if &self.pack != expected_pack {
            return Err(PersistenceError::PackMismatch {
                expected: expected_pack.clone(),
                found: self.pack.clone(),
            });
        }
        Ok(self
            .checkpoint
            .as_ref()
            .and_then(|checkpoint| {
                let from = match checkpoint.fit(self)? {
                    CheckpointFit::Within => checkpoint.events,
                    CheckpointFit::Before => 0,
                };
                Some(Start::Checkpoint {
                    settled: checkpoint.changes.iter().map(StateChange::from).collect(),
                    world_time: checkpoint.world_time,
                    next_event_id: checkpoint.last_event + 1,
                    from,
                })
            })
            .unwrap_or(Start::Beginning))
    }

    fn resume(
        &self,
        start: Start,
        baseline: WorldState,
        events: Vec<Event>,
    ) -> Result<World, PersistenceError> {
        let mut world = match start {
            Start::Checkpoint {
                settled,
                world_time,
                next_event_id,
                from,
            } => World::resume(baseline, &settled, world_time, next_event_id, events, from),
            // What `World::from_history` does, without a copy of the events.
            Start::Beginning => World::resume(baseline, &[], 0, 0, events, 0),
        }
        .map_err(PersistenceError::World)?;

        let empty_actions = ActionRegistry::new();
        world
            .advance_to(&empty_actions, self.world_time)
            .map_err(PersistenceError::World)?;

        for pending in &self.pending {
            world
                .schedule_at(pending.world_time, ActionRequest::from(&pending.request))
                .map_err(PersistenceError::World)?;
        }

        Ok(world)
    }

    /// The archive in the compact encoding, as one JSON object, with any
    /// further top-level fields (such as a World document's own) alongside.
    pub fn to_compact_json(
        &self,
        extra: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<Vec<u8>, PersistenceError> {
        self.to_compact_json_with(self.checkpoint.as_ref(), extra)
    }

    /// [`Self::to_compact_json`], written with `checkpoint` in place of the
    /// archive's own.
    pub fn to_compact_json_with(
        &self,
        checkpoint: Option<&ArchivedCheckpoint>,
        extra: &serde_json::Map<String, serde_json::Value>,
    ) -> Result<Vec<u8>, PersistenceError> {
        self.validate_header()?;
        let mut keys = Keys::default();
        if let Some(checkpoint) = checkpoint {
            keys.gather(&checkpoint.changes);
        }
        for event in &self.events {
            keys.gather(&event.changes);
        }
        let written = CompactArchiveOut {
            format: &self.format,
            format_version: WORLD_ARCHIVE_COMPACT_VERSION,
            pack: &self.pack,
            world_time: self.world_time,
            pending: &self.pending,
            keys: keys.names(),
            checkpoint: checkpoint.map(|checkpoint| CompactCheckpoint {
                checkpoint,
                keys: &keys,
            }),
            events: CompactEvents {
                events: &self.events,
                keys: &keys,
                previous: None,
            },
            extra,
        };
        // About what a lived World's events take each, so a long history
        // is written without being copied as it grows.
        let mut json = Vec::with_capacity(
            512 + 320 * self.events.len()
                + checkpoint.map_or(0, |checkpoint| 48 * checkpoint.changes.len()),
        );
        serde_json::to_writer(&mut json, &written).map_err(PersistenceError::Json)?;
        Ok(json)
    }

    /// Reads an archive in either encoding from a parsed JSON object:
    /// tagged (as a Pack process is handed one) or compact (as World files
    /// write it). An archive a preview or a newer World Machine wrote is
    /// refused by its version before anything else of it is read.
    pub fn from_json_value(value: &serde_json::Value) -> Result<Self, PersistenceError> {
        let version = value
            .get("format_version")
            .and_then(serde_json::Value::as_u64);
        if let Some(refused) = version.and_then(|version| FormatAge::of(version).refusal(version)) {
            return Err(refused);
        }
        let compact = version == Some(u64::from(WORLD_ARCHIVE_COMPACT_VERSION));
        let archive = if compact {
            let header = ArchiveHeader::deserialize(value).map_err(PersistenceError::Json)?;
            let keys = compact::keys_from(value.get("keys")).map_err(PersistenceError::Compact)?;
            let events = compact::events_from(
                value.get("events").unwrap_or(&serde_json::Value::Null),
                &keys,
            )
            .map_err(PersistenceError::Compact)?;
            Self {
                format: header.format,
                format_version: WORLD_ARCHIVE_VERSION,
                pack: header.pack,
                world_time: header.world_time,
                events,
                pending: header.pending,
                checkpoint: ArchivedCheckpoint::from_compact(value)?,
            }
        } else {
            Self::deserialize(value).map_err(PersistenceError::Json)?
        };
        archive.validate_header()?;
        Ok(archive)
    }

    fn validate_header(&self) -> Result<(), PersistenceError> {
        if self.format != WORLD_ARCHIVE_FORMAT {
            return Err(PersistenceError::UnsupportedFormat(self.format.clone()));
        }
        if self.format_version != WORLD_ARCHIVE_VERSION {
            let version = u64::from(self.format_version);
            return Err(FormatAge::of(version)
                .refusal(version)
                .unwrap_or(PersistenceError::UnsupportedVersion(self.format_version)));
        }
        validate_pack(&self.pack)
    }
}

/// What the player is told of a World a newer World Machine saved: it is
/// refused whole, never opened in part (the app shows it in the player's
/// language).
pub const NEWER_SAVE_MESSAGE: &str =
    "This World was saved by a newer World Machine. Update to open it.";

/// What the player is told of a World a v0.x preview saved.
pub const PREVIEW_SAVE_MESSAGE: &str = "This World is from a preview version and can't be opened.";

/// Where a World is restored from: its first event, or a checkpoint.
enum Start {
    Beginning,
    Checkpoint {
        settled: Vec<StateChange>,
        world_time: u64,
        next_event_id: u64,
        /// The first of the archive's events after the checkpoint.
        from: usize,
    },
}

fn validate_pack(pack: &WorldPackRef) -> Result<(), PersistenceError> {
    if pack.id.trim().is_empty() || pack.version.trim().is_empty() {
        return Err(PersistenceError::InvalidPack);
    }
    Ok(())
}

#[derive(Debug)]
pub enum PersistenceError {
    Json(serde_json::Error),
    /// A compact archive that does not read as one.
    Compact(String),
    UnsupportedFormat(String),
    UnsupportedVersion(u32),
    /// An archive a v0.x preview wrote: World Machine 1.0 starts its own
    /// save format, and opens none of theirs.
    PreviewVersion(u32),
    /// An archive a newer World Machine wrote.
    NewerVersion(u32),
    InvalidPack,
    PackMismatch {
        expected: WorldPackRef,
        found: WorldPackRef,
    },
    World(WorldError),
}

impl fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(error) => write!(f, "invalid world archive JSON: {error}"),
            Self::Compact(error) => write!(f, "invalid world archive: {error}"),
            Self::UnsupportedFormat(format) => {
                write!(f, "unsupported world archive format: {format}")
            }
            Self::UnsupportedVersion(version) => {
                write!(f, "unsupported world archive version: {version}")
            }
            Self::PreviewVersion(_) => f.write_str(PREVIEW_SAVE_MESSAGE),
            Self::NewerVersion(_) => f.write_str(NEWER_SAVE_MESSAGE),
            Self::InvalidPack => write!(f, "world archive pack id and version must be non-empty"),
            Self::PackMismatch { expected, found } => write!(
                f,
                "world archive pack mismatch: expected {}@{}, found {}@{}",
                expected.id, expected.version, found.id, found.version
            ),
            Self::World(error) => error.fmt(f),
        }
    }
}

impl Error for PersistenceError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            Self::World(error) => Some(error),
            Self::Compact(_)
            | Self::UnsupportedFormat(_)
            | Self::UnsupportedVersion(_)
            | Self::PreviewVersion(_)
            | Self::NewerVersion(_)
            | Self::InvalidPack
            | Self::PackMismatch { .. } => None,
        }
    }
}

#[derive(Serialize)]
struct CompactArchiveOut<'a> {
    format: &'a str,
    format_version: u32,
    pack: &'a WorldPackRef,
    world_time: u64,
    pending: &'a [ArchivedScheduledAction],
    #[serde(skip_serializing_if = "<[_]>::is_empty")]
    keys: &'a [std::borrow::Cow<'a, str>],
    #[serde(skip_serializing_if = "Option::is_none")]
    checkpoint: Option<CompactCheckpoint<'a, 'a>>,
    events: CompactEvents<'a, 'a>,
    #[serde(flatten)]
    extra: &'a serde_json::Map<String, serde_json::Value>,
}

#[derive(Deserialize)]
struct ArchiveHeader {
    format: String,
    pack: WorldPackRef,
    world_time: u64,
    #[serde(default)]
    pending: Vec<ArchivedScheduledAction>,
}

struct CompactCheckpoint<'a, 'k> {
    checkpoint: &'a ArchivedCheckpoint,
    keys: &'k Keys<'a>,
}

impl Serialize for CompactCheckpoint<'_, '_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeMap;
        let checkpoint = self.checkpoint;
        let mut map = serializer.serialize_map(Some(4))?;
        map.serialize_entry("events", &checkpoint.events)?;
        map.serialize_entry("last_event", &checkpoint.last_event)?;
        map.serialize_entry("world_time", &checkpoint.world_time)?;
        map.serialize_entry(
            "changes",
            &CompactChanges {
                changes: &checkpoint.changes,
                keys: self.keys,
            },
        )?;
        map.end()
    }
}

/// Where a World stood after the first events of its history, summed up as
/// the changes that take its Pack's starting state there. Replay can start
/// from it instead of from the first event; a history that keeps only what
/// came after it (a World code does) opens only with it.
///
/// It is derived from the recorded events alone, so it never needs the
/// Pack, and it is exact: applying [`ArchivedCheckpoint::changes`] to the
/// starting state gives the same state as applying every event it sums up.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ArchivedCheckpoint {
    /// How many events, from the first, it sums up.
    pub events: usize,
    /// The id of the last of them, or 0 for none.
    pub last_event: u64,
    /// The world time of the last of them.
    pub world_time: u64,
    /// The changes they came to, with every change a later one undid or
    /// replaced left out.
    pub changes: Vec<ArchivedStateChange>,
}

/// How a checkpoint stands to an archive's events.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CheckpointFit {
    /// The archive holds the events it sums up, and more after them.
    Within,
    /// The archive holds only events after it.
    Before,
}

impl ArchivedCheckpoint {
    /// The checkpoint that sums up these events, the first of a history.
    pub fn covering(events: &[ArchivedEvent]) -> Self {
        let mut checkpoint = Self::default();
        checkpoint.advance(events);
        checkpoint
    }

    /// Moves the checkpoint on over the events that came right after it.
    pub fn advance(&mut self, events: &[ArchivedEvent]) {
        let Some(last) = events.last() else {
            return;
        };
        let existing = std::mem::take(&mut self.changes);
        self.changes = settle(
            existing.into_iter().chain(
                events
                    .iter()
                    .flat_map(|event| event.changes.iter().cloned()),
            ),
        );
        self.events += events.len();
        self.last_event = last.id;
        self.world_time = last.world_time;
    }

    /// Whether this checkpoint belongs to the archive's history, and how.
    pub fn fit(&self, archive: &WorldArchive) -> Option<CheckpointFit> {
        if archive.world_time < self.world_time {
            return None;
        }
        if self.events == 0 {
            return Some(CheckpointFit::Within);
        }
        let covered = archive.events.get(self.events - 1);
        if covered
            .is_some_and(|event| event.id == self.last_event && event.world_time == self.world_time)
        {
            return Some(CheckpointFit::Within);
        }
        let first = archive.events.first();
        if first
            .is_none_or(|event| event.id > self.last_event && event.world_time >= self.world_time)
        {
            return Some(CheckpointFit::Before);
        }
        None
    }

    /// The checkpoint for the archive's history up to (not including) the
    /// first event at or after `world_time`, carried on from `self` where
    /// it still fits, and started again where it does not.
    pub fn at(previous: Option<&Self>, archive: &WorldArchive, world_time: u64) -> Self {
        let end = archive
            .events
            .partition_point(|event| event.world_time < world_time);
        match previous {
            Some(previous)
                if previous.fit(archive) == Some(CheckpointFit::Within)
                    && previous.events <= end =>
            {
                let mut next = previous.clone();
                next.advance(&archive.events[previous.events..end]);
                next
            }
            _ => Self::covering(&archive.events[..end]),
        }
    }

    /// The checkpoint a compact archive keeps, if it keeps one. `value` is
    /// the whole object the archive is read from.
    fn from_compact(value: &serde_json::Value) -> Result<Option<Self>, PersistenceError> {
        let Some(checkpoint) = value.get("checkpoint") else {
            return Ok(None);
        };
        let number = |key: &str| {
            checkpoint
                .get(key)
                .and_then(serde_json::Value::as_u64)
                .ok_or_else(|| PersistenceError::Compact(format!("checkpoint without {key}")))
        };
        let keys = compact::keys_from(value.get("keys")).map_err(PersistenceError::Compact)?;
        Ok(Some(Self {
            events: usize::try_from(number("events")?)
                .map_err(|_| PersistenceError::Compact("checkpoint too long".into()))?,
            last_event: number("last_event")?,
            world_time: number("world_time")?,
            changes: compact::changes_from(
                checkpoint
                    .get("changes")
                    .unwrap_or(&serde_json::Value::Null),
                &keys,
            )
            .map_err(PersistenceError::Compact)?,
        }))
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Target {
    Entity(u64),
    Relation(u64),
}

/// The changes that come to the same as `changes` applied in order: a
/// value set on something created along the way is folded into its
/// creation, and a value set again, or on something removed or created
/// anew, is left out. Something both created and removed along the way is
/// left out altogether, with everything folded into it, since a World keeps
/// no trace of what it removed; so is a relation made along the way on
/// something removed along the way, which went with it. Every
/// other creation and removal is kept, so every change kept meets the same
/// World it met in the full run (proven over random lists of changes by
/// `settling_any_changes_comes_to_the_same_world`).
fn settle(changes: impl Iterator<Item = ArchivedStateChange>) -> Vec<ArchivedStateChange> {
    let mut out: Vec<Option<ArchivedStateChange>> = Vec::new();
    // Where the live creation of each thing is, while nothing has removed it.
    let mut created: HashMap<Target, usize> = HashMap::new();
    // Where the latest write of each value of things not created here is.
    let mut written: HashMap<Target, HashMap<String, usize>> = HashMap::new();
    for change in changes {
        let (target, key) = match &change {
            ArchivedStateChange::CreateEntity { entity } => {
                let target = Target::Entity(entity.id);
                forget(&mut out, &mut written, target);
                created.insert(target, out.len());
                out.push(Some(change));
                continue;
            }
            ArchivedStateChange::CreateRelation { relation } => {
                let target = Target::Relation(relation.id);
                forget(&mut out, &mut written, target);
                created.insert(target, out.len());
                out.push(Some(change));
                continue;
            }
            ArchivedStateChange::RemoveEntity { entity } => {
                let target = Target::Entity(*entity);
                forget(&mut out, &mut written, target);
                // Removing a thing removes every relation on it, unrecorded.
                // A relation made along the way on it is made and gone
                // again, so it is not kept: kept, it could name something
                // else made along the way and left out.
                let on_it = created
                    .iter()
                    .filter(|(target, at)| {
                        matches!(target, Target::Relation(_))
                            && matches!(
                                &out[**at],
                                Some(ArchivedStateChange::CreateRelation { relation })
                                    if relation.from == *entity || relation.to == *entity
                            )
                    })
                    .map(|(target, _)| *target)
                    .collect::<Vec<_>>();
                for relation in on_it {
                    forget(&mut out, &mut written, relation);
                    if let Some(at) = created.remove(&relation) {
                        out[at] = None;
                    }
                }
                match created.remove(&target) {
                    // Made and gone again along the way: neither is kept.
                    Some(at) => out[at] = None,
                    None => out.push(Some(change)),
                }
                continue;
            }
            ArchivedStateChange::RemoveRelation { relation } => {
                let target = Target::Relation(*relation);
                forget(&mut out, &mut written, target);
                match created.remove(&target) {
                    // Made and gone again along the way: neither is kept.
                    Some(at) => out[at] = None,
                    None => out.push(Some(change)),
                }
                continue;
            }
            ArchivedStateChange::SetComponent { entity, key, .. }
            | ArchivedStateChange::RemoveComponent { entity, key } => {
                (Target::Entity(*entity), key)
            }
            ArchivedStateChange::SetRelationProperty { relation, key, .. }
            | ArchivedStateChange::RemoveRelationProperty { relation, key } => {
                (Target::Relation(*relation), key)
            }
        };
        if let Some(at) = created.get(&target) {
            if let Some(creation) = out[*at].as_mut() {
                fold_into(creation, change);
                continue;
            }
        }
        let key = key.clone();
        let at = out.len();
        out.push(Some(change));
        if let Some(earlier) = written.entry(target).or_default().insert(key, at) {
            out[earlier] = None;
        }
    }
    out.into_iter().flatten().collect()
}

fn forget(
    out: &mut [Option<ArchivedStateChange>],
    written: &mut HashMap<Target, HashMap<String, usize>>,
    target: Target,
) {
    for at in written
        .remove(&target)
        .into_iter()
        .flat_map(HashMap::into_values)
    {
        out[at] = None;
    }
}

fn fold_into(creation: &mut ArchivedStateChange, change: ArchivedStateChange) {
    let values = match creation {
        ArchivedStateChange::CreateEntity { entity } => &mut entity.components,
        ArchivedStateChange::CreateRelation { relation } => &mut relation.properties,
        _ => unreachable!("only creations are folded into"),
    };
    match change {
        ArchivedStateChange::SetComponent { key, value, .. }
        | ArchivedStateChange::SetRelationProperty { key, value, .. } => {
            values.insert(key, value);
        }
        ArchivedStateChange::RemoveComponent { key, .. }
        | ArchivedStateChange::RemoveRelationProperty { key, .. } => {
            values.remove(&key);
        }
        _ => unreachable!("only values are folded"),
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArchivedEvent {
    pub id: u64,
    pub kind: String,
    pub world_time: u64,
    pub actor: Option<u64>,
    pub targets: Vec<u64>,
    pub caused_by: Vec<u64>,
    pub payload: BTreeMap<String, ArchivedValue>,
    pub changes: Vec<ArchivedStateChange>,
}

impl From<&Event> for ArchivedEvent {
    fn from(event: &Event) -> Self {
        Self {
            id: event.id.0,
            kind: event.kind.to_string(),
            world_time: event.world_time,
            actor: event.actor.map(|id| id.0),
            targets: event.targets.iter().map(|id| id.0).collect(),
            caused_by: event.caused_by.iter().map(|id| id.0).collect(),
            payload: event
                .payload
                .iter()
                .map(|(name, value)| (name.to_string(), value.into()))
                .collect(),
            changes: event
                .changes
                .iter()
                .map(ArchivedStateChange::from)
                .collect(),
        }
    }
}

impl From<&ArchivedEvent> for Event {
    fn from(event: &ArchivedEvent) -> Self {
        Self {
            id: EventId::new(event.id),
            kind: event.kind.as_str().into(),
            world_time: event.world_time,
            actor: event.actor.map(EntityId::new),
            targets: event.targets.iter().copied().map(EntityId::new).collect(),
            caused_by: event.caused_by.iter().copied().map(EventId::new).collect(),
            payload: event
                .payload
                .iter()
                .map(|(name, value)| (name.as_str(), value.into()))
                .collect(),
            changes: event.changes.iter().map(StateChange::from).collect(),
        }
    }
}

impl From<ArchivedEvent> for Event {
    fn from(event: ArchivedEvent) -> Self {
        let mut event = Self {
            id: EventId::new(event.id),
            kind: event.kind.into(),
            world_time: event.world_time,
            actor: event.actor.map(EntityId::new),
            targets: event.targets.into_iter().map(EntityId::new).collect(),
            caused_by: event.caused_by.into_iter().map(EventId::new).collect(),
            payload: event
                .payload
                .into_iter()
                .map(|(name, value)| (name, value.into()))
                .collect(),
            changes: event.changes.into_iter().map(StateChange::from).collect(),
        };
        // Kept for as long as the World is open: only the room it needs,
        // where the file's reader left some to grow in.
        event.targets.shrink_to_fit();
        event.caused_by.shrink_to_fit();
        event.changes.shrink_to_fit();
        event
    }
}

fn values_into(values: BTreeMap<String, ArchivedValue>) -> BTreeMap<String, Value> {
    if values.len() <= SMALL_MAP {
        let mut out = BTreeMap::new();
        for (key, value) in values {
            out.insert(key, Value::from(value));
        }
        return out;
    }
    values
        .into_iter()
        .map(|(key, value)| (key, Value::from(value)))
        .collect()
}

/// As many entries as one node of a B-tree holds.
const SMALL_MAP: usize = 11;

/// A map converted value by value. One that fits in a single node of a
/// B-tree, as nearly every map in a history does, is built by inserting in
/// order, which asks for no memory beyond the node; a larger one all at
/// once, which packs its nodes full.
fn convert_map<A, B>(
    values: &BTreeMap<String, A>,
    convert: impl Fn(&A) -> B,
) -> BTreeMap<String, B> {
    if values.len() <= SMALL_MAP {
        let mut out = BTreeMap::new();
        for (key, value) in values {
            out.insert(key.clone(), convert(value));
        }
        return out;
    }
    values
        .iter()
        .map(|(key, value)| (key.clone(), convert(value)))
        .collect()
}

impl From<ArchivedStateChange> for StateChange {
    fn from(change: ArchivedStateChange) -> Self {
        match change {
            ArchivedStateChange::CreateEntity { entity } => Self::CreateEntity(Entity {
                id: EntityId::new(entity.id),
                kind: entity.kind,
                components: values_into(entity.components),
            }),
            ArchivedStateChange::RemoveEntity { entity } => {
                Self::RemoveEntity(EntityId::new(entity))
            }
            ArchivedStateChange::SetComponent { entity, key, value } => Self::SetComponent {
                entity: EntityId::new(entity),
                key: key.into(),
                value: Value::from(value),
            },
            ArchivedStateChange::RemoveComponent { entity, key } => Self::RemoveComponent {
                entity: EntityId::new(entity),
                key: key.into(),
            },
            ArchivedStateChange::CreateRelation { relation } => Self::CreateRelation(Relation {
                id: RelationId::new(relation.id),
                kind: relation.kind,
                from: EntityId::new(relation.from),
                to: EntityId::new(relation.to),
                properties: values_into(relation.properties),
            }),
            ArchivedStateChange::RemoveRelation { relation } => {
                Self::RemoveRelation(RelationId::new(relation))
            }
            ArchivedStateChange::SetRelationProperty {
                relation,
                key,
                value,
            } => Self::SetRelationProperty {
                relation: RelationId::new(relation),
                key: key.into(),
                value: Value::from(value),
            },
            ArchivedStateChange::RemoveRelationProperty { relation, key } => {
                Self::RemoveRelationProperty {
                    relation: RelationId::new(relation),
                    key: key.into(),
                }
            }
        }
    }
}

impl From<ArchivedValue> for Value {
    fn from(value: ArchivedValue) -> Self {
        match value {
            ArchivedValue::Null => Self::Null,
            ArchivedValue::Bool(value) => Self::Bool(value),
            ArchivedValue::Integer(value) => Self::Integer(value),
            ArchivedValue::Text(value) => Self::Text(value),
            ArchivedValue::Entity(value) => Self::Entity(EntityId::new(value)),
            ArchivedValue::List(values) => Self::List(values.into_iter().map(Self::from).collect()),
            ArchivedValue::Map(values) => Self::Map(values_into(values)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ArchivedStateChange {
    CreateEntity {
        entity: ArchivedEntity,
    },
    RemoveEntity {
        entity: u64,
    },
    SetComponent {
        entity: u64,
        key: String,
        value: ArchivedValue,
    },
    RemoveComponent {
        entity: u64,
        key: String,
    },
    CreateRelation {
        relation: ArchivedRelation,
    },
    RemoveRelation {
        relation: u64,
    },
    SetRelationProperty {
        relation: u64,
        key: String,
        value: ArchivedValue,
    },
    RemoveRelationProperty {
        relation: u64,
        key: String,
    },
}

impl From<&StateChange> for ArchivedStateChange {
    fn from(change: &StateChange) -> Self {
        match change {
            StateChange::CreateEntity(entity) => Self::CreateEntity {
                entity: ArchivedEntity::from(entity),
            },
            StateChange::RemoveEntity(entity) => Self::RemoveEntity { entity: entity.0 },
            StateChange::SetComponent { entity, key, value } => Self::SetComponent {
                entity: entity.0,
                key: key.to_string(),
                value: ArchivedValue::from(value),
            },
            StateChange::RemoveComponent { entity, key } => Self::RemoveComponent {
                entity: entity.0,
                key: key.to_string(),
            },
            StateChange::CreateRelation(relation) => Self::CreateRelation {
                relation: ArchivedRelation::from(relation),
            },
            StateChange::RemoveRelation(relation) => Self::RemoveRelation {
                relation: relation.0,
            },
            StateChange::SetRelationProperty {
                relation,
                key,
                value,
            } => Self::SetRelationProperty {
                relation: relation.0,
                key: key.to_string(),
                value: ArchivedValue::from(value),
            },
            StateChange::RemoveRelationProperty { relation, key } => Self::RemoveRelationProperty {
                relation: relation.0,
                key: key.to_string(),
            },
        }
    }
}

impl From<&ArchivedStateChange> for StateChange {
    fn from(change: &ArchivedStateChange) -> Self {
        match change {
            ArchivedStateChange::CreateEntity { entity } => {
                Self::CreateEntity(Entity::from(entity))
            }
            ArchivedStateChange::RemoveEntity { entity } => {
                Self::RemoveEntity(EntityId::new(*entity))
            }
            ArchivedStateChange::SetComponent { entity, key, value } => Self::SetComponent {
                entity: EntityId::new(*entity),
                key: key.as_str().into(),
                value: Value::from(value),
            },
            ArchivedStateChange::RemoveComponent { entity, key } => Self::RemoveComponent {
                entity: EntityId::new(*entity),
                key: key.as_str().into(),
            },
            ArchivedStateChange::CreateRelation { relation } => {
                Self::CreateRelation(Relation::from(relation))
            }
            ArchivedStateChange::RemoveRelation { relation } => {
                Self::RemoveRelation(RelationId::new(*relation))
            }
            ArchivedStateChange::SetRelationProperty {
                relation,
                key,
                value,
            } => Self::SetRelationProperty {
                relation: RelationId::new(*relation),
                key: key.as_str().into(),
                value: Value::from(value),
            },
            ArchivedStateChange::RemoveRelationProperty { relation, key } => {
                Self::RemoveRelationProperty {
                    relation: RelationId::new(*relation),
                    key: key.as_str().into(),
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArchivedEntity {
    pub id: u64,
    pub kind: String,
    pub components: BTreeMap<String, ArchivedValue>,
}

impl From<&Entity> for ArchivedEntity {
    fn from(entity: &Entity) -> Self {
        Self {
            id: entity.id.0,
            kind: entity.kind.clone(),
            components: convert_map(&entity.components, |value| ArchivedValue::from(value)),
        }
    }
}

impl From<&ArchivedEntity> for Entity {
    fn from(entity: &ArchivedEntity) -> Self {
        Self {
            id: EntityId::new(entity.id),
            kind: entity.kind.clone(),
            components: convert_map(&entity.components, |value| Value::from(value)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArchivedRelation {
    pub id: u64,
    pub kind: String,
    pub from: u64,
    pub to: u64,
    pub properties: BTreeMap<String, ArchivedValue>,
}

impl From<&Relation> for ArchivedRelation {
    fn from(relation: &Relation) -> Self {
        Self {
            id: relation.id.0,
            kind: relation.kind.clone(),
            from: relation.from.0,
            to: relation.to.0,
            properties: convert_map(&relation.properties, |value| ArchivedValue::from(value)),
        }
    }
}

impl From<&ArchivedRelation> for Relation {
    fn from(relation: &ArchivedRelation) -> Self {
        Self {
            id: RelationId::new(relation.id),
            kind: relation.kind.clone(),
            from: EntityId::new(relation.from),
            to: EntityId::new(relation.to),
            properties: convert_map(&relation.properties, |value| Value::from(value)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum ArchivedValue {
    Null,
    Bool(bool),
    Integer(i64),
    Text(String),
    Entity(u64),
    List(Vec<ArchivedValue>),
    Map(BTreeMap<String, ArchivedValue>),
}

impl From<&Value> for ArchivedValue {
    fn from(value: &Value) -> Self {
        match value {
            Value::Null => Self::Null,
            Value::Bool(value) => Self::Bool(*value),
            Value::Integer(value) => Self::Integer(*value),
            Value::Text(value) => Self::Text(value.clone()),
            Value::Entity(value) => Self::Entity(value.0),
            Value::List(values) => Self::List(values.iter().map(Self::from).collect()),
            Value::Map(values) => Self::Map(convert_map(values, |value| Self::from(value))),
        }
    }
}

impl From<&ArchivedValue> for Value {
    fn from(value: &ArchivedValue) -> Self {
        match value {
            ArchivedValue::Null => Self::Null,
            ArchivedValue::Bool(value) => Self::Bool(*value),
            ArchivedValue::Integer(value) => Self::Integer(*value),
            ArchivedValue::Text(value) => Self::Text(value.clone()),
            ArchivedValue::Entity(value) => Self::Entity(EntityId::new(*value)),
            ArchivedValue::List(values) => Self::List(values.iter().map(Self::from).collect()),
            ArchivedValue::Map(values) => Self::Map(convert_map(values, |value| Self::from(value))),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArchivedActionRequest {
    pub actor: Option<u64>,
    pub action: String,
    pub args: BTreeMap<String, ArchivedValue>,
    pub caused_by: Vec<u64>,
}

impl From<&ActionRequest> for ArchivedActionRequest {
    fn from(request: &ActionRequest) -> Self {
        Self {
            actor: request.actor.map(|id| id.0),
            action: request.action.clone(),
            args: convert_map(&request.args, |value| ArchivedValue::from(value)),
            caused_by: request.caused_by.iter().map(|id| id.0).collect(),
        }
    }
}

impl From<&ArchivedActionRequest> for ActionRequest {
    fn from(request: &ArchivedActionRequest) -> Self {
        Self {
            actor: request.actor.map(EntityId::new),
            action: request.action.clone(),
            args: convert_map(&request.args, |value| Value::from(value)),
            caused_by: request
                .caused_by
                .iter()
                .copied()
                .map(EventId::new)
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArchivedScheduledAction {
    pub world_time: u64,
    pub request: ArchivedActionRequest,
}

impl From<&world_core::ScheduledAction> for ArchivedScheduledAction {
    fn from(scheduled: &world_core::ScheduledAction) -> Self {
        Self {
            world_time: scheduled.world_time,
            request: ArchivedActionRequest::from(&scheduled.request),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_core::{Action, ActionError, EventDraft};

    struct AddUnits;

    impl Action for AddUnits {
        fn name(&self) -> &'static str {
            "add_units"
        }

        fn evaluate(
            &self,
            state: &WorldState,
            request: &ActionRequest,
        ) -> Result<EventDraft, ActionError> {
            let amount = match request.args.get("amount") {
                Some(Value::Integer(value)) => *value,
                _ => return Err(ActionError::Invalid("missing amount".into())),
            };
            let entity = request
                .actor
                .ok_or_else(|| ActionError::Invalid("missing actor".into()))?;
            let current = match state
                .entity(entity)
                .and_then(|item| item.component("units"))
            {
                Some(Value::Integer(value)) => *value,
                _ => return Err(ActionError::Invalid("missing units".into())),
            };

            let mut draft = EventDraft::new("units_added");
            draft.actor = Some(entity);
            draft.targets = vec![entity];
            draft.payload.insert("amount".into(), amount.into());
            draft.changes.push(StateChange::SetComponent {
                entity,
                key: "units".into(),
                value: (current + amount).into(),
            });
            Ok(draft)
        }
    }

    fn baseline() -> WorldState {
        let mut state = WorldState::default();
        state
            .seed_entity(Entity::new(EntityId::new(1), "counter").with_component("units", 0_i64))
            .unwrap();
        state
    }

    fn registry() -> ActionRegistry {
        let mut registry = ActionRegistry::new();
        registry.register(AddUnits).unwrap();
        registry
    }

    #[test]
    fn archive_round_trip_restores_history_time_and_pending_actions() {
        let registry = registry();
        let mut world = World::new(baseline());
        let first = world
            .execute(
                &registry,
                &ActionRequest::new("add_units")
                    .actor(EntityId::new(1))
                    .arg("amount", 3_i64),
            )
            .unwrap()
            .id;
        world.advance_to(&registry, 10).unwrap();
        world
            .schedule_at(
                20,
                ActionRequest::new("add_units")
                    .actor(EntityId::new(1))
                    .arg("amount", 7_i64)
                    .caused_by(first),
            )
            .unwrap();

        let pack = WorldPackRef::new("test.counter", "1");
        let archive = WorldArchive::capture(pack.clone(), &world).unwrap();
        let json = archive.to_json_pretty().unwrap();
        let decoded = WorldArchive::from_json(&json).unwrap();
        let mut restored = decoded.restore(&pack, baseline()).unwrap();
        assert_eq!(decoded.into_world(&pack, baseline()).unwrap(), restored);

        assert_eq!(restored.world_time(), 10);
        assert_eq!(restored.events(), world.events());
        assert_eq!(restored.state(), world.state());
        let restored_pending = restored.scheduler().pending().collect::<Vec<_>>();
        assert_eq!(restored_pending.len(), 1);
        assert_eq!(restored_pending[0].world_time, 20);
        assert_eq!(restored_pending[0].request.action, "add_units");
        assert_eq!(restored_pending[0].request.caused_by, vec![first]);

        let generated = restored.advance_to(&registry, 20).unwrap();
        assert_eq!(generated.len(), 1);
        let second = restored.event(generated[0]).unwrap();
        assert_eq!(second.id, EventId::new(2));
        assert_eq!(second.caused_by, vec![first]);
        assert_eq!(
            restored
                .state()
                .entity(EntityId::new(1))
                .unwrap()
                .component("units"),
            Some(&Value::Integer(10))
        );
    }

    #[test]
    fn restore_rejects_a_different_world_pack() {
        let world = World::new(baseline());
        let archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        let error = archive
            .restore(&WorldPackRef::new("other.pack", "1"), baseline())
            .unwrap_err();

        assert!(matches!(error, PersistenceError::PackMismatch { .. }));
    }

    #[test]
    fn archive_version_is_explicit_and_validated() {
        let world = World::new(baseline());
        let mut archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        archive.format_version += 1;

        assert!(matches!(
            archive.to_json_pretty(),
            Err(PersistenceError::UnsupportedVersion(_))
        ));
    }

    /// The 1.0 save contract: an archive of a v0.x preview's version (1 or
    /// 2) or of a newer World Machine's is refused, in either encoding, by
    /// its version alone, and says so in the player's words.
    #[test]
    fn preview_and_newer_archives_are_refused_by_their_version() {
        let world = World::new(baseline());
        let archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        assert_eq!(FormatAge::of(1), FormatAge::Preview);
        assert_eq!(FormatAge::of(2), FormatAge::Preview);
        assert_eq!(
            FormatAge::of(u64::from(WORLD_ARCHIVE_VERSION)),
            FormatAge::Current
        );
        assert_eq!(
            FormatAge::of(u64::from(WORLD_ARCHIVE_COMPACT_VERSION)),
            FormatAge::Current
        );
        assert_eq!(FormatAge::of(5), FormatAge::Newer);
        let tagged = archive.to_json_pretty().unwrap();
        let compact =
            String::from_utf8(archive.to_compact_json(&serde_json::Map::new()).unwrap()).unwrap();
        let tagged_version = format!("\"format_version\": {WORLD_ARCHIVE_VERSION}");
        let compact_version = format!("\"format_version\":{WORLD_ARCHIVE_COMPACT_VERSION}");
        assert!(tagged.contains(&tagged_version), "{tagged}");
        assert!(compact.contains(&compact_version), "{compact}");
        for (json, written) in [(&tagged, &tagged_version), (&compact, &compact_version)] {
            for preview in [1, 2] {
                let old = json.replace(written, &format!("\"format_version\":{preview}"));
                let error = WorldArchive::from_json(&old).unwrap_err();
                assert!(
                    matches!(error, PersistenceError::PreviewVersion(version) if version == preview),
                    "{error:?}"
                );
                assert_eq!(error.to_string(), PREVIEW_SAVE_MESSAGE);
            }
            let newer = json.replace(written, "\"format_version\":5");
            let error = WorldArchive::from_json(&newer).unwrap_err();
            assert!(
                matches!(error, PersistenceError::NewerVersion(5)),
                "{error:?}"
            );
            assert_eq!(error.to_string(), NEWER_SAVE_MESSAGE);
        }
        // Even one whose events a preview wrote in a form 1.0 cannot read:
        // its version is read first.
        let unreadable = r#"{"format":"world-machine","format_version":2,"pack":{"id":"p","version":"0.13.0"},"world_time":0,"events":[["?"]]}"#;
        assert!(matches!(
            WorldArchive::from_json(unreadable),
            Err(PersistenceError::PreviewVersion(2))
        ));
    }

    fn every_kind_of_value() -> Value {
        let mut map = BTreeMap::new();
        map.insert("plain".to_string(), Value::Integer(-4));
        map.insert("#".to_string(), Value::Text("looks like an entity".into()));
        let mut lone_hash = BTreeMap::new();
        lone_hash.insert("#".to_string(), Value::Integer(7));
        let mut lone_braces = BTreeMap::new();
        lone_braces.insert("{}".to_string(), Value::Map(BTreeMap::new()));
        Value::List(vec![
            Value::Null,
            Value::Bool(true),
            Value::Integer(i64::MIN),
            Value::Integer(i64::MAX),
            Value::Text("\"quoted\" and ☃".into()),
            Value::Entity(EntityId::new(u64::MAX)),
            Value::Map(map),
            Value::Map(lone_hash),
            Value::Map(lone_braces),
            Value::Map(BTreeMap::new()),
            Value::List(Vec::new()),
        ])
    }

    fn every_kind_of_change() -> Vec<StateChange> {
        let entity = EntityId::new(5);
        let relation = RelationId::new(9);
        vec![
            StateChange::CreateEntity(
                Entity::new(entity, "thing").with_component("odd", every_kind_of_value()),
            ),
            StateChange::SetComponent {
                entity,
                key: "a".into(),
                value: every_kind_of_value(),
            },
            StateChange::SetComponent {
                entity,
                key: "b".into(),
                value: 2_i64.into(),
            },
            StateChange::RemoveComponent {
                entity,
                key: "a".into(),
            },
            StateChange::RemoveComponent {
                entity,
                key: "b".into(),
            },
            StateChange::SetComponent {
                entity: EntityId::new(1),
                key: "a".into(),
                value: 1_i64.into(),
            },
            StateChange::CreateRelation(
                Relation::new(relation, "knows", EntityId::new(1), entity)
                    .with_property("since", 3_i64),
            ),
            StateChange::SetRelationProperty {
                relation,
                key: "since".into(),
                value: 4_i64.into(),
            },
            StateChange::RemoveRelationProperty {
                relation,
                key: "since".into(),
            },
            StateChange::RemoveRelation(relation),
            StateChange::RemoveEntity(entity),
        ]
    }

    fn event(id: u64, world_time: u64, changes: Vec<StateChange>) -> Event {
        let mut payload = BTreeMap::new();
        payload.insert("said".to_string(), Value::Text("Hello".into()));
        payload.insert("odd".to_string(), every_kind_of_value());
        Event {
            id: EventId::new(id),
            kind: "something".into(),
            world_time,
            actor: id.is_multiple_of(2).then(|| EntityId::new(1)),
            targets: vec![EntityId::new(1)],
            caused_by: (id > 1).then(|| EventId::new(id - 1)).into_iter().collect(),
            payload: payload.into(),
            changes,
        }
    }

    fn compact_round_trip(archive: &WorldArchive) -> WorldArchive {
        let json = archive.to_compact_json(&serde_json::Map::new()).unwrap();
        WorldArchive::from_json(std::str::from_utf8(&json).unwrap()).unwrap()
    }

    #[test]
    fn the_compact_encoding_reads_back_every_value_and_change() {
        let mut archive = WorldArchive::capture(
            WorldPackRef::new("test.counter", "1"),
            &World::new(baseline()),
        )
        .unwrap();
        archive.world_time = 40;
        archive.events = [
            event(1, 3, every_kind_of_change()),
            // The same time, the next id; then ids and times that jump.
            event(2, 3, Vec::new()),
            event(7, 3, every_kind_of_change()),
            event(8, 40, vec![]),
        ]
        .iter()
        .map(ArchivedEvent::from)
        .collect();
        assert_eq!(compact_round_trip(&archive), archive);

        let tagged = serde_json::to_vec(&archive).unwrap();
        let compact = archive.to_compact_json(&serde_json::Map::new()).unwrap();
        assert!(
            compact.len() * 2 < tagged.len(),
            "{} vs {}",
            compact.len(),
            tagged.len()
        );
    }

    #[test]
    fn a_tagged_archive_still_reads() {
        let registry = registry();
        let mut world = World::new(baseline());
        world
            .execute(
                &registry,
                &ActionRequest::new("add_units")
                    .actor(EntityId::new(1))
                    .arg("amount", 3_i64),
            )
            .unwrap();
        let archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        let tagged = archive.to_json_pretty().unwrap();
        assert!(tagged.contains("\"set_component\""));
        assert_eq!(WorldArchive::from_json(&tagged).unwrap(), archive);
        assert_eq!(compact_round_trip(&archive), archive);
    }

    #[test]
    fn a_damaged_compact_archive_is_refused() {
        let archive = WorldArchive::capture(
            WorldPackRef::new("test.counter", "1"),
            &World::new(baseline()),
        )
        .unwrap();
        let json =
            String::from_utf8(archive.to_compact_json(&serde_json::Map::new()).unwrap()).unwrap();
        for bad in [
            json.replace("\"events\":[]", "\"events\":[{\"k\":\"x\"}]"),
            json.replace(
                "\"events\":[]",
                "\"events\":[{\"k\":\"x\",\"t\":1,\"x\":[[\"s\",1,9,1]]}]",
            ),
            json.replace(
                "\"events\":[]",
                "\"events\":[{\"k\":\"x\",\"t\":1,\"x\":[[\"zz\",1]]}]",
            ),
            json.replace(
                "\"events\":[]",
                "\"events\":[{\"k\":\"x\",\"t\":1,\"p\":{\"f\":1.5}}]",
            ),
        ] {
            assert!(WorldArchive::from_json(&bad).is_err(), "{bad}");
        }
    }

    /// A payload nested far deeper than anything a World writes, as a
    /// hostile World file or World code can hold (a megabyte of `[` deflates
    /// to a kilobyte), is refused like any other damaged archive. It used to
    /// recurse once per bracket in the compact reader and overflow the
    /// stack, which takes the whole app down rather than refusing a file.
    #[test]
    fn a_deeply_nested_payload_is_refused_not_a_stack_overflow() {
        let mut archive = WorldArchive::capture(
            WorldPackRef::new("test.counter", "1"),
            &World::new(baseline()),
        )
        .unwrap();
        archive.world_time = 3;
        archive.events = vec![ArchivedEvent::from(&event(1, 3, Vec::new()))];
        let json =
            String::from_utf8(archive.to_compact_json(&serde_json::Map::new()).unwrap()).unwrap();
        assert!(json.contains("\"Hello\""), "{json}");
        let nested = |depth: usize, open: &str, close: &str| {
            json.replace(
                "\"Hello\"",
                &format!("{}1{}", open.repeat(depth), close.repeat(depth)),
            )
        };
        for (open, close) in [("[", "]"), ("{\"a\":", "}")] {
            let bad = nested(200_000, open, close);
            // On a thread with a small stack: Windows gives its main thread
            // a megabyte.
            let refused = std::thread::Builder::new()
                .stack_size(1024 * 1024)
                .spawn(move || WorldArchive::from_json(&bad).is_err())
                .unwrap()
                .join()
                .unwrap();
            assert!(refused, "{open}");
            // Nesting a World could write still reads, the same by both
            // readers.
            let shallow = nested(60, open, close);
            let read = WorldArchive::from_json(&shallow).unwrap();
            let value: serde_json::Value = serde_json::from_str(&shallow).unwrap();
            assert_eq!(read, WorldArchive::from_json_value(&value).unwrap());
        }
    }

    /// A little World that makes, changes and unmakes things and their
    /// relations, to sum up.
    fn busy_history() -> (WorldState, Vec<Event>) {
        let mut events = Vec::new();
        let mut time = 0;
        for round in 0..6_u64 {
            let thing = EntityId::new(10 + round % 3);
            let relation = RelationId::new(20 + round % 2);
            time += 1;
            let mut changes = Vec::new();
            if round >= 3 {
                changes.push(StateChange::RemoveEntity(thing));
            }
            changes.extend([
                StateChange::CreateEntity(
                    Entity::new(thing, "thing").with_component("made", round as i64),
                ),
                StateChange::SetComponent {
                    entity: thing,
                    key: "made".into(),
                    value: (round as i64 * 2).into(),
                },
                StateChange::SetComponent {
                    entity: EntityId::new(1),
                    key: "units".into(),
                    value: (round as i64).into(),
                },
                StateChange::SetComponent {
                    entity: EntityId::new(1),
                    key: format!("seen.{round}").into(),
                    value: true.into(),
                },
            ]);
            if round.is_multiple_of(2) {
                changes.push(StateChange::RemoveComponent {
                    entity: EntityId::new(1),
                    key: format!("seen.{}", round.saturating_sub(2)).into(),
                });
            }
            if round >= 2 {
                changes.push(StateChange::RemoveRelation(relation));
            }
            changes.extend([
                StateChange::CreateRelation(Relation::new(
                    relation,
                    "near",
                    EntityId::new(1),
                    thing,
                )),
                StateChange::SetRelationProperty {
                    relation,
                    key: "how".into(),
                    value: (round as i64).into(),
                },
                StateChange::SetRelationProperty {
                    relation: RelationId::new(30),
                    key: "how".into(),
                    value: (round as i64).into(),
                },
            ]);
            events.push(event(round + 1, time, changes));
        }
        let mut start = baseline();
        start
            .seed_entity(Entity::new(EntityId::new(2), "other"))
            .unwrap();
        start
            .seed_relation(Relation::new(
                RelationId::new(30),
                "knows",
                EntityId::new(1),
                EntityId::new(2),
            ))
            .unwrap();
        (start, events)
    }

    #[test]
    fn a_checkpoint_sums_up_its_events_exactly() {
        let (start, events) = busy_history();
        let full = World::from_history(start.clone(), &events).unwrap();
        let archive = WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &full).unwrap();
        let pack = WorldPackRef::new("test.counter", "1");
        let mut carried: Option<ArchivedCheckpoint> = None;
        for time in 0..=8 {
            let checkpoint = ArchivedCheckpoint::at(carried.as_ref(), &archive, time);
            let covered = archive
                .events
                .partition_point(|event| event.world_time < time);
            assert_eq!(
                checkpoint,
                ArchivedCheckpoint::covering(&archive.events[..covered])
            );
            assert_eq!(checkpoint.events, covered);
            assert!(checkpoint.fit(&archive) == Some(CheckpointFit::Within));

            // Applied to the start, it is where the events took the World.
            let settled = World::resume(
                start.clone(),
                &checkpoint
                    .changes
                    .iter()
                    .map(StateChange::from)
                    .collect::<Vec<_>>(),
                checkpoint.world_time,
                checkpoint.last_event + 1,
                Vec::new(),
                0,
            )
            .unwrap();
            let mut partial = World::from_history(start.clone(), &events[..covered]).unwrap();
            if covered == 0 {
                partial = World::new(start.clone());
            }
            assert_eq!(settled.state(), partial.state(), "at {time}");

            // Restored with it, whole or from it on, it is the full replay.
            let mut whole = archive.clone();
            whole.checkpoint = Some(checkpoint.clone());
            let restored = whole.restore(&pack, start.clone()).unwrap();
            assert_eq!(restored.state(), full.state());
            assert_eq!(restored.events(), full.events());
            // Taken rather than read, the same World.
            assert_eq!(
                whole.clone().into_world(&pack, start.clone()).unwrap(),
                restored
            );
            let mut tail = whole.clone();
            tail.events = archive.events[covered..].to_vec();
            if covered > 0 {
                assert_eq!(checkpoint.fit(&tail), Some(CheckpointFit::Before));
            }
            let restored = tail.restore(&pack, start.clone()).unwrap();
            assert_eq!(restored.state(), full.state());
            assert_eq!(restored.events(), &full.events()[covered..]);
            assert_eq!(
                tail.clone().into_world(&pack, start.clone()).unwrap(),
                restored
            );

            // It reads back as written, in either encoding.
            let json = tail.to_compact_json(&serde_json::Map::new()).unwrap();
            let read = WorldArchive::from_json(std::str::from_utf8(&json).unwrap()).unwrap();
            assert_eq!(read, tail);
            let tagged = tail.to_json_pretty().unwrap();
            assert_eq!(WorldArchive::from_json(&tagged).unwrap(), tail);
            carried = Some(checkpoint);
        }
        // The last one leaves out what later changes replaced.
        let changes = events
            .iter()
            .map(|event| event.changes.len())
            .sum::<usize>();
        assert!(carried.unwrap().changes.len() < changes);
    }

    /// Read from its text and from a parsed JSON value, the same archive,
    /// or refused by both; and read by the reader made for the compact
    /// encoding, when it reads it, the same archive again.
    fn read_both_ways(json: &str) -> Option<WorldArchive> {
        let from_value = serde_json::from_str::<serde_json::Value>(json)
            .map_err(PersistenceError::Json)
            .and_then(|value| WorldArchive::from_json_value(&value));
        // The reader made for the compact encoding reads only what it reads
        // as the JSON value reader does.
        if let Some((fast, _)) = fast::archive(json, Some("document")) {
            match (fast.validate_header(), &from_value) {
                (Ok(()), Ok(value)) => assert_eq!(&fast, value, "{json}"),
                (Err(_), Err(_)) => {}
                (fast, value) => panic!("{json}\nfast: {fast:?}\nfrom a value: {value:?}"),
            }
        }
        let from_text = WorldArchive::from_json_slice(json.as_bytes());
        match (from_text, from_value) {
            (Ok(text), Ok(value)) => {
                assert_eq!(text, value, "{json}");
                Some(text)
            }
            (Err(_), Err(_)) => None,
            (text, value) => panic!("{json}\nread from text: {text:?}\nfrom a value: {value:?}"),
        }
    }

    #[test]
    fn an_archive_reads_the_same_from_its_text_as_from_a_json_value() {
        let (start, events) = busy_history();
        let world = World::from_history(start, &events).unwrap();
        let mut archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        archive.events.extend(
            [
                event(20, 8, every_kind_of_change()),
                event(21, 8, Vec::new()),
            ]
            .iter()
            .map(ArchivedEvent::from),
        );
        archive.pending.push(ArchivedScheduledAction {
            world_time: 9,
            request: ArchivedActionRequest::from(
                &ActionRequest::new("add_units")
                    .actor(EntityId::new(1))
                    .arg("odd", every_kind_of_value()),
            ),
        });
        archive.checkpoint = Some(ArchivedCheckpoint::covering(&archive.events[..4]));
        let mut extra = serde_json::Map::new();
        extra.insert("document".into(), serde_json::json!({"display_title": "A"}));
        let compact = String::from_utf8(archive.to_compact_json(&extra).unwrap()).unwrap();
        assert_eq!(read_both_ways(&compact), Some(archive.clone()));
        // As World Machine writes it, the reader made for it reads it.
        assert_eq!(
            fast::archive(&compact, Some("document")).map(|(archive, _)| archive),
            Some(archive.clone())
        );
        let (read, document) =
            WorldArchive::from_json_slice_with(compact.as_bytes(), "document").unwrap();
        assert_eq!(read, archive);
        assert_eq!(document.unwrap().get(), r#"{"display_title":"A"}"#);

        // Written in another order, with the keys last, it still reads.
        let value: serde_json::Value = serde_json::from_str(&compact).unwrap();
        let mut reordered = String::from("{");
        let object = value.as_object().unwrap();
        let mut names = object.keys().cloned().collect::<Vec<_>>();
        names.sort_by_key(|name| name == "keys");
        for (at, name) in names.iter().enumerate() {
            if at > 0 {
                reordered.push(',');
            }
            reordered.push_str(&format!("{:?}:{}", name, object[name]));
        }
        reordered.push('}');
        assert!(reordered.ends_with("]}") && reordered.contains(",\"keys\":["));
        assert_eq!(read_both_ways(&reordered), Some(archive.clone()));

        // Tagged, pretty or not.
        let tagged = archive.to_json_pretty().unwrap();
        assert_eq!(read_both_ways(&tagged), Some(archive.clone()));
        let tagged = serde_json::to_string(&archive).unwrap();
        assert_eq!(read_both_ways(&tagged), Some(archive.clone()));

        // Damaged, in many ways: both readers refuse the same ones.
        let breakages = [
            ("\"t\":", "\"t\":-"),
            ("\"k\":\"", "\"k\":1,\"q\":\""),
            ("[\"s\",", "[\"s\",-1,"),
            ("[\"e+\",", "[\"e+\",1,"),
            ("[\"r+\",", "[\"r+\",\"x\","),
            ("[\"e-\",", "[\"e-\",1,"),
            ("{\"#\":", "{\"#\":-"),
            ("{\"{}\":", "{\"{}\":1,\"z\":"),
            ("\"format_version\":4", "\"format_version\":3"),
            ("\"format_version\":4", "\"format_version\":4.0"),
            ("\"keys\":[", "\"keys\":[1,"),
            ("\"last_event\":", "\"last_event\":\"x\",\"z\":"),
            ("\"changes\":[", "\"changes\":[[],"),
            ("\"events\":[", "\"events\":[{},"),
            (
                "\"events\":[",
                "\"events\":[{\"k\":\"a\",\"t\":1,\"p\":[]},",
            ),
            ("\"pending\":[", "\"pending\":[1,"),
            ("\"world_time\":", "\"world_time\":-"),
            ("{", "["),
        ];
        for (find, replace) in breakages {
            assert!(compact.contains(find), "{find}");
            for at in compact.match_indices(find).map(|(at, _)| at).take(40) {
                let mut bad = compact.clone();
                bad.replace_range(at..at + find.len(), replace);
                let _ = read_both_ways(&bad);
            }
        }
    }

    /// Damaged at random, byte by byte: whatever reads, reads the same by
    /// every reader, and whatever does not, reads by none.
    #[test]
    fn a_randomly_damaged_archive_reads_the_same_by_every_reader() {
        let (start, events) = busy_history();
        let world = World::from_history(start, &events).unwrap();
        let mut archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        archive
            .events
            .push(ArchivedEvent::from(&event(30, 9, every_kind_of_change())));
        archive.checkpoint = Some(ArchivedCheckpoint::covering(&archive.events[..3]));
        let mut extra = serde_json::Map::new();
        extra.insert("document".into(), serde_json::json!({"a": [1.5, "\\x"]}));
        let compact = archive.to_compact_json(&extra).unwrap();
        let alphabet = b"{}[]\",:#0123456789-.eE ntfrux+\\";
        let mut seed: u64 = 0x5eed;
        let mut next = move |bound: usize| {
            seed = seed
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as usize % bound
        };
        let mut read = 0;
        for _ in 0..3_000 {
            let mut bad = compact.clone();
            for _ in 0..1 + next(3) {
                let at = next(bad.len());
                let byte = alphabet[next(alphabet.len())];
                match next(3) {
                    0 => bad[at] = byte,
                    1 => bad.insert(at, byte),
                    _ => {
                        bad.remove(at);
                    }
                }
            }
            if let Ok(text) = std::str::from_utf8(&bad) {
                read += usize::from(read_both_ways(text).is_some());
            }
        }
        // Some damage still reads (a changed digit is another number).
        assert!(read > 100, "{read}");
    }

    /// A history written event by event, from its start or from what an
    /// archive wrote, writes the archive that writing it whole does.
    #[test]
    fn a_history_written_as_it_grows_writes_the_same_archive() {
        let (start, events) = busy_history();
        let world = World::from_history(start, &events).unwrap();
        let mut archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        archive
            .events
            .push(ArchivedEvent::from(&event(30, 9, every_kind_of_change())));
        archive.world_time = 9;
        let checkpoint = ArchivedCheckpoint::covering(&archive.events[..3]);
        let mut extra = serde_json::Map::new();
        extra.insert("document".into(), serde_json::json!({"display_title": "A"}));
        let head = WorldArchive::head;
        let whole = archive
            .to_compact_json_with(Some(&checkpoint), &extra)
            .unwrap();

        // Written a few events at a time.
        let mut history = CompactHistory::default();
        for events in archive.events.chunks(2) {
            history.push(events);
        }
        assert_eq!(history.len(), archive.events.len());
        let grown = history
            .to_compact_json(head(&archive), Some(&checkpoint), &extra)
            .unwrap();
        let mut expected = archive.clone();
        expected.checkpoint = Some(checkpoint.clone());
        assert_eq!(WorldArchive::from_json_slice(&grown).unwrap(), expected);

        // From what the whole archive wrote, on to events recorded after.
        let (read, document, kept) =
            WorldArchive::from_json_slice_kept(&whole, "document").unwrap();
        assert_eq!(read, expected);
        assert_eq!(document.unwrap().get(), r#"{"display_title":"A"}"#);
        let mut kept = kept.expect("written as World Machine writes");
        assert_eq!(
            kept.to_compact_json(head(&archive), Some(&checkpoint), &extra)
                .unwrap(),
            whole,
            "written as it was read, to the byte"
        );
        let mark = kept.mark();
        let later = ArchivedEvent::from(&event(31, 10, every_kind_of_change()));
        kept.push(std::slice::from_ref(&later));
        let mut longer = expected.clone();
        longer.events.push(later);
        longer.world_time = 10;
        let written = kept
            .to_compact_json(head(&longer), Some(&checkpoint), &extra)
            .unwrap();
        assert_eq!(WorldArchive::from_json_slice(&written).unwrap(), longer);
        kept.rewind(mark);
        assert_eq!(
            kept.to_compact_json(head(&archive), Some(&checkpoint), &extra)
                .unwrap(),
            whole
        );
    }

    #[test]
    fn a_checkpoint_from_another_history_is_not_used() {
        let (start, events) = busy_history();
        let world = World::from_history(start.clone(), &events).unwrap();
        let archive =
            WorldArchive::capture(WorldPackRef::new("test.counter", "1"), &world).unwrap();
        let mut other = ArchivedCheckpoint::covering(&archive.events[..3]);
        other.last_event = 99;
        let mut archive = archive;
        archive.checkpoint = Some(other.clone());
        assert_eq!(other.fit(&archive), None);
        let restored = archive
            .restore(&WorldPackRef::new("test.counter", "1"), start.clone())
            .unwrap();
        assert_eq!(restored.state(), world.state());
    }

    /// A small seeded generator (xorshift), so the property test below
    /// needs no dependency and every failure can be run again by its seed.
    struct Seeded(u64);

    impl Seeded {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }

        fn below(&mut self, n: u64) -> u64 {
            self.next() % n.max(1)
        }

        fn pick<T: Copy>(&mut self, items: &[T]) -> Option<T> {
            (!items.is_empty()).then(|| items[self.below(items.len() as u64) as usize])
        }
    }

    /// A World to start from: four things, two relations between them.
    fn property_start() -> WorldState {
        let mut state = WorldState::default();
        for id in 1..=4 {
            state
                .seed_entity(
                    world_core::Entity::new(EntityId::new(id), "thing")
                        .with_component("a", id as i64),
                )
                .unwrap();
        }
        for (id, from, to) in [(1, 1, 2), (2, 3, 4)] {
            state
                .seed_relation(
                    world_core::Relation::new(
                        RelationId::new(id),
                        "near",
                        EntityId::new(from),
                        EntityId::new(to),
                    )
                    .with_property("p", 1_i64),
                )
                .unwrap();
        }
        state
    }

    /// A random list of changes that all apply, one after another, to
    /// [`property_start`]: things and relations made, changed and removed,
    /// made again under the same id, and removed with relations still on
    /// them.
    fn random_changes(random: &mut Seeded, len: usize) -> Vec<StateChange> {
        use std::collections::{BTreeMap, BTreeSet};
        let mut things = (1..=4).collect::<BTreeSet<u64>>();
        let mut relations = BTreeMap::from([(1_u64, (1_u64, 2_u64)), (2, (3, 4))]);
        let keys = ["a", "b", "c"];
        let mut changes = Vec::new();
        while changes.len() < len {
            let live = things.iter().copied().collect::<Vec<_>>();
            let linked = relations.keys().copied().collect::<Vec<_>>();
            let value = world_core::Value::Integer(random.below(5) as i64);
            let key = keys[random.below(3) as usize].to_string();
            let change = match random.below(8) {
                0 => {
                    let id = 1 + random.below(8);
                    if things.contains(&id) {
                        continue;
                    }
                    let mut entity = world_core::Entity::new(EntityId::new(id), "thing");
                    for _ in 0..random.below(3) {
                        entity =
                            entity.with_component(keys[random.below(3) as usize], value.clone());
                    }
                    things.insert(id);
                    StateChange::CreateEntity(entity)
                }
                1 => {
                    let Some(id) = random.pick(&live) else {
                        continue;
                    };
                    things.remove(&id);
                    relations.retain(|_, (from, to)| *from != id && *to != id);
                    StateChange::RemoveEntity(EntityId::new(id))
                }
                2 => {
                    let Some(id) = random.pick(&live) else {
                        continue;
                    };
                    StateChange::SetComponent {
                        entity: EntityId::new(id),
                        key: key.into(),
                        value,
                    }
                }
                3 => {
                    let Some(id) = random.pick(&live) else {
                        continue;
                    };
                    StateChange::RemoveComponent {
                        entity: EntityId::new(id),
                        key: key.into(),
                    }
                }
                4 => {
                    let id = 1 + random.below(6);
                    let (Some(from), Some(to)) = (random.pick(&live), random.pick(&live)) else {
                        continue;
                    };
                    if relations.contains_key(&id) {
                        continue;
                    }
                    relations.insert(id, (from, to));
                    let mut relation = world_core::Relation::new(
                        RelationId::new(id),
                        "near",
                        EntityId::new(from),
                        EntityId::new(to),
                    );
                    if random.below(2) == 0 {
                        relation = relation.with_property(key, value);
                    }
                    StateChange::CreateRelation(relation)
                }
                5 => {
                    let Some(id) = random.pick(&linked) else {
                        continue;
                    };
                    relations.remove(&id);
                    StateChange::RemoveRelation(RelationId::new(id))
                }
                6 => {
                    let Some(id) = random.pick(&linked) else {
                        continue;
                    };
                    StateChange::SetRelationProperty {
                        relation: RelationId::new(id),
                        key: key.into(),
                        value,
                    }
                }
                _ => {
                    let Some(id) = random.pick(&linked) else {
                        continue;
                    };
                    StateChange::RemoveRelationProperty {
                        relation: RelationId::new(id),
                        key: key.into(),
                    }
                }
            };
            changes.push(change);
        }
        changes
    }

    fn applied(changes: &[StateChange]) -> Result<WorldState, WorldError> {
        World::resume(property_start(), changes, 0, 1, Vec::new(), 0)
            .map(|world| world.state().clone())
    }

    fn settled(changes: &[StateChange]) -> Vec<StateChange> {
        settle(changes.iter().map(ArchivedStateChange::from))
            .iter()
            .map(StateChange::from)
            .collect()
    }

    /// `settle` of any list of changes, applied to the World they started
    /// from, leaves it exactly as the whole list applied in order does; is
    /// never longer; and settles no further when settled again.
    #[test]
    fn settling_any_changes_comes_to_the_same_world() {
        for seed in 1..=3000_u64 {
            let mut random = Seeded(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            let len = random.below(48) as usize;
            let changes = random_changes(&mut random, len);
            let whole = applied(&changes).unwrap_or_else(|error| {
                panic!("seed {seed}: the generator made changes that do not apply: {error}")
            });
            let once = settled(&changes);
            assert!(once.len() <= changes.len(), "seed {seed}");
            let state = applied(&once).unwrap_or_else(|error| {
                panic!(
                    "seed {seed}: settled changes do not apply: {error}\n{changes:#?}\n{once:#?}"
                )
            });
            assert_eq!(state, whole, "seed {seed}\n{changes:#?}\n{once:#?}");
            let twice = settled(&once);
            assert_eq!(applied(&twice).unwrap(), whole, "seed {seed}");
            assert_eq!(twice.len(), once.len(), "seed {seed}");
        }
    }
}
