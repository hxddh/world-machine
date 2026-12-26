//! What the app carries with it is whole: its type has every character it
//! shows, and its licences name every crate it is built from.

use harbour::cast::{RESIDENTS, SPOTS, THINGS};
use harbour::play::{perform, Stage};
use harbour::{scenes, small_talk, Tongue};
use skrifa::{FontRef, MetadataProvider};
use std::collections::BTreeSet;

const TYPE: [(Tongue, [&[u8]; 2]); 3] = [
    (
        Tongue::English,
        [
            include_bytes!("../fonts/WorldText-400.ttf"),
            include_bytes!("../fonts/WorldText-700.ttf"),
        ],
    ),
    (
        Tongue::Chinese,
        [
            include_bytes!("../fonts/WorldTextSC-400.ttf"),
            include_bytes!("../fonts/WorldTextSC-700.ttf"),
        ],
    ),
    (
        Tongue::Japanese,
        [
            include_bytes!("../fonts/WorldTextJA-400.ttf"),
            include_bytes!("../fonts/WorldTextJA-700.ttf"),
        ],
    ),
];

/// Everything the harbour can say in `tongue`.
fn said(tongue: Tongue) -> String {
    let mut all = String::new();
    let names = THINGS.iter().map(|thing| thing.name);
    let names = names.chain(SPOTS.iter().map(|spot| spot.name));
    for name in names.chain(RESIDENTS.iter().map(|who| who.name)) {
        all.push_str(name.of(tongue));
    }
    for thing in 0..THINGS.len() {
        for line in small_talk(thing) {
            all.push_str(line.of(tongue));
        }
    }
    for scene in scenes() {
        all.push_str(scene.title.of(tongue));
        all.push_str(scene.caption.of(tongue));
        let spot = scene.spot.unwrap_or(4);
        let stood: Vec<_> = scene.things.iter().map(|thing| (*thing, spot)).collect();
        let start = Stage::morning(&stood, &[]);
        let played = perform(scene, spot, scene.things[0], start, &stood).expect("it plays");
        for line in &played.lines {
            all.push_str(line.what.1.of(tongue));
        }
    }
    all
}

#[test]
fn the_type_has_every_character_that_is_shown() {
    for (tongue, faces) in TYPE {
        let mut wanted: BTreeSet<char> = said(tongue).chars().collect();
        wanted.retain(|letter| !letter.is_control());
        for face in faces {
            let face = FontRef::new(face).expect("the face can be read");
            let missing: String = wanted
                .iter()
                .filter(|letter| face.charmap().map(**letter).is_none())
                .collect();
            assert!(missing.is_empty(), "{tongue:?} has no {missing}");
        }
    }
}

/// The app's own words are in one file with every language's, so each of
/// them is only asked to be in some face.
#[test]
fn the_type_has_the_apps_own_words() {
    let faces = TYPE.map(|(_, faces)| FontRef::new(faces[0]).unwrap());
    let source = include_str!("../src/text.rs");
    let missing: String = source
        .chars()
        .filter(|letter| *letter as u32 > 0x2e00)
        .filter(|letter| {
            faces
                .iter()
                .all(|face| face.charmap().map(*letter).is_none())
        })
        .collect();
    assert!(missing.is_empty(), "no face has {missing}");
}

/// Every crate in Cargo.lock from outside is in the list the app shows, and
/// no other: `python3 scripts/generate-acknowledgements.py` writes it.
#[test]
fn every_crate_it_is_built_from_is_acknowledged() {
    let lock = include_str!("../../../Cargo.lock");
    let mut locked = BTreeSet::new();
    for package in lock.split("[[package]]").skip(1) {
        let field = |name: &str| {
            package
                .lines()
                .find_map(|line| line.strip_prefix(&format!("{name} = \"")))
                .map(|value| value.trim_end_matches('"').to_string())
        };
        if field("source").is_some() {
            locked.insert((field("name").unwrap(), field("version").unwrap()));
        }
    }
    let listed: BTreeSet<_> = include_str!("../acknowledgements.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut fields = line.split('\t').map(str::to_string);
            (fields.next().unwrap(), fields.next().unwrap())
        })
        .collect();
    let stale: Vec<_> = locked.symmetric_difference(&listed).collect();
    assert!(
        stale.is_empty(),
        "run scripts/generate-acknowledgements.py: {stale:?}"
    );
}
