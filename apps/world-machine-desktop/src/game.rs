//! How a day goes: the tide has brought three things, one is put down, what
//! it sets off is acted out, and the night takes everyone home.
//!
//! The harbour itself is [`Harbour`]'s, changed only by its actions. This
//! holds what is showing: a clock, and the timeline it runs along.

use harbour::cast::Actor;
use harbour::chain::{trail, Chain};
use harbour::play::{
    act_out, dawn, last_night, pastime, perform, Frame, Part, Sound, Stage, Timeline,
};
use harbour::{scenes, Harbour, HarbourError, Invite, Page};
use harbour_art::Season;

/// Seconds the evening takes.
const DUSK: f32 = 1.1;
/// Seconds before what came of the day can be left behind.
const BREATH: f32 = 0.5;
/// Seconds between one small thing to do and the next.
const REST: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Phase {
    /// The tide has come; nothing is down yet.
    Morning,
    /// One thing sets off another.
    Chain,
    /// All of it has happened.
    Done,
    Dusk,
    Dawn,
    /// The night the album is full.
    Last,
    /// An old page, being played again.
    Again(usize),
}

/// What came of putting something down.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// How many things happened after the first.
    pub links: usize,
    pub trail: Vec<Actor>,
    /// The new page of the album it came to.
    pub scene: Option<usize>,
    /// Whether it went on for longer than anything before.
    pub record: bool,
    /// The longest anything had gone on until then.
    pub before: usize,
}

/// A friend's harbour, on the morning they sent. Nothing in it is kept.
struct Visit {
    harbour: Harbour,
    /// How far the friend's own thing went, and then the visitor's.
    theirs: usize,
    ours: Option<usize>,
}

pub struct Game {
    own: Harbour,
    visit: Option<Visit>,
    phase: Phase,
    timeline: Timeline,
    clock: f32,
    outcome: Option<Outcome>,
    /// The page that is played again, and what it is played over.
    old: Option<(Page, Phase, Timeline, f32)>,
    /// Seconds since anyone did anything small.
    rest: f32,
    turn: usize,
    /// Nobody strolls about while the player thinks.
    pub calm: bool,
    unsaved: bool,
}

fn names(marks: &[String]) -> Vec<&str> {
    marks.iter().map(String::as_str).collect()
}

impl Game {
    pub fn new(harbour: Harbour) -> Self {
        let mut game = Self {
            timeline: Timeline::still(Stage::morning(&[], &[])),
            own: harbour,
            visit: None,
            phase: Phase::Morning,
            clock: 0.0,
            outcome: None,
            old: None,
            rest: 0.0,
            turn: 0,
            calm: false,
            unsaved: true,
        };
        game.wake();
        game
    }

    /// The player's own harbour.
    pub fn own(&self) -> &Harbour {
        &self.own
    }

    /// The harbour that is showing: their own, or a friend's.
    pub fn harbour(&self) -> &Harbour {
        self.visit.as_ref().map_or(&self.own, |it| &it.harbour)
    }

    /// In a friend's harbour, how far their thing went and how far the
    /// visitor's, once it has gone.
    pub fn visiting(&self) -> Option<(usize, Option<usize>)> {
        self.visit.as_ref().map(|it| (it.theirs, it.ours))
    }

    pub fn phase(&self) -> &Phase {
        &self.phase
    }

    pub fn season(&self) -> Season {
        let old = self.old.as_ref().map(|(page, ..)| page.day);
        Season::of(harbour::season(old.unwrap_or(self.harbour().day())))
    }

    pub fn page(&self, scene: usize) -> Option<Page> {
        let mut pages = self.own.pages().into_iter();
        pages.find(|page| page.scene == scene)
    }

    /// What came of today's thing, once it has all happened.
    pub fn outcome(&self) -> Option<&Outcome> {
        self.outcome.as_ref().filter(|_| self.phase == Phase::Done)
    }

    /// The longest anything has gone on, and how many pages the album has:
    /// what is still happening is not given away.
    pub fn best(&self) -> usize {
        self.going().map_or(self.harbour().best(), |it| it.before)
    }

    pub fn seen(&self) -> usize {
        let new = self.going().is_some_and(|it| it.scene.is_some());
        self.own.pages().len() - usize::from(new)
    }

    fn going(&self) -> Option<&Outcome> {
        let here = self.phase == Phase::Chain && self.visit.is_none();
        self.outcome.as_ref().filter(|_| here)
    }

    /// How many things have happened so far, while they do.
    pub fn count(&self) -> usize {
        if self.phase != Phase::Chain || self.at_scene() {
            return 0;
        }
        let begun = self.timeline.links.iter();
        begun.filter(|at| **at <= self.clock).count().max(1) - 1
    }

    fn at_scene(&self) -> bool {
        match self.phase {
            Phase::Chain | Phase::Done => {
                let scene = self.outcome.as_ref().and_then(|it| it.scene);
                scene.is_some() && self.clock >= self.timeline.begins
            }
            Phase::Again(_) => true,
            _ => false,
        }
    }

    /// Where to look, if anywhere: the middle of what happens, and how much
    /// of the harbour across it needs.
    pub fn close(&self) -> Option<(f32, f32, f32)> {
        if self.at_scene() {
            let photo = self.timeline.photo;
            return Some((photo.x, photo.y, photo.width * 1.6));
        }
        if self.phase != Phase::Chain {
            return None;
        }
        // A little ahead of what happens.
        let mut aims = self.timeline.aims.iter().rev();
        let aim = aims.find(|aim| aim.at <= self.clock + 0.25)?;
        Some((aim.x, aim.y - 30.0, aim.width))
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
        let (standing, marks) = (self.harbour().standing(), self.harbour().marks());
        let stage = Stage::morning(&standing, &names(&marks));
        self.show(Phase::Morning, Timeline::still(stage));
    }

    /// Their own harbour again: a day that was over is not gone back to.
    fn wake(&mut self) {
        if self.own.done() && self.own.ends() {
            return self.last();
        }
        if self.own.done() && self.own.next_day().is_ok() {
            self.unsaved = true;
        }
        self.settle();
    }

    fn last(&mut self) {
        let (standing, marks) = (self.own.standing(), self.own.marks());
        self.show(Phase::Last, last_night(&standing, &names(&marks)));
    }

    /// Everyone where they are now, on their feet, before `placed`.
    fn as_it_stands(&self, placed: &[(usize, usize)], marks: &[String]) -> Stage {
        let mut stage = Stage::morning(placed, &names(marks));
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

    /// Puts `thing` down at `spot`, and sets off what comes of it.
    pub fn put(&mut self, thing: usize, spot: usize) -> Result<(), HarbourError> {
        if !self.open() {
            return Ok(());
        }
        let (board, marks) = (self.harbour().standing(), self.harbour().marks());
        let (day, best) = (self.harbour().day(), self.harbour().best());
        let start = self.as_it_stands(&board, &marks);
        let made = match &mut self.visit {
            Some(visit) => {
                let made = visit.harbour.put(thing, spot)?;
                visit.ours = Some(made.links.len() - 1);
                made
            }
            None => {
                let made = self.own.put(thing, spot)?;
                self.unsaved = true;
                made
            }
        };
        self.act(start, &board, &made, day as usize + spot, best);
        Ok(())
    }

    fn act(
        &mut self,
        start: Stage,
        board: &[(usize, usize)],
        made: &Chain,
        turn: usize,
        best: usize,
    ) {
        let links = made.links.len() - 1;
        self.outcome = Some(Outcome {
            links,
            trail: trail(&made.links),
            scene: made.scene.map(|(scene, ..)| scene),
            // The first of all is no record yet.
            record: self.visit.is_none() && best > 0 && links > best,
            before: best,
        });
        self.show(Phase::Chain, act_out(start, board, made, turn));
    }

    /// Plays an old page again, over whatever is showing.
    pub fn play_again(&mut self, scene: usize) {
        if self.visit.is_some() || !matches!(self.phase, Phase::Morning | Phase::Done) {
            return;
        }
        let Some(page) = self.page(scene) else { return };
        let start = Stage::morning(&page.stood, &names(&page.marks));
        match perform(&scenes()[scene], page.spot, page.thing, start, &page.stood) {
            Ok(told) => {
                let (phase, clock) = (self.phase.clone(), self.clock);
                let shown = std::mem::replace(
                    &mut self.timeline,
                    Timeline::still(Stage::morning(&[], &[])),
                );
                self.old = Some((page, phase, shown, clock));
                self.show(Phase::Again(scene), told);
            }
            // Every scene is played at every spot in the harbour's tests.
            Err(error) => eprintln!("world-machine: {error}"),
        }
    }

    fn end_again(&mut self) {
        if let Some((_, phase, timeline, clock)) = self.old.take() {
            self.show(phase, timeline);
            self.clock = clock;
        }
    }

    /// A friend's morning: what they put down is seen first.
    pub fn open_invite(&mut self, invite: &Invite) {
        let mut harbour = Harbour::visit(invite);
        let board = harbour.standing();
        let Ok(made) = harbour.put(invite.thing, invite.spot) else {
            return;
        };
        self.end_again();
        self.visit = Some(Visit {
            harbour,
            theirs: made.links.len() - 1,
            ours: None,
        });
        let start = Stage::morning(&board, &[]);
        self.act(start, &board, &made, invite.day as usize + invite.spot, 0);
    }

    /// Back from a friend's harbour.
    pub fn home(&mut self) {
        if self.visit.take().is_some() {
            self.outcome = None;
            self.wake();
        }
    }

    /// The same morning again, for something else.
    pub fn once_more(&mut self) {
        if self.phase != Phase::Done {
            return;
        }
        let harbour = match &mut self.visit {
            Some(visit) => &mut visit.harbour,
            None => &mut self.own,
        };
        if let Err(error) = harbour.take_back() {
            return eprintln!("world-machine: {error}");
        }
        self.unsaved |= self.visit.is_none();
        let from = self.timeline.at(self.timeline.length).stage;
        self.dawn(from);
    }

    fn dawn(&mut self, from: Stage) {
        self.outcome = None;
        let (standing, marks) = (self.harbour().standing(), self.harbour().marks());
        self.show(Phase::Dawn, dawn(from, &standing, &names(&marks)));
    }

    /// On to the next: ends what is playing, or the day.
    pub fn go_on(&mut self) {
        let over = self.timeline.length;
        match self.phase {
            Phase::Morning => {}
            Phase::Chain | Phase::Last | Phase::Dawn => self.clock = self.clock.max(over),
            // Whoever hurried here has not seen it yet.
            Phase::Done if self.clock < over + BREATH => {}
            Phase::Done => match self.visiting() {
                None => {
                    let end = self.timeline.at(over).stage;
                    self.show(Phase::Dusk, Timeline::still(end));
                }
                Some((_, None)) => self.once_more(),
                Some(_) => self.home(),
            },
            Phase::Again(_) => self.end_again(),
            Phase::Dusk => self.clock = self.clock.max(DUSK),
        }
    }

    /// Lets `seconds` go by, and tells what is heard in them.
    pub fn tick(&mut self, seconds: f32) -> Vec<Sound> {
        let from = self.clock;
        self.clock += seconds;
        let mut heard: Vec<_> = self.timeline.heard(from, self.clock).collect();
        let over = self.clock >= self.timeline.length;
        match self.phase {
            Phase::Morning if over => {
                self.rest += seconds;
                if self.rest > REST && !self.calm {
                    self.turn += 1;
                    let stage = self.timeline.at(self.clock).stage;
                    let placed = self.harbour().standing();
                    let told = pastime(stage, self.turn as u64, &placed);
                    self.show(Phase::Morning, told);
                }
            }
            Phase::Chain if over => {
                self.phase = Phase::Done;
                heard.push(Sound::Music(false));
                if self.outcome.as_ref().is_some_and(|it| it.scene.is_some()) {
                    heard.push(Sound::Once("shutter"));
                }
            }
            Phase::Again(_) if self.clock > self.timeline.length + 0.4 => {
                heard.push(Sound::Music(false));
                self.end_again();
            }
            Phase::Dusk if self.clock > DUSK => {
                if self.own.ends() {
                    self.last();
                } else {
                    heard.push(self.tomorrow());
                }
            }
            Phase::Last if over => {
                heard.push(Sound::Music(false));
                heard.push(self.tomorrow());
            }
            Phase::Dawn if over => self.settle(),
            _ => {}
        }
        heard
    }

    fn tomorrow(&mut self) -> Sound {
        let mut night = self.frame().stage;
        night.night = 1.0;
        if self.own.next_day().is_ok() {
            self.unsaved = true;
        }
        self.dawn(night);
        Sound::Once("wave")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harbour::SPOTS;

    fn until(game: &mut Game, phase: Phase) -> Vec<Sound> {
        let mut heard = Vec::new();
        for _ in 0..6000 {
            if *game.phase() == phase {
                return heard;
            }
            heard.extend(game.tick(1.0 / 30.0));
        }
        panic!("stuck at {:?}", game.phase());
    }

    /// On from what came of the day, once it has been seen.
    fn leave(game: &mut Game) {
        game.go_on();
        assert_eq!(*game.phase(), Phase::Done, "not at once");
        game.tick(1.0);
        game.go_on();
    }

    /// Something of today's that comes to a scene, the longer the better.
    fn best(harbour: &Harbour) -> (usize, usize) {
        let offer = harbour.offer().into_iter();
        let all = offer.flat_map(|thing| (0..SPOTS.len()).map(move |spot| (thing, spot)));
        let worth = |(thing, spot): &(usize, usize)| {
            let made = harbour.would(*thing, *spot);
            (made.scene.is_some(), made.links.len())
        };
        all.max_by_key(worth).unwrap()
    }

    /// The first morning on which something comes to a scene.
    fn game() -> Game {
        let mut harbour = Harbour::new(3);
        loop {
            let (thing, spot) = best(&harbour);
            if harbour.would(thing, spot).scene.is_some() {
                return Game::new(harbour);
            }
            harbour.put(thing, spot).unwrap();
            harbour.next_day().unwrap();
        }
    }

    #[test]
    fn a_day_goes_from_the_tide_to_a_new_page_to_the_next_tide() {
        let mut game = game();
        assert!(game.open() && game.take_unsaved());
        let day = game.own().day();
        let (thing, spot) = best(game.harbour());
        game.put(thing, spot).unwrap();
        assert!(game.take_unsaved());
        assert_eq!((game.phase(), game.outcome()), (&Phase::Chain, None));
        let mut most = 0;
        while *game.phase() == Phase::Chain {
            assert!(game.close().is_some());
            assert_eq!(game.seen(), 0);
            most = most.max(game.count());
            game.tick(1.0 / 30.0);
        }
        let outcome = game.outcome().unwrap().clone();
        assert_eq!(outcome.links, most);
        assert_eq!(outcome.trail[0], Actor::thing(thing));
        assert!(game.page(outcome.scene.unwrap()).is_some());
        // It stays until the player has had enough of it.
        for _ in 0..900 {
            game.tick(0.1);
        }
        assert_eq!(*game.phase(), Phase::Done);
        game.go_on();
        until(&mut game, Phase::Dawn);
        assert!(game.frame().stage.night > 0.9);
        until(&mut game, Phase::Morning);
        assert_eq!(game.own().day(), day + 1);
        assert_eq!(game.frame().stage.night, 0.0);
    }

    #[test]
    fn a_day_can_be_had_again() {
        let mut game = game();
        let (day, before) = (game.own().day(), game.own().standing());
        let (thing, spot) = best(game.harbour());
        game.put(thing, spot).unwrap();
        game.go_on();
        until(&mut game, Phase::Done);
        game.once_more();
        until(&mut game, Phase::Morning);
        assert_eq!((game.own().day(), game.own().standing()), (day, before));
        assert!(game.own().offer().contains(&thing));
        assert!(game.own().best() > 0 && game.own().pages().len() == 1);
    }

    #[test]
    fn a_game_left_in_the_middle_of_a_day_opens_on_the_next_morning() {
        let mut harbour = Harbour::new(5);
        harbour.put(harbour.offer()[0], 2).unwrap();
        let game = Game::new(harbour);
        assert!(game.open());
        assert_eq!(game.own().day(), 2);
    }

    #[test]
    fn an_old_page_plays_again_and_changes_nothing() {
        let mut game = game();
        let (thing, spot) = best(game.harbour());
        game.put(thing, spot).unwrap();
        game.go_on();
        until(&mut game, Phase::Done);
        let outcome = game.outcome().unwrap().clone();
        let scene = outcome.scene.unwrap();
        game.take_unsaved();
        let before = game.own().world().events().len();
        game.play_again(scene);
        assert_eq!(*game.phase(), Phase::Again(scene));
        until(&mut game, Phase::Done);
        assert_eq!(game.outcome(), Some(&outcome));
        assert_eq!(game.own().world().events().len(), before);
        assert!(!game.take_unsaved());
    }

    /// A friend's morning is seen, tried once and left, and one's own
    /// harbour is as it was.
    #[test]
    fn a_friends_morning_is_seen_and_then_tried() {
        let mut theirs = Harbour::new(8);
        let (thing, spot) = best(&theirs);
        let made = theirs.put(thing, spot).unwrap();
        let invite = Invite::read(&theirs.invite().unwrap().name()).unwrap();

        let mut game = Game::new(Harbour::new(3));
        let before = game.own().world().events().len();
        game.take_unsaved();
        game.open_invite(&invite);
        until(&mut game, Phase::Done);
        assert_eq!(game.outcome().unwrap().trail, trail(&made.links));
        assert_eq!(game.visiting(), Some((made.links.len() - 1, None)));
        leave(&mut game);
        until(&mut game, Phase::Morning);
        assert_eq!(game.harbour().offer(), theirs.offer());
        let other = theirs.offer().into_iter().find(|it| *it != thing).unwrap();
        game.put(other, 0).unwrap();
        until(&mut game, Phase::Done);
        let ours = game.outcome().unwrap().links;
        assert_eq!(game.visiting(), Some((made.links.len() - 1, Some(ours))));
        // It can be sent back.
        assert_eq!(game.harbour().invite().unwrap().thing, other);
        leave(&mut game);
        assert!(game.open() && game.visiting().is_none());
        assert_eq!(game.own().world().events().len(), before);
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
        for _ in 0..170 {
            game.tick(1.0 / 30.0);
        }
        let before = game.frame().stage;
        game.put(game.harbour().offer()[0], 3).unwrap();
        let after = game.frame().stage;
        for who in 0..8 {
            let who = Actor::resident(who);
            assert_eq!(before.get(who).get(Part::X), after.get(who).get(Part::X));
        }
    }

    /// The night the album is full nobody goes home, and then it is another
    /// day like any other.
    #[test]
    fn the_last_night_plays_and_the_days_go_on() {
        let mut harbour = Harbour::new(3);
        for _ in 0..3000 {
            let (thing, spot) = best(&harbour);
            harbour.put(thing, spot).unwrap();
            if harbour.full() {
                break;
            }
            harbour.next_day().unwrap();
        }
        assert!(harbour.ends());
        let day = harbour.day();
        let mut game = Game::new(harbour);
        assert_eq!(*game.phase(), Phase::Last);
        assert!(game.frame().stage.night > 0.9);
        until(&mut game, Phase::Morning);
        assert_eq!(game.own().day(), day + 1);
        assert!(game.own().full() && !game.own().ends());
    }
}
