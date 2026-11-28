//! The backups and file operations of `backups.rs` against what real
//! disks do: old files, a crashed run's leftovers, a removal part way.

use crate::tests::{mock_archive, temp_root};
use crate::*;
use std::fs::{self, File};
use std::time::SystemTime;

/// The day backup is the file as it stood before the day's first save,
/// and a second save that day must not reach it. `fs::copy` keeps the
/// file's own time on macOS (a clone) and on Windows, so a World last
/// saved days ago was kept as a day backup that already looked days
/// old, and the very next save replaced it.
#[test]
fn a_day_backup_of_an_old_file_outlasts_the_days_second_save() {
    let root = temp_root("day-backup-old");
    fs::create_dir_all(&root).unwrap();
    let path = root.join("old.world");
    write_archive_file(&path, &mock_archive(2)).unwrap();
    let two_days = std::time::Duration::from_secs(48 * 60 * 60);
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(SystemTime::now() - two_days)
        .unwrap();
    // Two saves, as two turns of one sitting make.
    write_archive_file(&path, &mock_archive(3)).unwrap();
    let kept = fs::metadata(day_backup_path(&path))
        .unwrap()
        .modified()
        .unwrap();
    assert!(kept.elapsed().unwrap() < std::time::Duration::from_secs(60 * 60));
    write_archive_file(&path, &mock_archive(4)).unwrap();
    assert_eq!(
        read_archive_file(&day_backup_path(&path)).unwrap(),
        mock_archive(2)
    );
    assert_eq!(
        read_archive_file(&backup_path(&path)).unwrap(),
        mock_archive(3)
    );
    let _ = fs::remove_dir_all(root);
}

/// A crash between writing a temporary file and renaming it leaves the
/// temporary file, as large as the World; listing the Worlds clears
/// those an hour old, and never a young one another writer may hold.
#[test]
fn a_crashed_runs_temporary_files_are_cleared_an_hour_on() {
    let root = temp_root("stale-temps");
    let library = WorldLibrary::new(root.clone());
    let id = WorldDocumentId::new("kept").unwrap();
    library.save(&id, &mock_archive(2)).unwrap();
    let old = root.join(".kept.world.123-456-0.tmp");
    let young = root.join(".kept.world.123-789-1.tmp");
    let not_ours = root.join("notes.tmp");
    for file in [&old, &young, &not_ours] {
        fs::write(file, b"half a World").unwrap();
    }
    File::options()
        .write(true)
        .open(&old)
        .unwrap()
        .set_modified(SystemTime::now() - std::time::Duration::from_secs(2 * 60 * 60))
        .unwrap();
    assert_eq!(library.list().unwrap().len(), 1);
    assert!(!old.exists());
    assert!(young.exists());
    assert!(not_ours.exists());
    let _ = fs::remove_dir_all(root);
}

/// Removing moves a World's backups before the World itself, so a move
/// that fails part way leaves the World where it was, and its backups
/// are never left behind for a later World of that name.
#[test]
fn removing_moves_the_backups_and_then_the_world() {
    let root = temp_root("remove-order");
    let library = WorldLibrary::new(root.clone());
    let id = WorldDocumentId::new("gone").unwrap();
    library.save(&id, &mock_archive(2)).unwrap();
    library.save(&id, &mock_archive(3)).unwrap();
    let path = library.path(&id);
    assert!(backup_path(&path).is_file());
    let moved = library.remove(&id).unwrap();
    assert_eq!(moved, library.removed_root().join("gone.world"));
    assert_eq!(read_archive_file(&moved).unwrap(), mock_archive(3));
    assert!(!path.exists());
    assert!(!backup_path(&path).exists());
    assert!(!day_backup_path(&path).exists());
    assert!(library.removed_root().join("gone.world.bak").is_file());
    let _ = fs::remove_dir_all(root);
}
