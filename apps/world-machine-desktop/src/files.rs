//! What the app keeps on disk: the harbour, the settings, and a note of a
//! crash. Everything is written away from the window, in order, and whole.
//!
//! World Machine 2's Worlds and settings are in the same folder under other
//! names. They are never read, and never touched.

use crate::platform;
use harbour::{Harbour, Tongue};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::thread::JoinHandle;
use world_persistence as text;

const HARBOUR: &str = "Harbour.world";
const SETTINGS: &str = "Harbour Settings.json";

/// Where a window was left.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Place {
    /// Whether enough of a window here would be on one of `displays` to
    /// take hold of.
    pub fn reachable(&self, displays: &[Place]) -> bool {
        let sound = [self.x, self.y, self.width, self.height]
            .iter()
            .all(|value| value.is_finite())
            && (400.0..20_000.0).contains(&self.width)
            && (300.0..20_000.0).contains(&self.height);
        sound
            && displays.iter().any(|display| {
                let across =
                    (self.x + self.width).min(display.x + display.width) - self.x.max(display.x);
                // Its top edge is what is taken hold of.
                let top = self.y - display.y;
                across > 120.0 && (-8.0..display.height - 40.0).contains(&top)
            })
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct Settings {
    /// A language of the player's choosing, or the system's.
    pub language: Option<String>,
    pub sound: bool,
    pub music: bool,
    pub window: Option<Place>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            language: None,
            sound: true,
            music: true,
            window: None,
        }
    }
}

impl Settings {
    pub fn tongue(&self) -> Tongue {
        self.language
            .clone()
            .into_iter()
            .chain(platform::locales())
            .find_map(|name| Tongue::from_id(&name))
            .unwrap_or_default()
    }
}

/// Holds the folder for this copy of the app until it is let go, unless
/// another has it. A disk that cannot be asked is nobody's.
pub fn alone(folder: &Path) -> Option<Option<fs::File>> {
    let _ = fs::create_dir_all(folder);
    let opened = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(folder.join("Harbour.lock"));
    let file = match opened {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => return None,
        Err(_) => return Some(None),
    };
    match file.try_lock() {
        Err(fs::TryLockError::WouldBlock) => None,
        _ => Some(Some(file)),
    }
}

enum Job {
    Write(PathBuf, String),
}

/// The folder, and a thread that writes into it.
pub struct Files {
    folder: PathBuf,
    jobs: Option<Sender<Job>>,
    writer: Option<JoinHandle<()>>,
}

impl Files {
    pub fn new(folder: PathBuf) -> Self {
        let (jobs, asked) = mpsc::channel::<Job>();
        let writer = std::thread::Builder::new()
            .name("files".into())
            .spawn(move || {
                while let Ok(Job::Write(path, mut content)) = asked.recv() {
                    let mut path = path;
                    // Only the last of several waiting for one file counts.
                    while let Ok(Job::Write(next, newer)) = asked.try_recv() {
                        if next != path {
                            write(&path, &content);
                        }
                        (path, content) = (next, newer);
                    }
                    write(&path, &content);
                }
            })
            .ok();
        Self {
            folder,
            jobs: Some(jobs),
            writer,
        }
    }

    pub fn settings(&self) -> Settings {
        let path = self.folder.join(SETTINGS);
        let read = |path: &Path| {
            fs::read_to_string(path)
                .ok()
                .and_then(|text| serde_json::from_str(&text).ok())
        };
        read(&path)
            .or_else(|| read(&text::before(&path)))
            .unwrap_or_default()
    }

    pub fn keep_settings(&self, settings: &Settings) {
        if let Ok(text) = serde_json::to_string_pretty(settings) {
            self.write(SETTINGS, text);
        }
    }

    /// The harbour as it was left, or the save before if the last cannot be
    /// read, or none. One that cannot be read, or is from a version with
    /// other scenes, is put aside, not lost.
    pub fn harbour(&self) -> Option<Harbour> {
        let path = self.folder.join(HARBOUR);
        let parse = |content: &str| {
            let harbour = Harbour::from_world(text::read(content).ok()?);
            harbour.is_whole().then_some(harbour)
        };
        match fs::read_to_string(&path) {
            Ok(content) => {
                if let Some(harbour) = parse(&content) {
                    return Some(harbour);
                }
                let _ = fs::rename(&path, self.aside());
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => {}
        }
        fs::read_to_string(text::before(&path))
            .ok()
            .and_then(|content| parse(&content))
    }

    /// A name no file has yet.
    fn aside(&self) -> PathBuf {
        (1..)
            .map(|number| {
                self.folder
                    .join(format!("Harbour (put aside {number}).world"))
            })
            .find(|path| !path.exists())
            .expect("some number is free")
    }

    pub fn keep_harbour(&self, harbour: &Harbour) {
        self.write(HARBOUR, text::write(harbour.world()));
    }

    /// Puts the harbour there is aside, so another can begin.
    pub fn put_harbour_aside(&mut self) {
        self.finish();
        let path = self.folder.join(HARBOUR);
        if path.exists() {
            let _ = fs::rename(&path, self.aside());
        }
        let _ = fs::remove_file(text::before(&path));
        *self = Self::new(self.folder.clone());
    }

    fn write(&self, name: &str, content: String) {
        if let Some(jobs) = &self.jobs {
            let _ = jobs.send(Job::Write(self.folder.join(name), content));
        }
    }

    /// Waits until everything asked for is written.
    pub fn finish(&mut self) {
        self.jobs = None;
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
    }
}

impl Drop for Files {
    fn drop(&mut self) {
        self.finish();
    }
}

fn write(path: &Path, content: &str) {
    if let Err(error) = text::keep(path, content) {
        eprintln!("world-machine: could not write {}: {error}", path.display());
    }
}

/// Has a crash written down in the log folder, for the player to send if
/// they choose. Nothing is sent from here.
pub fn write_down_crashes() {
    let Some(folder) = platform::log_dir() else {
        return;
    };
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        let since = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let story = format!(
            "{}\n{panic}\n\n{}\n",
            crate::build(),
            std::backtrace::Backtrace::force_capture()
        );
        let _ = fs::create_dir_all(&folder);
        let _ = fs::write(folder.join(format!("crash-{since}.txt")), story);
        before(panic);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("world-machine-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_folder_is_one_copys_at_a_time() {
        let folder = folder("alone");
        let first = alone(&folder);
        assert!(first.is_some() && alone(&folder).is_none());
        drop(first);
        assert!(alone(&folder).is_some());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_harbour_is_there_again_the_next_time() {
        let folder = folder("again");
        let mut harbour = Harbour::new(7);
        harbour.put(harbour.offer()[0], 3).unwrap();
        let mut files = Files::new(folder.clone());
        files.keep_harbour(&harbour);
        files.finish();
        let back = Files::new(folder.clone()).harbour().unwrap();
        assert_eq!(back.world().events(), harbour.world().events());
        assert_eq!(back.standing(), harbour.standing());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_spoiled_save_is_put_aside_and_the_one_before_is_used() {
        let folder = folder("spoiled");
        let mut files = Files::new(folder.clone());
        let mut harbour = Harbour::new(7);
        files.keep_harbour(&harbour);
        files.finish();
        harbour.put(harbour.offer()[0], 3).unwrap();
        let mut files = Files::new(folder.clone());
        files.keep_harbour(&harbour);
        files.finish();
        fs::write(folder.join(HARBOUR), "not a harbour").unwrap();
        let back = Files::new(folder.clone()).harbour().unwrap();
        assert!(!back.done(), "the save before the last");
        assert!(folder.join("Harbour (put aside 1).world").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_harbour_with_scenes_there_are_not_is_put_aside() {
        let folder = folder("other");
        let mut harbour = Harbour::new(7);
        while harbour.pages().is_empty() {
            harbour.put(harbour.offer()[0], 3).unwrap();
            harbour.next_day().unwrap();
        }
        let mut files = Files::new(folder.clone());
        files.keep_harbour(&harbour);
        files.finish();
        assert!(Files::new(folder.clone()).harbour().is_some());
        let name = harbour::scenes()[harbour.pages()[0].scene].id;
        let path = folder.join(HARBOUR);
        let content = fs::read_to_string(&path).unwrap();
        let other = content.replace(&format!("\"{name}\""), "\"a scene from before\"");
        assert_ne!(content, other);
        fs::write(&path, other).unwrap();
        assert!(Files::new(folder.clone()).harbour().is_none());
        assert!(folder.join("Harbour (put aside 1).world").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn beginning_again_keeps_the_old_harbour() {
        let folder = folder("begin");
        let mut files = Files::new(folder.clone());
        files.keep_harbour(&Harbour::new(7));
        files.put_harbour_aside();
        assert!(files.harbour().is_none());
        assert!(folder.join("Harbour (put aside 1).world").exists());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn settings_are_kept_and_strange_ones_are_forgiven() {
        let folder = folder("settings");
        let mut files = Files::new(folder.clone());
        let settings = Settings {
            language: Some("ja".into()),
            sound: false,
            ..Settings::default()
        };
        files.keep_settings(&settings);
        files.finish();
        let files = Files::new(folder.clone());
        assert_eq!(files.settings(), settings);
        assert_eq!(files.settings().tongue(), Tongue::Japanese);
        // Updating settings creates `.before`; corrupting primary falls back to `.before`.
        let mut next = settings.clone();
        next.music = false;
        let mut writer = Files::new(folder.clone());
        writer.keep_settings(&next);
        writer.finish();
        fs::write(folder.join(SETTINGS), "{\"sound\":3}").unwrap();
        assert_eq!(Files::new(folder.clone()).settings(), settings);
        // Corrupting both falls back to defaults.
        fs::write(world_persistence::before(&folder.join(SETTINGS)), "bad").unwrap();
        assert_eq!(Files::new(folder.clone()).settings(), Settings::default());
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_window_opens_where_it_was_if_that_can_be_reached() {
        let screen = Place {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let at = |x, y| Place {
            x,
            y,
            width: 1100.0,
            height: 700.0,
        };
        assert!(at(60.0, 40.0).reachable(&[screen]));
        assert!(!at(2000.0, 40.0).reachable(&[screen]));
        assert!(!at(60.0, 890.0).reachable(&[screen]));
        assert!(!at(f32::NAN, 0.0).reachable(&[screen]));
    }
}
