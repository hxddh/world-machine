#![forbid(unsafe_code)]

use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::error::Error;
use std::fmt;
use std::io::{Read, Write};
use std::sync::OnceLock;
use world_persistence::{
    ArchiveHead, ArchivedCheckpoint, CheckpointFit, CompactHistory, FormatAge, PersistenceError,
    WorldArchive, WorldPackRef, NEWER_SAVE_MESSAGE, PREVIEW_SAVE_MESSAGE,
};

pub const DOCUMENT_METADATA_FIELD: &str = "document";
/// How many of a World's own days make a season, for its checkpoints: a
/// World file carries one at the start of its latest season.
pub const CHECKPOINT_SEASON_UNITS: u64 = 30;
/// For a World that does not say what it counts time in, how much world
/// time a checkpoint's season is.
pub const CHECKPOINT_FALLBACK_SPAN: u64 = 30;
/// The largest World file a reader will unpack, so a hostile file cannot
/// fill memory: far more than years of any World's history.
pub const MAX_DOCUMENT_BYTES: u64 = 512 * 1024 * 1024;
const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];

/// The schema of the World files this World Machine writes: what a file
/// may hold beyond what its Pack version says. Written in every file's
/// summary beside the app that wrote it.
///
/// It goes up whenever a newer app writes something an older one would
/// misread or lose. The 1.0 save contract (docs/SAVES.md): a file of a
/// newer schema than this app's is refused whole, never opened in part;
/// one of an older schema than 1.0's, or with no summary at all, was
/// written by a v0.x preview and is refused too.
///
/// - 2: World Machine 1.0, its own save format (with the sitting ledger
///   the file carries). 0 and 1 were the previews'.
pub const WORLD_FILE_SCHEMA: u32 = 2;

static WRITING_APP: OnceLock<String> = OnceLock::new();

/// Names the app that writes World files from now on (such as
/// `World Machine 0.25.0`), for every file's summary. Set once, as the app
/// starts; later calls are ignored.
pub fn set_writing_app(app: impl Into<String>) {
    let _ = WRITING_APP.set(app.into());
}

/// The app World files are written by: what [`set_writing_app`] named, or
/// this library, for a program that never named itself.
pub fn writing_app() -> &'static str {
    WRITING_APP
        .get()
        .map(String::as_str)
        .unwrap_or(concat!("world-document ", env!("CARGO_PKG_VERSION")))
}

/// Who wrote a World file, and in which schema.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct FileWriter {
    /// [`WORLD_FILE_SCHEMA`] as the writer had it; 0 for a file from
    /// before files said.
    pub schema: u32,
    /// The app that wrote it, if the file says.
    pub app: Option<String>,
}

impl FileWriter {
    /// What this app writes.
    pub fn current() -> Self {
        Self {
            schema: WORLD_FILE_SCHEMA,
            app: Some(writing_app().to_string()),
        }
    }

    /// How the file stands to this World Machine: a preview's, its own, or
    /// a newer one's.
    pub fn age(&self) -> FormatAge {
        match self.schema.cmp(&WORLD_FILE_SCHEMA) {
            std::cmp::Ordering::Less => FormatAge::Preview,
            std::cmp::Ordering::Equal => FormatAge::Current,
            std::cmp::Ordering::Greater => FormatAge::Newer,
        }
    }

    /// Refuses a file this World Machine may not open: one a v0.x preview
    /// or a newer World Machine wrote.
    pub fn check(&self) -> Result<(), DocumentError> {
        match self.age() {
            FormatAge::Current => Ok(()),
            FormatAge::Preview => Err(DocumentError::PreviewFile),
            FormatAge::Newer => Err(DocumentError::NewerFile),
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorldDocumentMetadata {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_summary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage: Option<WorldLineage>,
    /// How the World looks, as its Pack last said, so a list of Worlds can
    /// draw each one in its own colours without opening it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_scenery: Option<DocumentScenery>,
    /// What the World counts its time in, so a list can say "Sol 5".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_calendar: Option<DocumentCalendar>,
    /// The shapes of what the World has built, oldest first, so its cover
    /// can show it filling up.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub display_marks: Vec<String>,
    /// Whether the World moves on by itself between visits.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub display_moves_alone: bool,
    /// Who and what stands in the World, as its Pack last drew it, so its
    /// cover can show its own people and buildings.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub display_cast: Vec<DocumentFigure>,
    /// The Pack's own drawings its cast is drawn with, as the Pack protocol
    /// writes them, so the cover draws each one as the World does.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub display_drawings: Vec<serde_json::Value>,
    /// The host's sitting ledger for this World (v0.30 S4, kept in the
    /// file from 1.0), so a World moved to another machine, or synced,
    /// keeps its sittings. Host metadata: never an Event or State, never
    /// replayed, and the World never reads it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_sittings: Option<DocumentSittings>,
}

/// A World's sittings, as the host's ledger keeps them in its file (see
/// `world_observer::SittingLedger`, which works out each sitting from it).
/// The local day is the only wall-clock reading anywhere in a World file,
/// and it stays here, beside the history, never in it.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DocumentSittings {
    /// How many sittings there have been.
    #[serde(default)]
    pub sittings: u64,
    /// The local day (days since 1970-01-01 on the player's calendar) the
    /// latest sitting began on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub began_on: Option<i64>,
    /// How many World days the latest sitting has passed.
    #[serde(default)]
    pub days_passed: u32,
    /// The morning the window has shown in the latest sitting, by its
    /// moment's stable key: presentation only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub morning_read: Option<String>,
}

/// One person, place or thing on a World's stage, as its cover draws it.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct DocumentFigure {
    /// Stable within the World, such as `entity-11`.
    pub id: String,
    /// `place`, `person` or `thing`.
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shape: Option<String>,
    /// The id of wherever it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    /// Where the Pack put it left to right, in thousandths of the stage.
    #[serde(default)]
    pub x: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clothes: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hair: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skin: Option<u32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bird: bool,
    /// What they carry, such as `fish` or `bread`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carries: Option<String>,
    /// Which of the World's drawings it is drawn with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drawing: Option<String>,
    /// What the app draws it as, from its own library of drawings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub art: Option<String>,
}

impl WorldDocumentMetadata {
    pub fn is_empty(&self) -> bool {
        self.display_title.is_none()
            && self.display_summary.is_none()
            && self.lineage.is_none()
            && self.display_scenery.is_none()
            && self.display_calendar.is_none()
            && self.display_marks.is_empty()
            && !self.display_moves_alone
            && self.display_cast.is_empty()
            && self.display_drawings.is_empty()
            && self.host_sittings.is_none()
    }
}

/// A World's unit of time and how much world time one of them is.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DocumentCalendar {
    pub unit: String,
    pub length: u64,
}

/// A World's colours as `0xRRGGBB`: sky, far ridge, near ridge, sun.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DocumentScenery {
    pub sky_top: u32,
    pub sky_bottom: u32,
    pub far: u32,
    pub near: u32,
    pub sun: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorldLineage {
    pub parent: WorldParent,
    pub branch: WorldBranchCause,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct WorldParent {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
    pub pack: WorldPackRef,
    pub world_time: u64,
    pub event_count: usize,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum WorldBranchCause {
    Strategy {
        choice_id: String,
        choice_title: String,
        horizon: u64,
    },
    Fork {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        label: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorldDocument {
    pub archive: WorldArchive,
    pub metadata: WorldDocumentMetadata,
}

impl WorldDocument {
    pub fn new(archive: WorldArchive) -> Self {
        Self {
            archive,
            metadata: WorldDocumentMetadata::default(),
        }
    }

    /// How much world time a checkpoint's season is for this World.
    pub fn season_span(&self) -> u64 {
        season_span(&self.metadata)
    }

    /// The world time the latest season began at.
    pub fn season_start(&self) -> u64 {
        let span = self.season_span();
        self.archive.world_time / span * span
    }

    /// Brings the archive's checkpoint up to the start of the latest
    /// season, carrying the one it has on rather than summing up the whole
    /// history again. The checkpoint lets opening the World replay only the
    /// season since; it is derived from the archive alone.
    pub fn settle_checkpoint(&mut self) {
        if let Cow::Owned(settled) = self.settled_checkpoint() {
            self.archive.checkpoint = Some(settled);
        }
    }

    /// The checkpoint at the start of the latest season: the one the
    /// document has when it is already there, or else that one carried on
    /// (or, when it does not belong to this history, a new one).
    pub fn settled_checkpoint(&self) -> Cow<'_, ArchivedCheckpoint> {
        let start = self.season_start();
        let end = self
            .archive
            .events
            .partition_point(|event| event.world_time < start);
        match &self.archive.checkpoint {
            Some(checkpoint)
                if checkpoint.events == end
                    && checkpoint.fit(&self.archive) == Some(CheckpointFit::Within) =>
            {
                Cow::Borrowed(checkpoint)
            }
            previous => Cow::Owned(ArchivedCheckpoint::at(
                previous.as_ref(),
                &self.archive,
                start,
            )),
        }
    }

    /// The document as a World file writes it: its archive in the compact
    /// encoding with its metadata and its checkpoint at the start of the
    /// latest season alongside, gzipped.
    ///
    /// The file begins with a summary of the World and the document's own
    /// fields, so a list of Worlds reads them without the history (see
    /// [`Self::summary_from_bytes`]).
    pub fn to_bytes(&self) -> Result<Vec<u8>, DocumentError> {
        // A checkpoint of nothing says nothing, so it is not written.
        let checkpoint = self.settled_checkpoint();
        let checkpoint = Some(checkpoint.as_ref()).filter(|checkpoint| checkpoint.events > 0);
        let json = self
            .archive
            .to_compact_json_with(checkpoint, &serde_json::Map::new())?;
        let summary = FileSummary {
            pack: &self.archive.pack,
            world_time: self.archive.world_time,
            event_count: self.archive.events.len(),
            schema: WORLD_FILE_SCHEMA,
            written_by: Some(writing_app().to_string()),
        };
        gzipped(&file_json(&summary, &self.metadata, &json)?)
    }

    /// [`Self::file_from_history`], with the history's events deflated in
    /// pieces as they were recorded (see [`DeflatedHistory`]), so only what
    /// the World recorded since the last save is deflated now. The file is
    /// one gzip stream, as any World file: it reads as the same document.
    pub fn file_from_deflated_history(
        metadata: &WorldDocumentMetadata,
        head: ArchiveHead<'_>,
        history: &CompactHistory,
        deflated: &mut DeflatedHistory,
        checkpoint: Option<&ArchivedCheckpoint>,
    ) -> Result<Vec<u8>, DocumentError> {
        let checkpoint = checkpoint.filter(|checkpoint| checkpoint.events > 0);
        let (archive_before, after) =
            history.around_events(head, checkpoint, &serde_json::Map::new())?;
        let summary = FileSummary {
            pack: head.pack,
            world_time: head.world_time,
            event_count: history.len(),
            schema: WORLD_FILE_SCHEMA,
            written_by: Some(writing_app().to_string()),
        };
        let before = file_json(&summary, metadata, &archive_before)?;
        let (from, text) = history.written_text();
        deflated.cover(text, from)?;

        let mut file = Vec::with_capacity(deflated.deflated_len() + before.len() / 4 + 64);
        file.extend_from_slice(&GZIP_HEADER);
        let mut crc = flate2::Crc::new();
        // Deflated in parts, each on its own, as the history's pieces are:
        // what changes with every save (the summary, the description but
        // its drawings, the World's clock and schedule), and the larger
        // parts that seldom do, which are deflated again only when they
        // did. Wherever the parts are cut, they join to the same text.
        let archive_at = before.len() + 1 - archive_before.len();
        let drawings = find(&before[..archive_at], b",\"display_drawings\":")
            .unwrap_or(archive_at - 1)
            .min(archive_at - 1);
        let checkpoint = find(&before[archive_at..], b",\"checkpoint\":")
            .map_or(before.len(), |at| archive_at + at);
        for (part, kept) in [
            (&before[..drawings], None),
            (&before[drawings..archive_at - 1], Some(0)),
            (&before[archive_at - 1..checkpoint], None),
            (&before[checkpoint..], Some(1)),
        ] {
            if part.is_empty() {
                continue;
            }
            match kept {
                Some(slot) => {
                    let head = &mut deflated.head[slot];
                    if head.as_ref().is_none_or(|head| head.text != part) {
                        let mut part_crc = flate2::Crc::new();
                        part_crc.update(part);
                        *head = Some(HeadPiece {
                            text: part.to_vec(),
                            deflated: deflate(part, flate2::FlushCompress::Full)?,
                            crc: part_crc,
                        });
                    }
                    let head = head.as_ref().expect("just kept");
                    file.extend_from_slice(&head.deflated);
                    crc.combine(&head.crc);
                }
                None => {
                    file.extend_from_slice(&deflate(part, flate2::FlushCompress::Full)?);
                    crc.update(part);
                }
            }
        }
        for piece in &deflated.pieces {
            file.extend_from_slice(&piece.deflated);
            crc.combine(&piece.crc);
        }
        file.extend_from_slice(&deflate(&after, flate2::FlushCompress::Finish)?);
        crc.update(&after);
        file.extend_from_slice(&crc.sum().to_le_bytes());
        file.extend_from_slice(&crc.amount().to_le_bytes());
        Ok(file)
    }

    /// A World file written from a history kept written as the World grew
    /// (see [`CompactHistory`]): what [`Self::to_bytes`] writes for a
    /// document with this metadata, whose archive has `head`, these events
    /// and `checkpoint`, already settled. Only the names the changes set may
    /// be listed in another order; it reads back as the same document.
    pub fn file_from_history(
        metadata: &WorldDocumentMetadata,
        head: ArchiveHead<'_>,
        history: &CompactHistory,
        checkpoint: Option<&ArchivedCheckpoint>,
    ) -> Result<Vec<u8>, DocumentError> {
        let checkpoint = checkpoint.filter(|checkpoint| checkpoint.events > 0);
        let json = history.to_compact_json(head, checkpoint, &serde_json::Map::new())?;
        let summary = FileSummary {
            pack: head.pack,
            world_time: head.world_time,
            event_count: history.len(),
            schema: WORLD_FILE_SCHEMA,
            written_by: Some(writing_app().to_string()),
        };
        gzipped(&file_json(&summary, metadata, &json)?)
    }

    /// The document as one line of compact JSON, with the checkpoint its
    /// archive has as it stands.
    pub fn to_compact_json(&self) -> Result<Vec<u8>, DocumentError> {
        self.compact_json_with(self.archive.checkpoint.as_ref())
    }

    fn compact_json_with(
        &self,
        checkpoint: Option<&ArchivedCheckpoint>,
    ) -> Result<Vec<u8>, DocumentError> {
        let mut extra = serde_json::Map::new();
        if !self.metadata.is_empty() {
            extra.insert(
                DOCUMENT_METADATA_FIELD.into(),
                serde_json::to_value(&self.metadata)?,
            );
        }
        Ok(self.archive.to_compact_json_with(checkpoint, &extra)?)
    }

    /// The document's compact JSON as a World file keeps it deflated, when
    /// `file` is one gzipped with a plain header, as World Machine writes
    /// them: the Pack protocol carries an archive deflated too, so a World
    /// opened from its file can be handed to a Pack as the file keeps it,
    /// rather than written and deflated again. The Pack reads the document's
    /// own fields alongside and passes over them.
    ///
    /// Only for a file [`Self::from_bytes`] has read, which checked what the
    /// deflated JSON unpacks to.
    pub fn deflated_json(file: &[u8]) -> Option<&[u8]> {
        const HEADER: usize = 10;
        const TRAILER: usize = 8;
        const DEFLATE: u8 = 8;
        let plain = file.len() > HEADER + TRAILER
            && file.starts_with(&GZIP_MAGIC)
            && file[2] == DEFLATE
            && file[3] == 0;
        plain.then(|| &file[HEADER..file.len() - TRAILER])
    }

    /// Reads a World file, under the 1.0 save contract: a file a v0.x
    /// preview or a newer World Machine wrote is refused whole
    /// ([`DocumentError::PreviewFile`], [`DocumentError::NewerFile`]), and
    /// nothing of it is read past its summary.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, DocumentError> {
        let json = unpacked(bytes)?;
        check_file(&json)?;
        Self::from_json_bytes(&json)
    }

    /// [`Self::from_bytes`], with the history as the file writes it, to
    /// write on from as the World records more (see
    /// [`Self::file_from_history`]); `None` for a file not written so.
    pub fn from_bytes_kept(bytes: &[u8]) -> Result<(Self, Option<CompactHistory>), DocumentError> {
        let json = unpacked(bytes)?;
        check_file(&json)?;
        let (archive, metadata, history) =
            WorldArchive::from_json_slice_kept(&json, DOCUMENT_METADATA_FIELD)?;
        Ok((
            Self {
                archive,
                metadata: metadata_from(metadata.as_deref())?,
            },
            history,
        ))
    }

    /// What a list of Worlds shows of the World in a file, read from the
    /// summary at its start without unpacking its history. Every World
    /// file 1.0 writes begins with one; `None` for a file without, which
    /// is no 1.0 World file (a v0.x preview's, or none at all). The
    /// summary is handed back whoever wrote the file: [`FileWriter::check`]
    /// says whether it may be opened.
    pub fn summary_from_bytes(bytes: &[u8]) -> Result<Option<DocumentSummary>, DocumentError> {
        if !bytes.starts_with(&GZIP_MAGIC) {
            // A preview's file was JSON before it was gzipped; anything
            // else (an empty or zeroed file, as a crash or a sync can
            // leave) is a damaged World file, which its backup can stand
            // in for, not a preview's.
            return if looks_like_json(bytes) {
                Ok(None)
            } else {
                Err(DocumentError::InvalidRoot)
            };
        }
        let mut decoder = GzDecoder::new(bytes).take(MAX_DOCUMENT_BYTES);
        let mut json = Vec::new();
        let mut chunk = vec![0; 64 * 1024];
        loop {
            let read = decoder.read(&mut chunk).map_err(DocumentError::Io)?;
            json.extend_from_slice(&chunk[..read]);
            match summary_prefix(&json) {
                Prefix::Whole(summary) => return (*summary).map(Some),
                Prefix::None => return Ok(None),
                Prefix::More if read == 0 => return Ok(None),
                Prefix::More => {}
            }
        }
    }

    /// Who wrote a World file, read from the summary at its start without
    /// unpacking its history. A file with no summary, or none that says,
    /// was written by a v0.x preview: schema 0.
    pub fn writer_from_bytes(bytes: &[u8]) -> Result<FileWriter, DocumentError> {
        Ok(Self::summary_from_bytes(bytes)?
            .map(|summary| summary.writer)
            .unwrap_or_default())
    }

    fn from_json_bytes(json: &[u8]) -> Result<Self, DocumentError> {
        // Read straight into the archive, without a tree of JSON values in
        // between. The persistence layer ignores document-only fields, so
        // Packs and Host code continue to consume a pure archive; the
        // document's own is handed back as it was written.
        let (archive, metadata) =
            WorldArchive::from_json_slice_with(json, DOCUMENT_METADATA_FIELD)?;
        Ok(Self {
            archive,
            metadata: metadata_from(metadata.as_deref())?,
        })
    }

    pub fn with_display_title(mut self, title: impl Into<String>) -> Self {
        self.metadata.display_title = Some(title.into());
        self
    }

    pub fn with_display_summary(mut self, summary: impl Into<String>) -> Self {
        self.metadata.display_summary = Some(summary.into());
        self
    }

    pub fn with_lineage(mut self, lineage: WorldLineage) -> Self {
        self.metadata.lineage = Some(lineage);
        self
    }

    /// Reads a document written as JSON with no file summary, such as a
    /// World code's ([`Self::to_compact_json`]). Its archive is held to the
    /// 1.0 contract by its own version.
    pub fn from_json(json: &str) -> Result<Self, DocumentError> {
        Self::from_json_bytes(json.as_bytes())
    }
}

/// Refuses a World file's JSON that 1.0 may not open: one with no summary
/// (a v0.x preview's), or whose summary says a preview or a newer World
/// Machine wrote it.
fn check_file(json: &[u8]) -> Result<(), DocumentError> {
    match summary_prefix(json) {
        Prefix::Whole(summary) => (*summary)?.writer.check(),
        Prefix::None if looks_like_json(json) => Err(DocumentError::PreviewFile),
        // Not JSON at all: a damaged file, not a preview's.
        Prefix::None => Err(DocumentError::InvalidRoot),
        // A summary that never ends: not a whole World file.
        Prefix::More => Err(DocumentError::InvalidRoot),
    }
}

/// What a damaged World file is said to be, wherever it is listed.
pub const DAMAGED_FILE_MESSAGE: &str = "This World's file is damaged or incomplete.";

/// Whether `bytes` begin as a JSON object does, as every World file any
/// version wrote does once unpacked.
fn looks_like_json(bytes: &[u8]) -> bool {
    bytes
        .iter()
        .find(|byte| !byte.is_ascii_whitespace())
        .is_some_and(|byte| *byte == b'{')
}

/// A gzip header with nothing optional in it, as flate2 writes one.
const GZIP_HEADER: [u8; 10] = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 0xff];

/// `data` deflated on its own, at the level World files use: `Full` leaves
/// the stream open at a byte boundary for more to follow, `Finish` ends it.
/// Where `needle` first is in `haystack`.
fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

fn deflate(data: &[u8], flush: flate2::FlushCompress) -> Result<Vec<u8>, DocumentError> {
    let mut compress = flate2::Compress::new(Compression::new(2), false);
    let mut out = Vec::with_capacity(data.len() / 3 + 64);
    loop {
        let consumed = compress.total_in() as usize;
        let status = compress
            .compress_vec(&data[consumed..], &mut out, flush)
            .map_err(|error| DocumentError::Io(std::io::Error::other(error)))?;
        let done = compress.total_in() as usize == data.len();
        match status {
            flate2::Status::StreamEnd => return Ok(out),
            _ if done && out.len() < out.capacity() && flush != flate2::FlushCompress::Finish => {
                return Ok(out)
            }
            _ => out.reserve(out.capacity().max(4096)),
        }
    }
}

/// A World's history, as its file writes it, deflated in pieces as it was
/// recorded: each piece on its own, so a save deflates only what came
/// since the last, and the pieces, joined, are part of one deflate stream.
/// Pieces of what one save added are joined into one, now and then, so they
/// pack about as well as the history deflated whole.
#[derive(Debug, Default)]
pub struct DeflatedHistory {
    pieces: Vec<Piece>,
    /// How many of the pieces, the first ones, are never joined with
    /// others again: large enough to pack as well as they ever would.
    settled: usize,
    /// How much of the history's text the pieces hold.
    covered: usize,
    /// The larger parts of the file before its events, as last written
    /// and deflated (the description's drawings; the checkpoint), so a
    /// save that writes one the same does not deflate it again. They
    /// change seldom: when the cast is drawn anew, once a season.
    head: [Option<HeadPiece>; 2],
}

#[derive(Debug)]
struct HeadPiece {
    text: Vec<u8>,
    deflated: Vec<u8>,
    crc: flate2::Crc,
}

#[derive(Debug)]
struct Piece {
    /// Where in the history's text it starts.
    start: usize,
    len: usize,
    deflated: Vec<u8>,
    crc: flate2::Crc,
}

/// How many small pieces are kept before they are joined.
const SMALL_PIECES: usize = 24;

/// How much text a joined piece holds before it is left as it is: many
/// times what deflate looks back on (32 KiB), so joining it with more would
/// save next to nothing.
const SETTLED_TEXT: usize = 256 * 1024;

impl DeflatedHistory {
    /// The history's text, `text`, deflated whole.
    pub fn of(text: &[u8]) -> Result<Self, DocumentError> {
        let mut deflated = Self::default();
        deflated.push(text, 0)?;
        deflated.settled = deflated.pieces.len();
        Ok(deflated)
    }

    /// Adds a piece of the history's text that begins at the byte `start`.
    fn push(&mut self, data: &[u8], start: usize) -> Result<(), DocumentError> {
        if data.is_empty() {
            return Ok(());
        }
        // Events are joined by commas; a piece after another starts with
        // the comma that joins it.
        let mut crc = flate2::Crc::new();
        crc.update(data);
        self.pieces.push(Piece {
            start,
            len: data.len(),
            deflated: deflate(data, flate2::FlushCompress::Full)?,
            crc,
        });
        self.covered = start + data.len();
        Ok(())
    }

    /// Deflates the text the history wrote since the pieces were made:
    /// `text` is the history's from the byte `from` on, which must be no
    /// later than [`Self::settled_text`].
    fn cover(&mut self, text: &[u8], from: usize) -> Result<(), DocumentError> {
        // The history may have gone back past what was deflated.
        self.go_back_to(from + text.len());
        self.push(&text[self.covered - from..], self.covered)?;
        // Many small pieces pack worse than one: join all not settled.
        if self.pieces.len() > self.settled + SMALL_PIECES {
            let start = self.settled_text();
            self.go_back_to(start);
            self.push(&text[start - from..], start)?;
            if text.len() - (start - from) >= SETTLED_TEXT {
                self.settled = self.pieces.len();
            }
        }
        Ok(())
    }

    /// How much of the history's text is deflated for good: it is not
    /// asked for again, so the history may let go of it.
    pub fn settled_text(&self) -> usize {
        self.pieces[..self.settled]
            .last()
            .map_or(0, |piece| piece.start + piece.len)
    }

    /// Forgets what was deflated past `len` bytes of the text, as when the
    /// history goes back to what it held then.
    pub fn go_back_to(&mut self, len: usize) {
        while self
            .pieces
            .last()
            .is_some_and(|piece| piece.start + piece.len > len)
        {
            self.pieces.pop();
        }
        self.covered = self
            .pieces
            .last()
            .map_or(0, |piece| piece.start + piece.len);
        self.settled = self.settled.min(self.pieces.len());
    }

    /// How many bytes the pieces take.
    pub fn deflated_len(&self) -> usize {
        self.pieces.iter().map(|piece| piece.deflated.len()).sum()
    }
}

/// How much world time a checkpoint's season is for a World with this
/// metadata.
pub fn season_span(metadata: &WorldDocumentMetadata) -> u64 {
    metadata
        .display_calendar
        .as_ref()
        .map(|calendar| calendar.length.max(1) * CHECKPOINT_SEASON_UNITS)
        .unwrap_or(CHECKPOINT_FALLBACK_SPAN)
}

/// The field a World file begins with, summing up its World for a list of
/// Worlds, beside the document's own fields.
pub const DOCUMENT_SUMMARY_FIELD: &str = "summary";

/// What a list of Worlds shows of the World in a file, without its history.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentSummary {
    pub pack: WorldPackRef,
    pub world_time: u64,
    pub event_count: usize,
    pub metadata: WorldDocumentMetadata,
    /// Who wrote the file, and in which schema.
    pub writer: FileWriter,
}

#[derive(Serialize, Deserialize)]
struct FileSummary<P> {
    pack: P,
    world_time: u64,
    event_count: usize,
    /// [`WORLD_FILE_SCHEMA`] as the writer had it; absent (0) before v0.25.
    #[serde(default, skip_serializing_if = "is_zero")]
    schema: u32,
    /// The app that wrote the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    written_by: Option<String>,
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

/// A World file's JSON: its summary and the document's own fields first,
/// then its archive (written with no fields of its own beside it).
fn file_json(
    summary: &FileSummary<&WorldPackRef>,
    metadata: &WorldDocumentMetadata,
    archive: &[u8],
) -> Result<Vec<u8>, DocumentError> {
    let mut json = Vec::with_capacity(archive.len() + 64 * 1024);
    json.extend_from_slice(b"{\"");
    json.extend_from_slice(DOCUMENT_SUMMARY_FIELD.as_bytes());
    json.extend_from_slice(b"\":");
    serde_json::to_writer(&mut json, summary)?;
    if !metadata.is_empty() {
        json.extend_from_slice(b",\"");
        json.extend_from_slice(DOCUMENT_METADATA_FIELD.as_bytes());
        json.extend_from_slice(b"\":");
        serde_json::to_writer(&mut json, metadata)?;
    }
    json.push(b',');
    json.extend_from_slice(&archive[1..]);
    Ok(json)
}

fn gzipped(json: &[u8]) -> Result<Vec<u8>, DocumentError> {
    // A low level: it finds most of what a history repeats, and a World is
    // saved after every change.
    let mut encoder = GzEncoder::new(Vec::with_capacity(json.len() / 8), Compression::new(2));
    encoder.write_all(json).map_err(DocumentError::Io)?;
    encoder.finish().map_err(DocumentError::Io)
}

/// A World file's JSON, gzipped or not.
fn unpacked(bytes: &[u8]) -> Result<Cow<'_, [u8]>, DocumentError> {
    if !bytes.starts_with(&GZIP_MAGIC) {
        return Ok(Cow::Borrowed(bytes));
    }
    // A gzip file ends with how long it unpacks to (modulo 4 GiB), so the
    // JSON is unpacked without being copied as it grows; a file that claims
    // far more than JSON packs to is not believed.
    let unpacked = bytes
        .last_chunk::<4>()
        .map_or(0, |size| u64::from(u32::from_le_bytes(*size)))
        .min(bytes.len() as u64 * 32)
        .min(MAX_DOCUMENT_BYTES + 1);
    let mut json = Vec::with_capacity(usize::try_from(unpacked).unwrap_or(0));
    GzDecoder::new(bytes)
        .take(MAX_DOCUMENT_BYTES + 1)
        .read_to_end(&mut json)
        .map_err(DocumentError::Io)?;
    if json.len() as u64 > MAX_DOCUMENT_BYTES {
        return Err(DocumentError::TooLarge);
    }
    Ok(Cow::Owned(json))
}

fn metadata_from(
    metadata: Option<&serde_json::value::RawValue>,
) -> Result<WorldDocumentMetadata, DocumentError> {
    Ok(match metadata {
        // Read as a JSON value when it does not read straight, as it always
        // was (a field given twice reads as the last).
        Some(metadata) => serde_json::from_str(metadata.get()).or_else(|_| {
            serde_json::from_str::<serde_json::Value>(metadata.get())
                .and_then(WorldDocumentMetadata::deserialize)
        })?,
        None => WorldDocumentMetadata::default(),
    })
}

enum Prefix {
    /// The summary and the document's fields, read (or refused).
    Whole(Box<Result<DocumentSummary, DocumentError>>),
    /// Not a file that begins with a summary.
    None,
    /// Not all unpacked yet.
    More,
}

/// The summary a World file's JSON begins with, and the document's fields
/// right after it, from as much of the JSON as is unpacked.
fn summary_prefix(json: &[u8]) -> Prefix {
    let lead = format!("{{\"{DOCUMENT_SUMMARY_FIELD}\":");
    if json.len() < lead.len() {
        return Prefix::More;
    }
    if !json.starts_with(lead.as_bytes()) {
        return Prefix::None;
    }
    let summary_start = lead.len();
    let Some(summary_end) = value_end(json, summary_start) else {
        return Prefix::More;
    };
    let lead = format!(",\"{DOCUMENT_METADATA_FIELD}\":");
    let rest = &json[summary_end..];
    let metadata = if rest.len() < lead.len() {
        return Prefix::More;
    } else if rest.starts_with(lead.as_bytes()) {
        let start = summary_end + lead.len();
        let Some(end) = value_end(json, start) else {
            return Prefix::More;
        };
        Some(&json[start..end])
    } else {
        None
    };
    let read = || -> Result<DocumentSummary, DocumentError> {
        let summary: FileSummary<WorldPackRef> =
            serde_json::from_slice(&json[summary_start..summary_end])?;
        let metadata = match metadata {
            Some(metadata) => {
                let raw: &serde_json::value::RawValue = serde_json::from_slice(metadata)?;
                metadata_from(Some(raw))?
            }
            None => WorldDocumentMetadata::default(),
        };
        Ok(DocumentSummary {
            pack: summary.pack,
            world_time: summary.world_time,
            event_count: summary.event_count,
            metadata,
            writer: FileWriter {
                schema: summary.schema,
                app: summary.written_by,
            },
        })
    };
    Prefix::Whole(Box::new(read()))
}

/// Where the JSON object or array starting at `start` ends, found by its
/// brackets and strings alone, if it ends within `json`.
fn value_end(json: &[u8], start: usize) -> Option<usize> {
    let mut depth = 0_usize;
    let mut at = start;
    while at < json.len() {
        match json[at] {
            b'"' => {
                at += 1;
                while *json.get(at)? != b'"' {
                    at += if json[at] == b'\\' { 2 } else { 1 };
                }
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(at + 1);
                }
            }
            _ => {}
        }
        at += 1;
    }
    None
}

#[derive(Debug)]
pub enum DocumentError {
    Persistence(PersistenceError),
    Json(serde_json::Error),
    InvalidRoot,
    Io(std::io::Error),
    TooLarge,
    /// A World file a v0.x preview wrote: 1.0 starts its own save format.
    PreviewFile,
    /// A World file a newer World Machine wrote.
    NewerFile,
}

impl DocumentError {
    /// Whether the 1.0 save contract refused it, and why: a preview's save
    /// or a newer World Machine's, however it was found out (the file's
    /// summary, or its archive's version). `Current` for any other error.
    pub fn age(&self) -> FormatAge {
        match self {
            Self::PreviewFile | Self::Persistence(PersistenceError::PreviewVersion(_)) => {
                FormatAge::Preview
            }
            Self::NewerFile | Self::Persistence(PersistenceError::NewerVersion(_)) => {
                FormatAge::Newer
            }
            _ => FormatAge::Current,
        }
    }
}

impl fmt::Display for DocumentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Persistence(error) => error.fmt(f),
            Self::Json(error) => write!(f, "invalid World document JSON: {error}"),
            Self::InvalidRoot => f.write_str(DAMAGED_FILE_MESSAGE),
            Self::Io(error) => write!(f, "unreadable World document: {error}"),
            Self::TooLarge => write!(f, "World document is too large to open"),
            Self::PreviewFile => f.write_str(PREVIEW_SAVE_MESSAGE),
            Self::NewerFile => f.write_str(NEWER_SAVE_MESSAGE),
        }
    }
}

impl Error for DocumentError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Persistence(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::Io(error) => Some(error),
            Self::InvalidRoot | Self::TooLarge | Self::PreviewFile | Self::NewerFile => None,
        }
    }
}

impl From<PersistenceError> for DocumentError {
    fn from(error: PersistenceError) -> Self {
        Self::Persistence(error)
    }
}

impl From<serde_json::Error> for DocumentError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_persistence::{WORLD_ARCHIVE_FORMAT, WORLD_ARCHIVE_VERSION};

    fn archive(world_time: u64) -> WorldArchive {
        WorldArchive {
            format: WORLD_ARCHIVE_FORMAT.into(),
            format_version: WORLD_ARCHIVE_VERSION,
            pack: WorldPackRef::new("world-machine.document-mock", "1"),
            world_time,
            events: Vec::new(),
            pending: Vec::new(),
            checkpoint: None,
        }
    }

    fn lineage() -> WorldLineage {
        WorldLineage {
            parent: WorldParent {
                document: Some("source-world".into()),
                pack: WorldPackRef::new("world-machine.document-mock", "1"),
                world_time: 12,
                event_count: 4,
            },
            branch: WorldBranchCause::Strategy {
                choice_id: "mock.choose-a".into(),
                choice_title: "Choose A".into(),
                horizon: 20,
            },
        }
    }

    /// The document as compact JSON, as a World code carries it.
    fn json_of(document: &WorldDocument) -> String {
        String::from_utf8(document.to_compact_json().unwrap()).unwrap()
    }

    #[test]
    fn reads_a_bare_archive_without_metadata() {
        let bare = archive(12).to_json_pretty().unwrap();

        let document = WorldDocument::from_json(&bare).unwrap();

        assert_eq!(document.archive.world_time, 12);
        assert_eq!(document.metadata, WorldDocumentMetadata::default());
    }

    #[test]
    fn display_title_round_trips_as_document_only_metadata() {
        let document = WorldDocument::new(archive(8)).with_display_title("A Small Mars");

        let json = json_of(&document);
        let decoded = WorldDocument::from_json(&json).unwrap();
        let pure_archive = WorldArchive::from_json(&json).unwrap();

        assert_eq!(
            decoded.metadata.display_title.as_deref(),
            Some("A Small Mars")
        );
        assert_eq!(pure_archive.world_time, 8);
        assert!(json.contains("\"display_title\""));
    }

    #[test]
    fn display_summary_round_trips_as_document_only_metadata() {
        let document = WorldDocument::new(archive(8))
            .with_display_title("A Small Mars")
            .with_display_summary("Ridge Network · care-led");

        let json = json_of(&document);
        let decoded = WorldDocument::from_json(&json).unwrap();
        let pure_archive = WorldArchive::from_json(&json).unwrap();

        assert_eq!(
            decoded.metadata.display_summary.as_deref(),
            Some("Ridge Network · care-led")
        );
        assert_eq!(pure_archive.world_time, 8);
        assert!(json.contains("\"display_summary\""));
    }

    #[test]
    fn lineage_round_trips_inside_the_same_world_file() {
        let document = WorldDocument::new(archive(32)).with_lineage(lineage());

        let json = json_of(&document);
        let decoded = WorldDocument::from_json(&json).unwrap();

        assert_eq!(decoded, document);
        assert!(json.contains("\"document\""));
        assert!(json.contains("\"strategy\""));
    }

    #[test]
    fn pure_archive_reader_ignores_document_metadata() {
        let document = WorldDocument::new(archive(32)).with_lineage(lineage());
        let json = json_of(&document);

        let archive = WorldArchive::from_json(&json).unwrap();

        assert_eq!(archive.world_time, 32);
        assert_eq!(archive.pack.id, "world-machine.document-mock");
    }

    #[test]
    fn empty_metadata_is_not_written() {
        let json = json_of(&WorldDocument::new(archive(5)));
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();

        assert!(value.get(DOCUMENT_METADATA_FIELD).is_none());
    }

    fn lived_archive() -> WorldArchive {
        use world_persistence::{ArchivedEvent, ArchivedStateChange, ArchivedValue};
        let mut archive = archive(99);
        archive.events = (1..=12)
            .map(|id| ArchivedEvent {
                id,
                kind: "lived".into(),
                world_time: id * 8,
                actor: Some(1),
                targets: Vec::new(),
                caused_by: Vec::new(),
                payload: Default::default(),
                changes: vec![ArchivedStateChange::SetComponent {
                    entity: 1,
                    key: "day".into(),
                    value: ArchivedValue::Integer(id as i64),
                }],
            })
            .collect();
        archive
    }

    #[test]
    fn a_world_file_is_gzipped_compact_json_with_a_seasons_checkpoint() {
        let mut document = WorldDocument::new(lived_archive()).with_display_title("Harbor");
        document.metadata.display_calendar = Some(DocumentCalendar {
            unit: "Day".into(),
            length: 1,
        });
        let bytes = document.to_bytes().unwrap();
        assert_eq!(bytes[..2], GZIP_MAGIC);

        let read = WorldDocument::from_bytes(&bytes).unwrap();
        assert_eq!(read.archive.events, document.archive.events);
        assert_eq!(read.metadata, document.metadata);
        // Its checkpoint is at the start of the latest thirty days: day 90.
        let checkpoint = read.archive.checkpoint.clone().expect("a checkpoint");
        assert_eq!(checkpoint.events, 11);
        assert_eq!(checkpoint.last_event, 11);
        assert_eq!(checkpoint.changes.len(), 1, "only the latest value is kept");
        assert_eq!(document.season_start(), 90);

        // Carried on, it comes to the same.
        let mut settled = document.clone();
        settled.archive.checkpoint =
            Some(ArchivedCheckpoint::covering(&document.archive.events[..4]));
        settled.settle_checkpoint();
        assert_eq!(settled.archive.checkpoint.as_ref(), Some(&checkpoint));
    }

    #[test]
    fn a_world_file_begins_with_what_a_list_of_worlds_shows() {
        let mut document = WorldDocument::new(lived_archive()).with_display_title("Harbor");
        document.metadata.display_marks = vec!["pier".into()];
        let file = document.to_bytes().unwrap();
        let summary = WorldDocument::summary_from_bytes(&file)
            .unwrap()
            .expect("a summary");
        assert_eq!(
            summary,
            DocumentSummary {
                pack: document.archive.pack.clone(),
                world_time: document.archive.world_time,
                event_count: document.archive.events.len(),
                metadata: document.metadata.clone(),
                writer: FileWriter::current(),
            }
        );
        let mut read = WorldDocument::from_bytes(&file).unwrap();
        read.archive.checkpoint = None;
        assert_eq!(read, document);

        // Without the document's own fields, and as files were written
        // before there was a summary: those are read whole.
        let bare = WorldDocument::new(lived_archive());
        let summary = WorldDocument::summary_from_bytes(&bare.to_bytes().unwrap())
            .unwrap()
            .unwrap();
        assert_eq!(summary.metadata, WorldDocumentMetadata::default());
        assert_eq!(summary.event_count, 12);
        let mut encoder = GzEncoder::new(Vec::new(), Compression::new(2));
        encoder
            .write_all(&document.to_compact_json().unwrap())
            .unwrap();
        let older = encoder.finish().unwrap();
        assert_eq!(WorldDocument::summary_from_bytes(&older).unwrap(), None);
        assert_eq!(
            WorldDocument::summary_from_bytes(json_of(&document).as_bytes()).unwrap(),
            None
        );
    }

    /// A file written from a history kept as the World grew is the file
    /// the whole document writes, read back.
    #[test]
    fn a_world_file_written_from_a_kept_history_reads_as_the_document() {
        let mut document = WorldDocument::new(lived_archive()).with_display_title("Harbor");
        document.settle_checkpoint();
        let file = document.to_bytes().unwrap();
        let (read, history) = WorldDocument::from_bytes_kept(&file).unwrap();
        let history = history.expect("written as World Machine writes");
        assert_eq!(history.len(), 12);
        let again = WorldDocument::file_from_history(
            &read.metadata,
            read.archive.head(),
            &history,
            read.archive.checkpoint.as_ref(),
        )
        .unwrap();
        assert_eq!(WorldDocument::from_bytes(&again).unwrap(), read);
        assert_eq!(read, WorldDocument::from_bytes(&file).unwrap());
    }

    /// Deflated in pieces as the history grows, the file is one gzip
    /// stream that reads as the document, however many pieces it took.
    #[test]
    fn a_world_file_deflated_in_pieces_reads_as_the_document() {
        use world_persistence::{ArchivedEvent, ArchivedStateChange, ArchivedValue};
        let event = |id: u64| ArchivedEvent {
            id,
            kind: "lived".into(),
            world_time: id * 8,
            actor: Some(1),
            targets: Vec::new(),
            caused_by: Vec::new(),
            payload: Default::default(),
            changes: vec![ArchivedStateChange::SetComponent {
                entity: 1,
                key: format!("day.{}", id % 7),
                value: ArchivedValue::Text(format!("day {id} of many")),
            }],
        };
        let mut document = WorldDocument::new(lived_archive()).with_display_title("Harbor");
        document.archive.events.clear();
        let mut history = CompactHistory::default();
        let mut deflated = DeflatedHistory::default();
        for id in 1..=200 {
            let mark = history.mark();
            let text_len = history.written_bytes();
            history.push(&[event(id)]);
            document.archive.events.push(event(id));
            document.archive.world_time = id * 8;
            if id % 17 == 0 {
                // A save that fails goes back, and is made again.
                let _ = WorldDocument::file_from_deflated_history(
                    &document.metadata,
                    document.archive.head(),
                    &history,
                    &mut deflated,
                    None,
                )
                .unwrap();
                history.rewind(mark);
                deflated.go_back_to(text_len);
                history.push(&[event(id)]);
            }
            let file = WorldDocument::file_from_deflated_history(
                &document.metadata,
                document.archive.head(),
                &history,
                &mut deflated,
                None,
            )
            .unwrap();
            assert_eq!(
                WorldDocument::from_bytes(&file).unwrap(),
                document,
                "at {id}"
            );
            if id % 50 == 0 {
                let whole = WorldDocument::file_from_history(
                    &document.metadata,
                    document.archive.head(),
                    &history,
                    None,
                )
                .unwrap();
                assert!(
                    file.len() < whole.len() * 2,
                    "{} against {}",
                    file.len(),
                    whole.len()
                );
                // Handed to a Pack as it is, it is the document's archive.
                let mut json = Vec::new();
                flate2::read::DeflateDecoder::new(WorldDocument::deflated_json(&file).unwrap())
                    .read_to_end(&mut json)
                    .unwrap();
                assert_eq!(
                    WorldArchive::from_json_slice(&json).unwrap(),
                    document.archive
                );
            }
        }
    }

    /// A World lives for years: its writer keeps only the text it has yet
    /// to pack for good, and the file still reads as the whole World.
    #[test]
    fn a_long_history_lets_go_of_the_text_it_has_packed() {
        use world_persistence::{ArchivedEvent, ArchivedValue};
        let event = |id: u64| ArchivedEvent {
            id,
            kind: "lived".into(),
            world_time: id,
            actor: Some(1),
            targets: Vec::new(),
            caused_by: Vec::new(),
            payload: std::iter::once((
                "said".to_string(),
                ArchivedValue::Text(format!("day {id}, {}", id * 7919 % 10_007).repeat(8)),
            ))
            .collect(),
            changes: Vec::new(),
        };
        let mut document = WorldDocument::new(lived_archive()).with_display_title("Long lived");
        document.archive.events.clear();
        let mut history = CompactHistory::default();
        let mut deflated = DeflatedHistory::default();
        let mut most = 0;
        for id in 1..=9_000 {
            history.push(&[event(id)]);
            document.archive.events.push(event(id));
            document.archive.world_time = id;
            if id % 10 != 0 {
                continue;
            }
            let file = WorldDocument::file_from_deflated_history(
                &document.metadata,
                document.archive.head(),
                &history,
                &mut deflated,
                None,
            )
            .unwrap();
            history.forget_text(deflated.settled_text());
            most = most.max(history.written_text().1.len());
            if id % 3_000 == 0 {
                assert_eq!(WorldDocument::from_bytes(&file).unwrap(), document);
                let whole = document.to_bytes().unwrap();
                assert!(
                    file.len() < whole.len() * 5 / 4,
                    "{} {}",
                    file.len(),
                    whole.len()
                );
            }
        }
        assert!(history.written_bytes() > 4 * SETTLED_TEXT);
        assert!(most < 2 * SETTLED_TEXT, "{most} bytes of text held");
    }

    #[test]
    fn a_world_file_keeps_its_json_deflated_as_the_pack_protocol_carries_it() {
        use flate2::read::DeflateDecoder;
        let mut document = WorldDocument::new(lived_archive()).with_display_title("Kept");
        document.settle_checkpoint();
        let file = document.to_bytes().unwrap();
        let deflated = WorldDocument::deflated_json(&file).expect("a plain gzip header");
        let mut json = Vec::new();
        DeflateDecoder::new(deflated)
            .read_to_end(&mut json)
            .unwrap();
        let read = WorldDocument::from_json(std::str::from_utf8(&json).unwrap()).unwrap();
        assert_eq!(read, WorldDocument::from_bytes(&file).unwrap());
        assert_eq!(WorldArchive::from_json_slice(&json).unwrap(), read.archive);

        assert!(WorldDocument::deflated_json(&json).is_none());
        assert!(WorldDocument::deflated_json(&file[..12]).is_none());
    }

    /// The 1.0 save contract, on a World file: one a v0.x preview wrote
    /// (no summary, as before v0.25; or the previews' schema, as v0.25 to
    /// v0.30 wrote) or a newer World Machine wrote is refused whole, in
    /// the player's words, and a cut file is refused.
    /// An empty or zeroed file is what a crash or a sync leaves: a damaged
    /// World file, which the backup can stand in for, never a preview's.
    #[test]
    fn an_empty_or_zeroed_file_is_damaged_not_a_preview() {
        for bytes in [Vec::new(), vec![0_u8; 4096], b"\x89PNG garbage".to_vec()] {
            let summary = WorldDocument::summary_from_bytes(&bytes).unwrap_err();
            assert_eq!(summary.age(), FormatAge::Current, "{summary:?}");
            let whole = WorldDocument::from_bytes(&bytes).unwrap_err();
            assert_eq!(whole.age(), FormatAge::Current, "{whole:?}");
        }
    }

    #[test]
    fn preview_and_newer_world_files_are_refused() {
        let document = WorldDocument::new(lived_archive()).with_display_title("Harbor");
        let file = document.to_bytes().unwrap();
        assert_eq!(
            WorldDocument::from_bytes(&file).unwrap().metadata,
            document.metadata
        );
        let json = unpacked(&file).unwrap().into_owned();
        let schema = format!("\"schema\":{WORLD_FILE_SCHEMA}");
        let text = String::from_utf8(json).unwrap();
        assert!(text.contains(&schema), "{text}");
        let refused = |text: &str| WorldDocument::from_bytes(&gzipped(text.as_bytes()).unwrap());
        // A preview's: before files said (no summary), or schema 1.
        let bare = refused(&json_of(&document)).unwrap_err();
        assert!(matches!(bare, DocumentError::PreviewFile), "{bare:?}");
        assert_eq!(bare.to_string(), PREVIEW_SAVE_MESSAGE);
        assert_eq!(bare.age(), FormatAge::Preview);
        let preview = refused(&text.replace(&schema, "\"schema\":1")).unwrap_err();
        assert!(matches!(preview, DocumentError::PreviewFile), "{preview:?}");
        let unsaid = refused(&text.replace(&format!(",{schema}"), "")).unwrap_err();
        assert!(matches!(unsaid, DocumentError::PreviewFile), "{unsaid:?}");
        // Not gzipped, as before v0.20: no 1.0 World file.
        assert!(matches!(
            WorldDocument::from_bytes(&document.to_compact_json().unwrap()),
            Err(DocumentError::PreviewFile)
        ));
        // A newer World Machine's.
        let newer = refused(&text.replace(&schema, "\"schema\":3")).unwrap_err();
        assert!(matches!(newer, DocumentError::NewerFile), "{newer:?}");
        assert_eq!(newer.to_string(), NEWER_SAVE_MESSAGE);
        assert_eq!(newer.age(), FormatAge::Newer);
        assert!(WorldDocument::from_bytes_kept(
            &gzipped(text.replace(&schema, "\"schema\":3").as_bytes()).unwrap()
        )
        .is_err());
        // Its summary still reads, for a list to say why.
        let summary = WorldDocument::summary_from_bytes(
            &gzipped(text.replace(&schema, "\"schema\":3").as_bytes()).unwrap(),
        )
        .unwrap()
        .unwrap();
        assert_eq!(summary.writer.age(), FormatAge::Newer);
        // An archive of a newer version, under a summary that says 1.0.
        let archive_version = format!(
            "\"format_version\":{}",
            world_persistence::WORLD_ARCHIVE_COMPACT_VERSION
        );
        assert!(text.contains(&archive_version));
        let newer = refused(&text.replace(&archive_version, "\"format_version\":9")).unwrap_err();
        assert_eq!(newer.age(), FormatAge::Newer, "{newer:?}");
        assert_eq!(newer.to_string(), NEWER_SAVE_MESSAGE);
        // A cut file is refused.
        assert!(WorldDocument::from_bytes(&file[..file.len() / 2]).is_err());
    }

    /// The sitting ledger travels in the file as host metadata, beside the
    /// history and never in it.
    #[test]
    fn the_sitting_ledger_travels_in_the_file_beside_the_history() {
        let mut document = WorldDocument::new(lived_archive());
        document.metadata.host_sittings = Some(DocumentSittings {
            sittings: 4,
            began_on: Some(20_391),
            days_passed: 1,
            morning_read: Some("event-12".into()),
        });
        let file = document.to_bytes().unwrap();
        let read = WorldDocument::from_bytes(&file).unwrap();
        assert_eq!(read.metadata.host_sittings, document.metadata.host_sittings);
        let summary = WorldDocument::summary_from_bytes(&file).unwrap().unwrap();
        assert_eq!(
            summary.metadata.host_sittings,
            document.metadata.host_sittings
        );
        // The archive the Pack is handed knows nothing of it.
        assert_eq!(read.archive.events, document.archive.events);
        let archive = serde_json::to_string(&read.archive).unwrap();
        assert!(!archive.contains("20391") && !archive.contains("host_sittings"));
    }
}
