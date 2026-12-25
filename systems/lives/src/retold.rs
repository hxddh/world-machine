//! How what is told of people is retold: never the same kind of story of
//! the same person more than [`MOST_TOLD_A_YEAR`] times in a year.
//!
//! It is read from the record alone and decides nothing: the Events are
//! kept as they were, and only what is told of them changes.

use super::*;

/// The most times in a year the same kind of story is told of the same
/// person.
pub const MOST_TOLD_A_YEAR: usize = 5;

/// Where someone keeps what they last did with a day, and how often this
/// year each kind of day was told of them, in one note:
/// "<activity>|<year>|<counts>", the counts a character a kind of day
/// ([`COUNTS`]: 0–9, then a–z and A–Z, so up to 61 a year), in the order
/// the Pack lists its activities, the kinds not yet lived at the end left
/// off. One note a person, whatever the year, so a long World's
/// checkpoint and code stay small.
pub(crate) const DID: &str = "lives.did";

/// A count, as [`DID`] writes it: one character each.
const COUNTS: &[u8; 62] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// What someone last did with a day: an activity's id, or nothing.
pub(crate) fn last_did(state: &WorldState, person: EntityId) -> &str {
    text(state, person, DID)
        .and_then(|did| did.split('|').next())
        .unwrap_or("")
}

/// How someone's days have gone this year: how many of each kind of day
/// the Pack lists were told of them, in its order.
pub(crate) struct Days {
    year: u64,
    counts: Vec<i64>,
}

/// A day lived, as [`Days::lived`] tells it.
pub(crate) struct Lived {
    /// Which time this year this kind of day is told of them.
    pub nth: i64,
    /// The note that keeps it, for [`DID`].
    pub note: String,
}

impl Days {
    /// `person`'s days in `year`, from what they keep.
    pub(crate) fn of(state: &WorldState, person: EntityId, year: u64) -> Self {
        // Kept this year, or nothing counted yet.
        let counts = text(state, person, DID)
            .and_then(|did| {
                let mut parts = did.splitn(3, '|');
                parts.next()?;
                let kept_year = parts.next()?.parse::<u64>().ok()?;
                let counts = parts.next()?;
                (kept_year == year).then(|| {
                    counts
                        .bytes()
                        .map(|c| COUNTS.iter().position(|d| *d == c).unwrap_or(0) as i64)
                        .collect::<Vec<_>>()
                })
            })
            .unwrap_or_default();
        Days { year, counts }
    }

    /// One more day of `activity`, and the note that keeps it.
    pub(crate) fn lived(mut self, cast: &Cast, activity: &str) -> Lived {
        let most = COUNTS.len() as i64 - 1;
        let nth = match cast.activities.iter().position(|kind| kind.id == activity) {
            Some(at) => {
                if self.counts.len() <= at {
                    self.counts.resize(at + 1, 0);
                }
                self.counts[at] = (self.counts[at] + 1).min(most);
                self.counts[at]
            }
            None => 1,
        };
        self.counts.truncate(cast.activities.len());
        while self.counts.last() == Some(&0) {
            self.counts.pop();
        }
        let counts = self
            .counts
            .iter()
            .map(|count| COUNTS[(*count).clamp(0, most) as usize] as char)
            .collect::<String>();
        Lived {
            nth,
            note: format!("{activity}|{}|{counts}", self.year),
        }
    }
}

/// Which time this year a lived day was, told on its Event when it was
/// lived.
pub(crate) const TOLD_NTH: &str = "told_nth";

/// A year, in world time: the Pack's calendar year when it keeps one, else
/// 365 periods.
pub fn year_length(cast: &Cast) -> u64 {
    cast.kin.map_or(365, |kin| kin.year.max(1)) * cast.period.max(1)
}

/// Which kind of story an Event tells, and of whom: a day lived by what
/// was done with it, anything else by its kind and its words. `None` for
/// what is told of nobody.
fn story_of(event: &Event) -> Option<(EntityId, &str, &str)> {
    let who = event.actor?;
    let what = match (event.kind.as_str(), event.payload.get("activity")) {
        ("lived", Some(Value::Text(activity))) => activity.as_str(),
        _ => match event.payload.get("told") {
            Some(Value::Text(told)) if !told.is_empty() => told.as_str(),
            _ => return None,
        },
    };
    Some((who, event.kind.as_str(), what))
}

/// Whether `event` would be told for the sixth time or more this year
/// (a year being `year` of world time from the World's start): the same
/// kind of story of the same person, told [`MOST_TOLD_A_YEAR`] times
/// already, is not told again until the year turns. Found through the
/// index of Events by kind, reading back from `event` only as far as the
/// year's start.
pub fn told_enough(world: &World, event: &Event, year: u64) -> bool {
    // Counted when it was lived, from what the person keeps: the same
    // whether the World kept every Event or resumed from a checkpoint.
    let counted = |event: &Event| match event.payload.get(TOLD_NTH) {
        Some(Value::Integer(nth)) => Some(*nth),
        _ => None,
    };
    let mut told = counted(event).map_or(0, |nth| nth - 1);
    let most = MOST_TOLD_A_YEAR as i64;
    if told >= most {
        return true;
    }
    // Days lived before they were counted (a World from before, mid-year)
    // are read back along the record, and add to the count.
    let Some(story) = story_of(event) else {
        return false;
    };
    let from = event.world_time - event.world_time % year.max(1);
    let index = world.history_index();
    let ids = index.of_kind(&event.kind);
    let before = &ids[..ids.partition_point(|id| *id < event.id)];
    for id in before.iter().rev() {
        let Some(earlier) = world.event(*id) else {
            continue;
        };
        if earlier.world_time < from {
            break;
        }
        if counted(earlier).is_none() && story_of(earlier) == Some(story) {
            told += 1;
            if told >= most {
                return true;
            }
        }
    }
    false
}
