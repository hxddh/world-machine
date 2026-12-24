//! The app's own settings file: sound, display, language and the World
//! voice, stored under Application Support.

use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};

const SETTINGS_VERSION: u32 = 1;
const SETTINGS_FILE_NAME: &str = "Analyst Settings.json";
static SAVE_SEQUENCE: AtomicU64 = AtomicU64::new(1);
static SETTINGS_UPDATE_LOCK: Mutex<()> = Mutex::new(());

/// Fields this version does not know (such as an older app's analyst
/// runtime paths) are ignored, so an older file still reads.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AppSettings {
    pub version: u32,
    /// The local program the World voice writes with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pi_program: Option<PathBuf>,
    /// Whether the Worlds this app opens are given a voice — the same local
    /// program, asked to say what happened in a World's own words when you come
    /// back to it. Off unless somebody turns it on, and omitted from the file
    /// while it is off, so a settings file written before this existed reads
    /// exactly as it did.
    #[serde(default, skip_serializing_if = "is_off")]
    pub world_voice: bool,
    /// Which way the voice reaches a model. Absent means the local program,
    /// which is the only way that existed when this field did not, so a
    /// settings file written before it keeps behaving as it did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub world_voice_source: Option<VoiceSource>,
    /// Which Claude model an API key asks; absent is
    /// `world_voice::DEFAULT_MODEL`. `WORLD_MACHINE_VOICE_MODEL` in the
    /// environment still wins over it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_model: Option<String>,
    /// Who gives a second opinion on each voice answer. Absent means the
    /// cloud judge when a key is stored and none otherwise, so a settings
    /// file written before it asks nothing new of a player without a key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_judge: Option<JudgeChoice>,
    /// Whether a World's window plays its landscape's quiet sound. On for
    /// a new install (see [`AppSettings::first_launch`]); a settings file
    /// written before that omits it while off, so a player who never turned
    /// it on keeps the quiet they had.
    #[serde(default, skip_serializing_if = "is_off")]
    pub ambient_sound: bool,
    /// The player's level for each sound (music, ambience, voices,
    /// interface), as a percentage. A sound not listed plays at its
    /// default level, and the field is omitted while all are.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub sound_levels: std::collections::BTreeMap<String, u8>,
    /// The language the app is shown in ("en", "zh-Hans", "ja"); absent follows
    /// the Mac.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// How large text is drawn, as a percentage from 100 to 200; absent is
    /// 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text_scale: Option<u32>,
    /// Whether colours are drawn with more contrast; absent follows the
    /// Mac's Increase Contrast.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub increase_contrast: Option<bool>,
    /// Whether the drawer shows the World's inner workings (its raw
    /// records and counters) for someone building Worlds. Off unless
    /// turned on, and omitted while off.
    #[serde(default, skip_serializing_if = "is_off")]
    pub developer: bool,
    /// Whether the player plays freely (1.0 P2): Goodnight offers "Sleep
    /// now", and the next day comes at once. Off unless turned on, and
    /// omitted while off. A preference of the app's: nothing of it is
    /// written in a World, and no World is the worse for either choice.
    #[serde(default, skip_serializing_if = "is_off")]
    pub play_freely: bool,
    /// Where a World shown as a strip goes: which edge, which display, and
    /// whether it stays in front. Omitted while it is as it starts.
    #[serde(default, skip_serializing_if = "StripSettings::is_default")]
    pub strip: StripSettings,
    /// Which gentle pointers the player has been shown, and which things
    /// they have used, so each pointer shows once and none points at what
    /// is known. Interface state, never a World's. Omitted while empty.
    #[serde(default, skip_serializing_if = "HintSettings::is_empty")]
    pub hints: HintSettings,
    /// The level every sound plays under, as a percentage; absent is 100.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_volume: Option<u8>,
    /// How often a World's window may draw while things move; absent is
    /// [`FrameRate::Sixty`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frame_rate: Option<FrameRate>,
    /// Battery saver: at most 30 frames a second, whatever `frame_rate`
    /// says. Off unless turned on, and omitted while off.
    #[serde(default, skip_serializing_if = "is_off")]
    pub battery_saver: bool,
    /// Whether the scene holds still; absent follows the system's Reduce
    /// Motion.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reduce_motion: Option<bool>,
    /// Whether a crash report saved on this computer is offered on the
    /// next launch. Asked unless the player chose never; nothing is ever
    /// sent without them sending it.
    #[serde(default, skip_serializing_if = "CrashReports::is_default")]
    pub crash_reports: CrashReports,
}

/// How often a World's window may draw while things move.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FrameRate {
    /// 30 frames a second.
    Thirty,
    /// 60 frames a second.
    #[default]
    Sixty,
    /// As often as the display refreshes (120 times a second on some).
    Display,
}

impl FrameRate {
    pub const ALL: [FrameRate; 3] = [FrameRate::Thirty, FrameRate::Sixty, FrameRate::Display];

    /// The most frames a second, or `None` for the display's own rate.
    pub fn cap(self) -> Option<u32> {
        match self {
            FrameRate::Thirty => Some(30),
            FrameRate::Sixty => Some(60),
            FrameRate::Display => None,
        }
    }

    /// What Settings calls it, in English.
    pub fn label(self) -> &'static str {
        match self {
            FrameRate::Thirty => "30 fps",
            FrameRate::Sixty => "60 fps",
            FrameRate::Display => "Display rate",
        }
    }
}

/// The battery saver's own cap.
pub const BATTERY_SAVER_FPS: u32 = 30;

/// Whether a crash report is offered on the next launch.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CrashReports {
    /// Offered once, on the next launch: the player chooses what, if
    /// anything, to do with it.
    #[default]
    Ask,
    /// Never offered; the reports are still written, as files.
    Never,
}

impl CrashReports {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// The gentle pointers' record, by name.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct HintSettings {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shown: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub used: Vec<String>,
}

impl HintSettings {
    fn is_empty(&self) -> bool {
        self.shown.is_empty() && self.used.is_empty()
    }
}

/// How a World shown as a strip along the edge of a screen is placed.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct StripSettings {
    /// Along the top of the screen rather than the bottom. Kept for the
    /// versions before a strip could go down a side; `edge` wins.
    #[serde(default, skip_serializing_if = "is_off")]
    pub top: bool,
    /// Which edge: `top`, `bottom`, `left` or `right`. Absent reads `top`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<String>,
    /// In front of every other window.
    #[serde(default, skip_serializing_if = "is_off")]
    pub always_on_top: bool,
    /// Which display it goes on, by the display's lasting identity; absent
    /// is the main display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
}

impl StripSettings {
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

fn is_off(value: &bool) -> bool {
    !*value
}

/// A voice that is actually usable: switched on, with something behind it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfiguredVoice {
    Program(String),
    Key(String),
    /// The model built into macOS, through `/usr/bin/fm`. Whether it is
    /// there and working is found out when it is asked; when it is not, the
    /// World's own words stand.
    OnDevice,
}

/// How a World's voice reaches a model.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum VoiceSource {
    /// A program already on this Mac. Where it sends anything is between the
    /// observer and it.
    #[default]
    Program,
    /// A key the observer gave the app. The only way a World's contents leave
    /// the machine because of World Machine itself.
    Key,
    /// The model built into macOS 27, through its `fm` program. Offered only
    /// where `fm` is present and answers.
    OnDevice,
}

/// Who gives a voice answer a second opinion before it is said.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JudgeChoice {
    /// No judge: the World's strict checks alone decide.
    Off,
    /// The stored key's small cloud model (Claude Haiku 4.5 by default).
    Cloud,
    /// The model built into macOS, through `/usr/bin/fm`.
    OnDevice,
}

/// A judge that can actually be asked.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConfiguredJudge {
    Key(String),
    OnDevice,
}

impl AppSettings {
    /// The judge chosen, or the default: the cloud judge when a key is
    /// stored, none otherwise.
    pub fn judge_choice(&self, key_stored: bool) -> JudgeChoice {
        self.voice_judge.unwrap_or(if key_stored {
            JudgeChoice::Cloud
        } else {
            JudgeChoice::Off
        })
    }

    /// The judge to ask about voice answers, if any: only while the voice
    /// is on and what the judge needs is there.
    pub fn configured_judge(&self, stored_key: Option<String>) -> Option<ConfiguredJudge> {
        if !self.world_voice {
            return None;
        }
        let key = stored_key.filter(|key| !key.trim().is_empty());
        match self.judge_choice(key.is_some()) {
            JudgeChoice::Off => None,
            JudgeChoice::Cloud => key.map(ConfiguredJudge::Key),
            JudgeChoice::OnDevice => Some(ConfiguredJudge::OnDevice),
        }
    }

    /// The player's level for a sound, or its default if never set.
    pub fn sound_level(&self, channel: crate::ambience::Channel) -> u8 {
        self.sound_levels
            .get(sound_key(channel))
            .copied()
            .unwrap_or_else(|| channel.default_level())
            .min(100)
    }

    /// The level every sound plays under, from 0 to 100.
    pub fn master_level(&self) -> u8 {
        self.master_volume.unwrap_or(100).min(100)
    }

    /// The frame rate chosen, or 60.
    pub fn frame_rate(&self) -> FrameRate {
        self.frame_rate.unwrap_or_default()
    }

    /// The most frames a second a World's window draws, after the battery
    /// saver; `None` is the display's own rate.
    pub fn frame_cap(&self) -> Option<u32> {
        let cap = self.frame_rate().cap();
        if self.battery_saver {
            Some(cap.map_or(BATTERY_SAVER_FPS, |cap| cap.min(BATTERY_SAVER_FPS)))
        } else {
            cap
        }
    }

    /// What a new install starts with: nothing chosen yet, and sound on at
    /// a gentle level, so the first World is heard without being loud. Only
    /// a missing settings file reads this way; an existing file keeps the
    /// player's own choice, sound off included.
    pub fn first_launch() -> Self {
        let mut settings = Self::empty();
        settings.ambient_sound = true;
        for channel in crate::ambience::Channel::ALL {
            settings
                .sound_levels
                .insert(sound_key(channel).to_string(), channel.gentle_level());
        }
        settings
    }

    pub fn empty() -> Self {
        Self {
            version: SETTINGS_VERSION,
            pi_program: None,
            world_voice: false,
            world_voice_source: None,
            voice_model: None,
            voice_judge: None,
            ambient_sound: false,
            sound_levels: Default::default(),
            language: None,
            text_scale: None,
            increase_contrast: None,
            developer: false,
            play_freely: false,
            strip: StripSettings::default(),
            hints: HintSettings::default(),
            master_volume: None,
            frame_rate: None,
            battery_saver: false,
            reduce_motion: None,
            crash_reports: CrashReports::Ask,
        }
    }

    /// Which way this app should give its Worlds a voice, if any.
    ///
    /// Every half has to be true — the voice turned on, a source chosen, and
    /// that source actually configured — so the rule lives here rather than
    /// being re-derived by each caller. A voice switched on with nothing behind
    /// it is no voice, and the Worlds read from their built-in copy.
    pub fn configured_voice(&self, stored_key: Option<String>) -> Option<ConfiguredVoice> {
        if !self.world_voice {
            return None;
        }
        match self.world_voice_source.unwrap_or_default() {
            VoiceSource::Program => Some(ConfiguredVoice::Program(
                self.pi_program.as_ref()?.display().to_string(),
            )),
            VoiceSource::Key => {
                let key = stored_key?;
                (!key.trim().is_empty()).then_some(ConfiguredVoice::Key(key))
            }
            VoiceSource::OnDevice => Some(ConfiguredVoice::OnDevice),
        }
    }

    pub fn validate(&self) -> Result<(), AppSettingsError> {
        if self.version != SETTINGS_VERSION {
            return Err(AppSettingsError::UnsupportedVersion(self.version));
        }
        if let Some(path) = self.pi_program.as_deref() {
            if !path.is_absolute() {
                return Err(AppSettingsError::InvalidPath {
                    field: "voice program",
                    path: path.to_path_buf(),
                });
            }
        }
        Ok(())
    }
}

impl Default for AppSettings {
    fn default() -> Self {
        Self::empty()
    }
}

#[derive(Debug)]
pub enum AppSettingsError {
    Io(String),
    Malformed(String),
    UnsupportedVersion(u32),
    InvalidPath { field: &'static str, path: PathBuf },
}

impl fmt::Display for AppSettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => f.write_str(message),
            Self::Malformed(message) => {
                write!(f, "Settings are malformed: {message}")
            }
            Self::UnsupportedVersion(version) => {
                write!(f, "Settings use unsupported format version {version}")
            }
            Self::InvalidPath { field, path } => {
                write!(f, "The {field} path must be absolute: {}", path.display())
            }
        }
    }
}

impl std::error::Error for AppSettingsError {}

/// The folder the app keeps its settings and Worlds in: on the Mac,
/// `~/Library/Application Support/World Machine` (see `platform.rs`).
pub fn application_support_root() -> Result<PathBuf, AppSettingsError> {
    crate::platform::current().support_dir().ok_or_else(|| {
        AppSettingsError::Io("World Machine could not locate the user's home directory".to_string())
    })
}

pub fn settings_path(root: &Path) -> PathBuf {
    root.join(SETTINGS_FILE_NAME)
}

pub fn load(root: &Path) -> Result<AppSettings, AppSettingsError> {
    let path = settings_path(root);
    if !path.exists() {
        return Ok(AppSettings::first_launch());
    }
    let mut file = File::open(&path).map_err(|error| {
        AppSettingsError::Io(format!(
            "World Machine could not read settings at {}: {error}",
            path.display()
        ))
    })?;
    let mut contents = String::new();
    file.read_to_string(&mut contents).map_err(|error| {
        // Not text: the file is damaged, not the disk.
        if error.kind() == std::io::ErrorKind::InvalidData {
            return AppSettingsError::Malformed(error.to_string());
        }
        AppSettingsError::Io(format!(
            "World Machine could not read settings at {}: {error}",
            path.display()
        ))
    })?;
    let settings: AppSettings = serde_json::from_str(&contents)
        .map_err(|error| AppSettingsError::Malformed(error.to_string()))?;
    settings.validate()?;
    Ok(settings)
}

pub fn save(root: &Path, settings: &AppSettings) -> Result<(), AppSettingsError> {
    settings.validate()?;
    fs::create_dir_all(root).map_err(|error| {
        AppSettingsError::Io(format!(
            "World Machine could not create settings directory {}: {error}",
            root.display()
        ))
    })?;
    let target = settings_path(root);
    let sequence = SAVE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    let temp = root.join(format!(
        ".{SETTINGS_FILE_NAME}.tmp-{}-{sequence}",
        std::process::id()
    ));
    let payload = serde_json::to_vec_pretty(settings)
        .map_err(|error| AppSettingsError::Malformed(error.to_string()))?;

    let write_result = write_temporary_settings(&temp, &payload);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temp);
        return Err(error);
    }

    fs::rename(&temp, &target).map_err(|error| {
        let _ = fs::remove_file(&temp);
        AppSettingsError::Io(format!(
            "World Machine could not replace settings at {}: {error}",
            target.display()
        ))
    })?;
    Ok(())
}

pub fn save_pi_program(root: &Path, path: PathBuf) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.pi_program = Some(path))
}

/// Turn a World's voice on or off. The program it uses is the one chosen
/// with `save_pi_program`; without one, this stays a preference with nothing
/// to act on, which is why the caller checks both.
pub fn save_world_voice(root: &Path, on: bool) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.world_voice = on)
}

/// The player's level for one sound, from 0 to 100.
pub fn save_sound_level(
    root: &Path,
    channel: crate::ambience::Channel,
    percent: u8,
) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| {
        settings
            .sound_levels
            .insert(sound_key(channel).to_owned(), percent.min(100));
    })
}

fn sound_key(channel: crate::ambience::Channel) -> &'static str {
    match channel {
        crate::ambience::Channel::Music => "music",
        crate::ambience::Channel::Ambience => "ambience",
        crate::ambience::Channel::Voices => "voices",
        crate::ambience::Channel::Interface => "interface",
    }
}

/// The language the app is shown in, or `None` to follow the Mac.
pub fn save_language(root: &Path, language: Option<String>) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.language = language)
}

/// How large text is drawn, from 100 to 200 percent.
pub fn save_text_scale(root: &Path, percent: u32) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| {
        settings.text_scale = (percent != 100).then_some(percent.clamp(100, 200))
    })
}

/// Whether colours are drawn with more contrast, or `None` to follow the
/// Mac.
pub fn save_increase_contrast(root: &Path, on: Option<bool>) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.increase_contrast = on)
}

/// The level every sound plays under, from 0 to 100.
pub fn save_master_volume(root: &Path, percent: u8) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| {
        settings.master_volume = (percent < 100).then_some(percent)
    })
}

/// How often a World's window may draw.
pub fn save_frame_rate(root: &Path, rate: FrameRate) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| {
        settings.frame_rate = (rate != FrameRate::default()).then_some(rate)
    })
}

/// Battery saver on or off.
pub fn save_battery_saver(root: &Path, on: bool) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.battery_saver = on)
}

/// Whether the scene holds still, or `None` to follow the system.
pub fn save_reduce_motion(root: &Path, on: Option<bool>) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.reduce_motion = on)
}

/// Whether a crash report is offered on the next launch.
pub fn save_crash_reports(root: &Path, choice: CrashReports) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.crash_reports = choice)
}

/// Whether the drawer shows the World's inner workings.
pub fn save_developer(root: &Path, on: bool) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.developer = on)
}

/// Whether the player plays freely: Goodnight offers "Sleep now".
pub fn save_play_freely(root: &Path, on: bool) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.play_freely = on)
}

/// Whether World windows play their landscape's sound.
pub fn save_ambient_sound(root: &Path, on: bool) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.ambient_sound = on)
}

/// Which way the voice reaches a model.
pub fn save_world_voice_source(root: &Path, source: VoiceSource) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| {
        settings.world_voice_source = Some(source)
    })
}

/// Which Claude model an API key asks; blank goes back to the default.
pub fn save_voice_model(root: &Path, model: Option<String>) -> Result<(), AppSettingsError> {
    let model = model
        .map(|model| model.trim().to_string())
        .filter(|model| !model.is_empty());
    update_settings(root, move |settings| settings.voice_model = model)
}

/// Who judges voice answers.
pub fn save_voice_judge(root: &Path, judge: JudgeChoice) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.voice_judge = Some(judge))
}

/// How a World shown as a strip is placed.
pub fn save_strip(root: &Path, strip: StripSettings) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| settings.strip = strip)
}

/// Adds to the gentle pointers' record. It only ever grows (a pointer
/// shown stays shown, a thing used stays used), so writes that land out of
/// order still leave everything that was written.
pub fn save_hints(root: &Path, hints: HintSettings) -> Result<(), AppSettingsError> {
    update_settings(root, move |settings| {
        for (kept, new) in [
            (&mut settings.hints.shown, hints.shown),
            (&mut settings.hints.used, hints.used),
        ] {
            for name in new {
                if !kept.contains(&name) {
                    kept.push(name);
                }
            }
            kept.sort();
        }
    })
}

fn update_settings(
    root: &Path,
    update: impl FnOnce(&mut AppSettings),
) -> Result<(), AppSettingsError> {
    let _guard = SETTINGS_UPDATE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut settings = match load(root) {
        Ok(settings) => settings,
        // A file that cannot be read is a disk's trouble, and may pass.
        Err(error @ AppSettingsError::Io(_)) => return Err(error),
        // One that can be read but not understood (damaged, or a later
        // app's) never will be, and would refuse every change from now on:
        // it is set aside, whole, and settings start again.
        Err(_) => {
            set_settings_aside(root)?;
            AppSettings::first_launch()
        }
    };
    update(&mut settings);
    save(root, &settings)
}

/// Moves a settings file this app cannot use beside itself, under a name
/// nothing holds yet, so nothing of it is lost.
fn set_settings_aside(root: &Path) -> Result<(), AppSettingsError> {
    let path = settings_path(root);
    let aside = (1_u32..)
        .map(|n| root.join(format!("{SETTINGS_FILE_NAME}.unreadable-{n}")))
        .find(|aside| !aside.exists())
        .expect("a free name");
    fs::rename(&path, &aside).map_err(|error| {
        AppSettingsError::Io(format!(
            "World Machine could not set aside the settings at {}: {error}",
            path.display()
        ))
    })
}

fn write_temporary_settings(temp: &Path, payload: &[u8]) -> Result<(), AppSettingsError> {
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(temp)
        .map_err(|error| {
            AppSettingsError::Io(format!(
                "World Machine could not write temporary settings {}: {error}",
                temp.display()
            ))
        })?;
    file.write_all(payload).map_err(|error| {
        AppSettingsError::Io(format!(
            "World Machine could not write temporary settings {}: {error}",
            temp.display()
        ))
    })?;
    file.write_all(b"\n").map_err(|error| {
        AppSettingsError::Io(format!(
            "World Machine could not finish temporary settings {}: {error}",
            temp.display()
        ))
    })?;
    file.sync_all().map_err(|error| {
        AppSettingsError::Io(format!(
            "World Machine could not sync temporary settings {}: {error}",
            temp.display()
        ))
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Barrier};
    use std::thread;
    use std::time::{SystemTime, UNIX_EPOCH};

    static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(1);

    /// `path`, written as on unix, made absolute on this system (on Windows
    /// a path needs a drive to be absolute).
    fn abs(path: &str) -> PathBuf {
        if cfg!(windows) {
            PathBuf::from(format!("C:{}", path.replace('/', "\\")))
        } else {
            PathBuf::from(path)
        }
    }

    struct Fixture {
        root: PathBuf,
    }

    impl Fixture {
        fn new() -> Self {
            let nonce = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos();
            let sequence = TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed);
            Self {
                root: std::env::temp_dir().join(format!(
                    "world-machine-app-settings-{}-{nonce}-{sequence}",
                    std::process::id()
                )),
            }
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    #[test]
    fn absent_file_loads_defaults() {
        let fixture = Fixture::new();
        assert_eq!(load(&fixture.root).unwrap(), AppSettings::first_launch());
    }

    #[test]
    fn a_new_install_hears_its_world_gently_and_an_old_one_keeps_its_quiet() {
        let fixture = Fixture::new();
        let fresh = load(&fixture.root).unwrap();
        assert!(fresh.ambient_sound);
        for channel in crate::ambience::Channel::ALL {
            let level = fresh.sound_level(channel);
            assert!(
                level > 0 && level < channel.default_level(),
                "{channel:?} at {level}"
            );
        }
        // The first thing a new player changes keeps the sound on.
        save_language(&fixture.root, Some("en".into())).unwrap();
        assert!(load(&fixture.root).unwrap().ambient_sound);
        // Someone who had a settings file with sound off keeps it off.
        let old = Fixture::new();
        save(&old.root, &AppSettings::empty()).unwrap();
        assert!(!load(&old.root).unwrap().ambient_sound);
        // And turning it off sticks.
        save_ambient_sound(&fixture.root, false).unwrap();
        assert!(!load(&fixture.root).unwrap().ambient_sound);
    }

    #[test]
    fn save_load_round_trip() {
        let fixture = Fixture::new();
        let settings = AppSettings {
            version: SETTINGS_VERSION,
            pi_program: Some(abs("/usr/local/bin/pi")),
            world_voice: false,
            world_voice_source: None,
            voice_model: None,
            voice_judge: None,
            ambient_sound: false,
            sound_levels: Default::default(),
            language: None,
            text_scale: None,
            increase_contrast: None,
            developer: false,
            play_freely: true,
            strip: StripSettings::default(),
            hints: HintSettings {
                shown: vec!["hands".into()],
                used: vec!["zoom".into()],
            },
            master_volume: Some(40),
            frame_rate: Some(FrameRate::Display),
            battery_saver: true,
            reduce_motion: Some(true),
            crash_reports: CrashReports::Never,
        };
        save(&fixture.root, &settings).unwrap();
        assert_eq!(load(&fixture.root).unwrap(), settings);
    }

    /// 1.0 P6: every new setting starts where a player expects, is left out
    /// of the file while it is, survives being written down through its own
    /// save, and changes nothing else.
    #[test]
    fn the_p6_settings_start_sensibly_and_round_trip() {
        const NEW_FIELDS: [&str; 5] = [
            "master_volume",
            "frame_rate",
            "battery_saver",
            "reduce_motion",
            "crash_reports",
        ];
        let fixture = Fixture::new();
        let root = &fixture.root;
        let fresh = load(root).unwrap();
        assert_eq!(fresh.master_level(), 100, "master volume");
        assert_eq!(fresh.frame_rate(), FrameRate::Sixty);
        assert_eq!(fresh.frame_cap(), Some(60));
        assert!(!fresh.battery_saver);
        assert_eq!(fresh.increase_contrast, None, "contrast follows the system");
        assert_eq!(fresh.reduce_motion, None, "motion follows the system");
        assert_eq!(fresh.crash_reports, CrashReports::Ask);
        assert!(!fresh.world_voice, "the AI voice is off");
        save(root, &AppSettings::empty()).unwrap();
        let written = fs::read_to_string(settings_path(root)).unwrap();
        for field in NEW_FIELDS {
            assert!(!written.contains(field), "{field} in {written}");
        }

        save_master_volume(root, 35).unwrap();
        save_frame_rate(root, FrameRate::Thirty).unwrap();
        save_battery_saver(root, true).unwrap();
        save_reduce_motion(root, Some(true)).unwrap();
        save_crash_reports(root, CrashReports::Never).unwrap();
        save_text_scale(root, 150).unwrap();
        save_increase_contrast(root, Some(true)).unwrap();
        let kept = load(root).unwrap();
        assert_eq!(kept.master_level(), 35);
        assert_eq!(kept.frame_rate(), FrameRate::Thirty);
        assert!(kept.battery_saver);
        assert_eq!(kept.reduce_motion, Some(true));
        assert_eq!(kept.crash_reports, CrashReports::Never);
        assert_eq!(kept.text_scale, Some(150));
        assert_eq!(kept.increase_contrast, Some(true));
        let written = fs::read_to_string(settings_path(root)).unwrap();
        assert!(written.contains("\"frame_rate\": \"thirty\""), "{written}");
        assert!(
            written.contains("\"crash_reports\": \"never\""),
            "{written}"
        );

        // Back to where they started, and out of the file again.
        save_master_volume(root, 100).unwrap();
        save_frame_rate(root, FrameRate::Sixty).unwrap();
        save_battery_saver(root, false).unwrap();
        save_reduce_motion(root, None).unwrap();
        save_crash_reports(root, CrashReports::Ask).unwrap();
        let written = fs::read_to_string(settings_path(root)).unwrap();
        for field in NEW_FIELDS {
            assert!(!written.contains(field), "{field} in {written}");
        }
        assert_eq!(
            load(root).unwrap().text_scale,
            Some(150),
            "nothing else changed"
        );
    }

    #[test]
    fn the_battery_saver_caps_every_rate_at_thirty() {
        let mut settings = AppSettings::empty();
        for (rate, cap) in [
            (FrameRate::Thirty, Some(30)),
            (FrameRate::Sixty, Some(60)),
            (FrameRate::Display, None),
        ] {
            settings.frame_rate = Some(rate);
            settings.battery_saver = false;
            assert_eq!(settings.frame_cap(), cap, "{rate:?}");
            settings.battery_saver = true;
            assert_eq!(settings.frame_cap(), Some(30), "{rate:?} on battery");
        }
    }

    /// Play freely (1.0 P2) is off for a new install and for a file written
    /// before it existed, kept once turned on, and left out of the file
    /// while off, so a file that never had it reads as it did.
    #[test]
    fn play_freely_is_off_until_chosen_and_kept_once_it_is() {
        let fixture = Fixture::new();
        assert!(!load(&fixture.root).unwrap().play_freely, "a new install");
        save(&fixture.root, &AppSettings::empty()).unwrap();
        let written = fs::read_to_string(settings_path(&fixture.root)).unwrap();
        assert!(!written.contains("play_freely"), "{written}");
        fs::write(
            settings_path(&fixture.root),
            r#"{"version":1,"developer":true}"#,
        )
        .unwrap();
        assert!(!load(&fixture.root).unwrap().play_freely, "an older file");
        save_play_freely(&fixture.root, true).unwrap();
        let loaded = load(&fixture.root).unwrap();
        assert!(loaded.play_freely);
        assert!(loaded.developer, "nothing else changed");
        save_play_freely(&fixture.root, false).unwrap();
        assert!(!load(&fixture.root).unwrap().play_freely);
        let written = fs::read_to_string(settings_path(&fixture.root)).unwrap();
        assert!(!written.contains("play_freely"), "{written}");
    }

    #[test]
    fn damaged_settings_are_set_aside_and_changes_are_kept_again() {
        let fixture = Fixture::new();
        fs::create_dir_all(&fixture.root).unwrap();
        let path = settings_path(&fixture.root);
        // Cut short, emptied, and not text at all: each kept, none lost.
        let damaged: [&[u8]; 3] = [b"{not-json", b"", &[0xff, 0xfe, 0x00]];
        for (n, contents) in damaged.iter().enumerate() {
            fs::write(&path, contents).unwrap();
            save_text_scale(&fixture.root, 150).unwrap();
            assert_eq!(load(&fixture.root).unwrap().text_scale, Some(150));
            let aside = fixture
                .root
                .join(format!("{SETTINGS_FILE_NAME}.unreadable-{}", n + 1));
            assert_eq!(&fs::read(aside).unwrap(), contents);
        }
    }

    #[test]
    fn unsupported_version_is_rejected_without_data_loss() {
        let fixture = Fixture::new();
        fs::create_dir_all(&fixture.root).unwrap();
        let path = settings_path(&fixture.root);
        let contents = r#"{"version":2,"pi_program":null}"#;
        fs::write(&path, contents).unwrap();
        assert!(matches!(
            load(&fixture.root),
            Err(AppSettingsError::UnsupportedVersion(2))
        ));
        assert_eq!(fs::read_to_string(&path).unwrap(), contents);
        // A change made here starts this app's own, and keeps the later one's.
        save_developer(&fixture.root, true).unwrap();
        assert!(load(&fixture.root).unwrap().developer);
        let aside = fixture
            .root
            .join(format!("{SETTINGS_FILE_NAME}.unreadable-1"));
        assert_eq!(fs::read_to_string(aside).unwrap(), contents);
    }

    #[test]
    fn relative_paths_are_rejected() {
        let mut settings = AppSettings::empty();
        settings.pi_program = Some(PathBuf::from("bin/pi"));
        assert!(matches!(
            settings.validate(),
            Err(AppSettingsError::InvalidPath { .. })
        ));
    }

    #[test]
    fn a_settings_file_from_an_older_app_still_reads() {
        // Fields an older app wrote, such as its analyst runtime paths, are
        // ignored rather than costing somebody their settings.
        let fixture = Fixture::new();
        fs::create_dir_all(&fixture.root).unwrap();
        fs::write(
            settings_path(&fixture.root),
            format!(
                r#"{{"version":1,"node_program":{},"pi_program":{},"provider":"x"}}"#,
                serde_json::to_string(&abs("/saved/node")).unwrap(),
                serde_json::to_string(&abs("/saved/pi")).unwrap(),
            ),
        )
        .unwrap();
        let loaded = load(&fixture.root).unwrap();
        assert_eq!(loaded.pi_program, Some(abs("/saved/pi")));
        assert!(
            !loaded.world_voice,
            "a voice nobody asked for was switched on"
        );
    }

    #[test]
    fn the_judge_is_the_keys_cloud_model_unless_chosen_otherwise() {
        let mut settings = AppSettings::empty();
        let key = || Some("sk-ant-test".to_string());
        assert_eq!(settings.configured_judge(key()), None, "voice off");
        settings.world_voice = true;
        assert_eq!(
            settings.configured_judge(key()),
            Some(ConfiguredJudge::Key("sk-ant-test".into()))
        );
        assert_eq!(settings.configured_judge(None), None);
        assert_eq!(settings.judge_choice(false), JudgeChoice::Off);
        settings.voice_judge = Some(JudgeChoice::Off);
        assert_eq!(settings.configured_judge(key()), None);
        settings.voice_judge = Some(JudgeChoice::OnDevice);
        assert_eq!(
            settings.configured_judge(None),
            Some(ConfiguredJudge::OnDevice)
        );
        settings.voice_judge = Some(JudgeChoice::Cloud);
        assert_eq!(settings.configured_judge(Some("  ".into())), None);
        // Absent from a file that never chose one.
        let json = serde_json::to_string(&AppSettings::empty()).unwrap();
        assert!(!json.contains("voice_judge"));
        settings.voice_judge = Some(JudgeChoice::OnDevice);
        assert!(serde_json::to_string(&settings)
            .unwrap()
            .contains("\"voice_judge\":\"on-device\""));
    }

    #[test]
    fn a_voice_needs_both_a_switch_and_something_behind_it() {
        // Any half missing means there is nothing to tell a World, so the app
        // passes it nothing and the World reads as it always has.
        let mut settings = AppSettings::empty();
        assert_eq!(settings.configured_voice(None), None);

        settings.world_voice = true;
        assert_eq!(
            settings.configured_voice(None),
            None,
            "a voice was claimed with nothing to write with"
        );

        settings.pi_program = Some(abs("/saved/pi"));
        assert_eq!(
            settings.configured_voice(None),
            Some(ConfiguredVoice::Program(
                abs("/saved/pi").display().to_string()
            )),
            "a settings file from before sources existed must keep using its program"
        );

        settings.world_voice = false;
        assert_eq!(
            settings.configured_voice(None),
            None,
            "a World was given a voice its observer had switched off"
        );
    }

    #[test]
    fn a_key_voice_is_the_stored_key_and_never_the_program() {
        let mut settings = AppSettings::empty();
        settings.world_voice = true;
        settings.world_voice_source = Some(VoiceSource::Key);
        settings.pi_program = Some(abs("/saved/pi"));

        assert_eq!(
            settings.configured_voice(None),
            None,
            "a key voice was claimed with no key stored"
        );
        assert_eq!(
            settings.configured_voice(Some("   ".into())),
            None,
            "whitespace was accepted as a key"
        );
        assert_eq!(
            settings.configured_voice(Some("sk-ant-test".into())),
            Some(ConfiguredVoice::Key("sk-ant-test".to_string())),
            "the key voice fell back to the program that happens to be configured"
        );
    }

    #[test]
    fn the_way_a_voice_reaches_a_model_survives_being_written_down() {
        let fixture = Fixture::new();
        save_pi_program(&fixture.root, abs("/saved/pi")).unwrap();
        assert_eq!(load(&fixture.root).unwrap().world_voice_source, None);

        save_world_voice_source(&fixture.root, VoiceSource::Key).unwrap();
        let stored = load(&fixture.root).unwrap();
        assert_eq!(stored.world_voice_source, Some(VoiceSource::Key));
        assert_eq!(
            stored.pi_program,
            Some(abs("/saved/pi")),
            "choosing a key threw away the program"
        );

        save_world_voice_source(&fixture.root, VoiceSource::Program).unwrap();
        assert_eq!(
            load(&fixture.root).unwrap().world_voice_source,
            Some(VoiceSource::Program)
        );
    }

    #[test]
    fn the_claude_model_and_the_on_device_voice_are_kept() {
        let fixture = Fixture::new();
        save(&fixture.root, &AppSettings::empty()).unwrap();
        let written = fs::read_to_string(settings_path(&fixture.root)).unwrap();
        assert!(!written.contains("voice_model"), "{written}");

        save_voice_model(&fixture.root, Some("  claude-opus-5-5 ".into())).unwrap();
        save_world_voice_source(&fixture.root, VoiceSource::OnDevice).unwrap();
        let stored = load(&fixture.root).unwrap();
        assert_eq!(stored.voice_model.as_deref(), Some("claude-opus-5-5"));
        assert_eq!(stored.world_voice_source, Some(VoiceSource::OnDevice));
        let written = fs::read_to_string(settings_path(&fixture.root)).unwrap();
        assert!(written.contains("\"on-device\""), "{written}");

        // The on-device voice needs nothing stored behind it.
        let mut on = stored.clone();
        on.world_voice = true;
        assert_eq!(on.configured_voice(None), Some(ConfiguredVoice::OnDevice));

        // Blank goes back to the default, and leaves no trace.
        save_voice_model(&fixture.root, Some("   ".into())).unwrap();
        assert_eq!(load(&fixture.root).unwrap().voice_model, None);
        save_voice_model(&fixture.root, Some("claude-sonnet-5".into())).unwrap();
        save_voice_model(&fixture.root, None).unwrap();
        assert_eq!(load(&fixture.root).unwrap().voice_model, None);
    }

    #[test]
    fn a_voice_is_off_until_it_is_turned_on_and_stays_where_it_is_put() {
        let fixture = Fixture::new();
        save_pi_program(&fixture.root, abs("/saved/pi")).unwrap();
        assert!(!load(&fixture.root).unwrap().world_voice);

        save_world_voice(&fixture.root, true).unwrap();
        let on = load(&fixture.root).unwrap();
        assert!(on.world_voice);
        assert_eq!(
            on.pi_program,
            Some(abs("/saved/pi")),
            "turning the voice on lost the program it needs"
        );

        save_world_voice(&fixture.root, false).unwrap();
        assert!(!load(&fixture.root).unwrap().world_voice);
        // Off is the default, so it leaves no trace in the file.
        let written = fs::read_to_string(settings_path(&fixture.root)).unwrap();
        assert!(!written.contains("world_voice"), "{written}");
    }

    #[test]
    fn concurrent_updates_do_not_drop_a_field() {
        let fixture = Fixture::new();
        let root = Arc::new(fixture.root.clone());
        let barrier = Arc::new(Barrier::new(3));

        let voice_root = Arc::clone(&root);
        let voice_barrier = Arc::clone(&barrier);
        let voice = thread::spawn(move || {
            voice_barrier.wait();
            save_world_voice(voice_root.as_ref(), true).unwrap();
        });

        let pi_root = Arc::clone(&root);
        let pi_barrier = Arc::clone(&barrier);
        let pi = thread::spawn(move || {
            pi_barrier.wait();
            save_pi_program(pi_root.as_ref(), abs("/concurrent/pi")).unwrap();
        });

        barrier.wait();
        voice.join().unwrap();
        pi.join().unwrap();

        let settings = load(root.as_ref()).unwrap();
        assert!(settings.world_voice);
        assert_eq!(settings.pi_program, Some(abs("/concurrent/pi")));
    }

    #[test]
    fn where_a_strip_goes_is_kept_and_left_out_until_chosen() {
        let fixture = Fixture::new();
        save(&fixture.root, &AppSettings::empty()).unwrap();
        let written = fs::read_to_string(settings_path(&fixture.root)).unwrap();
        assert!(!written.contains("strip"));
        let strip = StripSettings {
            top: true,
            always_on_top: true,
            display: Some("display-2".into()),
            edge: None,
        };
        save_strip(&fixture.root, strip.clone()).unwrap();
        assert_eq!(load(&fixture.root).unwrap().strip, strip);
        // Down a side, as a later version keeps it; and an older settings
        // file, with no edge, still reads.
        let side = StripSettings {
            edge: Some("left".into()),
            ..StripSettings::default()
        };
        save_strip(&fixture.root, side.clone()).unwrap();
        assert_eq!(load(&fixture.root).unwrap().strip, side);
        let older: StripSettings = serde_json::from_str(r#"{"top":true}"#).unwrap();
        assert!(older.top && older.edge.is_none());
    }

    #[test]
    fn the_hints_record_only_grows_and_is_left_out_until_there_is_one() {
        let fixture = Fixture::new();
        let root = &fixture.root;
        save(root, &AppSettings::empty()).unwrap();
        let written = fs::read_to_string(settings_path(root)).unwrap();
        assert!(!written.contains("hints"), "{written}");
        save_hints(
            root,
            HintSettings {
                shown: vec!["zoom".into(), "hands".into()],
                used: vec!["drawer".into()],
            },
        )
        .unwrap();
        // An older write landing late takes nothing away.
        save_hints(
            root,
            HintSettings {
                shown: vec!["hands".into()],
                used: Vec::new(),
            },
        )
        .unwrap();
        let hints = load(root).unwrap().hints;
        assert_eq!(hints.shown, vec!["hands".to_string(), "zoom".to_string()]);
        assert_eq!(hints.used, vec!["drawer".to_string()]);
    }

    #[test]
    fn save_replaces_target_without_leaving_temp_file() {
        let fixture = Fixture::new();
        let mut settings = AppSettings::empty();
        settings.pi_program = Some(abs("/first/pi"));
        save(&fixture.root, &settings).unwrap();
        settings.pi_program = Some(abs("/second/pi"));
        save(&fixture.root, &settings).unwrap();
        assert_eq!(load(&fixture.root).unwrap(), settings);
        let mut entries: Vec<_> = fs::read_dir(&fixture.root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        entries.sort();
        assert_eq!(entries, vec![SETTINGS_FILE_NAME]);
    }
}
