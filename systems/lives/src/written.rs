//! The letters a Pack has written for its people: each about one thing
//! that can happen, in the words of the one who would write it, telling
//! what came of it. A letter is only ever sent when what it is about is on
//! the record, once, and never close on the heels of the last; when nobody
//! has anything to tell, nobody writes.

use crate::*;
use std::collections::BTreeMap;

/// A letter as its writer would write it. The words may name the people it
/// is about by the slots of [`words_of`].
#[derive(Clone, Copy, Debug)]
pub struct Written {
    pub from: EntityId,
    /// How many periods after it happened there is something to tell.
    pub after: u64,
    /// Whether it is about someone who has gone.
    pub parting: bool,
    pub text: &'static str,
}

/// A Pack's letters, by what each is about, as `about` names an event.
#[derive(Clone, Copy, Debug)]
pub struct LetterBook {
    pub letters: fn() -> &'static BTreeMap<&'static str, Written>,
    pub about: fn(&Event) -> String,
    /// Whether there is more to tell of it yet: not while the Pack still
    /// has it in hand.
    pub settled: fn(&World, &Event) -> bool,
}

/// The fewest periods between two letters.
pub const LETTER_GAP: u64 = 8;
/// How many periods after a letter written at `then` the next may come: a
/// few more some times than others, so nobody writes to a timetable.
fn gap(then: u64) -> u64 {
    LETTER_GAP + mix(&[then, 97]) % 4
}

/// How far back a letter reaches, in periods.
const REACH: u64 = 60;

fn text<'a>(event: &'a Event, key: &str) -> Option<&'a str> {
    match event.payload.get(key) {
        Some(Value::Text(text)) if !text.is_empty() => Some(text),
        _ => None,
    }
}

/// What an event is, for looking up what a Pack has written about it: its
/// kind, and for this System's own events what kind of thing it was and
/// how it went ("situation_answered,feud,mend").
pub fn about(event: &Event) -> String {
    let parts: &[&str] = match event.kind.as_str() {
        "situation_answered" => &["kind", "answer"],
        "situation_lapsed" => &["kind"],
        "drawn_here" => &["trade"],
        "year_turned" => &["beat"],
        _ => &[],
    };
    parts
        .iter()
        .filter_map(|part| text(event, part))
        .fold(event.kind.to_string(), |about, part| {
            format!("{about},{part}")
        })
}

/// The people and things an event is about, by the slot a Pack's words
/// name them by: `{a}` and `{b}`, `{who}` for someone who came, `{baby}`
/// and its parents, `{topic}` for what a quarrel was over.
pub fn words_of(state: &WorldState, event: &Event) -> Vec<(&'static str, String)> {
    let person = |id: &EntityId| enrolled(state, *id).then(|| first_name(state, *id));
    let who = match event.payload.get("who") {
        Some(Value::Entity(who)) => Some(*who),
        _ => None,
    };
    let a = event.actor;
    let b = event
        .targets
        .iter()
        .find(|target| Some(**target) != a && Some(**target) != who);
    [
        ("a", a.as_ref().and_then(person)),
        ("b", b.and_then(person)),
        ("who", who.map(|who| first_name(state, who))),
        ("baby", who.map(|who| first_name(state, who))),
        ("topic", text(event, "topic").map(str::to_string)),
    ]
    .into_iter()
    .filter_map(|(slot, word)| Some((slot, word?)))
    .collect()
}

/// Whether `text` names anyone who has gone.
fn names_someone_gone(state: &WorldState, text: &str) -> bool {
    let words = text
        .split(|c: char| !c.is_alphanumeric())
        .collect::<BTreeSet<_>>();
    state
        .entities()
        .filter(|entity| gone(state, entity.id))
        .any(|entity| words.contains(first_name(state, entity.id).as_str()))
}

/// The next letter, if one is due: about the latest thing somebody has
/// something to tell of and has not yet written about, from someone other
/// than the last to write if there is a choice.
pub(crate) fn next_letter(world: &World, cast: &Cast) -> Option<ActionRequest> {
    let book = cast.letters?;
    let (state, now) = (world.state(), world.world_time());
    let span = cast.period.max(1);
    let sent = world.events_of_kind(&["letter_written"]);
    let last = letters(world).last().cloned();
    if last
        .as_ref()
        .is_some_and(|last| now < last.world_time + gap(last.world_time) * span)
    {
        return None;
    }
    let told = sent
        .iter()
        .filter_map(|event| text(event, "about"))
        .collect::<BTreeSet<_>>();
    let letters = (book.letters)();
    let events = world.events();
    let from = events.partition_point(|event| event.world_time + REACH * span < now);
    let (about, from, said, event) = events[from..]
        .iter()
        .filter_map(|event| {
            let about = (book.about)(event);
            let letter = letters.get(about.as_str())?;
            let said = fill_owned(letter.text, &words_of(state, event));
            let due = event.world_time + letter.after * span <= now
                && (book.settled)(world, event)
                && !told.contains(about.as_str())
                && enrolled(state, letter.from)
                && !gone(state, letter.from)
                && event.actor.filter(|_| letter.text.contains("{a}")) != Some(letter.from)
                && !event
                    .targets
                    .iter()
                    .any(|id| letter.text.contains("{b}") && *id == letter.from)
                && !said.contains('{')
                && (letter.parting || !names_someone_gone(state, &said));
            due.then_some((about, letter.from, said, event.id))
        })
        .max_by_key(|(_, from, _, event)| {
            (last.as_ref().map(|last| last.from) != Some(*from), *event)
        })?;
    Some(
        ActionRequest::new("lives_writes")
            .actor(from)
            .arg("who", Value::Entity(from))
            .arg("about", about)
            .arg("said", said)
            .caused_by(event),
    )
}

/// The letter a sitting's morning brings (the ritual System's), when one
/// is due.
pub fn morning_letter(world: &World, cast: &Cast) -> Option<ActionRequest> {
    next_letter(world, cast)
}

/// Someone writes the player a letter.
pub(crate) struct Writes;

impl Action for Writes {
    fn name(&self) -> &'static str {
        "lives_writes"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let who = arg_entity(request, "who")?;
        let said = arg_text(request, "said")?;
        let about = arg_text(request, "about")?;
        if !enrolled(state, who) || gone(state, who) {
            return Err(ActionError::Invalid("nobody to write it".into()));
        }
        if said.trim().is_empty() {
            return Err(ActionError::Invalid("an empty letter".into()));
        }
        let mut draft = EventDraft::new("letter_written");
        draft.actor = Some(who);
        draft.targets = vec![who];
        draft.payload.insert(
            "told".into(),
            format!("{} wrote to you", first_name(state, who)).into(),
        );
        draft.payload.insert("said".into(), said.into());
        draft.payload.insert("about".into(), about.into());
        draft.payload.insert("letter".into(), true.into());
        Ok(draft)
    }
}
