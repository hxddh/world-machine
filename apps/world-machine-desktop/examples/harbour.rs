//! Writes a save some days on, for pictures and for trying things:
//! `cargo run -p world-machine-desktop --example harbour -- FOLDER DAYS LANGUAGE`.
//! Each day puts down whatever comes to something new, or else goes on for
//! longest. DAYS may be `last`, for the night the album is full. With only a
//! folder, it says how far the save there has come.

use harbour::cast::SPOTS;
use harbour::Harbour;
use world_machine_desktop::files::{Files, Settings};
use world_machine_desktop::invite;

fn main() {
    let mut asked = std::env::args().skip(1);
    let folder = asked.next().expect("a folder");
    let Some(days) = asked.next() else {
        let files = Files::new(folder.into());
        let harbour = files.harbour().expect("a save");
        println!("{} {}", harbour.day(), harbour.pages().len());
        return;
    };
    let days: usize = match days.as_str() {
        "last" => usize::MAX,
        days => days.parse().expect("a number, or last"),
    };
    let language = asked.next();
    std::fs::create_dir_all(&folder).expect("the folder can be made");
    let mut harbour = Harbour::new(20_260_420);
    let mut link = None;
    for _ in 0..days {
        let offer = harbour.offer().into_iter();
        let all = offer.flat_map(|thing| (0..SPOTS.len()).map(move |spot| (thing, spot)));
        let worth = |(thing, spot): &(usize, usize)| {
            let made = harbour.would(*thing, *spot);
            (made.scene.is_some(), made.links.len())
        };
        let (thing, spot) = all.max_by_key(worth).expect("three things come");
        harbour.put(thing, spot).expect("it can go anywhere");
        link = invite::address(&harbour);
        if days == usize::MAX && harbour.ends() {
            break;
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
        "day {}, {} pages, {}",
        harbour.day(),
        harbour.pages().len(),
        link.unwrap_or_default()
    );
}
