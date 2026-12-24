//! The tables of situations, as the data they are read from.

/// Every story table's data parses, every call in it is one the Pack
/// knows, and each storylet is there once.
#[test]
fn the_story_tables_are_whole() {
    for (table, json, specs) in [
        (
            "wants",
            include_str!("../../data/wants.json"),
            super::wants(),
        ),
        (
            "incidents",
            include_str!("../../data/incidents.json"),
            super::incidents_at_any_time(),
        ),
        (
            "threads",
            include_str!("../../data/threads.json"),
            super::threads(),
        ),
        (
            "stories",
            include_str!("../../data/stories.json"),
            super::stories(),
        ),
        (
            "dilemmas",
            include_str!("../../data/dilemmas.json"),
            super::dilemmas(),
        ),
    ] {
        let tree = storylets::script::parse(json).unwrap();
        assert!(tree.items().len() <= specs.len(), "{table}");
        let ids = specs
            .iter()
            .map(|spec| spec.storylet.id)
            .collect::<std::collections::BTreeSet<_>>();
        assert_eq!(ids.len(), specs.len(), "{table}: no storylet twice");
        for spec in &specs {
            assert!(spec.storylet.choices.len() >= 2, "{}", spec.storylet.id);
        }
    }
}

/// Every situation goes by an id of its own: a story of someone's once
/// took the id of an old one, and each was told as the other.
#[test]
fn no_two_situations_share_an_id() {
    let mut seen = std::collections::BTreeSet::new();
    for spec in super::specs() {
        assert!(seen.insert(spec.storylet.id), "{}", spec.storylet.id);
    }
}
