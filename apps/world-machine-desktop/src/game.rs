//! How a day goes: the tide has brought three things, one is put down, what
//! comes of it is acted out and kept, and the night takes everyone home.
//!
//! The harbour itself is [`Harbour`]'s, changed only by its actions. This
//! holds what is showing: a clock, and the timeline it runs along.

use harbour::cast::Actor;
use harbour::play::{
    dawn, fetched, gathered, last_night, pastime, perform, shrug, Frame, Part, Sound, Stage,
    Timeline,
};
use harbour::{scenes, small_talk, Day, Harbour, HarbourError, Page};
use harbour_art::Season;

/// Seconds the evening takes.
const DUSK: f32 = 1.1;
/// Seconds between one small thing to do and the next.
const REST: f32 = 4.0;
/// Seconds a quiet day is left to be read.
const QUIET: f32 = 2.6;
/// The most people who show what is on their minds at once.
const MINDS: usize = 2;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// The tide has come; nothing is down yet.
    Morning,
    /// A new scene is playing.
    Scene(usize),
    /// Nothing new came of it.
    Quiet,
    /// The new page, being looked at.
    Page(usize),
    Dusk,
    Dawn,
    /// The night the album is full, before its picture is taken.
    Last,
    /// The season's picture.
    Over,
    /// An old page, being played again.
    Again(usize),
    /// A page from a friend's harbour, played and then looked at.
    Sent(usize),
}

pub struct Game {
    harbour: Harbour,
    phase: Phase,
    timeline: Timeline,
    clock: f32,
    /// The page that is played again, or that a friend sent.
    old: Option<Page>,
    /// Seconds since anyone did anything small.
    rest: f32,
    turn: u64,
    /// Seconds since the tide came.
    morning: f32,
    /// Nobody strolls about while the player thinks.
    pub calm: bool,
    hint: Option<usize>,
    unsaved: bool,
}

impl Game {
    pub fn new(harbour: Harbour) -> Self {
        let mut game = Self {
            timeline: Timeline::still(Stage::morning(&[], &[])),
            harbour,
            phase: Phase::Morning,
            clock: 0.0,
            old: None,
            rest: 0.0,
            turn: 0,
            morning: 0.0,
            calm: false,
            hint: None,
            unsaved: true,
        };
        // Left in the middle of a day that was already decided.
        if game.harbour.done() && !game.harbour.over() {
            let _ = game.harbour.next_day();
        }
        game.settle();
        game
    }

    pub fn harbour(&self) -> &Harbour {
        &self.harbour
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn season(&self) -> Season {
        let playing = matches!(self.phase, Phase::Again(_) | Phase::Sent(_));
        let old = self.old.as_ref().filter(|_| playing);
        Season::of(old.map_or(self.harbour.season(), |page| page.season))
    }

    pub fn page(&self, scene: usize) -> Option<Page> {
        self.harbour
            .pages()
            .into_iter()
            .find(|page| page.scene == scene)
    }

    /// What someone said today about something still to be seen.
    pub fn hint(&self) -> Option<usize> {
        self.hint
    }

    /// Seconds into the morning, while nothing is down yet.
    pub fn morning(&self) -> f32 {
        self.morning
    }

    /// Who has what on their mind today: first those whose thing is to be
    /// had, and only a few at once.
    pub fn minds(&self) -> Vec<(usize, Vec<usize>)> {
        let day = (self.harbour.season() * harbour::DAYS + self.harbour.day()) as usize;
        let mut had = self.harbour.offer();
        had.extend(self.harbour.standing().iter().map(|(thing, _)| *thing));
        let mut wishes = self.harbour.wishes();
        // Not the same two every morning.
        if !wishes.is_empty() {
            let from = day % wishes.len();
            wishes.rotate_left(from);
        }
        let to_be_had = |things: &[usize]| things.iter().any(|thing| had.contains(thing));
        wishes.sort_by_key(|(_, things, _)| !to_be_had(things));
        let mut minds: Vec<(usize, Vec<usize>)> = Vec::new();
        for (who, things, _) in wishes {
            let another = minds
                .iter()
                .all(|(other, same)| *other != who && *same != things);
            if another && minds.len() < if to_be_had(&things) { MINDS } else { 1 } {
                minds.push((who, things));
            }
        }
        minds
    }

    /// Where the picture is to be looked at closely, if anywhere: the middle
    /// of the scene, and how much of the harbour across it needs.
    pub fn close(&self) -> Option<(f32, f32, f32)> {
        let playing = matches!(
            self.phase,
            Phase::Scene(_) | Phase::Page(_) | Phase::Again(_) | Phase::Sent(_)
        );
        let photo = self.timeline.photo;
        (playing && self.clock >= self.timeline.begins).then_some((photo.x, photo.y, photo.width))
    }

    /// Whether the harbour has changed since this was last asked.
    pub fn take_unsaved(&mut self) -> bool {
        std::mem::take(&mut self.unsaved)
    }

    /// Whether a thing can be picked up now.
    pub fn open(&self) -> bool {
        self.phase == Phase::Morning
    }

    /// Whether something is moving that wants every frame.
    pub fn lively(&self) -> bool {
        self.clock < self.timeline.length || matches!(self.phase, Phase::Dusk)
    }

    pub fn frame(&self) -> Frame<'_> {
        let mut frame = self.timeline.at(self.clock);
        if self.phase == Phase::Dusk {
            let u = (self.clock / DUSK).min(1.0);
            frame.stage.night += (1.0 - frame.stage.night) * u;
        }
        frame
    }

    fn show(&mut self, phase: Phase, timeline: Timeline) {
        self.phase = phase;
        self.timeline = timeline;
        self.clock = 0.0;
        self.rest = 0.0;
    }

    /// The harbour as it stands, with nothing going on.
    fn settle(&mut self) {
        let marks = self.harbour.marks();
        let marks: Vec<_> = marks.iter().map(String::as_str).collect();
        let phase = if self.harbour.over() {
            Phase::Over
        } else {
            Phase::Morning
        };
        let standing = self.harbour.standing();
        self.morning = 0.0;
        if phase == Phase::Over && self.harbour.ends() {
            return self.show(Phase::Last, last_night(&standing, &marks));
        }
        let stage = if phase == Phase::Over && self.harbour.year_ends() {
            gathered(&standing, &marks)
        } else {
            Stage::morning(&standing, &marks)
        };
        self.show(phase, Timeline::still(stage));
    }

    /// Everyone where they are now, on their feet, with `placed` standing.
    fn as_it_stands(&self, placed: &[(usize, usize)], marks: &[String]) -> Stage {
        let marks: Vec<_> = marks.iter().map(String::as_str).collect();
        let mut stage = Stage::morning(placed, &marks);
        let here = self.timeline.at(self.clock).stage;
        for actor in Actor::all() {
            if actor.as_resident().is_some() || actor == Actor::GULL {
                let (to, from) = (&mut stage.beings[actor.index()].0, here.get(actor));
                for part in [Part::X, Part::Y, Part::Face] {
                    to[part as usize] = from.get(part);
                }
            }
        }
        stage
    }

    /// Puts `thing` down at `spot`, and begins what comes of it.
    pub fn put(&mut self, thing: usize, spot: usize) -> Result<(), HarbourError> {
        if !self.open() {
            return Ok(());
        }
        let day = self.harbour.put(thing, spot)?;
        self.unsaved = true;
        self.turn += 1;
        match day {
            Day::Scene(scene) => {
                if let Some(page) = self.page(scene) {
                    let start = self.as_it_stands(&page.stood, &page.marks);
                    let phase = Phase::Scene(scene);
                    let told = if page.spot == spot {
                        perform(&scenes()[scene], spot, thing, start, &page.stood)
                    } else {
                        let scene = &scenes()[scene];
                        fetched(scene, spot, page.spot, thing, start, &page.stood)
                    };
                    self.play(phase, told);
                }
            }
            Day::Quiet => {
                let placed = self.harbour.standing();
                let start = self.as_it_stands(&placed, &self.harbour.marks());
                let lines = small_talk(thing);
                let line = lines[self.turn as usize % lines.len()];
                self.hint = self.harbour.hint(thing);
                let turn = self.turn as usize;
                self.show(Phase::Quiet, shrug(thing, spot, start, &placed, line, turn));
            }
        }
        Ok(())
    }

    fn play(&mut self, phase: Phase, told: Result<Timeline, String>) {
        match told {
            Ok(timeline) => self.show(phase, timeline),
            // Every scene is played at every spot in the harbour's tests.
            Err(error) => {
                eprintln!("world-machine: {error}");
                self.settle();
            }
        }
    }

    /// Plays an old page again, over whatever the harbour is now.
    pub fn play_again(&mut self, scene: usize) {
        if !matches!(self.phase, Phase::Morning | Phase::Page(_) | Phase::Over) {
            return;
        }
        if let Some(page) = self.page(scene) {
            self.play_page(Phase::Again(scene), page);
        }
    }

    fn play_page(&mut self, phase: Phase, page: Page) {
        let marks: Vec<_> = page.marks.iter().map(String::as_str).collect();
        let start = Stage::morning(&page.stood, &marks);
        let scene = &scenes()[page.scene];
        let told = perform(scene, page.spot, page.thing, start, &page.stood);
        self.old = Some(page);
        self.play(phase, told);
    }

    /// Something a friend sent has come: the tide brings the thing, and
    /// what came of it there is shown, unless something is going on here.
    pub fn open_bottle(&mut self, page: Page) {
        if self.harbour.wash_up(page.thing).is_ok() {
            self.unsaved = true;
        }
        if matches!(
            self.phase,
            Phase::Morning | Phase::Last | Phase::Over | Phase::Sent(_)
        ) {
            self.play_page(Phase::Sent(page.scene), page);
        }
    }

    /// Whether what a friend sent has been played, and is there to be read.
    pub fn read_out(&self) -> bool {
        matches!(self.phase, Phase::Sent(_)) && self.clock >= self.timeline.length
    }

    /// Gives a standing thing back to the sea.
    pub fn give_back(&mut self, thing: usize) -> Result<(), HarbourError> {
        if self.open() {
            self.harbour.give_back(thing)?;
            self.unsaved = true;
            self.settle();
        }
        Ok(())
    }

    /// On to the next: ends what is playing, turns the page, begins the
    /// next season.
    pub fn go_on(&mut self) {
        match self.phase {
            Phase::Morning => {}
            Phase::Scene(_) | Phase::Last => self.clock = self.clock.max(self.timeline.length),
            Phase::Quiet if self.clock < self.timeline.length => self.clock = self.timeline.length,
            Phase::Quiet | Phase::Page(_) => self.dusk(),
            Phase::Sent(_) if !self.read_out() => self.clock = self.timeline.length,
            Phase::Again(_) | Phase::Sent(_) => self.end_again(),
            Phase::Dusk => self.clock = self.clock.max(DUSK),
            Phase::Dawn => self.clock = self.clock.max(self.timeline.length),
            Phase::Over => {
                if self.harbour.begin_season().is_ok() {
                    self.unsaved = true;
                }
                self.settle();
            }
        }
    }

    fn dusk(&mut self) {
        let end = self.timeline.at(self.timeline.length).stage;
        self.show(Phase::Dusk, Timeline::still(end));
    }

    fn end_again(&mut self) {
        self.settle();
        // A page is only new until the day ends; a day cut short by an old
        // page goes on from its evening.
        if self.harbour.done() && !self.harbour.over() {
            self.dusk();
        }
    }

    /// Lets `seconds` go by, and tells what is heard in them.
    pub fn tick(&mut self, seconds: f32) -> Vec<Sound> {
        let from = self.clock;
        self.clock += seconds;
        if self.open() {
            self.morning += seconds;
        }
        let mut heard: Vec<_> = self.timeline.heard(from, self.clock).collect();
        let over = self.clock >= self.timeline.length;
        match self.phase {
            Phase::Morning if over => {
                self.rest += seconds;
                if self.rest > REST && !self.calm {
                    self.turn += 1;
                    let stage = self.timeline.at(self.clock).stage;
                    let placed = self.harbour.standing();
                    self.show(Phase::Morning, pastime(stage, self.turn, &placed));
                }
            }
            Phase::Scene(scene) if over => {
                self.phase = Phase::Page(scene);
                heard.push(Sound::Music(false));
                heard.push(Sound::Once("shutter"));
            }
            Phase::Last if over => {
                self.phase = Phase::Over;
                heard.push(Sound::Music(false));
                heard.push(Sound::Once("shutter"));
            }
            Phase::Quiet if self.clock > self.timeline.length + QUIET => self.dusk(),
            Phase::Again(_) if self.clock > self.timeline.length + 0.4 => {
                heard.push(Sound::Music(false));
                self.end_again();
            }
            Phase::Dusk if self.clock > DUSK => {
                let mut night = self.frame().stage;
                night.night = 1.0;
                self.hint = None;
                if self.harbour.next_day().is_ok() {
                    self.unsaved = true;
                }
                if self.harbour.over() {
                    self.settle();
                } else {
                    let marks = self.harbour.marks();
                    let marks: Vec<_> = marks.iter().map(String::as_str).collect();
                    let dawn = dawn(night, &self.harbour.standing(), &marks);
                    self.show(Phase::Dawn, dawn);
                    heard.push(Sound::Once("wave"));
                }
            }
            Phase::Dawn if over => self.settle(),
            _ => {}
        }
        heard
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harbour::{DAYS, SPOTS};

    fn until(game: &mut Game, done: impl Fn(&Phase) -> bool) -> Vec<Sound> {
        let mut heard = Vec::new();
        for _ in 0..4000 {
            if done(game.phase()) {
                return heard;
            }
            heard.extend(game.tick(1.0 / 30.0));
        }
        panic!("stuck at {:?}", game.phase());
    }

    /// Something of today's that shows something new, if there is one.
    fn something_new(game: &Game) -> Option<(usize, usize)> {
        let harbour = game.harbour();
        harbour.offer().into_iter().find_map(|thing| {
            (0..SPOTS.len())
                .filter(|spot| harbour.room(*spot, None))
                .find(|spot| harbour.would(thing, *spot).is_some())
                .map(|spot| (thing, spot))
        })
    }

    #[test]
    fn a_day_goes_from_the_tide_to_a_new_page_to_the_next_tide() {
        let mut game = Game::new(Harbour::new(3));
        assert!(game.open() && game.take_unsaved());
        let (thing, spot) = something_new(&game).unwrap();
        game.put(thing, spot).unwrap();
        assert!(game.take_unsaved());
        let Phase::Scene(scene) = *game.phase() else {
            panic!("{:?}", game.phase());
        };
        let heard = until(&mut game, |phase| matches!(phase, Phase::Page(_)));
        assert!(heard.contains(&Sound::Once("thud")));
        assert!(game.page(scene).is_some());
        game.go_on();
        until(&mut game, |phase| *phase == Phase::Dawn);
        assert!(game.frame().stage.night > 0.9);
        until(&mut game, |phase| *phase == Phase::Morning);
        assert_eq!(game.harbour().day(), 2);
        assert_eq!(game.frame().stage.night, 0.0);
    }

    #[test]
    fn a_season_ends_with_its_picture_and_another_begins() {
        let mut game = Game::new(Harbour::new(11));
        for day in 1..=DAYS {
            assert_eq!(game.harbour().day(), day);
            let (thing, spot) = something_new(&game).unwrap_or_else(|| {
                let spot = (0..SPOTS.len()).find(|spot| game.harbour().room(*spot, None));
                (game.harbour().offer()[0], spot.unwrap())
            });
            game.put(thing, spot).unwrap();
            // Hurried through, as an impatient player would.
            for _ in 0..12 {
                if matches!(game.phase(), Phase::Morning | Phase::Over) {
                    break;
                }
                game.go_on();
                game.tick(0.02);
            }
        }
        assert_eq!(*game.phase(), Phase::Over);
        game.go_on();
        assert_eq!(*game.phase(), Phase::Morning);
        assert_eq!((game.harbour().season(), game.harbour().day()), (2, 1));
    }

    #[test]
    fn a_game_left_in_the_middle_of_a_day_opens_on_the_next_morning() {
        let mut harbour = Harbour::new(5);
        harbour.put(harbour.offer()[0], 2).unwrap();
        let game = Game::new(harbour);
        assert!(game.open());
        assert_eq!(game.harbour().day(), 2);
    }

    #[test]
    fn an_old_page_plays_again_and_changes_nothing() {
        let mut game = Game::new(Harbour::new(3));
        let (thing, spot) = something_new(&game).unwrap();
        game.put(thing, spot).unwrap();
        let Phase::Scene(scene) = *game.phase() else {
            panic!("a scene");
        };
        until(&mut game, |phase| matches!(phase, Phase::Page(_)));
        game.go_on();
        until(&mut game, |phase| *phase == Phase::Morning);
        game.take_unsaved();
        let before = game.harbour().world().events().len();
        game.play_again(scene);
        assert_eq!(*game.phase(), Phase::Again(scene));
        until(&mut game, |phase| *phase == Phase::Morning);
        assert_eq!(game.harbour().world().events().len(), before);
        assert!(!game.take_unsaved());
    }

    #[test]
    fn people_pass_the_time_while_the_player_thinks_unless_asked_to_be_calm() {
        let mut game = Game::new(Harbour::new(3));
        let begun = game.frame().stage;
        let mut moved = false;
        for _ in 0..60 * 30 {
            game.tick(1.0 / 30.0);
            moved |= game.frame().stage != begun;
        }
        assert!(moved && game.open());
        let mut calm = Game::new(Harbour::new(3));
        calm.calm = true;
        for _ in 0..60 * 30 {
            calm.tick(1.0 / 30.0);
            assert_eq!(calm.frame().stage, begun);
        }
    }

    /// Whoever is mid-stroll when a thing lands goes from where they are.
    #[test]
    fn nobody_jumps_when_a_thing_is_put_down() {
        let mut game = Game::new(Harbour::new(3));
        let (thing, spot) = something_new(&game).unwrap();
        for _ in 0..170 {
            game.tick(1.0 / 30.0);
        }
        let before = game.frame().stage;
        game.put(thing, spot).unwrap();
        let after = game.frame().stage;
        for who in 0..8 {
            let who = Actor::resident(who);
            assert_eq!(before.get(who).get(Part::X), after.get(who).get(Part::X));
        }
    }

    /// The night the album is full is seen before its picture is.
    #[test]
    fn the_last_night_plays_and_then_its_picture_is_taken() {
        let mut harbour = Harbour::new(3);
        while !harbour.full() {
            if harbour.over() {
                harbour.begin_season().unwrap();
            }
            let choices: Vec<_> = harbour
                .offer()
                .into_iter()
                .flat_map(|thing| (0..SPOTS.len()).map(move |spot| (thing, spot)))
                .filter(|(thing, spot)| harbour.room(*spot, Some(*thing)))
                .collect();
            let comes = |(thing, spot): &&(usize, usize)| harbour.comes_of(*thing, *spot).is_some();
            let turn = harbour.day() as usize * 7 % choices.len();
            let (thing, spot) = *choices.iter().find(comes).unwrap_or(&choices[turn]);
            harbour.put(thing, spot).unwrap();
            if !harbour.full() {
                harbour.next_day().unwrap();
            }
        }
        let mut game = Game::new(harbour);
        assert_eq!(*game.phase(), Phase::Last);
        assert!(game.frame().stage.night > 0.9);
        let heard = until(&mut game, |phase| *phase == Phase::Over);
        assert!(heard.contains(&Sound::Once("shutter")));
        game.go_on();
        assert_eq!(*game.phase(), Phase::Morning);
    }
}
