//! What differs from one operating system to the next: where the app keeps
//! its files, how it asks the web for one small thing, and whether the
//! player has asked their computer for less motion.

use std::env;
use std::path::PathBuf;
use std::process::Command;

const FOLDER: &str = "World Machine";

/// Set to keep the app's files somewhere else, as the picture job does.
pub const FOLDER_ENV: &str = "WORLD_MACHINE_FOLDER";

fn set(variable: &str) -> Option<PathBuf> {
    env::var_os(variable)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
}

/// The folder the harbour and the settings are kept in:
/// `~/Library/Application Support/World Machine` on a Mac,
/// `%APPDATA%\World Machine` on Windows.
pub fn support_dir() -> Option<PathBuf> {
    if let Some(folder) = set(FOLDER_ENV) {
        return Some(folder);
    }
    if cfg!(windows) {
        return Some(set("APPDATA")?.join(FOLDER));
    }
    if cfg!(target_os = "macos") {
        let home = set("HOME")?;
        return Some(home.join("Library/Application Support").join(FOLDER));
    }
    let data = set("XDG_DATA_HOME").or_else(|| Some(set("HOME")?.join(".local/share")))?;
    Some(data.join("world-machine"))
}

/// The folder a crash is written down in.
pub fn log_dir() -> Option<PathBuf> {
    if let Some(folder) = set(FOLDER_ENV) {
        return Some(folder.join("Logs"));
    }
    if cfg!(windows) {
        return Some(set("LOCALAPPDATA")?.join(FOLDER).join("Logs"));
    }
    if cfg!(target_os = "macos") {
        return Some(set("HOME")?.join("Library/Logs").join(FOLDER));
    }
    Some(support_dir()?.join("logs"))
}

/// Where a saved picture is offered to go first.
pub fn pictures_dir() -> PathBuf {
    let home = set(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default();
    let pictures = home.join("Pictures");
    if pictures.is_dir() {
        pictures
    } else {
        home
    }
}

/// The body of a web page, or nothing for any kind of failure. It is asked
/// for with the `curl` the system ships, so the app carries no web client.
pub fn fetch(url: &str, agent: &str) -> Option<String> {
    let program = if cfg!(windows) {
        set("SystemRoot")?.join("System32").join("curl.exe")
    } else if cfg!(target_os = "macos") {
        PathBuf::from("/usr/bin/curl")
    } else {
        PathBuf::from("curl")
    };
    let mut command = Command::new(program);
    command.args(["-fsSL", "--max-time", "6", "-A", agent, url]);
    // No console window opens for it.
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let output = command.output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Whether the player has asked their Mac for less motion.
pub fn reduce_motion() -> bool {
    cfg!(target_os = "macos") && asked("com.apple.universalaccess", "reduceMotion") == "1"
}

/// The languages the system speaks, the one wanted most first.
pub fn locales() -> Vec<String> {
    sys_locale::get_locales().collect()
}

/// A Mac's setting, as `defaults` tells it.
fn asked(domain: &str, key: &str) -> String {
    Command::new("/usr/bin/defaults")
        .args(["read", domain, key])
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}

/// The system and the machine, for a report.
pub fn describe() -> String {
    format!("{} {}", env::consts::OS, env::consts::ARCH)
}
