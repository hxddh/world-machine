//! One game in one page.

use crate::strokes;
use harbour::cast::{HIGH, SPOTS, THINGS, WIDE};
use harbour::play::{Part, Sound};
use harbour::{scenes, Harbour, Tongue, DAYS, SEASONS};
use serde_json::{json, Value};
use world_machine_desktop::album::{self, Picture};
use world_machine_desktop::bottle;
use world_machine_desktop::film::Film;
use world_machine_desktop::game::{Game, Phase};
use world_machine_desktop::table::{Fit, Table};
use world_machine_desktop::{hearing, text};
use world_paint::Pen;
use world_sound::{Command, Engine};

/// How wide a moving picture is.
const FILM: u32 = 600;

pub struct App {
    pub table: Table,
    pub tongue: Tongue,
    size: (f32, f32),
    /// Where the middle of a narrow window is, along the harbour.
    pan: f32,
    /// Where the harbour itself was taken hold of, and where it was then.
    grab: Option<(f32, f32)>,
    finger: (f32, f32),
    covered: bool,
    pub sound: Sounding,
    film: Option<Film>,
    /// What the page is about to read.
    pub told: String,
    pub floats: Vec<f32>,
    pub bytes: Vec<u8>,
}

/// What is heard, made here and played by the page. It outlives a game that
/// is started over.
#[derive(Default)]
pub struct Sounding {
    engine: Option<Engine>,
    rate: f32,
    turn: u32,
}

/// What a finger or a mouse did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Touch {
    Down,
    Moved,
    Up,
    Lost,
}

impl App {
    /// The game `save` tells of, or a new one.
    pub fn new(seed: u64, save: &str, tongue: Tongue, calm: bool) -> Self {
        let harbour = world_persistence::read(save)
            .ok()
            .map(Harbour::from_world)
            .filter(Harbour::is_whole)
            .unwrap_or_else(|| Harbour::new(seed));
        let mut app = Self {
            table: Table::new(Game::new(harbour), calm),
            tongue,
            size: (1280.0, 800.0),
            pan: 700.0,
            grab: None,
            finger: (0.0, 0.0),
            covered: false,
            sound: Sounding::default(),
            film: None,
            told: String::new(),
            floats: Vec::new(),
            bytes: Vec::new(),
        };
        app.resize((1280.0, 800.0));
        app
    }

    pub fn resize(&mut self, size: (f32, f32)) {
        self.size = size;
        self.go(self.pan);
        let narrow = self.whole().narrow();
        self.table.reach = if narrow { 104.0 } else { 86.0 };
    }

    pub fn size(&self) -> (f32, f32) {
        self.size
    }

    fn whole(&self) -> Fit {
        Fit::part(self.size.0, self.size.1, self.pan)
    }

    /// Shows another part of the harbour, if it is not all in sight.
    fn go(&mut self, pan: f32) {
        self.pan = pan;
        let whole = self.whole();
        if whole.narrow() {
            self.pan = (whole.left + whole.right) / 2.0;
            self.table.middle = self.pan;
        } else {
            self.table.middle = 750.0;
        }
    }

    pub fn cover(&mut self, covered: bool) {
        self.covered = covered;
        self.table.let_go();
        self.film = None;
    }

    // ---- the hand ----

    /// A finger hides what is under it, so what it holds is held above it.
    pub fn touch(&mut self, touch: Touch, on: (f32, f32), finger: bool) {
        self.finger = on;
        let view = self.table.view(self.whole());
        let at = view.in_harbour(on);
        match touch {
            Touch::Down => {
                if !self.table.press(at, on) {
                    self.grab = Some((on.0, self.pan));
                }
            }
            Touch::Moved => {
                if let Some((from, pan)) = self.grab {
                    self.go(pan - (on.0 - from) / view.scale);
                }
                let lift = if finger { 46.0 / view.scale } else { 0.0 };
                self.table.moved(at, on, lift);
            }
            Touch::Up => {
                self.grab = None;
                self.table.lifted();
            }
            Touch::Lost => {
                self.grab = None;
                self.table.let_go();
            }
        }
    }

    /// A number takes a thing; the rest are the page's own (`game.js`).
    pub fn key(&mut self, key: u32) {
        match key {
            1..=9 => self.table.take_number(key as usize - 1),
            10 => self.table.turn_to(-1),
            11 => self.table.turn_to(1),
            12 if self.table.target.is_some() => self.table.drop_here(),
            12 => self.table.game.go_on(),
            13 => self.table.let_go(),
            _ => {}
        }
        if let (1..=11, Some(spot)) = (key, self.table.target) {
            self.go(SPOTS[spot].x);
        }
    }

    /// What the hand holds near an edge brings more of the quay in.
    fn edge(&mut self, seconds: f32) {
        let dragged = self
            .table
            .held
            .is_some_and(|held| held.down && held.dragged);
        let edge = self.size.0 * 0.16;
        let by = (self.finger.0 - self.size.0 + edge).max(0.0) - (edge - self.finger.0).max(0.0);
        if !dragged || by == 0.0 || !self.whole().narrow() {
            return;
        }
        self.go(self.pan + by / edge * 620.0 * seconds);
        let (x, _) = self.whole().in_harbour(self.finger);
        if let Some(held) = &mut self.table.held {
            held.at.0 = x;
        }
        self.table.aim();
    }

    // ---- time ----

    pub fn tick(&mut self, seconds: f32) {
        let whole = self.whole();
        for sound in self.table.tick(seconds, whole) {
            match sound {
                Sound::Once(name) => self.sound.noise(name),
                Sound::Music(_) => {}
                Sound::Speak(who, syllables) => {
                    let frame = self.table.game.frame();
                    let place = hearing::place(frame.stage.get(who).get(Part::X));
                    let voice = hearing::voice(who);
                    self.sound.make(|turn, rate| {
                        let turn = (turn % 3) as u8;
                        let samples = world_sound::babble(voice, syllables, turn, rate);
                        Some(Command::Say { samples, place })
                    });
                }
            }
        }
        for name in self.table.take_noises() {
            self.sound.noise(name);
        }
        if let Some((_, (x, _))) = self.table.aimed(whole) {
            // A narrow window is where the scene was when it is over.
            self.go(self.pan + (x - self.pan) * (1.0 - (-2.6 * seconds).exp()));
        } else {
            self.edge(seconds);
        }
        let game = &self.table.game;
        let night = game.frame().stage.night > 0.5;
        let scene = hearing::scene(game.season(), night, self.table.music);
        self.sound.apply(Command::Scene(Some(scene)));
        let whole = self.whole();
        let sides = if whole.narrow() {
            (0.0, WIDE, whole.foot)
        } else {
            (whole.left, whole.right, whole.foot)
        };
        let pen = self.table.moving(sides, self.covered);
        strokes::write(&pen.ops, self.table.view(whole), &mut self.floats);
    }

    /// The place that stands still, by day or by `night`.
    pub fn place(&mut self, night: bool, (left, top, right, foot): (f32, f32, f32, f32)) {
        let mut pen = Pen::new();
        harbour_art::place(
            &mut pen,
            self.table.game.season(),
            night,
            left.min(-60.0),
            right.max(WIDE + 60.0),
            top.min(0.0),
            foot.max(HIGH),
        );
        let part = Fit {
            scale: 1.0,
            left,
            top,
            right,
            foot,
        };
        strokes::write(&pen.ops, part, &mut self.floats);
    }

    // ---- what the page puts in words ----

    pub fn state(&self) -> Value {
        let (tongue, game) = (self.tongue, &self.table.game);
        let harbour = game.harbour();
        let whole = self.whole();
        let view = self.table.view(whole);
        let mut labels = Vec::new();
        if game.open() {
            for (index, thing) in harbour.offer().into_iter().enumerate() {
                let (x, y) = view.on_screen((self.table.raft(index, 0.0).0, 896.0));
                let dim = self.table.held.is_some_and(|held| held.thing == thing);
                let name = THINGS[thing].name.of(tongue);
                labels.push(json!({"x": x, "y": y, "words": name, "dim": dim}));
            }
            if let Some(held) = self.table.held {
                if let Some(spot) = self.table.target {
                    let spot = &SPOTS[spot];
                    let (x, y) = view.on_screen((spot.x, spot.y + 24.0));
                    let name = spot.name.of(tongue);
                    labels.push(json!({"x": x, "y": y, "words": name, "red": true}));
                } else if self.table.stands(held.thing).is_some() {
                    let (_, y) = view.on_screen((0.0, 846.0));
                    let (words, red) = (text::SEA.of(tongue), self.table.over_sea(&held));
                    labels
                        .push(json!({"x": self.size.0 / 2.0, "y": y, "words": words, "red": red}));
                }
            }
        }
        let frame = game.frame();
        let lines: Vec<_> = frame
            .lines
            .iter()
            .map(|line| {
                let (who, words) = line.what;
                let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
                let (x, y) = view.on_screen((x, y - 12.0));
                json!({"x": x, "y": y, "words": words.of(tongue)})
            })
            .collect();
        let (phase, scene) = match game.phase() {
            Phase::Morning => ("morning", None),
            Phase::Scene(scene) => ("scene", Some(*scene)),
            Phase::Quiet => ("quiet", None),
            Phase::Page(scene) => ("page", Some(*scene)),
            Phase::Dusk => ("dusk", None),
            Phase::Dawn => ("dawn", None),
            Phase::Last => ("last", None),
            Phase::Over => ("over", None),
            Phase::Again(scene) => ("again", Some(*scene)),
            Phase::Sent(scene) if game.read_out() => ("read", Some(*scene)),
            Phase::Sent(scene) => ("sent", Some(*scene)),
        };
        let (season, day) = text::today(tongue, harbour.season(), harbour.day());
        let box_of = |fit: Fit| [fit.left, fit.top, fit.right, fit.foot, fit.scale];
        // Painted once for all of the harbour, however little is in sight.
        let around = Fit {
            left: whole.left.min(0.0),
            top: whole.top.min(0.0),
            right: whole.right.max(WIDE),
            foot: whole.foot.max(HIGH),
            ..whole
        };
        let near = self.table.aimed(whole);
        json!({
            "phase": phase,
            "scene": scene,
            "corner": [season, day],
            "count": text::count(tongue, harbour.pages().len()),
            "season": game.season() as usize,
            "night": frame.stage.night,
            "labels": labels,
            "lines": lines,
            "strip": self.table.strip(tongue),
            "view": box_of(view),
            "whole": box_of(around),
            "near": near.map(|(zoom, about)| box_of(whole.closer(zoom, about))),
            "held": self.table.held.is_some(),
        })
    }

    pub fn page(&self, scene: usize) -> Value {
        let (tongue, game) = (self.tongue, &self.table.game);
        if let Some(page) = game.page(scene) {
            let told = &scenes()[scene];
            let causes = game.harbour().because(scene);
            return json!({
                "seen": true,
                "title": told.title.of(tongue),
                "words": told.caption.of(tongue),
                "why": text::because(tongue, page.season, page.day, &causes),
                "elsewhere": text::elsewhere(tongue, scene),
                "bottle": bottle::name(&page),
            });
        }
        let later = !game.harbour().awaits(scene);
        let (title, words) = if later {
            (text::LATER_ON, "")
        } else {
            (text::UNSEEN, text::clue(tongue, scene))
        };
        json!({"seen": false, "later": later, "title": title.of(tongue), "words": words})
    }

    /// What is under a scene a friend has sent.
    pub fn friends_page(&self, scene: usize) -> Value {
        let (tongue, told) = (self.tongue, &scenes()[scene]);
        json!({
            "title": told.title.of(tongue),
            "words": told.caption.of(tongue),
            "why": text::FROM_A_FRIEND.of(tongue),
        })
    }

    /// What the season's picture, the year's, or the last one says under it.
    pub fn ending(&self) -> Value {
        let (tongue, harbour) = (self.tongue, self.table.game.harbour());
        let (season, seen) = (harbour.season(), harbour.pages().len());
        let new = |seasons| album::new_in(harbour, seasons);
        let ((title, words), next) = if harbour.ends() {
            let days = (season - 1) * DAYS + harbour.day();
            (text::last(tongue, days), text::STAY)
        } else if harbour.year_ends() {
            let told = text::year(tongue, season / SEASONS, new(SEASONS), seen);
            (told, text::ANOTHER_YEAR)
        } else {
            (
                text::ending(tongue, season, new(1), seen),
                text::NEXT_SEASON,
            )
        };
        json!({
            "title": title,
            "words": words,
            "next": next.of(tongue),
            "over": harbour.ends() || harbour.year_ends(),
        })
    }

    /// The words on the page's own buttons.
    pub fn words(&self) -> Value {
        let of = |words: harbour::Words| words.of(self.tongue);
        json!({
            "title": of(text::TITLE), "licences": of(text::LICENCES), "album": of(text::ALBUM), "settings": of(text::SETTINGS), "back": of(text::BACK),
            "next": of(text::NEXT_DAY), "skip": of(text::SKIP), "again": of(text::AGAIN),
            "over": of(text::START_OVER), "yes": of(text::YES_START_OVER),
            "cancel": of(text::CANCEL), "close": of(text::CLOSE), "note": of(text::ALBUM_NOTE),
            "language": of(text::LANGUAGE), "sound": of(text::SOUND), "music": of(text::MUSIC),
            "on": of(text::ON), "off": of(text::OFF), "toalbum": of(text::TO_ALBUM),
            "harbour": of(text::HARBOUR), "moving": of(text::SAVE_MOVING),
            "send": of(text::SEND), "bottle": of(text::BOTTLE), "bottled": of(text::BOTTLED),
            "yours": of(text::YOUR_HARBOUR),
            "home": of(text::HOME_SCREEN), "add": of(text::ADD), "how": of(text::HOME_SCREEN_HOW),
        })
    }

    // ---- pictures ----

    /// Paints a page's picture, or the season's when there is no such page,
    /// as red, green, blue and alpha.
    pub fn picture(&mut self, scene: Option<usize>, width: u32, height: u32) {
        let harbour = self.table.game.harbour();
        let picture = match scene {
            Some(scene) => Picture::of(harbour, scene),
            None => Picture::season(harbour),
        };
        self.bytes = picture.paint(width, height).take();
        // A page wants colours that are not dimmed by how clear they are.
        for dot in self.bytes.as_chunks_mut::<4>().0 {
            let clear = u32::from(dot[3]);
            if clear != 0 && clear != 255 {
                for part in &mut dot[..3] {
                    *part = (u32::from(*part) * 255 / clear).min(255) as u8;
                }
            }
        }
    }

    /// Begins a page's moving picture, its words in `letters`.
    pub fn film(&mut self, scene: usize, letters: Vec<u8>) {
        let page = self.table.game.page(scene);
        self.film = page.and_then(|page| Film::new(&page, self.tongue, letters, FILM).ok());
    }

    /// Makes the next of its pictures, and says how much of it is made; less
    /// than nothing if it cannot be. The finished file is in `bytes`.
    pub fn roll(&mut self) -> f32 {
        let Some(mut film) = self.film.take() else {
            return -1.0;
        };
        match film.step() {
            Ok(true) => {
                let done = film.done();
                self.film = Some(film);
                done
            }
            Ok(false) => film.finish().map_or(-1.0, |file| {
                self.bytes = file;
                1.0
            }),
            Err(_) => -1.0,
        }
    }
}

impl Sounding {
    /// Begins to be heard at `rate`, or changes how loud it is.
    pub fn listen(&mut self, rate: f32, sound: bool, music: bool) {
        if self.engine.is_none() {
            self.rate = rate;
            self.engine = Some(Engine::new(rate, 7));
        }
        self.apply(Command::Levels(hearing::levels(sound, music)));
    }

    /// The next of what is heard, left and right in turn.
    pub fn hear(&mut self, out: &mut [f32]) {
        out.fill(0.0);
        if let Some(engine) = &mut self.engine {
            engine.render(out);
        }
    }

    fn apply(&mut self, command: Command) {
        if let Some(engine) = &mut self.engine {
            engine.apply(command);
        }
    }

    fn noise(&mut self, name: &str) {
        self.make(|turn, rate| {
            let samples = world_sound::effect(name, turn, rate)?;
            Some(Command::Noise {
                samples,
                place: 0.0,
            })
        });
    }

    fn make(&mut self, make: impl FnOnce(u32, f32) -> Option<Command>) {
        self.turn += 1;
        // Nothing can be made before the page says how fast it plays.
        if self.engine.is_some() {
            if let Some(command) = make(self.turn, self.rate) {
                self.apply(command);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(app: &App, key: &str) -> Value {
        app.state()[key].clone()
    }

    /// A day on a telephone: a raft is touched, dragged up to a spot, and
    /// what comes of it is told, page and all.
    #[test]
    fn a_day_is_played_with_a_finger() {
        let mut app = App::new(3, "", Tongue::Chinese, true);
        app.resize((390.0, 844.0));
        app.tick(0.1);
        assert!(!app.floats.is_empty());
        let label = |app: &App, index: usize| {
            let labels = read(app, "labels");
            let at = |key: &str| labels[index][key].as_f64().unwrap() as f32;
            (at("x"), at("y"))
        };
        let raft = label(&app, 1);
        app.touch(Touch::Down, (raft.0, raft.1 - 30.0), true);
        assert_eq!(read(&app, "held"), json!(true));
        app.key(11);
        let there = label(&app, 3);
        app.touch(Touch::Moved, (there.0, there.1 + 20.0), true);
        assert_eq!(read(&app, "labels")[3]["red"], json!(true));
        app.touch(Touch::Up, there, true);
        assert!(app.table.game.harbour().done());
        assert!(app.table.game.take_unsaved());
        for _ in 0..600 {
            app.tick(0.1);
            if read(&app, "phase") == "page" {
                app.table.game.go_on();
            }
        }
        assert_eq!(read(&app, "phase"), "morning");
        let save = world_persistence::write(app.table.game.harbour().world());
        let again = App::new(9, &save, Tongue::English, true);
        assert_eq!(
            again.table.game.harbour().day(),
            app.table.game.harbour().day()
        );
        assert_eq!(read(&again, "count"), "Album 1/156");
    }

    /// The part of the harbour in sight is dragged along, and no further
    /// than there is.
    #[test]
    fn a_narrow_page_is_dragged_along_the_quay() {
        let mut app = App::new(3, "", Tongue::English, true);
        app.resize((390.0, 844.0));
        app.touch(Touch::Down, (300.0, 40.0), true);
        app.touch(Touch::Moved, (100.0, 40.0), true);
        let left = app.whole().left;
        assert!(left > 500.0, "{left}");
        app.touch(Touch::Moved, (-4000.0, 40.0), true);
        assert!((app.whole().right - WIDE).abs() < 1.0);
        app.touch(Touch::Up, (0.0, 40.0), true);
        assert!(app.table.game.open());
    }

    #[test]
    fn a_page_becomes_a_moving_picture() {
        let mut app = App::new(3, "", Tongue::English, true);
        let harbour = app.table.game.harbour();
        let (thing, spot) = harbour
            .offer()
            .into_iter()
            .flat_map(|thing| (0..SPOTS.len()).map(move |spot| (thing, spot)))
            .find(|(thing, spot)| harbour.would(*thing, *spot).is_some())
            .unwrap();
        app.table.game.put(thing, spot).unwrap();
        let scene = app.table.game.harbour().pages()[0].scene;
        let letters = include_bytes!("../../world-machine-desktop/fonts/WorldText-400.ttf");
        app.film(scene, letters.to_vec());
        let mut last = 0.0;
        loop {
            let done = app.roll();
            assert!(done > last, "{done} after {last}");
            last = done;
            if done >= 1.0 {
                break;
            }
        }
        assert!(app.bytes.starts_with(b"GIF89a"));
        assert_eq!(app.roll(), -1.0);
    }
}
