//! One game in one page.

use crate::strokes;
use harbour::cast::{HIGH, SPOTS, THINGS, WIDE};
use harbour::play::{Part, Sound};
use harbour::{scenes, Harbour, Tongue};
use serde_json::{json, Value};
use world_machine_desktop::album::{Picture, Shelves};
use world_machine_desktop::film::Film;
use world_machine_desktop::game::{Game, Phase};
use world_machine_desktop::table::{Fit, Table};
use world_machine_desktop::{hearing, invite, text};
use world_paint::Pen;
use world_sound::{Command, Engine};

/// How wide a moving picture is.
const FILM: u32 = 600;

pub struct App {
    pub table: Table,
    pub tongue: Tongue,
    /// Whether there was a save, and it could not be read.
    pub lost: bool,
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

impl App {
    /// The game `save` tells of, or a new one.
    pub fn new(seed: u64, save: &str, tongue: Tongue, calm: bool) -> Self {
        Self::open_save(seed, Some(save), !save.is_empty(), tongue, calm, true)
    }

    /// Opens raw bytes from storage, distinguishing corrupt compressed saves
    /// from an empty save, and choosing whether a finished day wakes to dawn.
    pub fn open_bytes(
        seed: u64,
        raw: Vec<u8>,
        tongue: Tongue,
        calm: bool,
        wake: bool,
    ) -> Self {
        let had = !raw.is_empty();
        let text = unpack(raw);
        Self::open_save(seed, text.as_deref(), had, tongue, calm, wake)
    }

    fn open_save(
        seed: u64,
        save: Option<&str>,
        had: bool,
        tongue: Tongue,
        calm: bool,
        wake: bool,
    ) -> Self {
        let kept = save
            .filter(|text| !text.is_empty())
            .and_then(|text| world_persistence::read(text).ok())
            .map(Harbour::from_world)
            .filter(Harbour::is_whole);
        let lost = kept.is_none() && had;
        let game = match kept {
            Some(harbour) => Game::loaded(harbour, wake),
            None => Game::new(Harbour::new(seed)),
        };
        Self {
            table: Table::new(game, calm),
            tongue,
            lost,
            covered: false,
            sound: Sounding::default(),
            film: None,
            told: String::new(),
            floats: Vec::new(),
            bytes: Vec::new(),
        }
    }

    pub fn cover(&mut self, covered: bool) {
        self.covered = covered;
        self.table.let_go();
        self.film = None;
    }

    // ---- the hand ----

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
    }

    // ---- time ----

    pub fn tick(&mut self, seconds: f32) {
        let seconds = if seconds.is_finite() {
            seconds.max(0.0)
        } else {
            0.0
        };
        for sound in self.table.tick(seconds) {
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
        let game = &self.table.game;
        let night = game.frame().stage.night > 0.5;
        let scene = hearing::scene(game.season(), night, self.table.music);
        self.sound.apply(Command::Scene(Some(scene)));
        let view = self.table.view();
        let sides = (view.left.min(0.0), view.right.max(WIDE), view.foot);
        let pen = self.table.moving(sides, self.covered);
        strokes::write(&pen.ops, view, &mut self.floats);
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
        let view = self.table.view();
        let mut labels = Vec::new();
        if game.open() {
            for (index, thing) in harbour.offer().into_iter().enumerate() {
                let (x, y) = view.on_screen((self.table.raft(index, 0.0).0, 896.0));
                let dim = self.table.held.is_some_and(|held| held.thing == thing);
                let name = THINGS[thing].name.of(tongue);
                labels.push(json!({"x": x, "y": y, "words": name, "dim": dim}));
            }
            if let Some(spot) = self.table.target {
                let spot = &SPOTS[spot];
                let (x, y) = view.on_screen((spot.x, spot.y + 24.0));
                labels.push(json!({"x": x, "y": y, "words": spot.name.of(tongue), "red": true}));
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
        let phase = match game.phase() {
            Phase::Morning => "morning",
            Phase::Chain => "chain",
            Phase::Done => "done",
            Phase::Dusk => "dusk",
            Phase::Dawn => "dawn",
            Phase::Last => "last",
            Phase::Again(_) => "again",
        };
        // Whose harbour it is, and after whose turn.
        let visit = match game.visiting() {
            None => 0,
            Some((_, None)) => 1,
            Some(_) => 2,
        };
        let day = text::today(tongue, harbour.day());
        let corner = if visit > 0 {
            [text::FRIENDS_HARBOUR.of(tongue).into(), day]
        } else {
            [day, String::new()]
        };
        let said = (*game.phase() == Phase::Done).then(|| {
            let said = text::said(tongue, game);
            json!({
                "title": said.title, "page": said.page,
                "trail": said.trail, "scene": said.scene,
            })
        });
        let box_of = |fit: Fit| [fit.left, fit.top, fit.right, fit.foot, fit.scale];
        // Painted once for all of the harbour, as near as it is ever seen,
        // however little of it is in sight.
        let around = Fit {
            scale: self.table.nearest(),
            ..self.table.around()
        };
        json!({
            "phase": phase,
            "visit": visit,
            "again": game.can_play_again(),
            "lively": self.table.moves() || game.lively() || self.table.held.is_some(),
            "corner": corner,
            "count": text::count(tongue, game.seen()),
            "said": said,
            "season": game.season() as usize,
            "night": frame.stage.night,
            "labels": labels,
            "lines": lines,
            "strip": self.table.strip(tongue),
            "view": box_of(view),
            "whole": box_of(around),
            "held": self.table.held.is_some(),
        })
    }

    pub fn page(&self, scene: usize) -> Value {
        if scene >= scenes().len() {
            return json!({"seen": false, "words": ""});
        }
        let (tongue, game) = (self.tongue, &self.table.game);
        if let Some(page) = game.page(scene) {
            let told = &scenes()[scene];
            return json!({
                "seen": true,
                "title": told.title.of(tongue),
                "words": told.caption.of(tongue),
                "why": text::because(tongue, page.day, game.own().began(scene)),
            });
        }
        json!({"seen": false, "words": text::clue(tongue, scene)})
    }

    /// The album: what is in it, and in what order.
    pub fn album(&self) -> Value {
        let game = &self.table.game;
        let shelves = Shelves::of_game(game);
        let later = (shelves.later > 0).then(|| text::later(self.tongue, shelves.later));
        json!({"seen": shelves.seen, "unseen": shelves.unseen, "later": later})
    }

    /// What comes after the `#` of the address that shows a friend today.
    pub fn invite(&self) -> String {
        let invite = self.table.game.harbour().invite();
        invite.map_or(String::new(), |invite| invite.name())
    }

    /// Goes to a friend's harbour, if that is where `address` leads.
    pub fn visit(&mut self, address: &str) -> bool {
        let invite = invite::read(address);
        if let Some(invite) = &invite {
            self.table.game.open_invite(invite);
        }
        invite.is_some()
    }

    /// The words on the page's own buttons.
    pub fn words(&self) -> Value {
        let of = |words: harbour::Words| words.of(self.tongue);
        json!({
            "title": of(text::TITLE), "licences": of(text::LICENCES), "album": of(text::ALBUM), "settings": of(text::SETTINGS), "back": of(text::BACK),
            "next": of(text::TOMORROW), "more": of(text::ONCE_MORE), "skip": of(text::SKIP), "again": of(text::AGAIN),
            "over": of(text::START_OVER), "sure": of(text::OVER_SURE),
            "notkept": of(text::NOT_KEPT), "badlink": of(text::BAD_LINK), "yes": of(text::YES_START_OVER),
            "cancel": of(text::CANCEL), "close": of(text::CLOSE), "note": of(text::ALBUM_NOTE),
            "language": of(text::LANGUAGE), "sound": of(text::SOUND), "music": of(text::MUSIC),
            "on": of(text::ON), "off": of(text::OFF), "toalbum": of(text::TO_ALBUM),
            "harbour": of(text::HARBOUR), "moving": of(text::SAVE_MOVING),
            "send": of(text::SEND), "invite": of(text::INVITE), "invited": of(text::INVITED),
            "reply": of(text::REPLY), "turn": of(text::MY_TURN),
            "yours": of(text::YOUR_HARBOUR),
            "home": of(text::HOME_SCREEN), "add": of(text::ADD), "how": of(text::HOME_SCREEN_HOW),
            "export": of(text::EXPORT_HARBOUR), "import": of(text::IMPORT_HARBOUR),
            "importbad": of(text::IMPORT_BAD), "postcard": of(text::POSTCARD),
        })
    }

    // ---- pictures ----

    /// Paints a page's picture, as red, green, blue and alpha.
    pub fn picture(&mut self, scene: usize, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if scene >= scenes().len() {
            self.bytes = vec![0; (width * height * 4) as usize];
            return;
        }
        let picture = Picture::of(self.table.game.own(), scene);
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

    /// Paints the whole harbour as a PNG keepsake postcard into `bytes`.
    pub fn postcard(&mut self, width: u32, height: u32) {
        let own = self.table.game.own();
        let standing = own.standing();
        let marks = own.marks();
        let mark_refs: Vec<&str> = marks.iter().map(String::as_str).collect();
        let season = harbour_art::Season::of(harbour::season(own.day()));
        let sheet = harbour_art::postcard(season, &standing, &mark_refs, width, height);
        self.bytes = sheet.encode_png().unwrap_or_default();
    }

    /// Leaves the save in `bytes`, packed.
    pub fn pack(&mut self) {
        let save = world_persistence::write(self.table.game.own().world());
        self.bytes = miniz_oxide::deflate::compress_to_vec(save.as_bytes(), 1);
    }

    /// Leaves the portable `.world` save JSON in `bytes`.
    pub fn export_save(&mut self) {
        self.bytes = world_persistence::write(self.table.game.own().world()).into_bytes();
    }

    /// Replaces the current harbour with an imported `.world` save; returns
    /// false without altering the harbour if the file is not valid.
    pub fn import_save(&mut self, raw: Vec<u8>) -> bool {
        let Some(text) = unpack(raw) else {
            return false;
        };
        let parsed = world_persistence::read(&text)
            .ok()
            .map(Harbour::from_world)
            .filter(Harbour::is_whole);
        let Some(harbour) = parsed else {
            return false;
        };
        let (size, calm) = (self.table.size(), self.table.calm);
        self.table = Table::new(Game::new(harbour), calm);
        self.table.resize(size);
        self.film = None;
        true
    }

    /// Begins a page's moving picture, its words in `letters`.
    pub fn film(&mut self, scene: usize, letters: Vec<u8>) {
        if scene >= scenes().len() {
            self.film = None;
            return;
        }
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

/// A save that was packed, or one that never was; `None` if non-empty bytes
/// could neither be inflated nor read as UTF-8.
pub fn unpack(kept: Vec<u8>) -> Option<String> {
    if kept.is_empty() {
        return Some(String::new());
    }
    let save = miniz_oxide::inflate::decompress_to_vec(&kept).unwrap_or(kept);
    String::from_utf8(save).ok()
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
    use world_machine_desktop::table::Touch;

    fn read(app: &App, key: &str) -> Value {
        app.state()[key].clone()
    }

    /// A day on a telephone: a raft is touched, dragged up to a spot, and
    /// what comes of it is told.
    #[test]
    fn a_day_is_played_with_a_finger() {
        let mut app = App::new(3, "", Tongue::Chinese, true);
        app.table.resize((390.0, 844.0));
        app.tick(0.1);
        assert!(!app.floats.is_empty());
        let label = |app: &App, index: usize| {
            let labels = read(app, "labels");
            let at = |key: &str| labels[index][key].as_f64().unwrap() as f32;
            (at("x"), at("y"))
        };
        let raft = label(&app, 1);
        app.table.touch(Touch::Down, (raft.0, raft.1 - 30.0), true);
        assert_eq!(read(&app, "held"), json!(true));
        app.key(11);
        for _ in 0..60 {
            app.tick(0.1);
        }
        let there = label(&app, 3);
        app.table
            .touch(Touch::Moved, (there.0, there.1 + 20.0), true);
        assert_eq!(read(&app, "labels")[3]["red"], json!(true));
        app.table.touch(Touch::Up, there, true);
        assert!(app.table.game.own().done());
        assert!(app.table.game.take_unsaved());
        assert_eq!(read(&app, "said"), Value::Null);
        for _ in 0..1200 {
            app.tick(0.1);
        }
        assert_eq!(read(&app, "phase"), "done");
        assert!(read(&app, "said")["title"].is_string());
        let sent = app.invite();
        app.table.game.go_on();
        for _ in 0..200 {
            app.tick(0.1);
        }
        assert_eq!(read(&app, "phase"), "morning");
        app.pack();
        let packed = app.bytes.clone();
        let save = unpack(packed.clone()).expect("packed save unpacks");
        assert!(save.len() > 3 * packed.len());
        assert_eq!(unpack(save.clone().into_bytes()).as_deref(), Some(save.as_str()));
        let broken = App::new(9, &save[..save.len() / 2], Tongue::English, true);
        assert!(broken.lost && !app.lost);
        let corrupt_packed = App::open_bytes(
            9,
            packed[..packed.len() / 2].to_vec(),
            Tongue::English,
            true,
            true,
        );
        assert!(corrupt_packed.lost);
        let mut again = App::new(9, &save, Tongue::English, true);
        assert!(!again.lost);
        assert_eq!(again.table.game.own().day(), 2);
        assert!(read(&again, "count")
            .as_str()
            .unwrap()
            .ends_with(&format!("/{}", scenes().len())));
        assert!(!again.visit("1.x") && again.visit(&sent));
        assert_eq!(read(&again, "visit"), 1);
        assert_eq!(read(&again, "corner")[0], "A friend’s harbour");
    }

    #[test]
    fn export_import_postcard_and_bounds_are_safe() {
        let mut app = App::new(5, "", Tongue::English, true);
        // Zero-dimension and out-of-bounds calls never panic.
        app.picture(99_999, 100, 100);
        app.picture(0, 0, 0);
        app.postcard(320, 180);
        assert!(app.bytes.starts_with(b"\x89PNG\r\n\x1a\n"));

        // Export and import round-trip, rejecting invalid saves without overwriting.
        let mut harbour = Harbour::new(7);
        let thing = harbour.offer()[0];
        harbour.put(thing, 0).unwrap();
        harbour.next_day().unwrap();
        let saved = world_persistence::write(harbour.world());
        assert!(!app.import_save(b"not a world file".to_vec()));
        assert_eq!(app.table.game.own().day(), 1);
        assert!(app.import_save(saved.into_bytes()));
        assert_eq!(app.table.game.own().day(), 2);
        app.export_save();
        let exported = String::from_utf8(app.bytes.clone()).unwrap();
        assert!(world_persistence::read(&exported).is_ok());
    }

    #[test]
    fn album_hides_unseen_scene_while_chain_plays() {
        let mut harbour = Harbour::new(3);
        let (thing, spot) = loop {
            let offer = harbour.offer();
            if let Some(found) = offer
                .into_iter()
                .flat_map(|t| (0..7).map(move |s| (t, s)))
                .find(|&(t, s)| harbour.would(t, s).scene.is_some())
            {
                break found;
            }
            let t = harbour.offer()[0];
            harbour.put(t, 0).unwrap();
            harbour.next_day().unwrap();
        };
        let save = world_persistence::write(harbour.world());
        let mut app = App::new(3, &save, Tongue::English, true);
        let before = app.album()["seen"].as_array().unwrap().len();
        app.table.game.put(thing, spot).unwrap();
        assert_eq!(read(&app, "phase"), "chain");
        let during = app.album()["seen"].as_array().unwrap().len();
        assert_eq!(during, before, "scene must stay hidden until Phase::Done");
        app.table.game.go_on();
        app.tick(0.1);
        assert_eq!(read(&app, "phase"), "done");
        let after = app.album()["seen"].as_array().unwrap().len();
        assert_eq!(after, before + 1);
    }

    #[test]
    fn a_page_becomes_a_moving_picture() {
        let mut harbour = Harbour::new(3);
        while harbour.pages().is_empty() {
            let offer = harbour.offer().into_iter();
            let mut all = offer.flat_map(|thing| (0..7).map(move |spot| (thing, spot)));
            let shows = |(thing, spot): &(usize, usize)| {
                let made = harbour.would(*thing, *spot);
                made.scene.is_some()
            };
            let (thing, spot) = all.find(shows).unwrap_or((harbour.offer()[0], 0));
            harbour.put(thing, spot).unwrap();
            harbour.next_day().unwrap();
        }
        let scene = harbour.pages()[0].scene;
        let save = world_persistence::write(harbour.world());
        let mut app = App::new(3, &save, Tongue::English, true);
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
