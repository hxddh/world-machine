use super::*;

const NOTES: EntityId = EntityId::new(100);
const SQUARE: EntityId = EntityId::new(50);
const QUAY: EntityId = EntityId::new(51);
const FUND: EntityId = EntityId::new(52);
const ANN: EntityId = EntityId::new(1);

const THINGS: &[Thing] = &[
    Thing {
        id: "bench",
        name: "Bench",
        verb: Verb::Build,
        shape: "bench",
        cost: 30,
        lasts: None,
        stages: &[],
        effect: Effect::Rest,
    },
    Thing {
        id: "bunting",
        name: "Bunting",
        verb: Verb::Decorate,
        shape: "bunting",
        cost: 10,
        lasts: Some(3),
        stages: &[],
        effect: Effect::None,
    },
    Thing {
        id: "garden",
        name: "Garden",
        verb: Verb::Plant,
        shape: "garden",
        cost: 5,
        lasts: None,
        stages: &[
            ("Seedlings", "sprouts"),
            ("Vegetable patch", "garden"),
            ("Garden in bloom", "garden"),
        ],
        effect: Effect::Harvest,
    },
];

const WORKS: &[Thing] = &[
    Thing {
        id: "bandstand",
        name: "Bandstand",
        verb: Verb::Build,
        shape: "bandstand",
        cost: 40,
        lasts: None,
        stages: &[],
        effect: Effect::Gather,
    },
    Thing {
        id: "boathouse",
        name: "Boathouse",
        verb: Verb::Build,
        shape: "boathouse",
        cost: 0,
        lasts: None,
        stages: &[],
        effect: Effect::None,
    },
];

fn kit(_: &WorldState) -> Kit {
    Kit {
        notes: NOTES,
        first: 200,
        room: 50,
        period: 10,
        things: THINGS,
        places: |_| vec![SQUARE, QUAY],
        people: |_| vec![ANN],
        purse: Some(Purse {
            entity: FUND,
            key: "cash",
            name: "the fund",
        }),
        gift_cost: 15,
        gift: |_, who| {
            vec![StateChange::SetComponent {
                entity: who,
                key: "glad".into(),
                value: true.into(),
            }]
        },
        invite: |_, who| {
            vec![StateChange::SetComponent {
                entity: who,
                key: "out".into(),
                value: true.into(),
            }]
        },
        gathering: SQUARE,
        growing: 3,
        per_period: 2,
        enjoy: |_, who, effect| {
            vec![StateChange::SetComponent {
                entity: who,
                key: format!("enjoyed.{}", effect.id()).into(),
                value: true.into(),
            }]
        },
        most_standing: 10,
        works: WORKS,
        plots: |_| {
            vec![
                Plot {
                    id: "p1".into(),
                    at: QUAY,
                    offers: vec!["bandstand", "boathouse"],
                },
                Plot {
                    id: "p2".into(),
                    at: SQUARE,
                    offers: vec!["bandstand"],
                },
            ]
        },
        wears: |state, id| {
            (text(state, id, "hands.thing") == Some("boathouse") || id == SQUARE).then_some("sail")
        },
        naming: |state, id| made(state).contains(&id).then(|| "work".to_string()),
        plot_stages: None,
        alters: None,
        first_growing: None,
    }
}

fn world(cash: i64) -> (World, ActionRegistry) {
    let mut state = WorldState::default();
    state
        .seed_entity(Entity::new(ANN, "person").with_component("name", "Ann"))
        .unwrap();
    state
        .seed_entity(Entity::new(SQUARE, "place").with_component("name", "the square"))
        .unwrap();
    state
        .seed_entity(Entity::new(QUAY, "place").with_component("name", "the quay"))
        .unwrap();
    state
        .seed_entity(Entity::new(FUND, "fund").with_component("cash", cash))
        .unwrap();
    let mut registry = ActionRegistry::new();
    register_actions(&mut registry, kit).unwrap();
    (World::new(state), registry)
}

fn pass(world: &mut World, registry: &ActionRegistry) {
    let target = world.world_time() + 10;
    world.advance_to(registry, target).unwrap();
    tick(world, registry, &kit(world.state())).unwrap();
}

#[test]
fn what_you_build_stands_where_you_put_it_and_costs() {
    let (mut world, registry) = world(100);
    let deed = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Build && deed.at == QUAY)
        .unwrap();
    world.execute(&registry, &do_request(&deed.key)).unwrap();
    let bench = made(world.state())[0];
    assert_eq!(
        world.state().entity(bench).unwrap().component("at"),
        Some(&Value::Entity(QUAY))
    );
    assert_eq!(integer(world.state(), FUND, "cash"), Some(70));
    let replayed = world.replay().unwrap();
    assert_eq!(replayed.state(), world.state());
}

#[test]
fn a_period_allows_only_so_much_and_the_purse_limits_it() {
    let (mut world, registry) = world(35);
    let build = |world: &World, place: EntityId| {
        deeds(world, &kit(world.state()))
            .into_iter()
            .find(|deed| deed.verb == Verb::Build && deed.at == place)
            .unwrap()
    };
    world
        .execute(&registry, &do_request(&build(&world, QUAY).key))
        .unwrap();
    let second = build(&world, SQUARE);
    assert!(second.unavailable.is_some(), "only 5 left in the fund");
    assert!(world.execute(&registry, &do_request(&second.key)).is_err());
}

#[test]
fn plants_grow_and_decorations_come_down_by_their_own_record() {
    let (mut world, registry) = world(100);
    let plant = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Plant && deed.at == SQUARE)
        .unwrap();
    world.execute(&registry, &do_request(&plant.key)).unwrap();
    let garden = made(world.state())[0];
    assert_eq!(text(world.state(), garden, "name"), Some("Seedlings"));
    for _ in 0..7 {
        pass(&mut world, &registry);
    }
    assert_eq!(text(world.state(), garden, "name"), Some("Garden in bloom"));
    assert!(world
        .events()
        .iter()
        .any(|event| event.kind == "plant_grew"));
}

#[test]
fn what_you_made_can_be_moved_and_people_can_be_given_to_and_invited() {
    let (mut world, registry) = world(100);
    let deed = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Build && deed.at == QUAY)
        .unwrap();
    world.execute(&registry, &do_request(&deed.key)).unwrap();
    pass(&mut world, &registry);
    let moving = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Move)
        .unwrap();
    assert_eq!(moving.at, SQUARE);
    world.execute(&registry, &do_request(&moving.key)).unwrap();
    let give = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Give)
        .unwrap();
    world.execute(&registry, &do_request(&give.key)).unwrap();
    assert_eq!(
        world.state().entity(ANN).unwrap().component("glad"),
        Some(&Value::Bool(true))
    );
    pass(&mut world, &registry);
    let invite = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Invite)
        .unwrap();
    world.execute(&registry, &do_request(&invite.key)).unwrap();
    assert!(world
        .events()
        .iter()
        .filter_map(told)
        .all(|told| !told.contains('{')));
}

#[test]
fn only_someone_living_here_can_be_given_to_or_invited() {
    let (mut world, registry) = world(100);
    for verb in ["give", "invite"] {
        for at in [SQUARE, FUND, EntityId::new(999)] {
            let key = format!("{verb}.someone.{}", at.0);
            assert!(
                world.execute(&registry, &do_request(&key)).is_err(),
                "{key} should be refused"
            );
        }
    }
    assert_eq!(
        world.state().entity(SQUARE).unwrap().component("glad"),
        None
    );
}

#[test]
fn what_you_make_can_stand_anywhere_along_the_ground_and_move_there() {
    let (mut world, registry) = world(100);
    let deed = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Build && deed.at == QUAY)
        .unwrap();
    world
        .execute(&registry, &do_request(&at_spot(&deed.key, 37)))
        .unwrap();
    let bench = made(world.state())[0];
    assert_eq!(integer(world.state(), bench, SPOT), Some(37));
    // A spot beyond the ground, or on a person, is refused.
    assert!(world
        .execute(&registry, &do_request(&format!("{}@140", deed.key)))
        .is_err());
    pass(&mut world, &registry);
    let moved = format!("move.{}.{}", bench.0, SQUARE.0);
    world
        .execute(&registry, &do_request(&at_spot(&moved, 80)))
        .unwrap();
    assert_eq!(integer(world.state(), bench, SPOT), Some(80));
    let replayed = world.replay().unwrap();
    assert_eq!(replayed.state(), world.state());
}

#[test]
fn what_you_just_made_or_moved_can_be_taken_back_the_same_period() {
    let (mut world, registry) = world(100);
    let deed = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Build && deed.at == QUAY)
        .unwrap();
    world.execute(&registry, &do_request(&deed.key)).unwrap();
    assert_eq!(integer(world.state(), FUND, "cash"), Some(70));
    assert_eq!(
        can_undo(world.state(), &kit(world.state())).as_deref(),
        Some("Take back the bench")
    );
    world.execute(&registry, &undo_request()).unwrap();
    assert!(made(world.state()).is_empty(), "the bench is gone again");
    assert_eq!(
        integer(world.state(), FUND, "cash"),
        Some(100),
        "and paid back"
    );
    assert_eq!(left_this_period(world.state(), &kit(world.state())), 2);
    assert!(
        world.execute(&registry, &undo_request()).is_err(),
        "once only"
    );
    // A move is taken back to where it stood; the next period, nothing is.
    world
        .execute(&registry, &do_request(&at_spot(&deed.key, 20)))
        .unwrap();
    let bench = made(world.state())[0];
    pass(&mut world, &registry);
    assert!(can_undo(world.state(), &kit(world.state())).is_none());
    world
        .execute(
            &registry,
            &do_request(&format!("move.{}.{}", bench.0, SQUARE.0)),
        )
        .unwrap();
    world.execute(&registry, &undo_request()).unwrap();
    let entity = world.state().entity(bench).unwrap();
    assert_eq!(entity.component("at"), Some(&Value::Entity(QUAY)));
    assert_eq!(integer(world.state(), bench, SPOT), Some(20));
    let replayed = world.replay().unwrap();
    assert_eq!(replayed.state(), world.state());
}

#[test]
fn people_use_what_you_make() {
    let (mut world, registry) = world(100);
    let build = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Build && deed.at == QUAY)
        .unwrap();
    world.execute(&registry, &do_request(&build.key)).unwrap();
    let plant = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Plant && deed.at == SQUARE)
        .unwrap();
    world.execute(&registry, &do_request(&plant.key)).unwrap();
    for _ in 0..16 {
        pass(&mut world, &registry);
    }
    let enjoyed = world
        .events()
        .iter()
        .filter(|event| event.kind == "enjoyed")
        .collect::<Vec<_>>();
    let rested = enjoyed
        .iter()
        .find(|event| event.payload.get("effect") == Some(&Value::Text("rest".into())))
        .expect("someone rests on the bench");
    assert_eq!(rested.actor, Some(ANN));
    assert!(said(rested).is_some(), "and says so");
    assert_eq!(
        world.state().entity(ANN).unwrap().component("enjoyed.rest"),
        Some(&Value::Bool(true))
    );
    // Once the garden has grown, what it grows is brought to the player.
    let harvest = enjoyed
        .iter()
        .find(|event| event.payload.get("effect") == Some(&Value::Text("harvest".into())))
        .expect("the garden gives");
    assert_eq!(harvest.payload.get("kept"), Some(&Value::Bool(true)));
    assert!(matches!(
        harvest.payload.get("keepsake"),
        Some(Value::Text(_))
    ));
    let grown_at = world
        .events()
        .iter()
        .filter(|event| event.kind == "plant_grew")
        .map(|event| event.world_time)
        .max()
        .unwrap();
    assert!(harvest.world_time > grown_at, "only once it has grown");
    let replayed = world.replay().unwrap();
    assert_eq!(replayed.state(), world.state());
}

#[test]
fn only_this_periods_count_of_deeds_is_kept() {
    let (mut world, registry) = world(1_000);
    for _ in 0..5 {
        let deed = deeds(&world, &kit(world.state()))
            .into_iter()
            .find(|deed| deed.unavailable.is_none() && deed.verb == Verb::Build)
            .unwrap();
        world.execute(&registry, &do_request(&deed.key)).unwrap();
        pass(&mut world, &registry);
    }
    let counts = |world: &World| {
        world
            .state()
            .entity(NOTES)
            .unwrap()
            .components
            .keys()
            .filter(|key| key.starts_with(DONE))
            .cloned()
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(&world).len(), 1, "{:?}", counts(&world));
    // What is left for today is counted as before.
    let deed = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.unavailable.is_none() && deed.verb == Verb::Build)
        .unwrap();
    world.execute(&registry, &do_request(&deed.key)).unwrap();
    assert_eq!(left_this_period(world.state(), &kit(world.state())), 1);
    assert_eq!(
        counts(&world),
        vec![done_key(period(world.state(), &kit(world.state())))]
    );
    let replayed = world.replay().unwrap();
    assert_eq!(replayed.state(), world.state());
}

#[test]
fn a_plot_takes_one_work_the_place_finishes() {
    let (mut world, registry) = world(100);
    let plots = plot_deeds(&world, &kit(world.state()));
    assert_eq!(plots.len(), 2);
    assert_eq!(plots[0].1.len(), 2);
    let key = plot_key("bandstand", "p1");
    assert_eq!(plots[0].1[0].key, key);
    // Not offered there, or not a plot at all: refused.
    assert!(world
        .execute(&registry, &do_request(&plot_key("boathouse", "p2")))
        .is_err());
    assert!(world
        .execute(&registry, &do_request(&plot_key("boathouse", "p9")))
        .is_err());
    let began = world.execute(&registry, &do_request(&key)).unwrap().clone();
    assert_eq!(began.kind, "built_by_hand");
    let work = made(world.state())[0];
    assert!(building(world.state(), work));
    assert_eq!(plot_of(world.state(), work), Some("p1"));
    assert_eq!(integer(world.state(), FUND, "cash"), Some(60));
    // The plot is taken, and the bandstand is built once: p2 has nothing
    // left to offer.
    let plots = plot_deeds(&world, &kit(world.state()));
    assert!(plots.iter().all(|(_, deeds)| deeds.is_empty()));
    assert!(world
        .execute(&registry, &do_request(&plot_key("bandstand", "p2")))
        .is_err());
    // It takes none of the room for what is made by hand, and is not moved.
    assert!(deeds(&world, &kit(world.state()))
        .iter()
        .all(|deed| deed.verb != Verb::Move));
    for _ in 0..3 {
        pass(&mut world, &registry);
    }
    let finished = world
        .events()
        .iter()
        .find(|event| event.kind == "plot_finished")
        .expect("the place finished it");
    // It rose a stage at a time, each following from the one before, and
    // was finished following from the last.
    let rose = world
        .events()
        .iter()
        .filter(|event| event.kind == "work_rose")
        .collect::<Vec<_>>();
    assert_eq!(rose.len(), 2);
    assert_eq!(rose[0].caused_by, vec![began.id]);
    assert_eq!(rose[1].caused_by, vec![rose[0].id]);
    assert_eq!(finished.caused_by, vec![rose[1].id]);
    assert!(!building(world.state(), work));
    let replayed = world.replay().unwrap();
    assert_eq!(replayed.state(), world.state());
}

#[test]
fn designs_and_names_are_checked_and_kept() {
    let (mut world, registry) = world(100);
    world
        .execute(&registry, &do_request(&plot_key("boathouse", "p1")))
        .unwrap();
    let boathouse = made(world.state())[0];
    let cells = "01".repeat(128);
    let design = format!("{cells}:8a");
    // Only what can wear one, and only a whole design.
    let bench = world
        .execute(&registry, &do_request(&format!("build.bench.{}", QUAY.0)))
        .unwrap()
        .targets[0];
    assert!(world
        .execute(&registry, &design_request(bench, &design))
        .is_err());
    for broken in [
        format!("{cells}:8"),
        format!("{cells}:88"),
        format!("{}:8a", &cells[1..]),
        cells.clone(),
    ] {
        assert!(world
            .execute(&registry, &design_request(boathouse, &broken))
            .is_err());
    }
    let painted = world
        .execute(&registry, &design_request(boathouse, &design))
        .unwrap()
        .kind
        .clone();
    assert_eq!(painted, "designed");
    assert_eq!(pattern_of(world.state(), boathouse), Some(design.as_str()));
    // Names: tidied, one to twenty-four letters, with nothing hidden in
    // them (an override, an isolate, a control character).
    for bad in ["", "   ", "\u{202E}\u{2066}\u{7}", &"x".repeat(25)] {
        assert!(world
            .execute(&registry, &name_request(boathouse, bad))
            .is_err());
    }
    assert!(world.execute(&registry, &name_request(ANN, "Bo")).is_err());
    let named_event = world
        .execute(&registry, &name_request(boathouse, "  Old Reliable "))
        .unwrap()
        .clone();
    assert_eq!(
        named_event.payload.get("told"),
        Some(&Value::Text("You named the work Old Reliable".into()))
    );
    assert_eq!(name(world.state(), boathouse), "Old Reliable");
    assert!(named(world.state(), boathouse));
    assert_eq!(was_called(world.state(), boathouse), Some("Boathouse"));
    // A right-to-left override would show the name backwards; it is
    // taken out, and the name kept as it reads.
    world
        .execute(
            &registry,
            &name_request(boathouse, "\u{202E}Second\nThoughts\u{200F}"),
        )
        .unwrap();
    assert_eq!(was_called(world.state(), boathouse), Some("Boathouse"));
    // Finished, it keeps the name it was given.
    for _ in 0..3 {
        pass(&mut world, &registry);
    }
    assert!(!building(world.state(), boathouse));
    assert_eq!(name(world.state(), boathouse), "Second Thoughts");
    let replayed = world.replay().unwrap();
    assert_eq!(replayed.state(), world.state());
}

#[test]
fn a_named_plant_grows_and_keeps_its_name() {
    let (mut world, registry) = world(100);
    world
        .execute(&registry, &do_request(&format!("plant.garden.{}", QUAY.0)))
        .unwrap();
    let garden = made(world.state())[0];
    world
        .execute(&registry, &name_request(garden, "Ann's Patch"))
        .unwrap();
    for _ in 0..10 {
        pass(&mut world, &registry);
    }
    assert_eq!(name(world.state(), garden), "Ann's Patch");
    assert_eq!(text(world.state(), garden, "shape"), Some("garden"));
    let grew = world
        .events()
        .iter()
        .filter(|event| event.kind == "plant_grew")
        .count();
    assert_eq!(grew, 2, "each stage once");
}

fn staged_kit(state: &WorldState) -> Kit {
    Kit {
        plot_stages: Some(PlotStages {
            keeper: FUND,
            first: 1,
            at: &[3],
            group: |_, plot| usize::from(plot.at == SQUARE),
        }),
        ..kit(state)
    }
}

#[test]
fn plots_open_in_stages_and_a_world_begun_before_keeps_them_all() {
    let (mut world, _) = world(100);
    let mut registry = ActionRegistry::new();
    register_actions(&mut registry, staged_kit).unwrap();
    let kit = staged_kit(world.state());
    // A World that never began to stage its plots keeps every one.
    assert_eq!(open_plots(world.state(), &kit).len(), 2);
    assert!(stage_plots(&mut world, &registry, &kit).unwrap().is_some());
    assert!(stage_plots(&mut world, &registry, &kit).unwrap().is_none());
    assert_eq!(open_plots(world.state(), &kit).len(), 1);
    let closed = (kit.plots)(world.state())
        .into_iter()
        .find(|plot| !open_plots(world.state(), &kit).contains(plot))
        .unwrap();
    // Nothing is built on a plot not yet open.
    let key = plot_key(closed.offers[0], &closed.id);
    assert!(world.execute(&registry, &do_request(&key)).is_err());
    let mut cleared = Vec::new();
    for _ in 0..4 {
        let target = world.world_time() + 10;
        world.advance_to(&registry, target).unwrap();
        for id in tick(&mut world, &registry, &kit).unwrap() {
            let event = world.event(id).unwrap();
            if event.kind == "plot_cleared" {
                cleared.push(told(event).unwrap());
            }
        }
    }
    assert_eq!(cleared.len(), 1, "{cleared:?}");
    assert!(cleared[0].starts_with("A new plot was cleared by "));
    assert_eq!(open_plots(world.state(), &kit).len(), 2);
    assert_eq!(world.replay().unwrap().state(), world.state());
}

fn quick_first_kit(state: &WorldState) -> Kit {
    Kit {
        first_growing: Some(1),
        ..kit(state)
    }
}

/// A Pack can make a new player's first build a short one: the first work
/// on a plot is finished the next period, the next takes the usual time,
/// and each keeps what it took, so a World replays exactly.
#[test]
fn the_first_work_on_a_plot_can_go_up_quickly() {
    let (mut town, _) = world(100);
    let mut registry = ActionRegistry::new();
    register_actions(&mut registry, quick_first_kit).unwrap();
    town.execute(&registry, &do_request(&plot_key("boathouse", "p1")))
        .unwrap();
    let first = made(town.state())[0];
    assert!(building(town.state(), first));
    pass(&mut town, &registry);
    assert!(
        !building(town.state(), first),
        "the first is up in a period"
    );
    town.execute(&registry, &do_request(&plot_key("bandstand", "p2")))
        .unwrap();
    let second = *made(town.state()).iter().find(|id| **id != first).unwrap();
    pass(&mut town, &registry);
    assert!(
        building(town.state(), second),
        "the next takes the usual time"
    );
    for _ in 0..2 {
        pass(&mut town, &registry);
    }
    assert!(!building(town.state(), second));
    let kit = quick_first_kit(town.state());
    assert_eq!(
        finished_at(town.state(), &kit, second).unwrap()
            - finished_at(town.state(), &kit, first).unwrap(),
        3
    );
    // A Kit without a quick first build leaves every work at its own pace.
    let (mut plain, registry) = world(100);
    plain
        .execute(&registry, &do_request(&plot_key("boathouse", "p1")))
        .unwrap();
    let work = made(plain.state())[0];
    pass(&mut plain, &registry);
    assert!(building(plain.state(), work));
    let replayed = town.replay().unwrap();
    assert_eq!(replayed.state(), town.state());
}

#[test]
fn plots_open_a_stretch_at_a_time_from_the_middle() {
    let plot = |id: &str, at| Plot {
        id: id.into(),
        at,
        offers: vec!["bandstand"],
    };
    // Four on the quay, two on the square.
    let plots = [
        plot("q0", QUAY),
        plot("q1", QUAY),
        plot("q2", QUAY),
        plot("q3", QUAY),
        plot("s0", SQUARE),
        plot("s1", SQUARE),
    ];
    let stages = PlotStages {
        keeper: FUND,
        first: 2,
        at: &[],
        group: |_, plot| usize::from(plot.at == SQUARE),
    };
    let order = crate::mark::opening_order(&WorldState::default(), &stages, &plots)
        .into_iter()
        .map(|at| plots[at].id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(order, ["q2", "s1", "q3", "s0", "q1", "q0"]);
}

/// Something planted was recorded without its article ("You planted apple
/// tree by …"); one thing reads with one, many without.
#[test]
fn one_thing_planted_is_told_with_its_article() {
    let event = |said: &str| Event {
        id: world_core::EventId::new(1),
        kind: "planted_by_hand".into(),
        world_time: 0,
        actor: None,
        targets: Vec::new(),
        caused_by: Vec::new(),
        payload: [("told".to_string(), Value::Text(said.into()))].into(),
        changes: Vec::new(),
    };
    for (recorded, told_as) in [
        (
            "You planted apple tree by the pub",
            "You planted an apple tree by the pub",
        ),
        (
            "You planted vegetable garden by the pub",
            "You planted a vegetable garden by the pub",
        ),
        (
            "You planted sunflowers by the pub",
            "You planted sunflowers by the pub",
        ),
        (
            "You planted a herb garden by the pub",
            "You planted a herb garden by the pub",
        ),
    ] {
        assert_eq!(told(&event(recorded)).as_deref(), Some(told_as));
    }
}

/// A work begun on a plot rises a stage at a time: a site marked out, its
/// frame up a third of the way through, nearly done at two thirds, and
/// finished; each stage drawn as itself and told.
#[test]
fn a_work_on_a_plot_rises_in_stages_each_told() {
    let (mut world, registry) = world(100);
    world
        .execute(&registry, &do_request(&plot_key("bandstand", "p2")))
        .unwrap();
    let work = made(world.state())[0];
    let stage = |world: &World| (rising(world.state(), work), rising_art(world.state(), work));
    let mut seen = vec![stage(&world)];
    for _ in 0..3 {
        pass(&mut world, &registry);
        seen.push(stage(&world));
    }
    assert_eq!(
        seen,
        [
            (Some(0), Some(SITE)),
            (Some(1), Some(SCAFFOLD)),
            (Some(2), Some(NEARLY)),
            (None, None),
        ]
    );
    let told = world
        .events()
        .iter()
        .filter(|event| matches!(event.kind.as_str(), "work_rose" | "plot_finished"))
        .filter_map(told)
        .collect::<Vec<_>>();
    assert_eq!(
        told,
        [
            "The frame of the bandstand you began by the square went up",
            "The bandstand you began by the square was nearly done",
            "The bandstand you began by the square was finished",
        ]
    );
    assert_eq!(world.replay().unwrap().state(), world.state());
}

/// A work that takes five periods rises at the second and the fourth; one
/// that takes a single period is simply finished the next.
#[test]
fn a_works_stages_fall_through_the_time_it_takes() {
    assert_eq!(rise::stage_due(5, 1), Some(2));
    assert_eq!(rise::stage_due(5, 2), Some(4));
    assert_eq!(rise::stage_due(3, 1), Some(1));
    assert_eq!(rise::stage_due(3, 2), Some(2));
    assert_eq!(rise::stage_due(1, 1), None);
}

/// Something a Pack puts up and sets rising (a pier's new section) rises a
/// stage a period and is finished, each stage following from the last; put
/// up again once it has stood, it is never a bare site.
#[test]
fn what_a_pack_puts_up_rises_a_stage_a_period() {
    let (world, registry) = world(100);
    let mut state = world.state().clone();
    let section = EntityId::new(240);
    let stood = EntityId::new(241);
    state
        .seed_entity(
            Entity::new(section, FIXTURE)
                .with_component("name", "The pier's new section")
                .with_component("at", Value::Entity(SQUARE))
                .with_component(RISING, 0),
        )
        .unwrap();
    state
        .seed_entity(
            Entity::new(stood, FIXTURE)
                .with_component("name", "The lamp post on the point, unlit")
                .with_component("at", Value::Entity(SQUARE))
                .with_component(RISING, 0)
                .with_component(ROSE, -1),
        )
        .unwrap();
    let mut world = World::new(state);
    assert_eq!(rising_art(world.state(), section), Some(SITE));
    assert_eq!(rising_art(world.state(), stood), Some(SCAFFOLD));
    // Going up, it is drawn as its stage, never as the drawing it wears
    // finished (the lamp's lantern).
    use world_projection::{CanvasItem, SelectionId};
    let mut items = [CanvasItem {
        id: SelectionId::Entity(stood),
        drawing: Some("lantern".into()),
        ..CanvasItem::default()
    }];
    crate::plots::dress_rising(world.state(), &mut items);
    assert_eq!(items[0].art.as_deref(), Some(SCAFFOLD));
    assert_eq!(items[0].drawing, None);
    for _ in 0..3 {
        pass(&mut world, &registry);
    }
    assert_eq!(rising(world.state(), section), None);
    let rose = |target: EntityId| {
        world
            .events()
            .iter()
            .filter(|event| event.kind == "work_rose" && event.targets == [target])
            .cloned()
            .collect::<Vec<_>>()
    };
    let section_rose = rose(section);
    assert_eq!(
        section_rose.iter().filter_map(told).collect::<Vec<_>>(),
        [
            "The frame of the pier's new section went up",
            "The pier's new section was nearly done",
            "The pier's new section was finished",
        ]
    );
    assert_eq!(section_rose[1].caused_by, vec![section_rose[0].id]);
    assert_eq!(section_rose[2].caused_by, vec![section_rose[1].id]);
    assert_eq!(
        told(&rose(stood)[0]).as_deref(),
        Some("The frame of the lamp post on the point went up")
    );
    assert_eq!(world.replay().unwrap().state(), world.state());
}

/// While a work goes up, one person works at it all day and another
/// carries a load over; a new bench draws someone to sit on it, and a
/// planting someone to water it. The same every time, and nothing is
/// recorded.
#[test]
fn people_lend_a_hand_and_use_what_is_put_down() {
    use days::{Doing, Use};
    let (mut world, registry) = world(200);
    let people = (1..=6).map(EntityId::new).collect::<Vec<_>>();
    world
        .execute(&registry, &do_request(&plot_key("bandstand", "p2")))
        .unwrap();
    let site = made(world.state())[0];
    let bench = deeds(&world, &kit(world.state()))
        .into_iter()
        .find(|deed| deed.verb == Verb::Build && deed.at == SQUARE)
        .unwrap();
    world.execute(&registry, &do_request(&bench.key)).unwrap();
    let bench = *made(world.state()).iter().find(|id| **id != site).unwrap();
    let events = world.events().len();
    let errands_as = |used: Use| {
        errands(
            &world,
            &kit(world.state()),
            &people,
            |thing| (thing == bench).then_some(used),
            |who, _| Some(who.0 as f32),
        )
    };
    let seats = errands_as(Use::Seat);
    assert_eq!(world.events().len(), events);
    let count = |errands: &std::collections::BTreeMap<EntityId, Errand>, doing, at| {
        errands
            .values()
            .filter(|errand| errand.doing == doing && errand.at == at)
            .count()
    };
    assert_eq!(count(&seats, Doing::Work, site), 1, "{seats:?}");
    assert_eq!(count(&seats, Doing::Haul, site), 1, "{seats:?}");
    assert_eq!(count(&seats, Doing::Sit, bench), 1, "{seats:?}");
    assert_eq!(seats, errands_as(Use::Seat));
    let planting = errands_as(Use::Planting);
    assert_eq!(count(&planting, Doing::Tend, bench), 1, "{planting:?}");
    // Whoever spends their day nearest lends a hand.
    assert_eq!(seats.keys().copied().collect::<Vec<_>>(), people[..3]);
}

/// What only touches a work on the way (a morning's tending, a design, a
/// name) is never what its next stage follows from: the building's cause
/// stays its own chain back to the deed that began it.
#[test]
fn only_what_moves_a_work_on_is_its_next_stage_s_cause() {
    let work = EntityId::new(7);
    let event = |changes: Vec<StateChange>| Event {
        id: world_core::EventId::new(1),
        kind: "any".into(),
        world_time: 0,
        actor: None,
        targets: Vec::new(),
        caused_by: Vec::new(),
        payload: Default::default(),
        changes,
    };
    let set = |entity: EntityId, key: &str| StateChange::SetComponent {
        entity,
        key: key.into(),
        value: Value::Integer(1),
    };
    use crate::rise::advances_construction;
    assert!(!advances_construction(
        &event(vec![set(work, "ritual.tended_on")]),
        work
    ));
    assert!(advances_construction(&event(vec![set(work, RISING)]), work));
    assert!(advances_construction(&event(vec![set(work, ROSE)]), work));
    assert!(advances_construction(
        &event(vec![StateChange::RemoveComponent {
            entity: work,
            key: RISING.into()
        }]),
        work
    ));
    assert!(!advances_construction(
        &event(vec![set(EntityId::new(8), RISING)]),
        work
    ));
}

/// The village's kit, whose things change and are taken to.
fn alters_kit(state: &WorldState) -> Kit {
    Kit {
        alters: Some(crate::Alters {
            paints: 3,
            extension: 5,
            extends: |_, _| true,
        }),
        ..kit(state)
    }
}

fn alters_world(cash: i64) -> (World, ActionRegistry) {
    let state = world(cash).0.state().clone();
    let mut registry = ActionRegistry::new();
    register_actions(&mut registry, alters_kit).unwrap();
    (World::new(state), registry)
}

#[test]
fn what_stands_is_turned_painted_and_built_on_to_once() {
    let (mut world, registry) = alters_world(100);
    world
        .execute(&registry, &do_request(&plot_key("bandstand", "p1")))
        .unwrap();
    let work = made(world.state())[0];
    let alter = |world: &mut World, change: &str| {
        world
            .execute(&registry, &alter_request(work, change))
            .map(|event| event.payload.get("told").cloned())
    };
    // Nothing about it changes while it is still going up.
    if building(world.state(), work) {
        assert!(alter(&mut world, "turn").is_err());
    }
    for _ in 0..4 {
        let next = world.world_time() + 10;
        world.advance_to(&registry, next).unwrap();
        let kit = alters_kit(world.state());
        tick(&mut world, &registry, &kit).unwrap();
    }
    assert!(!building(world.state(), work));
    let cash = integer(world.state(), FUND, "cash").unwrap();
    assert_eq!(
        alter(&mut world, "turn").unwrap(),
        Some(Value::Text("You turned the bandstand round".into()))
    );
    assert!(turned(world.state(), work));
    alter(&mut world, "turn").unwrap();
    assert!(!turned(world.state(), work));
    alter(&mut world, "paint-2").unwrap();
    assert_eq!(paint_of(world.state(), work), Some(2));
    assert!(alter(&mut world, "paint-2").is_err(), "that colour already");
    assert!(alter(&mut world, "paint-3").is_err(), "no such paint");
    assert_eq!(
        integer(world.state(), FUND, "cash"),
        Some(cash),
        "both free"
    );
    alter(&mut world, "extend").unwrap();
    assert!(extended(world.state(), work));
    assert_eq!(integer(world.state(), FUND, "cash"), Some(cash - 5));
    assert!(alter(&mut world, "extend").is_err(), "only once");
    assert!(world
        .execute(&registry, &alter_request(SQUARE, "turn"))
        .is_err());
    assert_eq!(world.replay().unwrap().state(), world.state());
}

#[test]
fn someone_takes_to_what_you_arrange_and_a_world_without_it_never_does() {
    for arranged in [true, false] {
        let (mut world, registry) = if arranged {
            alters_world(200)
        } else {
            world(200)
        };
        for deed in ["build.bench", "plant.garden"] {
            let spot = if deed.starts_with("build") { 40 } else { 50 };
            world
                .execute(
                    &registry,
                    &do_request(&at_spot(&format!("{deed}.{}", SQUARE.0), spot)),
                )
                .unwrap();
        }
        for _ in 0..3 {
            let next = world.world_time() + 10;
            world.advance_to(&registry, next).unwrap();
            let kit = if arranged {
                alters_kit(world.state())
            } else {
                kit(world.state())
            };
            tick(&mut world, &registry, &kit).unwrap();
        }
        let liked = world.events_of_kind(&["arrangement_liked"]);
        assert_eq!(liked.len(), usize::from(arranged));
        if let Some(liked) = liked.first() {
            assert_eq!(liked.actor, Some(ANN));
            assert!(!liked.caused_by.is_empty(), "it follows from the arranging");
            assert_eq!(
                told(liked).as_deref().map(|told| told.contains("bench")),
                Some(true)
            );
        }
    }
}
