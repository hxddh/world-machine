//! What the app does that needs no window: how a day goes, what it says in
//! each language, what it keeps on disk and what it asks of the system.

// `allocator` makes the package's one unsafe call, to libc.
#![deny(unsafe_code)]

pub mod album;
#[allow(unsafe_code)]
pub mod allocator;
pub mod files;
pub mod film;
pub mod game;
pub mod hearing;
pub mod invite;
pub mod lettering;
pub mod platform;
pub mod table;
pub mod text;
pub mod updates;

/// The version this is, and the tag it was released under if it was.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASE_TAG: Option<&str> = option_env!("WORLD_MACHINE_RELEASE_TAG");
const COMMIT: Option<&str> = option_env!("WORLD_MACHINE_BUILD_COMMIT");

/// The version this build was released as, its `-pre.N` included.
pub fn release_version() -> &'static str {
    match RELEASE_TAG.map(str::trim) {
        Some(tag) if !tag.is_empty() => tag.trim_start_matches('v'),
        _ => VERSION,
    }
}

/// Which build this is, for a report.
pub fn build() -> String {
    let commit = COMMIT.map(str::trim).filter(|commit| !commit.is_empty());
    format!(
        "World Machine {} · {} · {}",
        release_version(),
        commit.unwrap_or("dev"),
        platform::describe()
    )
}
