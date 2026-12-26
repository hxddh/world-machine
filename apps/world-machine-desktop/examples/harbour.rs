//! Writes a save some days on, for pictures and for trying things:
//! `cargo run -p world-machine-desktop --example harbour -- FOLDER DAYS LANGUAGE`.
//! Each day puts down whatever shows something new, or else a thing that is
//! still wanted somewhere. DAYS may be `last`, for the night the album is
//! full. With only a folder, it says how far the save there has come.

use harbour::cast::SPOTS;
use harbour::{scenes, Day, Harbour};
use world_machine_desktop::files::{Files, Settings};

fn main() {
    let mut asked = std::env::args().skip(1);
    let folder = asked.next().expect("a folder");
    let Some(days) = asked.next() else {
        let files = Files::new(folder.into());
        let harbour = files.harbour().expect("a save");
        let days = (harbour.season() - 1) * harbour::DAYS + harbour.day();
        println!("{days} {}", harbour.pages().len());
        return;
    };
    let days: usize = match days.as_str() {
        "last" => usize::MAX,
        days => days.parse().expect("a number, or last"),
    };
    let language = asked.next();
    std::fs::create_dir_all(&folder).expect("the folder can be made");
    let mut harbour = Harbour::new(20_260_420);
    let mut seen = 0;
    for _ in 0..days {
        if harbour.over() {
            if days == usize::MAX && harbour.ends() {
                break;
            }
            harbour.begin_season().expect("the next season begins");
            continue;
        }
        let choices: Vec<_> = harbour
            .offer()
            .into_iter()
            .flat_map(|thing| (0..SPOTS.len()).map(move |spot| (thing, spot)))
            .filter(|(thing, spot)| harbour.room(*spot, Some(*thing)))
            .collect();
        let shows = |(thing, spot): &&(usize, usize)| harbour.would(*thing, *spot).is_some();
        let comes = |(thing, spot): &&(usize, usize)| harbour.comes_of(*thing, *spot).is_some();
        let (thing, spot) = *choices
            .iter()
            .find(shows)
            .or_else(|| choices.iter().find(comes))
            .or_else(|| choices.iter().find(|choice| wanted(&harbour, **choice)))
            .unwrap_or(&choices[0]);
        if matches!(harbour.put(thing, spot), Ok(Day::Scene(_))) {
            seen += 1;
        }
        harbour.next_day().expect("the day ends");
    }
    let mut files = Files::new(folder.into());
    files.keep_harbour(&harbour);
    files.keep_settings(&Settings {
        language,
        ..Settings::default()
    });
    files.finish();
    println!(
        "season {}, day {}, {seen} scenes{}",
        harbour.season(),
        harbour.day(),
        if harbour.over() { ", over" } else { "" }
    );
}

/// Whether a scene still to come needs `thing` at `spot`.
fn wanted(harbour: &Harbour, (thing, spot): (usize, usize)) -> bool {
    scenes().iter().enumerate().any(|(index, scene)| {
        scene.things.contains(&thing)
            && scene.spot.is_none_or(|only| only == spot)
            && harbour.awaits(index)
    })
}
