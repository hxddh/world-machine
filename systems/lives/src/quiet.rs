//! Quiet days: on a day that brought nothing else, a small first. Someone
//! speaks for the first time of someone or something they have never
//! mentioned, or shows the player a corner of a place they have not seen.
//!
//! What has been spoken of and shown is kept in the System's notes, so
//! nothing here reads the whole history to know what is still to come.
//! Besides what a Pack gives, what has happened lately is always something
//! someone has not yet spoken of, so the firsts never run out.

use super::*;

/// A corner of a place, for a quiet day: where it is, what it is called
/// ("the net loft"), and what whoever shows it says.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub place: EntityId,
    pub name: &'static str,
    pub said: &'static str,
}

/// Something someone may speak of for the first time ("the lighthouse"),
/// with the things they might say of it; with nothing of its own to say,
/// it is spoken of in a few words that fit anything.
#[derive(Clone, Copy, Debug)]
pub struct Subject {
    pub about: &'static str,
    pub said: &'static [&'static str],
}

/// How a Pack keeps its quiet days. The default has only what has happened
/// lately, and people, to speak of.
#[derive(Clone, Copy, Debug, Default)]
pub struct QuietDays {
    /// One day in this many is left quiet, once the first stretch of that
    /// many has passed: no letter, nothing shown and nothing spoken of for
    /// the first time. None: no day is.
    pub still_every: Option<u64>,
    /// Corners of the Pack's places a quiet day can show.
    pub corners: &'static [Corner],
    /// What people can speak of for the first time, besides each other.
    pub subjects: &'static [Subject],
}

/// What someone has spoken of for the first time: `p<id>` for a person,
/// `s<index>` for one of the Pack's subjects.
const SPOKE_OF: &str = "lives.spoke_of";
/// The corners the player has been shown, by their place in the Pack's
/// list.
const CORNERS_SEEN: &str = "lives.corners_seen";
/// How many firsts there have been.
const FIRSTS: &str = "lives.firsts";
/// How far back what has happened lately reaches, for a first word on it.
const HAPPENING_PERIODS: u64 = 60;

/// What happened between people, as something to speak of for the first
/// time: this System's own moments, told in its own words.
const SPOKEN_OF: [&str; 4] = [
    "bond_changed",
    "situation_answered",
    "suggestion_held",
    "year_turned",
];

/// Something that happened, as something to speak of.
const THE_DAY: &str = "the day {told}";

/// An evening two people spent together, as something to speak of.
const EVENING: &str = "the evening {a} and {b} spent at {place}";

/// Something that happened lately, to speak of: an evening two people
/// spent somewhere, or a day as it was told.
enum Happening<'a> {
    Evening(EntityId, EntityId, EntityId),
    Day(&'a str),
}

fn text_hash(text: &str) -> u64 {
    mix(&text.bytes().map(u64::from).collect::<Vec<_>>())
}

fn happening_key(told: &str) -> String {
    format!(
        "n{:x}",
        mix(&told.bytes().map(u64::from).collect::<Vec<_>>())
    )
}

/// What someone says of something with no words of its own.
const REACTIONS: [&str; 6] = [
    "It means more to me than I let on.",
    "I've a soft spot for it, if I'm honest.",
    "I could take it or leave it, to be fair.",
    "It always puts me in a good mood.",
    "My mother loved it. So do I.",
    "I remember the first time, clear as day.",
];

const PERSON_INTROS: [&str; 6] = [
    "I've never told you about {other}, have I?",
    "Funny, I've never once mentioned {other}.",
    "Did I ever tell you about {other}?",
    "You'll know {other} by now.",
    "Can I tell you something about {other}?",
    "I've been meaning to say something about {other}.",
];

const SUBJECT_INTROS: [&str; 6] = [
    "I've never told you what I think of {subject}.",
    "Funny, we've never talked about {subject}.",
    "Can I tell you something about {subject}?",
    "You've never heard me on {subject}, have you?",
    "Here's something about {subject} I've never said.",
    "I don't think I've said a word about {subject} before.",
];

/// What someone thinks of someone else, said for the first time: two ways
/// for each way two people can stand, speaking of them as `other_is`.
fn view_of(
    state: &WorldState,
    person: EntityId,
    other: EntityId,
    other_is: Pronouns,
    seed: u64,
) -> String {
    let view = opinion(state, person, other);
    let them = other_is.them();
    let lines: [&str; 2] = if partner(state, person) == Some(other) {
        [
            "I'd be lost without {them}.",
            match other_is {
                Pronouns::He => "He makes every day easier.",
                Pronouns::She => "She makes every day easier.",
                Pronouns::They => "They make every day easier.",
            },
        ]
    } else if view >= 50 {
        [
            "One of the best people I know.",
            "I'd trust {them} with anything.",
        ]
    } else if view >= 20 {
        ["I like {them}. I really do.", "Good company, always."]
    } else if view > -20 {
        [
            "We get on well enough.",
            "We nod in passing. That's about it.",
        ]
    } else if view > -50 {
        [
            "We don't see eye to eye.",
            "Best we keep out of each other's way.",
        ]
    } else {
        [
            "I'd rather not talk about {them}, to be honest.",
            "We fell out. It still stings.",
        ]
    };
    fill(lines[(seed % 2) as usize], &[("them", them)])
}

fn texts(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn component<'a>(state: &'a WorldState, entity: EntityId, key: &str) -> Option<&'a Value> {
    state.entity(entity)?.component(key)
}

fn spoken_of(state: &WorldState, person: EntityId) -> Vec<String> {
    texts(component(state, person, SPOKE_OF))
}

fn corners_seen(state: &WorldState, cast: &Cast) -> Vec<i64> {
    match component(state, cast.notes, CORNERS_SEEN) {
        Some(Value::List(items)) => items
            .iter()
            .filter_map(|item| match item {
                Value::Integer(at) => Some(*at),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// A list with one more on the end, keeping at most `most`.
fn pushed(mut list: Vec<String>, item: String, most: usize) -> Value {
    list.push(item);
    let skip = list.len().saturating_sub(most);
    Value::List(list.into_iter().skip(skip).map(Value::Text).collect())
}

/// "The harbour held its Regatta" as it reads inside a sentence: an
/// opening article or everyone-word lowered, a name left as it is.
pub(crate) fn inside(told: &str) -> String {
    let first = told.split(' ').next().unwrap_or("");
    if matches!(
        first,
        "The" | "A" | "An" | "Every" | "Everyone" | "Nobody" | "You"
    ) {
        let mut chars = told.chars();
        chars
            .next()
            .map(|c| c.to_lowercase().chain(chars).collect())
            .unwrap_or_default()
    } else {
        told.to_string()
    }
}

/// A small first, as the Action records it.
pub(crate) struct Firsts(pub(crate) fn(&WorldState) -> Cast);

impl Action for Firsts {
    fn name(&self) -> &'static str {
        "lives_first"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let cast = (self.0)(state);
        let who = arg_entity(request, "who")?;
        let told = arg_text(request, "told")?;
        let said = arg_text(request, "said")?;
        if !enrolled(state, who) || gone(state, who) || said.trim().is_empty() {
            return Err(ActionError::Invalid("nobody to say it".into()));
        }
        let mut draft;
        if let Ok(corner) = arg_text(request, "corner") {
            let at = corner
                .parse::<i64>()
                .map_err(|_| ActionError::Invalid("which corner?".into()))?;
            let mut seen = corners_seen(state, &cast);
            if seen.contains(&at) {
                return Err(ActionError::Invalid("already seen".into()));
            }
            seen.push(at);
            draft = EventDraft::new("corner_shown");
            draft.changes.push(StateChange::SetComponent {
                entity: cast.notes,
                key: CORNERS_SEEN.into(),
                value: Value::List(seen.into_iter().map(Value::Integer).collect()),
            });
        } else {
            let about = arg_text(request, "about")?;
            let spoken = spoken_of(state, who);
            if spoken.iter().any(|said| said == about) {
                return Err(ActionError::Invalid("already spoken of".into()));
            }
            draft = EventDraft::new("first_mentioned");
            draft.changes.push(StateChange::SetComponent {
                entity: who,
                key: SPOKE_OF.into(),
                value: pushed(spoken, about.to_string(), usize::MAX),
            });
        }
        draft.changes.push(StateChange::SetComponent {
            entity: cast.notes,
            key: FIRSTS.into(),
            value: (integer(state, cast.notes, FIRSTS).unwrap_or(0) + 1).into(),
        });
        draft.actor = Some(who);
        draft.targets = vec![who];
        draft.payload.insert("told".into(), told.into());
        draft.payload.insert("said".into(), said.into());
        draft.payload.insert("first".into(), true.into());
        Ok(draft)
    }
}

/// How many firsts the World has had.
pub fn firsts_count(state: &WorldState, cast: &Cast) -> i64 {
    integer(state, cast.notes, FIRSTS).unwrap_or(0)
}

/// The kinds of event a small first comes in.
pub(crate) const FIRST_KINDS: [&str; 2] = ["first_mentioned", "corner_shown"];

/// Every small first the player has had, as told, oldest first: found
/// through the World's index of its history by kind, not by reading all
/// of it.
pub fn firsts(world: &World) -> Vec<String> {
    world
        .events_of_kind(&FIRST_KINDS)
        .into_iter()
        .filter_map(told)
        .collect()
}

/// The request for the next small first, if there is one still to have.
fn next_first(
    world: &World,
    cast: &Cast,
    quiet: &QuietDays,
    people: &[EntityId],
) -> Option<ActionRequest> {
    let state = world.state();
    let now = period(state, cast);
    let count = firsts_count(state, cast);
    let mut order = people.to_vec();
    order.sort_by_key(|person| mix(&[person.0, now, 71]));
    // Corners, subjects and people in turn, so no one kind runs out first.
    let corner = || {
        let seen = corners_seen(state, cast);
        let (at, corner) = quiet
            .corners
            .iter()
            .enumerate()
            .filter(|(at, _)| !seen.contains(&(*at as i64)))
            .min_by_key(|(at, _)| mix(&[*at as u64, 73]))?;
        // Shown by someone who works there, else by whoever comes first.
        let who = order
            .iter()
            .copied()
            .find(|person| (cast.work)(state, *person) == Some(corner.place))
            .or_else(|| order.first().copied())?;
        let told = format!("{} showed you {}", first_name(state, who), corner.name);
        Some(
            ActionRequest::new("lives_first")
                .actor(who)
                .arg("who", Value::Entity(who))
                .arg("corner", at.to_string())
                .arg("told", told)
                .arg("said", corner.said),
        )
    };
    // In a place's first kind days nobody brings up its storms.
    let subject = || {
        if (cast.kind)(state) {
            return None;
        }
        order.iter().copied().find_map(|who| {
            let spoken = spoken_of(state, who);
            let (at, subject) = quiet
                .subjects
                .iter()
                .enumerate()
                .filter(|(at, _)| !spoken.contains(&format!("s{at}")))
                .min_by_key(|(at, _)| mix(&[who.0, *at as u64, 79]))?;
            let seed = mix(&[who.0, at as u64, now, 83]);
            let intro = pick(&SUBJECT_INTROS, seed)?;
            let line = pick(subject.said, seed >> 8).or_else(|| pick(&REACTIONS, seed >> 8))?;
            let said = format!(
                "{} {line}",
                fill_owned(intro, &[("subject", subject.about.to_string())])
            );
            let told = format!(
                "{} spoke of {} for the first time",
                first_name(state, who),
                subject.about
            );
            Some(
                ActionRequest::new("lives_first")
                    .actor(who)
                    .arg("who", Value::Entity(who))
                    .arg("about", format!("s{at}"))
                    .arg("told", told)
                    .arg("said", said),
            )
        })
    };
    let person = || {
        order.iter().copied().find_map(|who| {
            let spoken = spoken_of(state, who);
            let other = order
                .iter()
                .copied()
                .filter(|other| *other != who && !spoken.contains(&format!("p{}", other.0)))
                .min_by_key(|other| mix(&[who.0, other.0, 89]))?;
            let seed = mix(&[who.0, other.0, now, 97]);
            let other_name = first_name(state, other);
            let intro = pick(&PERSON_INTROS, seed)?;
            let said = format!(
                "{} {}",
                fill_owned(intro, &[("other", other_name.clone())]),
                view_of(state, who, other, pronouns(state, cast, other), seed >> 8)
            );
            let told = format!(
                "{} spoke of {other_name} for the first time",
                first_name(state, who)
            );
            Some(
                ActionRequest::new("lives_first")
                    .actor(who)
                    .arg("who", Value::Entity(who))
                    .arg("about", format!("p{}", other.0))
                    .arg("told", told)
                    .arg("said", said),
            )
        })
    };
    // What has happened lately is always something someone has not yet
    // spoken of, so firsts never run out: what changed between people, in
    // this System's own words, and an evening two others spent together.
    let happening = || {
        let events = world.events();
        let since = world
            .world_time()
            .saturating_sub(HAPPENING_PERIODS * cast.period.max(1));
        let from = events.partition_point(|event| event.world_time < since);
        // Each as (who it is between, the key it is remembered by, how it
        // is told); what it is called is worked out only for the one
        // spoken of.
        let happenings = events[from..]
            .iter()
            .filter_map(|event| {
                if event.kind == "lived" {
                    let a = event.actor?;
                    let b = *event.targets.first()?;
                    if a == b || !enrolled(state, a) || !enrolled(state, b) {
                        return None;
                    }
                    let place = match event.payload.get("place") {
                        Some(Value::Entity(place)) if state.entity(*place).is_some() => *place,
                        _ => return None,
                    };
                    let key = format!("h{}-{}-{}", a.0.min(b.0), a.0.max(b.0), place.0);
                    return Some((vec![a, b], key, Happening::Evening(a, b, place)));
                }
                if !SPOKEN_OF.contains(&event.kind.as_str()) {
                    return None;
                }
                match event.payload.get("told") {
                    Some(Value::Text(told)) if !told.is_empty() => {
                        Some((Vec::new(), happening_key(told), Happening::Day(told)))
                    }
                    _ => None,
                }
            })
            .collect::<Vec<_>>();
        let called = |happening: &Happening| match happening {
            Happening::Evening(a, b, place) => fill_owned(
                EVENING,
                &[
                    ("a", first_name(state, *a)),
                    ("b", first_name(state, *b)),
                    ("place", name(state, *place)),
                ],
            ),
            Happening::Day(told) => fill_owned(THE_DAY, &[("told", inside(told))]),
        };
        order.iter().copied().find_map(|who| {
            let spoken = spoken_of(state, who);
            let (key, happening) = happenings
                .iter()
                .filter(|(between, key, _)| !between.contains(&who) && !spoken.contains(key))
                .map(|(_, key, happening)| (key, happening))
                .max_by_key(|(key, _)| mix(&[who.0, text_hash(key), now, 107]))?;
            let about = called(happening);
            let seed = mix(&[who.0, text_hash(key), now, 109]);
            let intro = pick(&SUBJECT_INTROS, seed)?;
            let line = pick(&REACTIONS, seed >> 8)?;
            let said = format!(
                "{} {line}",
                fill_owned(intro, &[("subject", about.clone())])
            );
            let told_first = format!(
                "{} spoke of {about} for the first time",
                first_name(state, who)
            );
            Some(
                ActionRequest::new("lives_first")
                    .actor(who)
                    .arg("who", Value::Entity(who))
                    .arg("about", key.clone())
                    .arg("told", told_first)
                    .arg("said", said),
            )
        })
    };
    let kinds: [&dyn Fn() -> Option<ActionRequest>; 4] = [&corner, &subject, &person, &happening];
    let start = count.rem_euclid(4) as usize;
    (0..4).find_map(|offset| kinds[(start + offset) % 4]())
}

/// Whether today is one of the days left quiet: never in a World's first
/// stretch of days, while everything is new.
pub(crate) fn still_day(quiet: &QuietDays, now: u64) -> bool {
    quiet
        .still_every
        .is_some_and(|every| every > 1 && now > every && now % every == every / 2)
}

/// A quiet day: a small first, unless it is one of those left quiet.
pub(crate) fn quiet_day(
    world: &mut World,
    actions: &ActionRegistry,
    cast: &Cast,
    quiet: &QuietDays,
    people: &[EntityId],
) -> Option<EventId> {
    if still_day(quiet, period(world.state(), cast)) {
        return None;
    }
    let request = next_first(world, cast, quiet, people)?;
    world.execute(actions, &request).ok().map(|event| event.id)
}

#[cfg(test)]
mod rhythm {
    use super::*;

    #[test]
    fn some_days_are_left_quiet() {
        let quiet = QuietDays {
            still_every: Some(40),
            ..QuietDays::default()
        };
        let still = (0..360)
            .filter(|now| still_day(&quiet, *now))
            .collect::<Vec<_>>();
        assert!(still.iter().all(|now| *now > 40), "{still:?}");
        assert!((3..=9).contains(&still.len()), "{still:?}");
        // A Pack that asks for none keeps every day.
        assert!((0..360).all(|now| !still_day(&QuietDays::default(), now)));
    }
}

#[cfg(test)]
mod articles {
    #[test]
    fn a_word_that_starts_with_a_vowel_takes_an() {
        assert_eq!(
            crate::articled("Yusuf, a engineer from Phobos, wants a room. A orchard!"),
            "Yusuf, an engineer from Phobos, wants a room. An orchard!"
        );
        assert_eq!(
            crate::articled("a banana, a unicorn"),
            "a banana, a unicorn"
        );
        assert_eq!(
            crate::articled("Mixtape: side A is loud."),
            "Mixtape: side A is loud."
        );
    }
}
