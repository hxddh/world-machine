//! The catalogs Pocket Universe is read with: the Systems' words, and its
//! own, which the app does not carry. Tiny Society is read with what the
//! app installs (`world_builtins::ZH_HANS`, `JA`), so a line it borrowed
//! from the other World would be found missing.
#![allow(dead_code)]

pub const POCKET_ZH_HANS: [&str; 2] = [
    world_builtins::ZH_HANS[0],
    include_str!("../../../../worlds/pocket-universe/locales/zh-Hans.tsv"),
];

pub const POCKET_JA: [&str; 2] = [
    world_builtins::JA[0],
    include_str!("../../../../worlds/pocket-universe/locales/ja.tsv"),
];

/// Every line Pocket Universe's residents can say of their own, in
/// Simplified Chinese.
pub fn pocket_zh_hans_voices() -> String {
    world_builtins::voice_lines(&POCKET_ZH_HANS, pocket_universe::voice_templates())
}

/// The same lines in Japanese.
pub fn pocket_ja_voices() -> String {
    world_builtins::voice_lines(&POCKET_JA, pocket_universe::voice_templates())
}

/// `catalogs` and `voices` as one.
pub fn catalog(catalogs: &[&str], voices: &str) -> world_i18n::Catalog {
    let mut catalog = catalogs
        .iter()
        .fold(world_i18n::Catalog::default(), |mut all, text| {
            all.extend(text);
            all
        });
    catalog.extend(voices);
    catalog
}
