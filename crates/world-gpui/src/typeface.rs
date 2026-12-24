//! The app's own type: a text face for what is read small, and a story
//! face for what somebody says or writes, bundled so a World looks the
//! same on every computer (made by `scripts/make-fonts.py`).
//!
//! Chinese and Japanese have one hand each, with the Latin letters in it;
//! both faces are that hand there, so a page never mixes two.

use std::borrow::Cow;

use gpui::{App, FontWeight, SharedString, Styled};
use world_i18n::Language;

const FILES: [&[u8]; 10] = [
    include_bytes!("../fonts/WorldText-400.ttf"),
    include_bytes!("../fonts/WorldText-500.ttf"),
    include_bytes!("../fonts/WorldText-700.ttf"),
    include_bytes!("../fonts/WorldStory-400.ttf"),
    include_bytes!("../fonts/WorldStory-400i.ttf"),
    include_bytes!("../fonts/WorldStory-700.ttf"),
    include_bytes!("../fonts/WorldTextSC-400.ttf"),
    include_bytes!("../fonts/WorldTextSC-700.ttf"),
    include_bytes!("../fonts/WorldTextJA-400.ttf"),
    include_bytes!("../fonts/WorldTextJA-700.ttf"),
];

/// Whose work the type is made from, and the licence it is used and given
/// on under, as the app must show it.
pub const LICENCE: &str = include_str!("../fonts/OFL.txt");

/// Gives the app its type. Asked once, before the first window; should a
/// system refuse the files, its own type stands in.
pub fn install(cx: &App) {
    let files = FILES.iter().map(|file| Cow::Borrowed(*file)).collect();
    if let Err(error) = cx.text_system().add_fonts(files) {
        eprintln!("world-machine: its type could not be loaded: {error}");
    }
}

/// The face for what is read small: labels, lists, buttons.
pub fn text() -> SharedString {
    match world_i18n::language() {
        Language::English => "World Text",
        Language::SimplifiedChinese => "World Text SC",
        Language::Japanese => "World Text JA",
    }
    .into()
}

/// The face for what is said, written or told, and for titles.
pub fn story() -> SharedString {
    match world_i18n::language() {
        Language::English => "World Story".into(),
        _ => text(),
    }
}

/// Setting an element in one of the two faces.
pub trait Typeset: Styled + Sized {
    /// In the text face: what every window's root is set in.
    fn in_text(self) -> Self {
        self.font_family(text())
    }

    /// In the story face.
    fn in_story(self) -> Self {
        self.font_family(story())
    }

    /// A title: the story face, bold, close-set.
    fn titled(self) -> Self {
        self.in_story().font_weight(FontWeight::BOLD)
    }
}

impl<E: Styled + Sized> Typeset for E {}

#[cfg(test)]
mod tests {
    use super::*;
    use skrifa::{string::StringId, MetadataProvider};

    fn covers(file: &[u8], text: &str) -> Vec<char> {
        let face = skrifa::FontRef::new(file).expect("a font").charmap();
        text.chars()
            .filter(|c| !c.is_whitespace() && !c.is_control() && *c != '\u{2060}')
            .filter(|c| face.map(*c).is_none())
            .collect()
    }

    /// Every character the app can show in a language is in that
    /// language's own hand, both weights.
    #[test]
    fn each_language_is_covered_whole() {
        // The app's own catalogs, the Systems', and those of every World
        // in the repository.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let worlds = std::fs::read_dir(root.join("worlds"))
            .unwrap()
            .map(|world| world.unwrap().path())
            .filter(|world| world.join("locales").is_dir())
            .collect::<Vec<_>>();
        assert!(worlds.len() >= 2);
        for (files, language) in [
            ([FILES[6], FILES[7]], "zh-Hans"),
            ([FILES[8], FILES[9]], "ja"),
        ] {
            let read = |at: std::path::PathBuf| std::fs::read_to_string(at).unwrap();
            let mut catalogs = vec![
                read(root.join(format!("crates/world-gpui/locales/{language}.tsv"))),
                read(root.join(format!(
                    "crates/world-builtins/locales/systems.{language}.tsv"
                ))),
            ];
            for world in &worlds {
                catalogs.push(read(world.join(format!("locales/{language}.tsv"))));
            }
            for file in files {
                let mut missing: Vec<char> = catalogs
                    .iter()
                    .flat_map(|catalog| catalog.lines())
                    .filter(|line| !line.starts_with('#'))
                    .filter_map(|line| line.split_once('\t'))
                    .flat_map(|(_, shown)| covers(file, shown))
                    .collect();
                missing.sort();
                missing.dedup();
                assert!(
                    missing
                        .iter()
                        .all(|c| !c.is_alphabetic() && *c < '\u{3000}'),
                    "run scripts/make-fonts.py: {missing:?}"
                );
            }
        }
    }

    #[test]
    fn every_face_goes_by_the_name_it_is_asked_for() {
        let names: Vec<String> = FILES
            .iter()
            .map(|file| {
                let face = skrifa::FontRef::new(file).unwrap();
                let name = face
                    .localized_strings(StringId::TYPOGRAPHIC_FAMILY_NAME)
                    .next()
                    .map(|name| name.to_string());
                name.expect("a family name")
            })
            .collect();
        for language in Language::ALL {
            world_i18n::set_thread_language(Some(language));
            for family in [text(), story()] {
                assert!(names.iter().any(|name| *name == *family), "{family}");
            }
        }
        world_i18n::set_thread_language(None);
    }
}
