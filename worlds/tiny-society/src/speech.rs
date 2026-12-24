//! Talking to the harbour's people in the player's own words: what the
//! conversation System needs to know about the harbour, and the harbour's
//! own words for its places, its work and its needs.

use crate::model::OPERATING_STATUS;
use crate::{BAKERY, HARBOR, PUB, SCHOOL};
use conversation::faces::in_chinese;
use society_basic::JOB;
use world_core::{ActionRequest, EntityId, Value, World, WorldState};

fn text(world: &World, id: EntityId, key: &str) -> Option<String> {
    match world.state().entity(id)?.component(key)? {
        Value::Text(value) => Some(value.clone()),
        _ => None,
    }
}

/// What the harbour's people speak of that is not on the scene, as the
/// harbour's own lines name it in English and in Chinese: the mainland
/// over the water, the boats, everyone who lives or will live here, and
/// the people they remember.
pub(crate) const ELSEWHERE: &[&str] = &[
    "the mainland",
    "大陆",
    "Sea Finch",
    "海雀号",
    "Kittiwake",
    "三趾鸥号",
    "Brave Molly",
    "勇敢的莫莉号",
    "Jonas",
    "Mara",
    "Leo",
    "Emma",
    "Mia",
    "Noah",
    "Evan",
    "Sofia",
    "Ivo",
    "Ada",
    "Old Tam",
    "老Tam",
    "Clark",
    "Bess",
    "Pike",
    "Finn",
    "Pim",
    "Rolf",
    "Button",
    "the Wren",
    "鹪鹩号",
];

/// Every name the harbour's lines can say, in each language it speaks:
/// its people and everyone who may come to live here, the people they
/// remember, its places, boats and days, each in translation.
pub(crate) const NAMES: &str = include_str!("../lexicon/names.tsv");

/// What the harbour has that is the real world's own: its coins.
const ERA_HAS: &[&str] = &[
    "penny",
    "pennies",
    "pence",
    "shilling*",
    "便士",
    "先令",
    "ペニー",
    "シリング",
];

/// What the harbour lacks beyond what its time (before television) does:
/// its era lexicon, in English, Chinese and Japanese.
const ERA_LACKS: &[&str] = &[
    "fax",
    "faxed",
    "fax machine",
    "photocopier",
    "photocopy",
    "jet",
    "jets",
    "jet plane",
    "jumbo jet",
    "helicopter*",
    "motorway",
    "supermarket*",
    "washing machine*",
    "dishwasher*",
    "freezer*",
    "transistor*",
    "tape recorder*",
    "satellite*",
    "astronaut*",
    "nuclear",
    "plastic bag*",
    "传真",
    "复印机",
    "喷气式",
    "直升机",
    "高速公路",
    "超市",
    "洗衣机",
    "洗碗机",
    "冰柜",
    "晶体管",
    "录音机",
    "卫星",
    "宇航员",
    "核电",
    "塑料袋",
    "ファックス",
    "ファクス",
    "コピー機",
    "ジェット機",
    "ヘリコプター",
    "高速道路",
    "スーパーマーケット",
    "洗濯機",
    "食洗機",
    "冷凍庫",
    "トランジスタ",
    "テープレコーダー",
    "人工衛星",
    "宇宙飛行士",
    "原発",
    "レジ袋",
];

/// Every name the harbour knows, read once: [`NAMES`], every name the
/// harbour's people can have, and each by its other names.
fn lexicon() -> &'static [String] {
    static LEXICON: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    LEXICON.get_or_init(|| {
        let people = crate::people_names();
        conversation::lexicon_of(
            people
                .iter()
                .copied()
                .chain(ELSEWHERE.iter().copied())
                .chain(
                    crate::almanac::FESTIVALS
                        .iter()
                        .map(|festival| festival.name),
                ),
            aliases,
            NAMES,
        )
    })
}

pub(crate) fn kit(_: &WorldState) -> conversation::Kit {
    conversation::Kit {
        era: conversation::Era::Radio,
        elsewhere: ELSEWHERE,
        lexicon,
        era_has: ERA_HAS,
        era_lacks: ERA_LACKS,
        period: crate::persistence::WORLD_DAY_TICKS,
        unit: "day",
        settlement: "the harbour",
        people: crate::story::people_in,
        places: |state| {
            [HARBOR, BAKERY, PUB, SCHOOL]
                .into_iter()
                .filter(|place| state.entity(*place).is_some())
                .collect()
        },
        place_line,
        need_line,
        work_line,
        role_line,
        works: crate::story::goals,
        place_mood: crate::talk::harbour_mood,
        coming_up: |world| {
            let almanac = crate::almanac::almanac(world.state());
            calendar::coming_up(world.state(), &almanac, 7)
        },
        aliases,
        weather,
        occasions: |state| {
            crate::almanac::almanac(state)
                .festivals
                .iter()
                .map(|festival| festival.name.to_string())
                .collect()
        },
        recalled: |_, event, who| crate::story::recalled(event, who),
    }
}

/// The other names the harbour's people and places go by.
pub(crate) fn aliases(name: &str) -> Vec<String> {
    let names: &[&str] = match name {
        "Jonas" => &["乔纳斯", "ジョナス"],
        "Mara" => &["玛拉", "マーラ", "マラ"],
        "Leo" => &["利奥", "里奥", "レオ"],
        "Emma" => &["艾玛", "エマ"],
        "Mia" => &["米娅", "米亚", "ミア"],
        "Noah" => &["诺亚", "ノア"],
        "Evan" => &["埃文", "エヴァン", "エバン"],
        "Sofia" => &["索菲亚", "苏菲亚", "ソフィア"],
        "Ivo" => &["伊沃", "イーヴォ", "イボ"],
        "Ada" => &["艾达", "エイダ"],
        "the harbour" => &["harbour", "quay", "港口", "码头", "港", "波止場"],
        "Harbour Bakery" => &["bakery", "面包店", "パン屋"],
        "Island School" => &["学校"],
        "Anchor Pub" => &["酒馆", "酒吧", "酒場", "パブ"],
        _ => &[],
    };
    names
        .iter()
        .copied()
        .chain(in_chinese(crate::ZH_HANS, name))
        .chain(in_chinese(crate::JA, name))
        .map(str::to_string)
        .chain(conversation::forms_in(NAMES, name))
        .collect()
}

/// What the harbour's sky is doing, in anybody's words.
fn weather(world: &World) -> String {
    use world_projection::Weather;
    match crate::story::weather(world) {
        Weather::Clear => "Clear skies. Lovely out on the water.",
        Weather::Cloudy => "Grey, but dry. It'll hold, I think.",
        Weather::Rain => "Wet. It's been coming down all day.",
        Weather::Storm => "A proper storm. The boats are staying in.",
        Weather::Snow => "Snow on the quay! Everything's gone quiet.",
        Weather::Fog => "Thick fog. You can't see the end of the quay.",
        Weather::Dust => "Dusty and dry.",
    }
    .into()
}

/// Who is at a place now, by name.
fn there_now(world: &World, place: EntityId, who: EntityId) -> Vec<String> {
    crate::story::people(world)
        .into_iter()
        .filter(|person| *person != who && lives::at(world.state(), *person) == Some(place))
        .map(|person| lives::name(world.state(), person))
        .collect()
}

fn place_line(world: &World, who: EntityId, place: EntityId) -> String {
    let bakery_open = text(world, BAKERY, OPERATING_STATUS).as_deref() != Some("closed");
    let mut line = match place {
        BAKERY if !bakery_open => "The bakery's shut. Everyone feels it.".to_string(),
        BAKERY if who == crate::MARA => "My bakery? Busy, warm, never enough hours.".into(),
        BAKERY => "Mara's bread is the best thing about this place.".into(),
        PUB if who == crate::LEO => {
            "The pub keeps me on my feet. And in everyone's secrets.".into()
        }
        PUB => "The pub's where everyone ends up of an evening.".into(),
        SCHOOL if who == crate::EMMA => "The children keep me young. And tired.".into(),
        SCHOOL => "Emma works wonders with those children.".into(),
        HARBOR => "The harbour's the heart of it all. Boats in, boats out.".into(),
        _ => format!("{}? It's alright.", lives::name(world.state(), place)),
    };
    let there = there_now(world, place, who);
    match there.as_slice() {
        [] => {}
        [one] => line.push_str(&format!(" {one}'s there now.")),
        [first, .., last] => line.push_str(&format!(" {first} and {last} are there now.")),
    }
    line
}

fn need_line(world: &World, who: EntityId) -> (String, Option<String>) {
    // Worked out once for where the World stands, not once for everyone
    // asked: the openers ask it of every resident in every snapshot, which
    // made a three-year turn a quarter slower (H2, v0.28).
    struct Available(Vec<world_projection::ProjectionCommand>);
    let commands = world.as_it_stands(|| Available(crate::projection::available_commands(world)));
    crate::talk::request(world, who, &commands.0)
        .unwrap_or_else(|| ("Nothing, really. Thanks for asking.".into(), None))
}

fn work_line(world: &World, who: EntityId) -> Option<String> {
    Some(
        match text(world, who, JOB)?.as_str() {
            "baker" => "Up before dawn for the bread, every day.",
            "apprentice_baker" => "Learning the bread. My loaves are getting there.",
            "pub_owner" => "Pulling pints and hearing everyone's troubles.",
            "teacher" => "Lessons, marking, more lessons.",
            "fisher" => "Out on the water whenever the weather lets me.",
            "carpenter" => "Timber and nails. There's always something wants mending.",
            "student" => "Lessons all day. Some of them are even good.",
            "mayor" => "Meetings, letters, and keeping everyone talking.",
            "shop_assistant" => "Minding the shop. You hear everything over a counter.",
            "unemployed" => "I haven't any. It's eating at me.",
            _ => return None,
        }
        .into(),
    )
}

/// Who someone is, as anybody in the harbour would put it: by their
/// trade, or where they work.
fn role_line(world: &World, who: EntityId) -> Option<String> {
    let state = world.state();
    let x = lives::first_name(state, who);
    let line = match text(world, who, JOB)?.as_str() {
        "baker" => "{x}'s the baker.",
        "apprentice_baker" => "{x}'s learning the baking.",
        "pub_owner" => "{x} runs the pub.",
        "teacher" => "{x} teaches the children.",
        "fisher" => "{x} fishes for a living.",
        "carpenter" => "{x}'s the carpenter.",
        "student" => "{x}'s still at school.",
        "mayor" => "{x}'s the mayor.",
        "shop_assistant" => "{x} works in the shop.",
        "child" => "{x}'s only little.",
        "unemployed" => "{x}'s looking for work.",
        _ => {
            let place = crate::life::work(state, who).filter(|at| state.entity(*at).is_some())?;
            return Some(format!("{x} works at {}.", lives::name(state, place)));
        }
    };
    Some(line.replace("{x}", &x))
}

/// What a language model should be asked to hear the player's words to
/// someone with.
pub(crate) fn prompt(world: &World, who: EntityId, words: &str) -> Option<String> {
    conversation::prompt_for(world, &kit(world.state()), who, words)
}

/// The same, as data, for an app that builds the prompt itself.
pub(crate) fn voice_hearing(
    world: &World,
    who: EntityId,
    words: &str,
) -> Option<world_projection::VoiceHearing> {
    conversation::hearing_for(world, &kit(world.state()), who, words)
        .map(|hearing| conversation::to_voice(&hearing))
}

/// How someone the player can talk to stands with them.
pub(crate) fn standing_of(world: &World, who: EntityId) -> Option<world_projection::Standing> {
    conversation::faces::standing_of(world, &kit(world.state()), who)
}

/// Hears what the player says to someone and answers, ready to record: with
/// the listener's ears if it has something usable to say, the System's own
/// otherwise.
pub(crate) fn say(
    world: &World,
    who: EntityId,
    words: &str,
    listener: &mut dyn conversation::Listener,
) -> Result<ActionRequest, String> {
    conversation::say_with(world, &kit(world.state()), who, words, listener)
}

/// The open favour's quick reply, chosen with a click: done as offered,
/// never heard (`conversation::say_offered`).
pub(crate) fn say_offered(
    world: &World,
    who: EntityId,
    words: &str,
) -> Result<ActionRequest, String> {
    conversation::say_offered(world, &kit(world.state()), who, words)
}

/// Records a favour done, if what the player just said (`spoken`) did it.
pub(crate) fn favour_done(
    world: &mut World,
    actions: &world_core::ActionRegistry,
    spoken: world_core::EventId,
) -> Result<Option<world_core::EventId>, world_core::WorldError> {
    let kit = kit(world.state());
    conversation::favour::follow_up(world, actions, &kit, spoken)
}

/// At the end of a day the player was there for, someone may ask a favour.
pub(crate) fn favour_asked(
    world: &mut World,
    actions: &world_core::ActionRegistry,
    away: bool,
) -> Result<Vec<world_core::EventId>, world_core::WorldError> {
    let kit = kit(world.state());
    conversation::favour::tick(world, actions, &kit, away)
}

/// Everyone asking the player something now.
pub(crate) fn askers(world: &World) -> std::collections::BTreeSet<EntityId> {
    conversation::faces::askers(&crate::story::commands(world))
}

/// How someone feels, for their face.
pub(crate) fn mood_of(
    world: &World,
    who: EntityId,
    askers: &std::collections::BTreeSet<EntityId>,
) -> Option<world_projection::Mood> {
    conversation::faces::mood_of(world, &kit(world.state()), who, askers, || {
        // A child of the harbour, too young for its everyday life, is happy.
        (!lives::parents(world.state(), who).is_empty()).then_some(world_projection::Mood::Happy)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use conversation::corpus;

    /// Everyday things a player types are heard as what they mean, spoken
    /// to anyone in the harbour about anyone else, in English, Chinese and
    /// Japanese.
    #[test]
    fn people_understand_everyday_phrases() {
        let society = crate::TinySociety::new().unwrap();
        let world = society.world();
        let kit = kit(world.state());
        for (who, other, other_zh, other_ja) in [
            (crate::MARA, "Leo", "利奥", "レオ"),
            (crate::LEO, "Noah", "诺亚", "ノア"),
            (crate::EMMA, "Sofia", "索菲亚", "ソフィア"),
        ] {
            let phrases = corpus::filled(&corpus::Blanks {
                person: other.into(),
                person_zh: Some(other_zh.into()),
                place: "bakery".into(),
                place_zh: Some("面包店".into()),
                person_ja: Some(other_ja.into()),
                place_ja: Some("パン屋".into()),
                occasion: Some("Lantern Night".into()),
            });
            let score = corpus::score(&phrases, |words| {
                conversation::hear(world.state(), &kit, who, words).intent
            });
            assert!(score.misheard.is_empty(), "{:#?}", score.misheard);
            assert!(
                score.unclear_percent() <= 10.0,
                "{:.1}%: {:#?}",
                score.unclear_percent(),
                score.unclear
            );
        }
    }
}
