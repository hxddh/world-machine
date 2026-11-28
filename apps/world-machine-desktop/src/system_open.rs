use gpui::Application;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use url::Url;

/// What the system asked to open: an open event's URL, or a file named on
/// the command line. They are kept apart because a Windows path is not a
/// URL, yet parses as one: `C:\Users\Leo\Meadow.world` reads as scheme `c`.
#[derive(Debug)]
enum Opened {
    Url(String),
    Path(PathBuf),
}

static OPENED: OnceLock<Mutex<Vec<Opened>>> = OnceLock::new();

fn queue() -> &'static Mutex<Vec<Opened>> {
    OPENED.get_or_init(|| Mutex::new(Vec::new()))
}

pub fn install(application: &Application) {
    application.on_open_urls(|urls| {
        if let Ok(mut pending) = queue().lock() {
            pending.extend(urls.into_iter().map(Opened::Url));
        }
    });
    // Windows and Linux hand a double-clicked file to a new launch on its
    // command line, not as an open event: those are opened the same way.
    let files = files_from_args(std::env::args_os().skip(1));
    if !files.is_empty() {
        if let Ok(mut pending) = queue().lock() {
            pending.extend(files.into_iter().map(|file| Opened::Path(file.into())));
        }
    }
}

/// The files named on a command line: every argument that is not an
/// option (macOS's own `-psn_…` included) and names a file.
pub fn files_from_args(args: impl IntoIterator<Item = std::ffi::OsString>) -> Vec<String> {
    args.into_iter()
        .filter_map(|arg| arg.into_string().ok())
        .filter(|arg| !arg.starts_with('-'))
        .filter(|arg| std::path::Path::new(arg).is_file())
        .collect()
}

pub fn drain_paths() -> Vec<Result<PathBuf, String>> {
    let opened = match queue().lock() {
        Ok(mut pending) => std::mem::take(&mut *pending),
        Err(_) => return vec![Err("system open-event queue is poisoned".into())],
    };
    opened
        .into_iter()
        .map(|opened| match opened {
            Opened::Url(url) => path_from_open_url(&url),
            Opened::Path(path) => Ok(path),
        })
        .collect()
}

pub fn path_from_open_url(value: &str) -> Result<PathBuf, String> {
    // A drive letter is a path, never a URL scheme anyone opens us with.
    if is_drive_path(value) {
        return Ok(PathBuf::from(value));
    }
    match Url::parse(value) {
        Ok(url) if url.scheme() == "file" => url
            .to_file_path()
            .map_err(|_| format!("could not convert file URL to a local path: {value}")),
        Ok(url) => Err(format!(
            "unsupported system open URL scheme: {}",
            url.scheme()
        )),
        Err(_) => Ok(PathBuf::from(value)),
    }
}

/// Whether `value` starts like a Windows path on a drive: `C:\` or `C:/`.
fn is_drive_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'\\' | b'/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_percent_encoded_file_urls() {
        // A file URL names a drive on Windows.
        let (url, path) = if cfg!(windows) {
            (
                "file:///C:/tmp/Shared%20World.world",
                r"C:\tmp\Shared World.world",
            )
        } else {
            (
                "file:///tmp/Shared%20World.world",
                "/tmp/Shared World.world",
            )
        };
        assert_eq!(path_from_open_url(url).unwrap(), PathBuf::from(path));
    }

    #[test]
    fn accepts_plain_paths_for_non_bundle_launchers() {
        assert_eq!(
            path_from_open_url("/tmp/portable.world").unwrap(),
            PathBuf::from("/tmp/portable.world")
        );
    }

    #[test]
    fn a_command_line_names_only_existing_files() {
        let dir = std::env::temp_dir().join(format!("wm-args-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("Meadow.world");
        std::fs::write(&file, b"x").unwrap();
        let found = files_from_args([
            std::ffi::OsString::from("-psn_0_12345"),
            file.clone().into_os_string(),
            dir.join("missing.world").into_os_string(),
        ]);
        assert_eq!(found, vec![file.to_string_lossy().into_owned()]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Explorer launches `"World Machine.exe" "C:\Users\Leo\Meadow.world"`;
    /// that used to be refused as "unsupported system open URL scheme: c",
    /// so no double-click opened anything on Windows.
    #[test]
    fn a_windows_drive_path_is_a_path_not_a_url_scheme() {
        for path in [r"C:\Users\Leo\Meadow.world", "d:/Worlds/Meadow.worldcode"] {
            assert_eq!(path_from_open_url(path).unwrap(), PathBuf::from(path));
        }
    }

    #[test]
    fn rejects_non_file_urls() {
        assert!(path_from_open_url("https://example.com/demo.world").is_err());
    }
}
