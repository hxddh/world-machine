//! What the harbour can bear.
//!
//! The harbour fund pays for its upkeep every week, more for every work it
//! has built, and people have only so many evenings to give. Whoever is
//! let down again and again takes work on the mainland for a season. So a
//! yes costs something, and so does a no.

use crate::{
    story::{self, AWAY, MOOD, STORY},
    EMMA, EVAN, HARBOR, NOAH, SOFIA,
};
use society_basic::CASH;
use storylets::{Condition, Effect};
use world_core::{
    Action, ActionError, ActionRegistry, ActionRequest, EntityId, EventDraft, EventId, StateChange,
    Value, World, WorldError, WorldState,
};

/// How tired the harbour's hands are, from rested to worn out.
pub(crate) const TIRED: &str = "keep.tired";
pub(crate) const WORN_OUT: i64 = 10;
/// What a part of a work, and everyone turning out, ask of people.
pub(crate) const PART_TIRES: i64 = 3;
pub(crate) const TOGETHER_TIRES: i64 = 5;

/// The upkeep of the quay and the lamp, and of each work built since, a
/// week.
const QUAY_KEEP: i64 = 20;
const WORK_KEEP: i64 = 4;
const WEEK: u64 = 7;
/// What the fund keeps back for the boat's wages: no upkeep, and nothing
/// the player says yes to, is paid out of it.
pub(crate) const HELD_BACK: i64 = 60;
/// What each household puts in when the fund cannot keep the boat going.
const PUT_IN: i64 = 15;
/// Weeks in a row the upkeep went unpaid.
const UNPAID: &str = "keep.unpaid";
/// Weeks of it before everyone puts something in.
const UNPAID_LONG: i64 = 3;
const WEEDS: EntityId = EntityId::new(426);
// Not one of the ids kept for people who come.
const _: () = assert!(WEEDS.0 < crate::life::FIRST_VISITOR);

/// Who may take work on the mainland once let down this often, and for
/// how many days. The rest have a boat, a bakery or a pub to mind.
const MAY_LEAVE: [EntityId; 6] = [EVAN, NOAH, SOFIA, EMMA, story::ADA, story::IVO];
const LET_DOWN: i64 = 3;
const GONE_FOR: i64 = 40;
const FED_UP: &str = "fed up";
const LEFT_ON: &str = "keep.left_on";
const PUT_BEHIND: &str = "keep.put_behind";

pub(crate) fn register_actions(registry: &mut ActionRegistry) -> Result<(), ActionError> {
    registry.register(PayKeep)?;
    registry.register(PassTheHat)?;
    registry.register(Rest)?;
    registry.register(Leave)?;
    registry.register(ComeBack)?;
    registry.register(SpiritsSettle)?;
    Ok(())
}

fn integer(state: &WorldState, entity: EntityId, key: &str) -> i64 {
    match state
        .entity(entity)
        .and_then(|entity| entity.component(key))
    {
        Some(Value::Integer(value)) => *value,
        _ => 0,
    }
}

fn today(state: &WorldState) -> u64 {
    storylets::period_index(state, story::deck())
}

pub(crate) fn tired(state: &WorldState) -> i64 {
    integer(state, STORY, TIRED)
}

/// Asks this much of everyone's evenings.
pub(crate) fn tires(by: i64) -> Effect {
    Effect::Add {
        entity: STORY,
        key: TIRED,
        by,
        min: 0,
        max: WORN_OUT,
    }
}

/// People have this many evenings left to give.
pub(crate) fn can_give(evenings: i64) -> Condition {
    Condition::Below(STORY, TIRED, WORN_OUT - evenings + 1)
}

/// What someone keeps back whatever the player says: the harbour, its
/// boat's wages.
pub(crate) fn held_back(who: EntityId) -> i64 {
    if who == HARBOR {
        HELD_BACK
    } else {
        0
    }
}

/// What a week's upkeep comes to.
pub(crate) fn weekly(state: &WorldState) -> i64 {
    let deck = story::deck();
    let built = deck
        .goals
        .iter()
        .filter(|goal| storylets::finished(state, deck, goal.id))
        .count() as i64;
    QUAY_KEEP + WORK_KEEP * built
}

/// The week's upkeep: paid out of the fund, or left undone, and then it
/// shows.
struct PayKeep;

impl Action for PayKeep {
    fn name(&self) -> &'static str {
        "pay_the_keep"
    }

    fn evaluate(&self, state: &WorldState, _: &ActionRequest) -> Result<EventDraft, ActionError> {
        if state.entity(STORY).is_none() || !today(state).is_multiple_of(WEEK) {
            return Err(ActionError::Invalid("the upkeep isn't due".into()));
        }
        let fund = integer(state, HARBOR, CASH);
        let due = weekly(state);
        let set = |entity, key: &str, value: i64| StateChange::SetComponent {
            entity,
            key: key.into(),
            value: value.into(),
        };
        let mut draft;
        if fund >= due + HELD_BACK {
            draft = EventDraft::new("keep_paid");
            let market = integer(state, crate::model::MAINLAND_MARKET, CASH);
            draft.changes = vec![
                set(HARBOR, CASH, fund - due),
                set(crate::model::MAINLAND_MARKET, CASH, market + due),
                set(STORY, UNPAID, 0),
            ];
        } else {
            let weeks = integer(state, STORY, UNPAID) + 1;
            draft = EventDraft::new("keep_unpaid");
            draft.payload.insert(
                "told".into(),
                match weeks {
                    1 => "The harbour fund couldn't cover the week's upkeep",
                    2 => "The upkeep went unpaid again, and weeds are coming up on the quay",
                    _ => "Nobody has paid for the quay's upkeep in weeks",
                }
                .into(),
            );
            draft.changes = storylets::applied(
                state,
                story::deck(),
                &[
                    story::mood(-1),
                    storylets::build(
                        WEEDS,
                        "Weeds between the quay stones",
                        "sprouts",
                        HARBOR,
                        Some(WEEK + 1),
                    ),
                ],
            );
            draft.changes.push(set(STORY, UNPAID, weeks));
        }
        draft.targets = vec![HARBOR];
        draft.payload.insert("amount".into(), due.into());
        Ok(draft)
    }
}

/// With the fund too low to keep the boat going, or the upkeep weeks
/// behind, everyone who can puts
/// something in.
struct PassTheHat;

impl Action for PassTheHat {
    fn name(&self) -> &'static str {
        "pass_the_hat"
    }

    fn evaluate(&self, state: &WorldState, _: &ActionRequest) -> Result<EventDraft, ActionError> {
        let fund = integer(state, HARBOR, CASH);
        let unpaid = integer(state, STORY, UNPAID);
        if state.entity(STORY).is_none() || (fund >= HELD_BACK / 2 && unpaid < UNPAID_LONG) {
            return Err(ActionError::Invalid("the fund can wait".into()));
        }
        let givers = story::people_in(state)
            .into_iter()
            .filter(|who| integer(state, *who, CASH) >= PUT_IN * 2)
            .collect::<Vec<_>>();
        if givers.is_empty() {
            return Err(ActionError::Invalid("nobody has anything to put in".into()));
        }
        let mut draft = EventDraft::new("hat_passed");
        draft.targets = vec![HARBOR];
        draft.payload.insert(
            "told".into(),
            "The fund ran low, and everyone put something in".into(),
        );
        draft.changes = storylets::applied(state, story::deck(), &[story::mood(-1)]);
        draft.changes.push(StateChange::SetComponent {
            entity: HARBOR,
            key: CASH.into(),
            value: (fund + PUT_IN * givers.len() as i64).into(),
        });
        draft.changes.push(StateChange::SetComponent {
            entity: STORY,
            key: UNPAID.into(),
            value: 0.into(),
        });
        for who in givers {
            draft.changes.push(StateChange::SetComponent {
                entity: who,
                key: CASH.into(),
                value: (integer(state, who, CASH) - PUT_IN).into(),
            });
        }
        Ok(draft)
    }
}

/// A night's sleep. With someone gone, everyone else does their share,
/// and rests only every other night.
struct Rest;

impl Action for Rest {
    fn name(&self) -> &'static str {
        "harbour_rests"
    }

    fn evaluate(&self, state: &WorldState, _: &ActionRequest) -> Result<EventDraft, ActionError> {
        if tired(state) == 0 {
            return Err(ActionError::Invalid("everyone is rested".into()));
        }
        if gone(state).is_some() && today(state).is_multiple_of(2) {
            return Err(ActionError::Invalid("everyone is doing extra".into()));
        }
        let mut draft = EventDraft::new("harbour_rested");
        draft.changes = storylets::applied(state, story::deck(), &[tires(-1)]);
        Ok(draft)
    }
}

/// Who has gone to the mainland, fed up.
fn gone(state: &WorldState) -> Option<EntityId> {
    MAY_LEAVE.into_iter().find(|who| {
        matches!(
            state.entity(*who).and_then(|entity| entity.component(AWAY)),
            Some(Value::Text(away)) if away == FED_UP
        )
    })
}

fn let_down(state: &WorldState, who: EntityId) -> i64 {
    storylets::kindness(state, story::deck(), who).1
}

/// Who has been let down once too often, more than they have been helped.
fn fed_up(state: &WorldState) -> Option<EntityId> {
    if gone(state).is_some() {
        return None;
    }
    let here = story::people_in(state);
    let asking = storylets::open(state, story::deck())
        .into_iter()
        .map(|open| open.asker)
        .collect::<Vec<_>>();
    MAY_LEAVE.into_iter().find(|who| {
        let (helped, _) = storylets::kindness(state, story::deck(), *who);
        let since = let_down(state, *who) - integer(state, *who, PUT_BEHIND);
        here.contains(who) && !asking.contains(who) && since >= LET_DOWN && since > helped
    })
}

struct Leave;

impl Action for Leave {
    fn name(&self) -> &'static str {
        "leave_fed_up"
    }

    fn evaluate(&self, state: &WorldState, _: &ActionRequest) -> Result<EventDraft, ActionError> {
        let who = fed_up(state).ok_or_else(|| ActionError::Invalid("nobody is fed up".into()))?;
        let mut draft = EventDraft::new("left_fed_up");
        draft.actor = Some(who);
        draft.targets = vec![who];
        draft.payload.insert(
            "told".into(),
            format!(
                "{} took work on the mainland, tired of being told no",
                lives::name(state, who)
            )
            .into(),
        );
        draft
            .payload
            .insert("said".into(), "I'll go where I'm some use.".into());
        draft.changes = storylets::applied(state, story::deck(), &[story::mood(-1)]);
        draft.changes.extend([
            StateChange::SetComponent {
                entity: who,
                key: AWAY.into(),
                value: FED_UP.into(),
            },
            StateChange::SetComponent {
                entity: who,
                key: LEFT_ON.into(),
                value: (today(state) as i64).into(),
            },
        ]);
        Ok(draft)
    }
}

struct ComeBack;

impl Action for ComeBack {
    fn name(&self) -> &'static str {
        "come_back"
    }

    fn evaluate(&self, state: &WorldState, _: &ActionRequest) -> Result<EventDraft, ActionError> {
        let who = gone(state)
            .filter(|who| today(state) as i64 - integer(state, *who, LEFT_ON) >= GONE_FOR)
            .ok_or_else(|| ActionError::Invalid("nobody is due back".into()))?;
        let mut draft = EventDraft::new("came_back");
        draft.actor = Some(who);
        draft.targets = vec![who];
        draft.payload.insert(
            "told".into(),
            format!("{} is back from the mainland", lives::name(state, who)).into(),
        );
        draft
            .payload
            .insert("said".into(), "Well. It's still here, then.".into());
        draft.changes = vec![
            StateChange::RemoveComponent {
                entity: who,
                key: AWAY.into(),
            },
            StateChange::SetComponent {
                entity: who,
                key: PUT_BEHIND.into(),
                value: let_down(state, who).into(),
            },
        ];
        Ok(draft)
    }
}

/// Nobody stays at the very top or bottom for long: a day at either end of
/// the harbour's spirits eases them one step back.
struct SpiritsSettle;

impl Action for SpiritsSettle {
    fn name(&self) -> &'static str {
        "spirits_settle"
    }

    fn evaluate(
        &self,
        state: &WorldState,
        _request: &ActionRequest,
    ) -> Result<EventDraft, ActionError> {
        let mood = match state.entity(STORY).and_then(|story| story.component(MOOD)) {
            Some(Value::Integer(mood)) => *mood,
            _ => 0,
        };
        if mood.abs() < 5 {
            return Err(ActionError::Invalid(
                "the harbour's spirits are not at an end".into(),
            ));
        }
        let mut draft = EventDraft::new("spirits_settled");
        draft.changes.push(StateChange::SetComponent {
            entity: STORY,
            key: MOOD.into(),
            value: (mood - mood.signum()).into(),
        });
        Ok(draft)
    }
}

/// The day's share of all this.
pub(crate) fn tick(
    world: &mut World,
    actions: &ActionRegistry,
) -> Result<Vec<EventId>, WorldError> {
    let mut events = Vec::new();
    for action in [
        "harbour_rests",
        "pay_the_keep",
        "pass_the_hat",
        "come_back",
        "leave_fed_up",
    ] {
        match world.execute(actions, &ActionRequest::new(action)) {
            Ok(event) => events.push(event.id),
            Err(WorldError::Action(_)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(events)
}
