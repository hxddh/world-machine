//! What the player is given: letters, keepsakes, and how often they
//! come.

use crate::*;

/// A letter from someone, as the letter box names it.
pub fn letter_name(state: &WorldState, person: EntityId) -> String {
    fill_owned(LETTER, &[("name", first_name(state, person))])
}

/// A letter someone wrote the player: who, what it says, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    pub from: EntityId,
    pub note: String,
    pub event: EventId,
    pub world_time: u64,
}

/// The kinds of event a letter comes in.
pub(crate) const LETTER_KINDS: [&str; 2] = ["letter_written", "guest_visited"];

/// Whether an event of this kind has ever been recorded, asked of the
/// World's index of its history rather than by reading it.
pub(crate) fn happened(world: &World, kind: &str) -> bool {
    !world.history_index().of_kind(kind).is_empty()
}

/// The letter an event brings, if it brings one.
pub(crate) fn letter_of(event: &Event) -> Option<Letter> {
    if !LETTER_KINDS.contains(&event.kind.as_str()) {
        return None;
    }
    // A guest's letter is passed on by whoever welcomed them.
    let key = if event.kind == "guest_visited" {
        "note"
    } else {
        "said"
    };
    Some(Letter {
        from: event.actor?,
        note: match event.payload.get(key) {
            Some(Value::Text(text)) => text.clone(),
            _ => String::new(),
        },
        event: event.id,
        world_time: event.world_time,
    })
}

/// Every letter the player has been written, oldest first: found through
/// the World's index of its history by kind, so asking costs the same
/// however long the World has lived.
pub fn letters(world: &World) -> Vec<Letter> {
    world
        .events_of_kind(&LETTER_KINDS)
        .into_iter()
        .filter_map(letter_of)
        .collect()
}

/// Everyone who could write to the player, by the letter box's name for
/// their letter, and whether they have yet.
pub fn letter_writers(world: &World, cast: &Cast) -> Vec<(String, bool)> {
    let wrote = world
        .events_of_kind(&["letter_written"])
        .into_iter()
        .filter_map(|event| event.actor)
        .collect::<BTreeSet<_>>();
    let state = world.state();
    (cast.people)(world)
        .into_iter()
        .map(|person| (letter_name(state, person), wrote.contains(&person)))
        .collect()
}

/// The most keepsakes a week, so each one still means something.
pub const KEEPSAKES_A_WEEK: usize = 3;

/// Whether there is room for another keepsake this week. One place in the
/// week is kept for a friend's keepsake the player may still be answering
/// for, so a week never holds more than [`KEEPSAKES_A_WEEK`].
pub fn room_for_keepsake(world: &World, cast: &Cast) -> bool {
    let since = world.world_time().saturating_sub(cast.period * 7);
    // Only the week's tail of the history is read.
    let events = world.events();
    let from = events.partition_point(|event| event.world_time <= since);
    events[from..].iter().filter_map(keepsake_of_event).count() < KEEPSAKES_A_WEEK - 1
}

/// Whether this period has already brought the player something new:
/// something to keep, a letter, or someone met for the first time.
/// Whatever came after the last round (the rest of that day, and what the
/// player did before this one) was that day's news.
pub(crate) fn something_new_lately(world: &World) -> bool {
    let events = world.events();
    let (before, lately) =
        events.split_at(events.partition_point(|event| event.world_time < world.world_time()));
    let kept = |event: &Event| {
        event.kind == "keepsake_left"
            || event.kind == "letter_written"
            || event.payload.get("kept") == Some(&Value::Bool(true))
            || (event.kind == "situation_answered"
                && event.payload.get("kind") == Some(&Value::Text("keepsake".into())))
    };
    if lately.iter().any(kept) {
        return true;
    }
    let meets = |event: &&Event| {
        matches!(
            event.kind.as_str(),
            "greeted"
                | "warmed"
                | "reacted"
                | "situation_came_up"
                | "keepsake_left"
                | "letter_written"
        )
    };
    let newly = lately
        .iter()
        .filter(meets)
        .filter_map(|event| event.actor)
        .collect::<BTreeSet<_>>();
    if newly.is_empty() {
        return false;
    }
    let mut known = before
        .iter()
        .filter(meets)
        .filter_map(|event| event.actor)
        .collect::<BTreeSet<_>>();
    // Someone the player has already spoken to is not met for the first
    // time when they ask something.
    known.extend(
        before
            .iter()
            .filter(|event| event.kind == "spoken")
            .filter_map(|event| event.targets.first().copied()),
    );
    newly.iter().any(|person| !known.contains(person))
}

/// No day passes with nothing new: on a day that brought the player
/// nothing to keep and nobody new, someone they have not met comes over
/// to say hello; or, now and then, someone who has something to tell
/// writes; or else there is a small first (see [`QuietDays`]). While the
/// player is away only letters come. A World not yet begun is left alone.
pub(crate) fn daily(
    world: &mut World,
    actions: &ActionRegistry,
    cast: &Cast,
    away: bool,
    quiet: &QuietDays,
) -> Option<EventId> {
    if !happened(world, "greeted") || something_new_lately(world) {
        return None;
    }
    let met = met(world);
    let state = world.state();
    let people = (cast.people)(world)
        .into_iter()
        .filter(|person| enrolled(state, *person) && !gone(state, *person))
        .collect::<Vec<_>>();
    if let Some(stranger) = people.iter().find(|person| !away && !met.contains(person)) {
        let mut request = ActionRequest::new("lives_greets")
            .actor(*stranger)
            .arg("who", Value::Entity(*stranger))
            .arg("later", "a quiet day");
        // Someone who has written, asked a favour or looked after what is
        // the player's says hello as to someone they know of.
        if strangers::crossed(world, *stranger) {
            request = request.arg("known", "crossed paths");
        }
        return world.execute(actions, &request).ok().map(|event| event.id);
    }
    if let Some(letter) = next_letter(world, cast) {
        if let Ok(event) = world.execute(actions, &letter) {
            return Some(event.id);
        }
    }
    if away {
        return None;
    }
    quiet::quiet_day(world, actions, cast, quiet, &people)
}

/// On the player's return: something to keep from whoever thinks best of
/// them, or, when the week has no room for one, a letter, if someone has
/// something to tell.
pub fn welcome_back(
    world: &mut World,
    actions: &ActionRegistry,
    cast: &Cast,
    why: &str,
) -> Result<Option<EventId>, WorldError> {
    if let Some(id) = leave_keepsake(world, actions, cast, why)? {
        return Ok(Some(id));
    }
    Ok(next_letter(world, cast)
        .and_then(|request| world.execute(actions, &request).ok().map(|event| event.id)))
}

/// Something the player was given to keep: who gave it, what it is, what
/// they said with it, and when.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keepsake {
    pub from: EntityId,
    pub what: String,
    pub note: String,
    pub event: EventId,
    pub world_time: u64,
}

/// The kinds of event something to keep comes in: what someone leaves,
/// an answer that gives something, a guest's gift, and what a garden the
/// player planted grew. A System that marks something else as given to
/// keep (`"kept": true`) adds its kind here.
pub(crate) const KEPT_KINDS: [&str; 4] = [
    "keepsake_left",
    "situation_answered",
    "guest_visited",
    "enjoyed",
];

/// The keepsake an event gives the player, if it gives one.
pub(crate) fn keepsake_of_event(event: &Event) -> Option<Keepsake> {
    let kept = event.kind == "keepsake_left"
        || (event.kind == "situation_answered"
            && event.payload.get("kind") == Some(&Value::Text("keepsake".into())))
        // Anything any System marks as given to keep: what a garden the
        // player planted grew, say.
        || event.payload.get("kept") == Some(&Value::Bool(true));
    if !kept {
        return None;
    }
    let text = |key: &str| match event.payload.get(key) {
        Some(Value::Text(text)) => Some(text.clone()),
        _ => None,
    };
    Some(Keepsake {
        from: event.actor?,
        what: text("keepsake")?,
        note: text("said").unwrap_or_default(),
        event: event.id,
        world_time: event.world_time,
    })
}

/// Everything the player has been given to keep, oldest first: found
/// through the World's index of its history by kind, so asking costs the
/// same however long the World has lived.
pub fn keepsakes(world: &World) -> Vec<Keepsake> {
    // Kept with the World and brought up to date with the events recorded
    // since: a recorded event never changes, and one recorded after has a
    // later id than any before it, so the keepsakes found stay found, in
    // the order of their ids.
    let events = world.events();
    let kept = world.derived::<KeptKeepsakes>(|kept| {
        if let Some(kept) = kept {
            if kept.read == events.len() && events.last().map(|event| event.id) == kept.last {
                return kept;
            }
            if kept.read < events.len()
                && events[..kept.read].last().map(|event| event.id) == kept.last
            {
                let newer = &events[kept.read..];
                let mut newest = kept.newest;
                let later = newer.iter().all(|event| {
                    let later = newest.is_none_or(|newest| event.id > newest);
                    newest = Some(event.id);
                    later
                });
                if later {
                    let mut keepsakes = kept.keepsakes.clone();
                    keepsakes.extend(
                        newer
                            .iter()
                            .filter(|event| KEPT_KINDS.contains(&event.kind.as_str()))
                            .filter_map(keepsake_of_event),
                    );
                    return std::sync::Arc::new(KeptKeepsakes {
                        read: events.len(),
                        last: events.last().map(|event| event.id),
                        newest,
                        keepsakes,
                    });
                }
            }
        }
        std::sync::Arc::new(KeptKeepsakes {
            read: events.len(),
            last: events.last().map(|event| event.id),
            newest: events.iter().map(|event| event.id).max(),
            keepsakes: world
                .events_of_kind(&KEPT_KINDS)
                .into_iter()
                .filter_map(keepsake_of_event)
                .collect(),
        })
    });
    kept.keepsakes.clone()
}

/// The keepsakes found in a World's first `read` events: the last of them
/// `last`, the latest id among them `newest`.
pub(crate) struct KeptKeepsakes {
    pub(crate) read: usize,
    pub(crate) last: Option<EventId>,
    pub(crate) newest: Option<EventId>,
    pub(crate) keepsakes: Vec<Keepsake>,
}

/// Every keepsake someone living here now could give the player, in the
/// World's words, each with a word on how it comes: the welcome, what is
/// left while the player is away, and each person's own.
pub fn possible_keepsakes(world: &World, cast: &Cast) -> Vec<(String, String)> {
    let state = world.state();
    let words = [
        ("gathering", name(state, cast.gathering)),
        ("settlement", cast.settlement.to_string()),
        ("unit", cast.unit.to_string()),
    ];
    let mut all = Vec::new();
    // One welcome is given: the one that was, or the first while none has.
    let welcomes = WELCOME
        .iter()
        .map(|what| fill_owned(what, &words))
        .collect::<Vec<_>>();
    let kept = keepsakes(world)
        .into_iter()
        .map(|kept| kept.what)
        .collect::<BTreeSet<_>>();
    let welcome = welcomes
        .iter()
        .find(|what| kept.contains(*what))
        .or(welcomes.first())
        .cloned()
        .unwrap_or_default();
    all.push((welcome, "Given for your first work here".to_string()));
    for what in LEFT_FOR_YOU {
        all.push((
            fill_owned(what, &words),
            "Left for you as a season turns".to_string(),
        ));
    }
    for person in (cast.people)(world) {
        let what = fill_owned(
            keepsake_of((cast.voice)(person), (cast.traits)(person)),
            &words,
        );
        all.push((
            what,
            format!("From {}, once you are close", first_name(state, person)),
        ));
    }
    let mut seen = BTreeSet::new();
    all.retain(|(what, _)| seen.insert(what.clone()));
    all
}
