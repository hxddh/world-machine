use crate::model::OPERATING_STATUS;
use crate::social::JONAS_DAILY_LIVING_COST;
use crate::{
    behaviors, build_action_registry, projection, seed, TinySociety, TinySocietyBranch, BAKERY,
    EMMA, HARBOR, JONAS, LEO, MARA, PUB, SCHOOL,
};
use society_basic::{integer_component, CASH, JOB};
use std::error::Error;
use world_core::{
    ActionRegistry, ActionRequest, BehaviorRegistry, BehaviorRuntime, EntityId, EventId, Value,
    World,
};
use world_persistence::{PersistenceError, WorldArchive, WorldPackRef};
use world_projection::ProjectionSnapshot;

pub const TINY_SOCIETY_PACK_ID: &str = "world-machine.tiny-society";
pub const TINY_SOCIETY_PACK_VERSION: &str = "2.0.0";

pub(crate) const WORLD_DAY_TICKS: u64 = 10;
const MORNING_OFFSET_TICKS: u64 = 5;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VisitCursor {
    pub event_count: usize,
}

impl VisitCursor {
    pub const fn new(event_count: usize) -> Self {
        Self { event_count }
    }
}

pub fn tiny_society_pack_ref() -> WorldPackRef {
    WorldPackRef::new(TINY_SOCIETY_PACK_ID, TINY_SOCIETY_PACK_VERSION)
}

impl TinySociety {
    pub fn archive(&self) -> Result<WorldArchive, PersistenceError> {
        WorldArchive::capture(tiny_society_pack_ref(), &self.world)
    }

    pub fn archive_json(&self) -> Result<String, PersistenceError> {
        self.archive()?.to_json_pretty()
    }

    pub fn resume_archive(archive: &WorldArchive) -> Result<Self, Box<dyn Error>> {
        if archive.pack != tiny_society_pack_ref() {
            return Self::resume_owned_archive(archive.clone());
        }
        let baseline = seed::seed_world()?;
        let world = archive.restore(&tiny_society_pack_ref(), baseline)?;
        restored_simulation(world)
    }

    /// As [`Self::resume_archive`], taking the archive so its history is
    /// moved into the World rather than held twice while it opens.
    /// A save of an earlier version is taken over by this one's rules (see
    /// [`crate::upgrade`]).
    pub fn resume_owned_archive(mut archive: WorldArchive) -> Result<Self, Box<dyn Error>> {
        let from = crate::upgrade::taken_over(&mut archive);
        let mut world = Self::recorded(archive)?;
        if let Some(from) = from {
            crate::upgrade::take_over(&mut world, build_action_registry()?, from)?;
        }
        restored_simulation(world)
    }

    /// The World exactly as `archive` recorded it, whichever version of the
    /// Pack wrote it, with nothing appended.
    pub fn recorded(archive: WorldArchive) -> Result<World, Box<dyn Error>> {
        let pack = archive.pack.clone();
        Ok(archive.into_world(&pack, seed::seed_world()?)?)
    }

    pub fn resume_json(json: &str) -> Result<Self, Box<dyn Error>> {
        let archive = WorldArchive::from_json(json)?;
        Self::resume_archive(&archive)
    }

    pub fn visit_cursor(&self) -> VisitCursor {
        VisitCursor::new(self.world.events().len())
    }

    pub fn projection_snapshot_since(&self, cursor: VisitCursor) -> ProjectionSnapshot {
        crate::with_previews(
            &self.world,
            projection::snapshot_since(&self.world, Some(cursor.event_count)),
        )
    }
}

impl TinySocietyBranch {
    pub fn archive(&self) -> Result<WorldArchive, PersistenceError> {
        WorldArchive::capture(tiny_society_pack_ref(), &self.world)
    }

    pub fn archive_json(&self) -> Result<String, PersistenceError> {
        self.archive()?.to_json_pretty()
    }

    pub fn visit_cursor(&self) -> VisitCursor {
        VisitCursor::new(self.world.events().len())
    }

    pub fn projection_snapshot_since(&self, cursor: VisitCursor) -> ProjectionSnapshot {
        crate::shown(&self.world, Some(cursor.event_count))
    }

    /// Days passing while nobody is watching.
    pub fn advance_days(&mut self, days: u64) -> Result<Vec<EventId>, Box<dyn Error>> {
        self.pass_days(days, true)
    }

    /// Days passing, with the player (`away` false) or without them.
    pub(crate) fn pass_days(
        &mut self,
        days: u64,
        away: bool,
    ) -> Result<Vec<EventId>, Box<dyn Error>> {
        if days == 0 {
            return Ok(Vec::new());
        }

        let actions = build_action_registry()?;
        let mut behavior_registry = BehaviorRegistry::new();
        behaviors::register(&mut behavior_registry)?;
        let mut generated_events = Vec::new();

        for _ in 0..days {
            // The day begins with an Event of its own, and everything the
            // day's rules record follows from it (invariant 5).
            let day = calendar::begin_day(&mut self.world, actions)?;
            generated_events.push(day);
            let one_day =
                |world: &mut World| pass_one_day(world, actions, &behavior_registry, away);
            generated_events.extend(self.world.following(day, one_day)?);
            // A new player's first session is played in one sitting: each
            // of its days opens on its morning as it comes, after the day.
            if !away && crate::arrival::first_session_morning(self.world.state()) {
                let questions =
                    ritual::questions_put(&crate::projection::available_commands(&self.world));
                generated_events.extend(ritual::morning(
                    &mut self.world,
                    actions,
                    &crate::life::rite(),
                    Some(day),
                    &questions,
                )?);
            }
        }

        Ok(generated_events)
    }
}

/// One day of the harbour, after its [`calendar::DAY_BEGAN`] Event.
fn pass_one_day(
    world: &mut World,
    actions: &ActionRegistry,
    behavior_registry: &BehaviorRegistry,
    away: bool,
) -> Result<Vec<EventId>, Box<dyn Error>> {
    let mut generated_events = Vec::new();
    let start_time = world.world_time();
    let morning_time = start_time
        .checked_add(MORNING_OFFSET_TICKS)
        .ok_or_else(|| std::io::Error::other("Tiny Society world time overflow"))?;
    let end_time = start_time
        .checked_add(WORLD_DAY_TICKS)
        .ok_or_else(|| std::io::Error::other("Tiny Society world time overflow"))?;

    schedule_jonas_living_cost(world, morning_time)?;
    schedule_daily_bakery_purchases(world, morning_time)?;
    generated_events.extend(advance_branch_checkpoint(
        world,
        actions,
        behavior_registry,
        morning_time,
    )?);

    schedule_daily_shifts(world, end_time)?;
    generated_events.extend(advance_branch_checkpoint(
        world,
        actions,
        behavior_registry,
        end_time,
    )?);

    // Things people do because of how things stand, rather than in
    // reaction to one Event, are checked once a day.
    let mut daily = crate::livelihood::seek_work_if_needed(world, actions)?;
    // A question nobody answered is answered by the harbour, at most
    // one per day, so a long absence reads as a sequence rather than
    // resolving in one jump when somebody returns.
    daily.extend(crate::drift::resolve_overdue(world, actions)?);
    for event in daily {
        generated_events.push(event);
        let run = BehaviorRuntime::run_from_event(world, actions, behavior_registry, event, 32)?;
        generated_events.extend(run.generated_events);
    }
    // The storyteller has the last word of the day: what lapses,
    // whether the chapter turns, and what comes up next.
    generated_events.extend(crate::story::tick(world, actions, away)?);
    Ok(generated_events)
}

fn advance_branch_checkpoint(
    world: &mut World,
    actions: &ActionRegistry,
    behaviors: &BehaviorRegistry,
    world_time: u64,
) -> Result<Vec<EventId>, Box<dyn Error>> {
    let scheduled = world.advance_to(actions, world_time)?;
    let mut generated = scheduled.clone();
    for event in scheduled {
        let run = BehaviorRuntime::run_from_event(world, actions, behaviors, event, 32)?;
        generated.extend(run.generated_events);
    }
    Ok(generated)
}

fn schedule_jonas_living_cost(world: &mut World, world_time: u64) -> Result<(), Box<dyn Error>> {
    if integer_component(world.state(), JONAS, CASH)? < JONAS_DAILY_LIVING_COST {
        // A day Jonas cannot pay for used to be a day the world said nothing
        // about: the scheduler returned early and the only trace was a cash
        // figure that stopped moving. Record the first such day instead, once
        // per spell, so the return briefing can say what happened to him.
        if crate::hardship::should_record_unmet_living_cost(world.state()) {
            world.schedule_at(
                world_time,
                ActionRequest::new("record_unmet_living_cost").actor(JONAS),
            )?;
        }
        return Ok(());
    }
    world.schedule_at(
        world_time,
        ActionRequest::new("pay_living_cost")
            .actor(JONAS)
            .arg("resident", JONAS)
            .arg("amount", JONAS_DAILY_LIVING_COST),
    )?;
    Ok(())
}

fn schedule_daily_bakery_purchases(
    world: &mut World,
    world_time: u64,
) -> Result<(), Box<dyn Error>> {
    if !bakery_is_open(world) {
        return Ok(());
    }

    for (customer, amount) in [(EMMA, 9_i64), (LEO, 11_i64)] {
        if integer_component(world.state(), customer, CASH)? < amount {
            continue;
        }
        world.schedule_at(
            world_time,
            ActionRequest::new("buy_bread")
                .actor(customer)
                .arg("customer", customer)
                .arg("amount", amount),
        )?;
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WageReservation {
    Reserved,
    Shortfall,
}

fn schedule_daily_shifts(world: &mut World, world_time: u64) -> Result<(), Box<dyn Error>> {
    let mut shifts = Vec::new();
    if current_job(world, MARA) == Some("baker") {
        shifts.push((MARA, BAKERY, 20_i64));
    }
    if current_job(world, EMMA) == Some("teacher") {
        shifts.push((EMMA, SCHOOL, 18_i64));
    }
    // Whoever keeps the pub: Leo, until he hands it on.
    for keeper in [LEO, crate::SOFIA] {
        if current_job(world, keeper) == Some("pub_owner") {
            shifts.push((keeper, PUB, 22_i64));
        }
    }

    match current_job(world, JONAS) {
        Some("fisher") => shifts.push((JONAS, HARBOR, 25_i64)),
        Some("bakery_temp") => shifts.push((JONAS, BAKERY, 18_i64)),
        _ => {}
    }

    let mut budgets = Vec::<(EntityId, i64)>::new();
    let mut shortfall_workplaces = Vec::<EntityId>::new();
    for (worker, workplace, wage) in shifts {
        if shortfall_workplaces.contains(&workplace) {
            continue;
        }
        match reserve_wage(world, &mut budgets, workplace, wage)? {
            WageReservation::Reserved => {
                world.schedule_at(
                    world_time,
                    ActionRequest::new("work_shift")
                        .actor(worker)
                        .arg("worker", worker)
                        .arg("workplace", workplace)
                        .arg("wage", wage),
                )?;
            }
            WageReservation::Shortfall if workplace == BAKERY => {
                shortfall_workplaces.push(workplace);
                world.schedule_at(
                    world_time,
                    ActionRequest::new("record_payroll_shortfall")
                        .actor(worker)
                        .arg("worker", worker)
                        .arg("workplace", workplace)
                        .arg("wage", wage),
                )?;
            }
            WageReservation::Shortfall => {}
        }
    }
    Ok(())
}

fn reserve_wage(
    world: &World,
    budgets: &mut Vec<(EntityId, i64)>,
    workplace: EntityId,
    wage: i64,
) -> Result<WageReservation, Box<dyn Error>> {
    let position = budgets
        .iter()
        .position(|(candidate, _)| *candidate == workplace);
    let budget = match position {
        Some(position) => &mut budgets[position].1,
        None => {
            budgets.push((
                workplace,
                integer_component(world.state(), workplace, CASH)?,
            ));
            &mut budgets.last_mut().expect("budget was just inserted").1
        }
    };

    if *budget < wage {
        return Ok(WageReservation::Shortfall);
    }
    *budget -= wage;
    Ok(WageReservation::Reserved)
}

fn bakery_is_open(world: &World) -> bool {
    matches!(
        world
            .state()
            .entity(BAKERY)
            .and_then(|entity| entity.component(OPERATING_STATUS)),
        Some(Value::Text(status)) if status == "open"
    )
}

fn current_job(world: &World, resident: EntityId) -> Option<&str> {
    match world.state().entity(resident)?.component(JOB)? {
        Value::Text(job) => Some(job.as_str()),
        _ => None,
    }
}

fn restored_simulation(world: World) -> Result<TinySociety, Box<dyn Error>> {
    let actions = build_action_registry()?;
    let mut behaviors = BehaviorRegistry::new();
    behaviors::register(&mut behaviors)?;

    Ok(TinySociety {
        world,
        actions,
        behaviors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{JONAS_LEO_TRUST, SUPPORT_STATUS};

    fn support_status(world: &World) -> Option<&str> {
        match world.state().entity(JONAS)?.component(SUPPORT_STATUS)? {
            Value::Text(status) => Some(status.as_str()),
            _ => None,
        }
    }

    fn jonas_leo_trust(world: &World) -> Option<i64> {
        match world
            .state()
            .relation(JONAS_LEO_TRUST)?
            .properties
            .get("trust")?
        {
            Value::Integer(trust) => Some(*trust),
            _ => None,
        }
    }

    #[test]
    fn dismissed_worker_does_not_resume_work_when_days_advance() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let mut branch = society.branch();
        let cursor = branch.visit_cursor();
        let starting_time = branch.world.world_time();

        branch.advance_days(2).unwrap();

        assert_eq!(
            branch.world.world_time(),
            starting_time + 2 * WORLD_DAY_TICKS
        );
        let new_events = &branch.world.events()[cursor.event_count..];
        let routine_shifts = new_events
            .iter()
            .filter(|event| event.kind == "work_shift_completed")
            .collect::<Vec<_>>();
        assert_eq!(routine_shifts.len(), 6);
        assert!(routine_shifts
            .iter()
            .all(|event| event.actor != Some(JONAS)));

        let snapshot = branch.projection_snapshot_since(cursor);
        let briefing = snapshot.briefing.expect("Tiny Society has a briefing");
        assert_eq!(briefing.title, "While you were away");
        assert!(briefing
            .items
            .iter()
            .any(|item| item.title == "The town kept working"));
    }

    #[test]
    fn dismissed_branch_bakery_sales_cover_maras_daily_payroll() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let mut branch = society.branch();
        let cursor = branch.visit_cursor();
        let bakery_before = integer_component(branch.world.state(), BAKERY, CASH).unwrap();
        let emma_before = integer_component(branch.world.state(), EMMA, CASH).unwrap();
        let leo_before = integer_component(branch.world.state(), LEO, CASH).unwrap();

        branch.advance_days(5).unwrap();

        let new_events = &branch.world.events()[cursor.event_count..];
        let purchases = new_events
            .iter()
            .filter(|event| event.kind == "bread_purchased")
            .collect::<Vec<_>>();
        assert_eq!(purchases.len(), 10);
        assert_eq!(
            purchases
                .iter()
                .filter_map(|event| match event.payload.get("amount") {
                    Some(Value::Integer(amount)) => Some(*amount),
                    _ => None,
                })
                .sum::<i64>(),
            100
        );
        assert_eq!(
            integer_component(branch.world.state(), BAKERY, CASH).unwrap(),
            bakery_before
        );
        assert_eq!(
            integer_component(branch.world.state(), EMMA, CASH).unwrap(),
            emma_before + 5 * (18 - 9)
        );
        assert_eq!(
            integer_component(branch.world.state(), LEO, CASH).unwrap(),
            leo_before + 5 * (22 - 11)
        );
        assert!(!branch
            .world
            .events()
            .iter()
            .any(|event| event.kind == "bakery_closed"));

        let briefing = branch
            .projection_snapshot_since(cursor)
            .briefing
            .expect("Tiny Society has a return briefing");
        assert!(briefing
            .items
            .iter()
            .any(|item| item.title == "Harbour Bakery had customers"));
    }

    #[test]
    fn dismissal_eventually_activates_jonas_social_safety_net() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let mut branch = society.branch();
        let cursor = branch.visit_cursor();

        assert_eq!(support_status(&branch.world), Some("none"));
        assert_eq!(jonas_leo_trust(&branch.world), Some(76));
        assert_eq!(
            integer_component(branch.world.state(), JONAS, CASH).unwrap(),
            85
        );

        branch.advance_days(10).unwrap();

        let new_events = &branch.world.events()[cursor.event_count..];
        assert_eq!(
            new_events
                .iter()
                .filter(|event| event.kind == "living_cost_paid")
                .count(),
            10
        );
        let requests = new_events
            .iter()
            .filter(|event| event.kind == "support_requested")
            .collect::<Vec<_>>();
        let support = new_events
            .iter()
            .filter(|event| event.kind == "support_received")
            .collect::<Vec<_>>();
        assert_eq!(requests.len(), 1);
        assert_eq!(support.len(), 1);
        let request = requests[0];
        let received = support[0];
        assert_eq!(request.caused_by.len(), 1);
        assert_eq!(
            branch
                .world
                .event(request.caused_by[0])
                .expect("support request cause remains in history")
                .kind,
            "living_cost_paid"
        );
        assert_eq!(received.caused_by, vec![request.id]);
        assert_eq!(received.actor, Some(LEO));
        assert_eq!(
            received.payload.get("amount"),
            Some(&Value::Integer(crate::social::LEO_SUPPORT_AMOUNT))
        );
        assert_eq!(support_status(&branch.world), Some("received"));
        assert_eq!(jonas_leo_trust(&branch.world), Some(84));
        assert_eq!(
            integer_component(branch.world.state(), JONAS, CASH).unwrap(),
            45
        );

        let briefing = branch
            .projection_snapshot_since(cursor)
            .briefing
            .expect("Tiny Society has a return briefing");
        assert!(briefing
            .items
            .iter()
            .any(|item| item.title == "Leo helped Jonas stay afloat"));

        let archive = branch.archive().unwrap();
        let resumed = TinySociety::resume_archive(&archive).unwrap();
        assert_eq!(support_status(resumed.world()), Some("received"));
        assert_eq!(jonas_leo_trust(resumed.world()), Some(84));
        assert_eq!(
            integer_component(resumed.world().state(), JONAS, CASH).unwrap(),
            45
        );
    }

    #[test]
    fn retained_worker_keeps_working_on_future_days() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let dismissal = society
            .world()
            .events()
            .iter()
            .find(|event| event.kind == "worker_dismissed")
            .expect("story has a dismissal")
            .id;
        let mut branch = society.branch();
        branch.fork_before_event(dismissal).unwrap();
        branch.continue_with_retention().unwrap();
        let cursor = branch.visit_cursor();
        let starting_time = branch.world.world_time();

        branch.advance_days(1).unwrap();

        assert_eq!(branch.world.world_time(), starting_time + WORLD_DAY_TICKS);
        let new_events = &branch.world.events()[cursor.event_count..];
        assert!(new_events
            .iter()
            .any(|event| { event.kind == "work_shift_completed" && event.actor == Some(JONAS) }));
    }

    #[test]
    fn retention_income_keeps_jonas_off_the_social_safety_net() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let dismissal = society
            .world()
            .events()
            .iter()
            .find(|event| event.kind == "worker_dismissed")
            .expect("story has a dismissal")
            .id;
        let mut branch = society.branch();
        branch.fork_before_event(dismissal).unwrap();
        branch.continue_with_retention().unwrap();
        let cursor = branch.visit_cursor();
        let starting_cash = integer_component(branch.world.state(), JONAS, CASH).unwrap();

        branch.advance_days(12).unwrap();

        let new_events = &branch.world.events()[cursor.event_count..];
        assert!(new_events
            .iter()
            .all(|event| event.kind != "support_requested" && event.kind != "support_received"));
        assert_eq!(support_status(&branch.world), Some("none"));
        assert_eq!(jonas_leo_trust(&branch.world), Some(76));
        assert_eq!(
            integer_component(branch.world.state(), JONAS, CASH).unwrap(),
            starting_cash + 12 * (18 - JONAS_DAILY_LIVING_COST)
        );
    }

    #[test]
    fn retaining_jonas_can_close_the_bakery_while_dismissal_stays_stable() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let dismissal = society
            .world()
            .events()
            .iter()
            .find(|event| event.kind == "worker_dismissed")
            .expect("story has a dismissal")
            .id;

        let mut dismissed_branch = society.branch();
        let dismissed_cash =
            integer_component(dismissed_branch.world.state(), BAKERY, CASH).unwrap();
        dismissed_branch.advance_days(30).unwrap();
        assert_eq!(
            integer_component(dismissed_branch.world.state(), BAKERY, CASH).unwrap(),
            dismissed_cash
        );
        assert!(!dismissed_branch
            .world
            .events()
            .iter()
            .any(|event| event.kind == "bakery_closed"));

        let mut retained_branch = society.branch();
        retained_branch.fork_before_event(dismissal).unwrap();
        retained_branch.continue_with_retention().unwrap();
        let retained_days = days_until_event(&mut retained_branch, "bakery_closed", 30);
        assert!(retained_days <= 30);

        let closure = retained_branch
            .world
            .events()
            .iter()
            .find(|event| event.kind == "bakery_closed")
            .expect("retained branch eventually closes the bakery");
        assert_eq!(closure.caused_by.len(), 1);
        assert_eq!(
            retained_branch
                .world
                .event(closure.caused_by[0])
                .expect("closure cause remains in history")
                .kind,
            "payroll_shortfall"
        );
        assert_eq!(
            current_job(&retained_branch.world, MARA),
            Some("bakery_closed")
        );
        assert_eq!(
            current_job(&retained_branch.world, JONAS),
            Some("unemployed")
        );
    }

    #[test]
    fn bakery_stays_closed_after_the_payroll_crisis() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let dismissal = society
            .world()
            .events()
            .iter()
            .find(|event| event.kind == "worker_dismissed")
            .expect("story has a dismissal")
            .id;
        let mut branch = society.branch();
        branch.fork_before_event(dismissal).unwrap();
        branch.continue_with_retention().unwrap();
        days_until_event(&mut branch, "bakery_closed", 30);
        let cursor = branch.visit_cursor();

        branch.advance_days(2).unwrap();

        assert!(branch.world.events()[cursor.event_count..]
            .iter()
            .filter(|event| event.kind == "work_shift_completed")
            .all(|event| !event.targets.contains(&BAKERY)));
        assert!(branch.world.events()[cursor.event_count..]
            .iter()
            .all(|event| event.kind != "bread_purchased"));
    }

    #[test]
    fn mara_can_reopen_the_bakery_without_automatically_rehiring_jonas() {
        let mut society = TinySociety::new().unwrap();
        society.run_story().unwrap();
        let dismissal = society
            .world()
            .events()
            .iter()
            .find(|event| event.kind == "worker_dismissed")
            .expect("story has a dismissal")
            .id;
        let mut branch = society.branch();
        branch.fork_before_event(dismissal).unwrap();
        branch.continue_with_retention().unwrap();
        days_until_event(&mut branch, "bakery_closed", 30);

        let closure = branch
            .world
            .events()
            .iter()
            .rev()
            .find(|event| event.kind == "bakery_closed")
            .expect("retained branch closes the bakery")
            .id;
        let mara_before = integer_component(branch.world.state(), MARA, CASH).unwrap();
        let bakery_before = integer_component(branch.world.state(), BAKERY, CASH).unwrap();
        assert_eq!(current_job(&branch.world, JONAS), Some("unemployed"));
        assert!(branch
            .projection_snapshot()
            .commands
            .iter()
            .any(|command| command.id == crate::REOPEN_BAKERY_COMMAND));

        let reopened = branch
            .invoke_projection_command(crate::REOPEN_BAKERY_COMMAND)
            .unwrap();

        assert_eq!(reopened.len(), 1);
        let event = branch
            .world
            .event(reopened[0])
            .expect("reopen command creates an event");
        assert_eq!(event.kind, "bakery_reopened");
        assert_eq!(event.caused_by, vec![closure]);
        assert_eq!(
            integer_component(branch.world.state(), MARA, CASH).unwrap(),
            mara_before - crate::BAKERY_REOPEN_INVESTMENT
        );
        assert_eq!(
            integer_component(branch.world.state(), BAKERY, CASH).unwrap(),
            bakery_before + crate::BAKERY_REOPEN_INVESTMENT
        );
        assert_eq!(current_job(&branch.world, MARA), Some("baker"));
        assert_eq!(current_job(&branch.world, JONAS), Some("unemployed"));
        assert!(!branch
            .projection_snapshot()
            .commands
            .iter()
            .any(|command| command.id == crate::REOPEN_BAKERY_COMMAND));

        let archive = branch.archive().unwrap();
        let resumed = TinySociety::resume_archive(&archive).unwrap();
        assert_eq!(current_job(resumed.world(), MARA), Some("baker"));
        assert_eq!(current_job(resumed.world(), JONAS), Some("unemployed"));

        let cursor = branch.visit_cursor();
        branch.advance_days(1).unwrap();
        assert!(branch.world.events()[cursor.event_count..]
            .iter()
            .any(|event| {
                event.kind == "work_shift_completed"
                    && event.actor == Some(MARA)
                    && event.targets.contains(&BAKERY)
            }));
        assert!(branch.world.events()[cursor.event_count..]
            .iter()
            .any(|event| event.kind == "bread_purchased"));
    }

    #[test]
    fn zero_days_is_a_noop() {
        let society = TinySociety::new().unwrap();
        let mut branch = society.branch();
        let starting_time = branch.world.world_time();
        let starting_events = branch.world.events().len();

        let generated = branch.advance_days(0).unwrap();

        assert!(generated.is_empty());
        assert_eq!(branch.world.world_time(), starting_time);
        assert_eq!(branch.world.events().len(), starting_events);
    }

    fn days_until_event(branch: &mut TinySocietyBranch, kind: &str, max_days: u64) -> u64 {
        for day in 1..=max_days {
            branch.advance_days(1).unwrap();
            if branch.world.events().iter().any(|event| event.kind == kind) {
                return day;
            }
        }
        panic!("event {kind} did not occur within {max_days} days");
    }
}
