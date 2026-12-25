//! The letters the two who were here first write the player, in every
//! place: each about one thing that happened, and what came of it. The
//! mechanics are the `lives` System's.

use crate::{SLOT_B, SLOT_E};
use lives::Written;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use world_core::{EntityId, Event};

/// What each is about, who writes it, how many periods after, and what it
/// says.
const LETTERS: &[(&str, EntityId, u64, &str)] = &[
    ("situation_answered,feud,mend", SLOT_B, 3, "{a} and {b} are speaking again. Mostly about you, and how you made them."),
    ("situation_answered,feud,leave", SLOT_E, 4, "You were right to stay out of it, I think. {a} and {b} are being so polite to each other that nobody can bear it."),
    ("situation_lapsed,feud", SLOT_B, 4, "Nobody stepped in, so {a} and {b} have divided the table between them. I eat in the middle."),
    ("situation_answered,learn,teach", SLOT_E, 5, "{a} has had five lessons now and corrected the teacher in two of them."),
    ("situation_answered,learn,not_now", SLOT_B, 5, "{a} has stopped asking to be taught and started watching over shoulders instead. It may come to the same thing."),
    ("situation_answered,worn,rest", SLOT_B, 3, "{a} slept through the whole day off you gave out, and asked if it could be counted again."),
    ("situation_answered,worn,push", SLOT_E, 3, "The work got done. {a} fell asleep standing up, and we moved round them quietly."),
    ("situation_answered,lonely,invite", SLOT_B, 4, "{a} came to supper because you asked, stayed late, and left with the good spoon. We take it as a promise."),
    ("situation_answered,party,party", SLOT_E, 2, "We are still finding bits of your party. This morning it was half a cake, behind the tools."),
    ("situation_answered,party,quiet", SLOT_B, 3, "No party, then. {a} had already made the hats, so we wore them to wash up."),
    ("situation_answered,sweet,ask", SLOT_B, 6, "{a} did ask. {a} walked into a door on the way back, smiling."),
    ("situation_answered,sweet,wait", SLOT_E, 6, "{a} is waiting, as you advised. {a} has cleaned everything twice, and started on my things."),
    ("situation_answered,leaving,stay", SLOT_B, 5, "{a} has unpacked. The bag is being used for onions, so I think it is settled."),
    ("situation_lapsed,learn", SLOT_E, 6, "{a} waited to hear about those lessons and then made up some of their own. We have two new holes in the wall."),
    ("situation_lapsed,lonely", SLOT_B, 5, "{a} still eats alone. I have started leaving a second cup out, and yesterday it was used."),
    ("drawn_here", SLOT_E, 6, "{who} has been here a week and has already moved every chair. It is better, which nobody will say."),
    ("born", SLOT_B, 6, "{baby} has one tooth and no patience. We have all been bitten, and we are all delighted."),
    ("plot_finished", SLOT_B, 4, "What you began is finished. We stood round it for a while, and then somebody leaned on it, and now it is ours."),
    ("year_turned", SLOT_E, 3, "I found the list we made this time last year. Four things done, two forgotten, and one I now deny writing."),
    ("came_of_age", SLOT_B, 4, "{who} is grown up and has asked for a key. We have no locks, so I am making one."),
    ("built_by_hand", SLOT_E, 3, "I walked round the thing you made four times, looking for the join. Either there isn't one, or you hide them better than I do."),
    ("decorated_by_hand", SLOT_B, 3, "Somebody said the place looked different and couldn't say how. I knew. I let them guess until supper."),
    ("planted_by_hand", SLOT_E, 6, "What you planted has come up. It is as tall as my thumb and has been given two names already."),
];

fn letters() -> &'static BTreeMap<&'static str, Written> {
    static ALL: OnceLock<BTreeMap<&'static str, Written>> = OnceLock::new();
    ALL.get_or_init(|| {
        LETTERS
            .iter()
            .map(|(about, from, after, text)| {
                let letter = Written {
                    from: *from,
                    after: *after,
                    parting: false,
                    text,
                };
                (*about, letter)
            })
            .collect()
    })
}

/// What a letter about this event is kept under: exactly what happened,
/// or, failing that, what kind of thing it was.
fn about(event: &Event) -> String {
    let about = lives::about(event);
    if letters().contains_key(about.as_str()) {
        about
    } else {
        event.kind.to_string()
    }
}

pub(crate) const BOOK: lives::LetterBook = lives::LetterBook {
    letters,
    about,
    settled: |_, _| true,
};
