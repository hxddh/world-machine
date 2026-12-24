#![forbid(unsafe_code)]

pub mod achievements;
mod actions;
#[cfg(test)]
mod agency;
mod almanac;
mod almanac_page;
mod arrival;
#[cfg(test)]
mod art_tests;
mod behaviors;
mod book;
mod chapters;
mod drawings;
mod drift;
#[cfg(test)]
mod exploit_tests;
#[cfg(test)]
mod favours_tests;
mod finds;
#[cfg(test)]
mod first_minutes;
mod firsts;
mod fishing;
mod handwork;
mod hardship;
mod host;
mod interventions;
mod keeper;
mod kin;
mod legends;
#[cfg(test)]
mod lexicon_tests;
mod life;
mod livelihood;
mod local_economy;
mod model;
mod moments;
mod payroll;
mod persistence;
#[cfg(test)]
mod players;
mod plots;
#[cfg(test)]
mod plots_tests;
mod projection;
mod reciprocity;
mod recovery;
#[cfg(test)]
mod red_team;
#[cfg(test)]
mod seams_tests;
mod seed;
mod social;
mod speech;
mod staffing;
mod story;
mod talk;
mod town;
pub mod upgrade;
#[cfg(test)]
mod voice_tests;
mod voices;
#[cfg(test)]
mod words_tests;
mod years;

use std::error::Error;
use world_agent::{
    AgentExecutor, AgentRuntime, AvailableAction, MockAgentRuntime, ScopedPerception,
};
use world_core::{
    ActionRegistry, ActionRequest, BehaviorRegistry, BehaviorRuntime, Event, EventId, World,
};
use world_projection::ProjectionSnapshot;

#[cfg(test)]
pub(crate) use world_core::Value;

pub use host::{
    tiny_society_registration, tiny_society_registration_with_listener, ListenerFactory,
};
pub use model::{
    BAKERY, EMMA, EVAN, HARBOR, JONAS, JONAS_BOAT, LEO, MARA, MIA, NOAH, PUB, SCHOOL, SOFIA,
    WEDDING_ORDER,
};
pub use persistence::{
    tiny_society_pack_ref, VisitCursor, TINY_SOCIETY_PACK_ID, TINY_SOCIETY_PACK_VERSION,
};

/// Tiny Society in Simplified Chinese: English, a tab, then the
/// translation, a line each.
pub const ZH_HANS: &str = include_str!("../locales/zh-Hans.tsv");

/// Tiny Society in Japanese, the same way.
pub const JA: &str = include_str!("../locales/ja.tsv");

/// The core residents' own lines as templates and what fills them, for
/// showing every one of them in another language.
pub type VoiceTemplates = Vec<(
    &'static [&'static str],
    &'static [(&'static str, &'static [&'static str])],
)>;

/// Every name a Tiny Society person can have, and the people its
/// residents speak of who are never seen ("Old Tam", "the Clark twins").
/// A name is shown in Latin letters in every language, as it is written.
pub fn people_names() -> Vec<&'static str> {
    [
        "Jonas", "Mara", "Leo", "Emma", "Mia", "Noah", "Evan", "Sofia", "Ivo", "Ada",
    ]
    .into_iter()
    .chain(life::VISITOR_NAMES.iter().copied())
    .chain(kin::CHILD_NAMES.iter().copied())
    .chain(["Tam", "Clark", "Bess", "Pike"])
    .collect()
}

pub fn voice_templates() -> VoiceTemplates {
    [JONAS, MARA, LEO, EMMA, MIA, NOAH, EVAN, SOFIA]
        .into_iter()
        .filter_map(voices::voice)
        .map(|voice| (voice.lines, voice.slots))
        .collect()
}

pub const RETAIN_WORKER_COMMAND: &str = "tiny-society.retain-worker";
pub const REOPEN_BAKERY_COMMAND: &str = "tiny-society.reopen-bakery";
pub const LEAN_REOPEN_BAKERY_COMMAND: &str = "tiny-society.reopen-bakery-lean";
pub const REPAIR_BOAT_COMMAND: &str = "tiny-society.repair-sea-finch";
pub const SELL_BOAT_COMMAND: &str = "tiny-society.sell-sea-finch";
pub const MEND_BOAT_TOGETHER_COMMAND: &str = "tiny-society.mend-sea-finch-together";
pub const TAKE_JONAS_ON_COMMAND: &str = "tiny-society.take-jonas-on";
pub const BAKERY_REOPEN_INVESTMENT: i64 = 120;

pub struct TinySociety {
    world: World,
    actions: &'static ActionRegistry,
    behaviors: BehaviorRegistry,
}

#[derive(Clone)]
pub struct TinySocietyBranch {
    world: World,
}

pub(crate) use lives::shown::{guest_words, guests_staying};

/// Mark each choice with how it would move the town's gauges, by making it
/// on a copy of the town and reading them again. The town's rules answer the
/// same way twice, so the mark is what will happen, not a guess.
pub(crate) fn with_previews(world: &World, snapshot: ProjectionSnapshot) -> ProjectionSnapshot {
    // What each choice would do is the same for as long as the town stands
    // as it does, so it is worked out once for each way it stands.
    let kept =
        world.as_it_stands(|| Previews(previews(world, &snapshot.commands, &snapshot.gauges)));
    previewed(world, snapshot, &kept)
}

/// The snapshot with its guests, and each choice marked with what it
/// would do: from `kept`, if it was worked out for these very choices.
fn previewed(
    world: &World,
    mut snapshot: ProjectionSnapshot,
    kept: &Previews,
) -> ProjectionSnapshot {
    world_projection::with_guests(&mut snapshot, &guests_staying(world, &life::cast()));
    let choices = || {
        snapshot
            .commands
            .iter()
            .filter(|command| command.hand.is_none())
    };
    let fresh;
    let previews = if kept.0.len() == choices().count()
        && kept
            .0
            .iter()
            .zip(choices())
            .all(|((id, _), command)| *id == command.id)
    {
        &kept.0
    } else {
        fresh = previews(world, &snapshot.commands, &snapshot.gauges);
        &fresh
    };
    for ((_, moves), command) in previews.iter().zip(
        snapshot
            .commands
            .iter_mut()
            .filter(|command| command.hand.is_none()),
    ) {
        if let Some(moves) = moves {
            command.moves = moves.clone();
        }
    }
    snapshot
}

/// The harbour as the player is shown it (with what changed since the
/// `since`th event, if asked), kept with the World for as long as it stands
/// as it does: looking again at a harbour nothing has changed costs a copy,
/// as it does of a Pack in a process of its own.
pub(crate) fn shown(world: &World, since: Option<usize>) -> ProjectionSnapshot {
    let standing = world.standing();
    let kept = world.derived::<Shown>(|kept| match kept {
        Some(kept) if kept.standing == standing && kept.since == since => kept,
        kept => {
            if let Some(stale) = kept {
                let_go_later(stale);
            }
            std::sync::Arc::new(Shown {
                standing,
                since,
                snapshot: show(world, since),
            })
        }
    });
    kept.snapshot.clone()
}

/// Lets go of a snapshot the World no longer stands as away from the turn:
/// a three-year harbour's takes milliseconds to free, which a turn would
/// otherwise wait for. It is freed once nothing else holds it (the World
/// keeps it until the new one replaces it, and a copy of the World may keep
/// it longer).
fn let_go_later(stale: std::sync::Arc<Shown>) {
    use std::sync::mpsc::{channel, RecvTimeoutError, Sender};
    use std::sync::{Arc, Mutex, OnceLock};
    use std::time::Duration;
    static LET_GO: OnceLock<Option<Mutex<Sender<Arc<Shown>>>>> = OnceLock::new();
    let sender = LET_GO.get_or_init(|| {
        let (sender, receiver) = channel::<Arc<Shown>>();
        std::thread::Builder::new()
            .name("tiny-society-let-go".into())
            .spawn(move || {
                let mut held = Vec::new();
                loop {
                    // Asleep while it holds nothing; while it holds
                    // something still in use, it looks again now and then.
                    let next = if held.is_empty() {
                        receiver.recv().map_err(|_| RecvTimeoutError::Disconnected)
                    } else {
                        receiver.recv_timeout(Duration::from_millis(50))
                    };
                    match next {
                        Ok(stale) => held.push(stale),
                        Err(RecvTimeoutError::Timeout) => {}
                        Err(RecvTimeoutError::Disconnected) => return,
                    }
                    held.retain(|stale| Arc::strong_count(stale) > 1);
                }
            })
            .ok()
            .map(|_| Mutex::new(sender))
    });
    if let Some(sender) = sender {
        if let Ok(sender) = sender.lock() {
            // With nowhere to send it, it is let go of here, as before.
            let _ = sender.send(stale);
        }
    }
}

/// The harbour's snapshot, with what each choice would do worked out on a
/// thread of its own meanwhile: trying the choices on a copy reads the
/// World and changes nothing, so the snapshot is the same whichever
/// finishes first.
fn show(world: &World, since: Option<usize>) -> ProjectionSnapshot {
    std::thread::scope(|scope| {
        let trying = std::thread::Builder::new()
            .name("tiny-society-previews".into())
            .spawn_scoped(scope, || {
                world.as_it_stands(|| {
                    let commands = projection::available_commands(world);
                    Previews(previews(world, &commands, &projection::gauges(world)))
                })
            });
        let snapshot = projection::snapshot_since(world, since);
        let kept = match trying {
            Ok(trying) => trying
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic)),
            // No thread to be had: worked out here instead.
            Err(_) => world
                .as_it_stands(|| Previews(previews(world, &snapshot.commands, &snapshot.gauges))),
        };
        previewed(world, snapshot, &kept)
    })
}

/// A snapshot kept by [`shown`], with where the World stood.
struct Shown {
    standing: world_core::Standing,
    since: Option<usize>,
    snapshot: ProjectionSnapshot,
}

/// How each choice on offer (by its id) would move the town's gauges, if
/// it can be made.
struct Previews(Vec<(String, Option<Vec<world_projection::GaugeMove>>)>);

fn previews(
    world: &World,
    commands: &[world_projection::ProjectionCommand],
    before: &[world_projection::Gauge],
) -> Vec<(String, Option<Vec<world_projection::GaugeMove>>)> {
    // One copy for every choice, each tried and then taken back: going back
    // to a checkpoint leaves the copy exactly as it was, so each mark is
    // what that choice alone would do.
    let mut copy = TinySocietyBranch {
        world: world.sketch(world_projection::RECENT_EVENTS),
    };
    let mut previews = Vec::new();
    for command in commands {
        // A deed of the player's own hands is not a choice to weigh.
        if command.hand.is_some() {
            continue;
        }
        let checkpoint = copy.world.checkpoint();
        let moves = copy
            .invoke_projection_command(&command.id)
            .is_ok()
            .then(|| world_projection::gauge_moves(before, &projection::gauges(&copy.world)));
        previews.push((command.id.clone(), moves));
        copy.world.rollback(checkpoint);
    }
    previews
}

impl TinySocietyBranch {
    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn projection_snapshot(&self) -> ProjectionSnapshot {
        shown(&self.world, None)
    }

    /// A story the harbour tells about itself: a legend, a moment or a
    /// year's almanac. Read from the history alone; changes nothing.
    pub fn story(
        &self,
        request: world_projection::StoryRequest,
    ) -> Option<world_projection::StoryPage> {
        use world_projection::{StoryPage, StoryRequest};
        match request {
            StoryRequest::Legend(subject) => {
                legends::legend(&self.world, subject).map(StoryPage::Legend)
            }
            StoryRequest::Moment(id) => moments::moment(&self.world, &id).map(StoryPage::Moment),
            StoryRequest::Almanac(year) => {
                let moments = moments::moments(&self.world);
                almanac_page::almanac(&self.world, year, &moments).map(StoryPage::Almanac)
            }
            StoryRequest::Scene(event) => legends::scene(&self.world, event).map(StoryPage::Scene),
        }
    }

    /// On the player's return, someone who thinks well of them leaves them
    /// something, with a line about the latest of what happened since
    /// `since`.
    pub fn leave_keepsake(&mut self, since: VisitCursor) -> Result<Vec<EventId>, Box<dyn Error>> {
        let start = since.event_count.min(self.world.events().len());
        // The film of the return tells its beats; the note tells something
        // it has not, so nothing is told twice in a row.
        let filmed = projection::briefing_from(&self.world, Some(start), true)
            .items
            .into_iter()
            .filter_map(|item| match item.selection {
                Some(world_projection::SelectionId::Event(id)) => Some(id),
                _ => None,
            })
            .collect::<std::collections::BTreeSet<_>>();
        let told = self.world.events()[start..]
            .iter()
            .rev()
            .filter(|event| !filmed.contains(&event.id))
            .filter(|event| {
                lives::is_news(event) || event.kind == "festival_held" || story::is_storylet(event)
            })
            .find_map(|event| story::told(&self.world, event).map(|told| (event.id, told)));
        // The keepsake follows what its note tells of, or else the last day
        // that passed while the player was away.
        let cause = told.as_ref().map(|(id, _)| *id).or_else(|| {
            self.world.events()[start..]
                .iter()
                .rev()
                .find(|event| calendar::is_day_begun(event))
                .map(|event| event.id)
        });
        let why = told.map(|(_, told)| format!("{told}.")).unwrap_or_default();
        let actions = build_action_registry()?;
        let left = following(&mut self.world, cause, |world| {
            lives::welcome_back(world, actions, &life::cast(), &why, &firsts::quiet_days())
        })?;
        Ok(left.into_iter().collect())
    }

    /// A new harbour as a new player finds it: Day 1, fair weather, and
    /// someone coming over to say hello before anything is asked. The
    /// harbour's old storm is not part of it (see [`arrival`]).
    pub fn new_world() -> Result<Self, Box<dyn Error>> {
        let actions = build_action_registry()?;
        let mut world = World::new(seed::seed_world()?);
        world.advance_to(actions, persistence::WORLD_DAY_TICKS)?;
        world.execute(actions, &ActionRequest::new("harbour_arrived"))?;
        let mut branch = Self { world };
        branch.begin_story()?;
        Ok(branch)
    }

    /// Starts the storyteller. A new World opens on the place, and its
    /// first question waits for the player's first deed. All of it follows
    /// from the player's arrival, when there was one.
    pub fn begin_story(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let actions = build_action_registry()?;
        let arrived = self
            .world
            .events_of_kind(&["arrived"])
            .last()
            .map(|event| event.id);
        following(&mut self.world, arrived, |world| {
            let mut events = story::tick(world, actions, false)?;
            // Someone comes over to say hello, and the first question follows.
            // The one who says hello names who the player is here.
            let hello = if arrived.is_some() { keeper::HELLO } else { "" };
            events.extend(lives::greet_saying(world, actions, &life::cast(), hello)?);
            events.extend(story::first_question(world, actions)?);
            Ok(events)
        })
    }

    pub fn fork_before_event(&mut self, event_id: EventId) -> Result<(), Box<dyn Error>> {
        let position = self
            .world
            .events()
            .iter()
            .position(|event| event.id == event_id)
            .ok_or_else(|| std::io::Error::other(format!("unknown event {event_id}")))?;
        self.world = self.world.fork_after(position)?;
        Ok(())
    }

    pub fn invoke_projection_command(
        &mut self,
        command_id: &str,
    ) -> Result<Vec<EventId>, Box<dyn Error>> {
        match command_id {
            RETAIN_WORKER_COMMAND => self.continue_with_retention(),
            REOPEN_BAKERY_COMMAND => self.reopen_bakery(),
            LEAN_REOPEN_BAKERY_COMMAND => recovery::reopen_lean(self),
            REPAIR_BOAT_COMMAND => self.repair_boat_with_leo(),
            SELL_BOAT_COMMAND => self.sell_sea_finch(),
            MEND_BOAT_TOGETHER_COMMAND => self.mend_sea_finch_together(),
            TAKE_JONAS_ON_COMMAND => self.take_jonas_on(),
            story::WAIT_COMMAND => self.pass_days(1, false),
            world_projection::SITTING_BEGINS_COMMAND => self.morning(),
            _ if story::parse_command(command_id).is_some() => self.answer(command_id),
            _ if life::parse_command(command_id).is_some() => self.answer_life(command_id),
            _ if kin::parse_command(command_id).is_some() => self.place_memorial(command_id),
            _ if handwork::parse_command(command_id).is_some() => self.do_deed(command_id),
            _ if plots::parse_command(command_id).is_some() => self.mark(command_id),
            _ if command_id.starts_with(life::SUGGEST_COMMAND) => self.suggest(command_id),
            _ if conversation::report::parse_command(command_id).is_some() => {
                self.report(command_id)
            }
            _ => Err(
                std::io::Error::other(format!("unknown projection command: {command_id}")).into(),
            ),
        }
    }

    /// A sitting begins (v0.30 S4): this day's morning comes, if it has
    /// not, after the day's beginning, with its letter, its main question,
    /// what was tended overnight and a find (the ritual System). Refused
    /// when the day has had its morning, or on the harbour's first day, so
    /// a host knows a morning came only when one did.
    pub fn morning(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let actions = build_action_registry()?;
        let day = self
            .world
            .events_of_kind(&[calendar::DAY_BEGAN])
            .last()
            .map(|event| event.id);
        let questions = ritual::questions_put(&projection::available_commands(&self.world));
        let came = ritual::morning(&mut self.world, actions, &life::rite(), day, &questions)?
            .ok_or_else(|| std::io::Error::other("this day has had its morning"))?;
        Ok(vec![came])
    }

    /// Someone from another of the player's Worlds visits: a letter for
    /// the letter box and, if the week has room, something to keep.
    pub fn host(
        &mut self,
        guest: &world_projection::Guest,
    ) -> Result<Vec<EventId>, Box<dyn Error>> {
        let actions = build_action_registry()?;
        let (look, drawing) = (guest.look_code(), guest.drawing_code());
        // A guest's visit is the player's doing, from another of their
        // Worlds: a root of its own.
        Ok(vec![lives::host_guest_with(
            &mut self.world,
            actions,
            &life::cast(),
            &guest_words(guest, &look, &drawing),
        )?])
    }

    /// The player suggests something; the harbour decides how it goes.
    fn suggest(&mut self, command_id: &str) -> Result<Vec<EventId>, Box<dyn Error>> {
        let idea = command_id.trim_start_matches(life::SUGGEST_COMMAND);
        let actions = build_action_registry()?;
        let request = lives::suggestion_request(idea, life::fair(&self.world));
        Ok(vec![self.world.execute(actions, &request)?.id])
    }

    /// Reports something said to the player ("report this line"): an
    /// Event caused by the exchange it reports, nothing else.
    fn report(&mut self, command_id: &str) -> Result<Vec<EventId>, Box<dyn Error>> {
        let spoken = conversation::report::parse_command(command_id)
            .ok_or_else(|| std::io::Error::other(format!("not a report: {command_id}")))?;
        let actions = build_action_registry()?;
        let id = conversation::report::report(&mut self.world, actions, spoken)
            .map_err(std::io::Error::other)?;
        Ok(vec![id])
    }

    /// Answers one of the storyteller's storylets, and lets the town react.
    fn answer(&mut self, command_id: &str) -> Result<Vec<EventId>, Box<dyn Error>> {
        let (storylet, choice) = story::parse_command(command_id)
            .ok_or_else(|| std::io::Error::other(format!("not a storylet: {command_id}")))?;
        let actions = build_action_registry()?;
        let mut behaviors = BehaviorRegistry::new();
        behaviors::register(&mut behaviors)?;
        // The answer follows the question it answers; all that comes of it
        // follows the answer.
        let event = self
            .world
            .execute(
                actions,
                &storylets::choose_request_in(&self.world, storylet, choice),
            )?
            .id;
        self.world.following(event, |world| {
            let run = BehaviorRuntime::run_from_event(world, actions, &behaviors, event, 32)?;
            let mut events = vec![event];
            events.extend(run.generated_events);
            // The harbour sees the player here: it takes up the works they
            // let wait.
            events.extend(story::player_seen(world, actions)?);
            // A work just finished leaves something to keep, and a
            // gathering may bring two people together.
            events.extend(story::mementos(world, actions, &[event])?);
            events.extend(story::gathered(world, actions, event)?);
            Ok(events)
        })
    }

    /// The player puts up a bench for someone the harbour lost, where they
    /// choose.
    fn place_memorial(&mut self, command_id: &str) -> Result<Vec<EventId>, Box<dyn Error>> {
        let (who, spot) = kin::parse_command(command_id)
            .ok_or_else(|| std::io::Error::other(format!("not a memorial: {command_id}")))?;
        let actions = build_action_registry()?;
        let mut request = lives::memorial_request(who, true, spot);
        if let Some(died) = self
            .world
            .events_of_kind(&["died"])
            .into_iter()
            .rev()
            .find(|event| event.payload.get("who") == Some(&world_core::Value::Entity(who)))
        {
            request = request.caused_by(died.id);
        }
        Ok(vec![self.world.execute(actions, &request)?.id])
    }

    fn answer_life(&mut self, command_id: &str) -> Result<Vec<EventId>, Box<dyn Error>> {
        let (situation, answer) = life::parse_command(command_id)
            .ok_or_else(|| std::io::Error::other(format!("not a situation: {command_id}")))?;
        let actions = build_action_registry()?;
        let event = self
            .world
            .execute(
                actions,
                &lives::answer_request_in(&self.world, situation, answer),
            )?
            .id;
        Ok(vec![event])
    }

    /// Says something to someone in the player's own words, and records
    /// what they were heard to mean and what was answered. The day does
    /// not pass.
    pub fn say(
        &mut self,
        who: world_core::EntityId,
        words: &str,
    ) -> Result<Vec<EventId>, Box<dyn Error>> {
        self.say_with(who, words, &mut conversation::OwnEars)
    }

    /// Says something to someone, heard by a listener of the player's
    /// choosing, such as a language model; what it hears is only a
    /// proposal the rules check.
    pub fn say_with(
        &mut self,
        who: world_core::EntityId,
        words: &str,
        listener: &mut dyn conversation::Listener,
    ) -> Result<Vec<EventId>, Box<dyn Error>> {
        let request =
            speech::say(&self.world, who, words, listener).map_err(std::io::Error::other)?;
        self.said(request)
    }

    /// Says the open favour's quick reply to someone, chosen with a click:
    /// done as the favour offers, never heard, whatever language the
    /// player's button showed it in.
    pub fn say_offered(
        &mut self,
        who: world_core::EntityId,
        words: &str,
    ) -> Result<Vec<EventId>, Box<dyn Error>> {
        let request =
            speech::say_offered(&self.world, who, words).map_err(std::io::Error::other)?;
        self.said(request)
    }

    /// Records what the player said, and what it did.
    fn said(&mut self, request: world_core::ActionRequest) -> Result<Vec<EventId>, Box<dyn Error>> {
        let actions = build_action_registry()?;
        let event = self.world.execute(actions, &request)?.id;
        self.world.following(event, |world| {
            let mut events = vec![event];
            events.extend(speech::favour_done(world, actions, event)?);
            events.extend(story::after_first_deed(world, actions)?);
            Ok(events)
        })
    }

    /// The player paints a design on something, or names it: the harbour
    /// checks it like anything else, and it changes nothing else.
    /// A design or a name the player gave, as a typed intent (protocol
    /// v8): `what` is `design` or `name`, `target` the command the harbour
    /// offered, `argument` the design's text or the name.
    pub fn mark_typed(
        &mut self,
        what: &str,
        target: &str,
        argument: &str,
    ) -> Result<Vec<EventId>, Box<dyn Error>> {
        let request = plots::typed_request(what, target, argument)
            .ok_or_else(|| std::io::Error::other(format!("not a {what}: {target}")))?;
        let actions = build_action_registry()?;
        Ok(vec![self.world.execute(actions, &request)?.id])
    }

    fn mark(&mut self, command_id: &str) -> Result<Vec<EventId>, Box<dyn Error>> {
        let request = plots::request(command_id)
            .ok_or_else(|| std::io::Error::other(format!("not a mark: {command_id}")))?;
        let actions = build_action_registry()?;
        Ok(vec![self.world.execute(actions, &request)?.id])
    }

    fn do_deed(&mut self, command_id: &str) -> Result<Vec<EventId>, Box<dyn Error>> {
        let deed = handwork::parse_command(command_id)
            .ok_or_else(|| std::io::Error::other(format!("not a deed: {command_id}")))?;
        let actions = build_action_registry()?;
        if deed == handwork::UNDO {
            return Ok(vec![
                self.world.execute(actions, &hands::undo_request())?.id,
            ]);
        }
        let event = self.world.execute(actions, &hands::do_request(deed))?.id;
        // Everything the deed brings about follows from it.
        self.world.following(event, |world| {
            let mut events = vec![event];
            // Someone nearby says what they make of it, and in a new
            // harbour the first question follows.
            let made = world.event(event).is_some_and(|made| {
                matches!(
                    made.kind.as_str(),
                    "built_by_hand" | "decorated_by_hand" | "planted_by_hand"
                )
            });
            events.extend(lives::react_to(world, actions, &life::cast(), event)?);
            // Making something of their own, the player lends a hand with
            // what the harbour is making of its own accord.
            if made {
                let lent = story::lend_a_hand(world, actions)?;
                events.extend(story::mementos(world, actions, &lent)?);
                events.extend(lent);
            }
            events.extend(story::after_first_deed(world, actions)?);
            Ok(events)
        })
    }

    pub fn continue_with_retention(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let order_loss = self
            .world
            .events()
            .iter()
            .rev()
            .find(|event| event.kind == "order_lost")
            .map(|event| event.id)
            .ok_or_else(|| std::io::Error::other("branch has no lost order to respond to"))?;
        if self
            .world
            .events()
            .iter()
            .any(|event| event.kind == "worker_retained")
        {
            return Err(std::io::Error::other("Jonas has already been retained").into());
        }

        let actions = build_action_registry()?;
        let retained = self
            .world
            .execute(
                actions,
                &ActionRequest::new("retain_worker")
                    .actor(MARA)
                    .caused_by(order_loss),
            )?
            .id;

        let next_shift = self.world.world_time() + 5;
        self.world.schedule_at(
            next_shift,
            ActionRequest::new("work_shift")
                .actor(JONAS)
                .arg("worker", JONAS)
                .arg("workplace", BAKERY)
                .arg("wage", 18_i64)
                .caused_by(retained),
        )?;

        let mut events = vec![retained];
        events.extend(self.world.advance_to(actions, next_shift)?);
        Ok(events)
    }

    pub fn reopen_bakery(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let closure = self
            .world
            .events()
            .iter()
            .rev()
            .find(|event| event.kind == "bakery_closed")
            .map(|event| event.id)
            .ok_or_else(|| std::io::Error::other("the bakery has not closed"))?;
        let actions = build_action_registry()?;
        let reopened = self
            .world
            .execute(
                actions,
                &ActionRequest::new("reopen_bakery")
                    .actor(MARA)
                    .caused_by(closure),
            )?
            .id;
        Ok(vec![reopened])
    }

    pub fn sell_sea_finch(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let withdrawal = self
            .world
            .events()
            .iter()
            .rev()
            .find(|event| event.kind == "backing_withdrawn")
            .map(|event| event.id)
            .ok_or_else(|| {
                std::io::Error::other("Sea Finch is not for sale while her repair is still backed")
            })?;
        let actions = build_action_registry()?;
        let sold = self
            .world
            .execute(
                actions,
                &ActionRequest::new("sell_sea_finch")
                    .actor(JONAS)
                    .caused_by(withdrawal),
            )?
            .id;
        Ok(vec![sold])
    }

    /// With Leo's backing gone, everyone mends Sea Finch together.
    pub fn mend_sea_finch_together(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let withdrawal = self
            .world
            .events()
            .iter()
            .rev()
            .find(|event| event.kind == "backing_withdrawn")
            .map(|event| event.id)
            .ok_or_else(|| std::io::Error::other("Leo's backing still stands"))?;
        let actions = build_action_registry()?;
        let mended = self
            .world
            .execute(
                actions,
                &ActionRequest::new("mend_sea_finch_together")
                    .actor(JONAS)
                    .caused_by(withdrawal),
            )?
            .id;
        Ok(vec![mended])
    }

    pub fn take_jonas_on(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let asked = self
            .world
            .events()
            .iter()
            .rev()
            .find(|event| event.kind == "work_sought")
            .map(|event| event.id)
            .ok_or_else(|| std::io::Error::other("Jonas has not asked the bakery for work"))?;
        let actions = build_action_registry()?;
        let taken_on = self
            .world
            .execute(
                actions,
                &ActionRequest::new("take_jonas_on")
                    .actor(MARA)
                    .caused_by(asked),
            )?
            .id;
        Ok(vec![taken_on])
    }

    pub fn repair_boat_with_leo(&mut self) -> Result<Vec<EventId>, Box<dyn Error>> {
        let support = self
            .world
            .events()
            .iter()
            .rev()
            .find(|event| event.kind == "support_received")
            .map(|event| event.id)
            .ok_or_else(|| std::io::Error::other("Leo has not supported Jonas yet"))?;
        let actions = build_action_registry()?;
        let repaired = self
            .world
            .execute(
                actions,
                &ActionRequest::new("repair_jonas_boat")
                    .actor(LEO)
                    .caused_by(support),
            )?
            .id;
        Ok(vec![repaired])
    }
}

/// Runs `run` following `cause`, when there is one (see
/// [`World::following`]): what it records names `cause` as its cause.
pub(crate) fn following<T>(
    world: &mut World,
    cause: Option<EventId>,
    run: impl FnOnce(&mut World) -> T,
) -> T {
    match cause {
        Some(cause) => world.following(cause, run),
        None => run(world),
    }
}

impl TinySociety {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let actions = build_action_registry()?;

        let mut behaviors = BehaviorRegistry::new();
        behaviors::register(&mut behaviors)?;

        let mut simulation = Self {
            world: World::new(seed::seed_world()?),
            actions,
            behaviors,
        };
        simulation.schedule_routines()?;
        simulation
            .world
            .schedule_at(10, ActionRequest::new("storm_arrives"))?;
        Ok(simulation)
    }

    pub fn world(&self) -> &World {
        &self.world
    }

    pub fn projection_snapshot(&self) -> ProjectionSnapshot {
        with_previews(&self.world, projection::snapshot(&self.world))
    }

    pub fn branch(&self) -> TinySocietyBranch {
        TinySocietyBranch {
            world: self.world.clone(),
        }
    }

    pub fn run_story(&mut self) -> Result<(), Box<dyn Error>> {
        let mut runtime = MockAgentRuntime::scripted(["assign_temporary_work"]);
        self.run_story_with_runtime(&mut runtime)
    }

    pub fn run_story_with_runtime<R>(&mut self, runtime: &mut R) -> Result<(), Box<dyn Error>>
    where
        R: AgentRuntime,
    {
        self.advance_checkpoint(5)?;
        self.advance_checkpoint(10)?;

        let loan_request = self
            .world
            .events()
            .iter()
            .find(|event| event.kind == "loan_requested")
            .map(|event| event.id)
            .ok_or_else(|| std::io::Error::other("loan request was not created"))?;

        let options = [
            AvailableAction::new(
                "Offer Jonas temporary work at the bakery",
                ActionRequest::new("assign_temporary_work").actor(MARA),
            ),
            AvailableAction::new(
                "Decline to offer temporary work",
                ActionRequest::new("decline_temporary_work").actor(MARA),
            ),
        ];
        let perception = ScopedPerception::new([MARA, JONAS, LEO, BAKERY]);
        let execution = AgentExecutor::decide_and_execute(
            runtime,
            &perception,
            &mut self.world,
            self.actions,
            MARA,
            &options,
            &[loan_request],
        )?;

        let temporary_work = self
            .world
            .event(execution.outcome_event)
            .filter(|event| event.kind == "temporary_work_assigned")
            .map(|event| event.id)
            .ok_or_else(|| std::io::Error::other("Mara did not assign temporary work"))?;

        self.world.schedule_at(
            20,
            ActionRequest::new("miss_shift")
                .actor(JONAS)
                .caused_by(temporary_work),
        )?;

        self.advance_checkpoint(15)?;
        self.advance_checkpoint(20)?;
        Ok(())
    }

    pub fn causal_story(&self) -> Vec<&Event> {
        const STORY: [&str; 8] = [
            "storm_started",
            "boat_damaged",
            "income_lost",
            "loan_requested",
            "temporary_work_assigned",
            "shift_missed",
            "order_lost",
            "worker_dismissed",
        ];

        STORY
            .iter()
            .filter_map(|kind| self.world.events().iter().find(|event| event.kind == *kind))
            .collect()
    }

    fn schedule_routines(&mut self) -> Result<(), Box<dyn Error>> {
        for (time, worker, workplace, wage) in [
            (5, MARA, BAKERY, 20_i64),
            (5, EMMA, SCHOOL, 18),
            (5, LEO, PUB, 22),
            (5, JONAS, HARBOR, 25),
            (15, MARA, BAKERY, 20),
            (15, EMMA, SCHOOL, 18),
            (15, LEO, PUB, 22),
        ] {
            self.world.schedule_at(
                time,
                ActionRequest::new("work_shift")
                    .actor(worker)
                    .arg("worker", worker)
                    .arg("workplace", workplace)
                    .arg("wage", wage),
            )?;
        }
        Ok(())
    }

    fn advance_checkpoint(&mut self, world_time: u64) -> Result<Vec<EventId>, Box<dyn Error>> {
        let scheduled = self.world.advance_to(self.actions, world_time)?;
        let mut all = scheduled.clone();
        for event in scheduled {
            let run = BehaviorRuntime::run_from_event(
                &mut self.world,
                self.actions,
                &self.behaviors,
                event,
                32,
            )?;
            all.extend(run.generated_events);
        }
        Ok(all)
    }
}

/// The harbour's Actions, made once for the life of the program: the rules
/// never change while it runs, and every choice tried for a preview asks
/// for them.
fn build_action_registry() -> Result<&'static ActionRegistry, Box<dyn Error>> {
    static ACTIONS: std::sync::OnceLock<ActionRegistry> = std::sync::OnceLock::new();
    if let Some(actions) = ACTIONS.get() {
        return Ok(actions);
    }
    let made = make_action_registry()?;
    Ok(ACTIONS.get_or_init(|| made))
}

fn make_action_registry() -> Result<ActionRegistry, Box<dyn Error>> {
    let mut actions = ActionRegistry::new();
    society_basic::register_actions(&mut actions)?;
    world_agent::register_actions(&mut actions)?;
    actions::register(&mut actions)?;
    arrival::register_actions(&mut actions)?;
    fishing::register_actions(&mut actions)?;
    drift::register_actions(&mut actions)?;
    hardship::register_actions(&mut actions)?;
    keeper::register_actions(&mut actions)?;
    livelihood::register_actions(&mut actions)?;
    interventions::register(&mut actions)?;
    local_economy::register_actions(&mut actions)?;
    payroll::register_actions(&mut actions)?;
    reciprocity::register_actions(&mut actions)?;
    recovery::register_actions(&mut actions)?;
    social::register_actions(&mut actions)?;
    staffing::register_actions(&mut actions)?;
    story::register_actions(&mut actions)?;
    upgrade::register_actions(&mut actions)?;
    years::register_actions(&mut actions)?;
    ritual::register_actions(&mut actions, life::rite())?;
    Ok(actions)
}

#[cfg(test)]
mod density;
#[cfg(test)]
mod friendship;
#[cfg(test)]
mod long_run;
#[cfg(test)]
mod stories_tests;
#[cfg(test)]
mod summaries_tests;
#[cfg(test)]
mod tests;
