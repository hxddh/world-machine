//! Every harbour an earlier release saved is taken over by this one: its
//! Events stay as they were, one says it was upgraded, and it is written
//! on under the new version with the old file kept beside it.

use tiny_society::upgrade::{began_in, is_upgrade, UPGRADES_FROM};
use tiny_society::{TinySociety, TINY_SOCIETY_PACK_VERSION};
use world_document::WorldDocument;
use world_library::{DurableWorldSession, WorldLibrary};
use world_projection::ProjectionIntent::InvokeCommand;

fn registry() -> world_host::WorldRegistry {
    let mut registry = world_host::WorldRegistry::new();
    registry
        .register(tiny_society::tiny_society_registration())
        .unwrap();
    registry
}

#[test]
fn an_earlier_releases_harbour_is_taken_over_once_and_its_file_kept() {
    let saves = world_pack_testkit::release::release_saves(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/releases"),
    );
    let mut upgraded = 0;
    for save in saves {
        let before = WorldDocument::from_bytes(&std::fs::read(&save).unwrap()).unwrap();
        let from = before.archive.pack.version.clone();
        if from == TINY_SOCIETY_PACK_VERSION {
            continue;
        }
        assert!(UPGRADES_FROM.contains(&from.as_str()), "{from}");
        upgraded += 1;
        let dir = std::env::temp_dir().join(format!(
            "world-machine-upgrade-{}-{upgraded}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("kept.world");
        std::fs::copy(&save, &file).unwrap();
        let library = WorldLibrary::new(dir.join("library"));
        let registry = registry();

        // Only looked at, the file is left as it was.
        let mut session = DurableWorldSession::open_file(file.clone(), &registry).unwrap();
        let shown = session.snapshot();
        assert_eq!(session.pack().version, TINY_SOCIETY_PACK_VERSION);
        assert_eq!(std::fs::read(&file).unwrap(), std::fs::read(&save).unwrap());
        assert!(
            shown
                .timeline
                .items
                .iter()
                .all(|item| !item.title.to_lowercase().contains("upgrad")),
            "History tells what happened there, not what the app did"
        );

        for _ in 0..2 {
            session
                .handle(
                    InvokeCommand("tiny-society.let-day-pass".into()),
                    &registry,
                    &library,
                )
                .unwrap();
        }
        session.flush().unwrap();
        drop(session);

        let kept = world_library::upgrade_backup_path(&file, &from);
        assert_eq!(std::fs::read(&kept).unwrap(), std::fs::read(&save).unwrap());
        let after = WorldDocument::from_bytes(&std::fs::read(&file).unwrap()).unwrap();
        assert_eq!(after.archive.pack.version, TINY_SOCIETY_PACK_VERSION);
        assert!(after.archive.events.starts_with(&before.archive.events));
        let world = TinySociety::resume_owned_archive(after.archive).unwrap();
        let marks = world
            .world()
            .events()
            .iter()
            .filter(|e| is_upgrade(e))
            .collect::<Vec<_>>();
        assert_eq!(marks.len(), 1);
        assert_eq!(
            marks[0].caused_by.first().map(|cause| cause.0),
            before.archive.events.last().map(|event| event.id),
            "it follows from the last thing the old release recorded"
        );
        assert_eq!(began_in(world.world().state()), from);
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(upgraded >= 2, "the 1.0 and 1.1 saves are both taken over");
    assert_eq!(
        began_in(TinySociety::new().unwrap().world().state()),
        TINY_SOCIETY_PACK_VERSION
    );
}
