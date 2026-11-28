use std::env;
use std::io;
use std::path::{Path, PathBuf};
use world_persistence::WorldPackRef;

const INCLUDED_PACKS_OVERRIDE_ENV: &str = "WORLD_MACHINE_INCLUDED_PACKS_DIR";
const INCLUDED_PACKS_RESOURCE_DIR: &str = "World Packs";

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IncludedPack {
    pub pack: WorldPackRef,
    pub title: &'static str,
    pub description: &'static str,
    pub experience: &'static str,
    pub featured: bool,
    pub path: PathBuf,
}

#[derive(Clone, Copy)]
struct IncludedPackSpec {
    id: &'static str,
    version: &'static str,
    title: &'static str,
    description: &'static str,
    experience: &'static str,
    featured: bool,
    file_name: &'static str,
}

const INCLUDED_PACKS: &[IncludedPackSpec] = &[
    IncludedPackSpec {
        id: "world-machine.tiny-society",
        version: "1.0.0",
        title: "Tiny Society",
        description: "A harbour town that grows a day at a time. You are the new keeper of its Book. Its people want things of you, the sea and the calendar bring storms and feasts, and every season closes a chapter of the town's story.",
        experience: "Answer what people ask · Build the pier · See how the chapter ends",
        featured: true,
        file_name: "tiny-society.worldpack",
    },
    IncludedPackSpec {
        id: "world-machine.pocket-universe",
        version: "1.0.0",
        title: "Pocket Universe",
        description: "Begin a tiny world, let the people in it live, and watch their choices, friendships and habits become what that place is known for.",
        experience: "Pick a place · Answer what they ask · See what it becomes",
        featured: false,
        file_name: "pocket-universe.worldpack",
    },
];

pub fn discover() -> io::Result<Vec<IncludedPack>> {
    if let Some(root) = env::var_os(INCLUDED_PACKS_OVERRIDE_ENV) {
        return Ok(discover_in(Path::new(&root)));
    }

    let executable = env::current_exe()?;
    let Some(root) = resource_root_for_executable(&executable) else {
        return Ok(Vec::new());
    };
    Ok(discover_in(&root))
}

/// Where the included Packs are for the app at `executable`: inside the
/// Mac's app bundle, `Contents/Resources/World Packs`; anywhere else (the
/// Windows installer's folder), `World Packs` beside the executable.
fn resource_root_for_executable(executable: &Path) -> Option<PathBuf> {
    let folder = executable.parent()?;
    if folder.file_name()?.to_str()? == "MacOS" {
        let contents = folder.parent()?;
        return Some(contents.join("Resources").join(INCLUDED_PACKS_RESOURCE_DIR));
    }
    Some(folder.join(INCLUDED_PACKS_RESOURCE_DIR))
}

fn discover_in(root: &Path) -> Vec<IncludedPack> {
    discover_with(root, crate::library_setup::builtin_pack_ids())
}

/// A World the app runs itself (`builtin`) is always there, with no file:
/// it is compiled in, so no bundle of it is shipped, read or installed. A
/// Pack the app launches is there when its bundle is.
fn discover_with(root: &Path, builtin: &std::collections::BTreeSet<String>) -> Vec<IncludedPack> {
    INCLUDED_PACKS
        .iter()
        .filter_map(|spec| {
            let path = root.join(spec.file_name);
            (builtin.contains(spec.id) || path.is_file()).then(|| IncludedPack {
                pack: WorldPackRef::new(spec.id, spec.version),
                title: spec.title,
                description: spec.description,
                experience: spec.experience,
                featured: spec.featured,
                path,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    static NONCE: AtomicU64 = AtomicU64::new(1);

    fn scratch_dir() -> PathBuf {
        let nonce = NONCE.fetch_add(1, Ordering::Relaxed);
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        env::temp_dir().join(format!(
            "world-machine-included-packs-{}-{timestamp}-{nonce}",
            process::id()
        ))
    }

    #[test]
    fn bundled_resource_root_is_derived_only_from_a_macos_app_layout() {
        let executable =
            PathBuf::from("/tmp/World Machine.app/Contents/MacOS/world-machine-desktop");
        assert_eq!(
            resource_root_for_executable(&executable),
            Some(PathBuf::from(
                "/tmp/World Machine.app/Contents/Resources/World Packs"
            ))
        );
        // Windows: the installer puts the Packs beside the executable.
        assert_eq!(
            resource_root_for_executable(Path::new("/tmp/World Machine/World Machine.exe")),
            Some(PathBuf::from("/tmp/World Machine/World Packs"))
        );
    }

    #[test]
    fn discovery_uses_a_fixed_allowlist_instead_of_scanning_the_directory() {
        let root = scratch_dir();
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("pocket-universe.worldpack"), b"pocket").unwrap();
        fs::write(root.join("surprise.worldpack"), b"surprise").unwrap();

        let packs = discover_with(&root, &Default::default());
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].pack.id, "world-machine.pocket-universe");
        assert_eq!(packs[0].pack.version, "1.0.0");
        assert_eq!(packs[0].title, "Pocket Universe");
        assert!(!packs[0].featured);
        assert_eq!(
            packs[0].experience,
            "Pick a place · Answer what they ask · See what it becomes"
        );
        assert_eq!(packs[0].path, root.join("pocket-universe.worldpack"));

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn included_pack_order_is_product_defined_and_stable() {
        let root = scratch_dir();
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("surprise.worldpack"), b"surprise").unwrap();
        fs::write(root.join("pocket-universe.worldpack"), b"pocket").unwrap();

        let packs = discover_in(&root);
        assert_eq!(
            packs
                .iter()
                .map(|pack| pack.pack.id.as_str())
                .collect::<Vec<_>>(),
            vec![
                "world-machine.tiny-society",
                "world-machine.pocket-universe"
            ]
        );
        assert_eq!(packs.iter().filter(|pack| pack.featured).count(), 1);
        assert!(packs[0].featured);
        assert!(packs[1..].iter().all(|pack| !pack.featured));

        fs::remove_dir_all(root).unwrap();
    }

    /// Tiny Society runs inside the app, so New features it with no bundle
    /// of it shipped beside the app: the packaging no longer builds one, and
    /// a folder with no Packs at all (the demo's) still offers it.
    #[test]
    fn a_world_the_app_runs_itself_needs_no_bundle() {
        let root = scratch_dir();
        let builtin = crate::library_setup::builtin_pack_ids();
        let packs = discover_in(&root);
        assert!(!packs.is_empty());
        assert_eq!(packs.len(), builtin.len());
        assert!(packs.iter().all(|pack| builtin.contains(&pack.pack.id)));
        assert!(packs.iter().any(|pack| pack.featured), "New has its World");
    }
}
