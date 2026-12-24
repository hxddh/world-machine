//! Reading a World file whole, under the save contract.

use crate::{DocumentRevision, LibraryError};
use std::path::Path;
use std::{fs, io};
use world_document::WorldDocument;
use world_persistence::{CompactHistory, FormatAge};

/// A World file as read: its bytes, which revision of it they are, and the
/// document they hold.
pub(crate) struct ReadFile {
    pub(crate) bytes: Vec<u8>,
    pub(crate) revision: DocumentRevision,
    pub(crate) document: WorldDocument,
    /// Its history as the file writes it, when World Machine wrote it.
    pub(crate) history: Option<CompactHistory>,
}

/// Reads a World file under the 1.0 save contract: one a v0.x preview or
/// a newer World Machine wrote is refused whole
/// ([`LibraryError::PreviewSave`], [`LibraryError::NewerSave`]), before
/// any World is opened from it.
pub(crate) fn read_file(path: &Path) -> Result<ReadFile, LibraryError> {
    let bytes = fs::read(path)?;
    let revision = DocumentRevision::from_bytes(&bytes);
    let (document, history) = WorldDocument::from_bytes_kept(&bytes)?;
    Ok(ReadFile {
        bytes,
        revision,
        document,
        history,
    })
}

/// Refuses to write over the World file at `path` when a newer World
/// Machine wrote it: what it holds may be what this one cannot read. A
/// preview's file, or one that cannot be read at all, may be written over.
pub(crate) fn refuse_unopenable_file_at(path: &Path) -> Result<(), LibraryError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(LibraryError::Io(error)),
    };
    match WorldDocument::writer_from_bytes(&bytes) {
        Ok(writer) if writer.age() == FormatAge::Newer => Err(LibraryError::NewerSave),
        _ => Ok(()),
    }
}
