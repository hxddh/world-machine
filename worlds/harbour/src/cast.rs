//! Who lives in the harbour, what the tide can bring, and where it goes.

use crate::Words;

const fn w(zh: &'static str, en: &'static str, ja: &'static str) -> Words {
    Words::new(zh, en, ja)
}

/// The harbour is drawn in a frame this wide and high; a wider window
/// shows more shore on either side.
pub const WIDE: f32 = 1500.0;
pub const HIGH: f32 = 940.0;

/// A place a thing can be put. Three things fit, and two on the roof.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub id: &'static str,
    pub name: Words,
    pub x: f32,
    pub y: f32,
}

pub const SPOTS: [Spot; 7] = [
    Spot {
        id: "roof",
        name: w("屋顶", "the roof", "屋根の上"),
        x: 615.0,
        y: 262.0,
    },
    Spot {
        id: "pub",
        name: w("酒馆门口", "the pub door", "酒場の前"),
        x: 250.0,
        y: 522.0,
    },
    Spot {
        id: "bakery",
        name: w("面包房门口", "the bakery door", "パン屋の前"),
        x: 962.0,
        y: 522.0,
    },
    Spot {
        id: "tree",
        name: w("大树下", "the big tree", "大きな木の下"),
        x: 560.0,
        y: 712.0,
    },
    Spot {
        id: "beach",
        name: w("沙滩", "the beach", "砂浜"),
        x: 900.0,
        y: 776.0,
    },
    Spot {
        id: "light",
        name: w("灯塔下", "the lighthouse", "灯台の下"),
        x: 1180.0,
        y: 716.0,
    },
    Spot {
        id: "pier",
        name: w("码头尽头", "the end of the pier", "桟橋の先"),
        x: 210.0,
        y: 800.0,
    },
];

pub fn spot(id: &str) -> Option<usize> {
    SPOTS.iter().position(|spot| spot.id == id)
}

/// A thing the tide brings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub id: &'static str,
    pub name: Words,
}

const fn thing(id: &'static str, name: Words) -> Thing {
    Thing { id, name }
}

pub const THINGS: [Thing; 36] = [
    thing("bench", w("长椅", "bench", "ベンチ")),
    thing("jam", w("果酱", "jam", "ジャム")),
    thing("scarecrow", w("稻草人", "scarecrow", "かかし")),
    thing("gramophone", w("留声机", "gramophone", "蓄音機")),
    thing("tub", w("浴缸", "bathtub", "バスタブ")),
    thing("kite", w("风筝", "kite", "凧")),
    thing("mirror", w("镜子", "mirror", "鏡")),
    thing("lantern", w("灯笼", "lantern", "ちょうちん")),
    thing("umbrella", w("大阳伞", "parasol", "パラソル")),
    thing("ladder", w("梯子", "ladder", "はしご")),
    thing("snowman", w("雪人", "snowman", "雪だるま")),
    thing("fishbowl", w("金鱼缸", "fishbowl", "金魚鉢")),
    thing("telescope", w("望远镜", "telescope", "望遠鏡")),
    thing("bell", w("铜钟", "brass bell", "鐘")),
    thing("chess", w("棋盘", "chessboard", "チェス盤")),
    thing("bed", w("床", "bed", "ベッド")),
    thing("door", w("门", "door", "ドア")),
    thing("mailbox", w("邮筒", "postbox", "ポスト")),
    thing("piano", w("钢琴", "piano", "ピアノ")),
    thing("statue", w("石像", "statue", "石像")),
    thing("cake", w("蛋糕", "cake", "ケーキ")),
    thing("balloons", w("气球", "balloons", "風船")),
    thing("seesaw", w("跷跷板", "seesaw", "シーソー")),
    thing("drum", w("大鼓", "big drum", "太鼓")),
    thing("egg", w("大蛋", "giant egg", "大きな卵")),
    thing("goat", w("山羊", "goat", "ヤギ")),
    thing("cannon", w("大炮", "cannon", "大砲")),
    thing("trunk", w("戏服箱", "costume trunk", "衣装箱")),
    thing("easel", w("画架", "easel", "イーゼル")),
    thing("tent", w("帐篷", "tent", "テント")),
    thing("signpost", w("路牌", "signpost", "道しるべ")),
    thing("beehive", w("蜂箱", "beehive", "ミツバチの箱")),
    thing("rug", w("地毯", "rug", "じゅうたん")),
    thing("clock", w("落地钟", "tall clock", "のっぽの時計")),
    thing("pot", w("汤锅", "soup pot", "大鍋")),
    thing("bottle", w("漂流瓶", "message in a bottle", "瓶の手紙")),
];

pub fn thing_named(id: &str) -> Option<usize> {
    THINGS.iter().position(|thing| thing.id == id)
}

/// Someone who lives here, and where they stand when nothing is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resident {
    pub id: &'static str,
    pub name: Words,
    pub home: (f32, f32),
}

const fn resident(id: &'static str, name: Words, home: (f32, f32)) -> Resident {
    Resident { id, name, home }
}

pub const RESIDENTS: [Resident; 8] = [
    resident("evan", w("埃文", "Evan", "エヴァン"), (415.0, 752.0)),
    resident("emma", w("艾玛", "Emma", "エマ"), (806.0, 540.0)),
    resident("leo", w("利奥", "Leo", "レオ"), (346.0, 536.0)),
    resident("noah", w("诺亚", "Noah", "ノア"), (742.0, 700.0)),
    resident("mara", w("玛拉", "Mara", "マーラ"), (1090.0, 536.0)),
    resident("sofia", w("索菲亚", "Sofia", "ソフィア"), (1046.0, 706.0)),
    resident("mia", w("米娅", "Mia", "ミア"), (652.0, 764.0)),
    resident("jonas", w("乔纳斯", "Jonas", "ヨナス"), (92.0, 752.0)),
];

/// Small things a scene brings with it and takes away again.
pub const PROPS: [&str; 42] = [
    "boat",
    "ship",
    "bread",
    "mugs",
    "steps",
    "brolly",
    "blanket",
    "moon",
    "fireflies",
    "sock",
    "apple",
    "beam",
    "fish",
    "letter",
    "ball",
    "picture",
    "bees",
    "crab",
    "chick",
    "star",
    "spoon",
    "seat",
    "pie",
    "far",
    "table",
    "trophy",
    "straw",
    "redkite",
    "mini",
    "shop",
    "mate",
    "calf",
    "dial",
    "chalk",
    "stall",
    "score",
    "palm",
    "cloud",
    "glass",
    "cuckoo",
    "castle",
    "globe",
];

/// Anyone or anything a scene can move, by number: residents, the gull and
/// the whale, the things, then the props.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Actor(pub u8);

impl Actor {
    pub const GULL: Self = Self(8);
    pub const WHALE: Self = Self(9);
    const THING: u8 = 10;
    const PROP: u8 = Self::THING + THINGS.len() as u8;
    pub const COUNT: usize = Self::PROP as usize + PROPS.len();

    pub fn all() -> impl Iterator<Item = Self> {
        (0..Self::COUNT as u8).map(Self)
    }

    pub const fn resident(index: usize) -> Self {
        Self(index as u8)
    }

    pub const fn thing(index: usize) -> Self {
        Self(Self::THING + index as u8)
    }

    pub fn named(id: &str) -> Option<Self> {
        match id {
            "gull" => return Some(Self::GULL),
            "whale" => return Some(Self::WHALE),
            _ => {}
        }
        RESIDENTS
            .iter()
            .position(|who| who.id == id)
            .map(Self::resident)
            .or_else(|| thing_named(id).map(Self::thing))
            .or_else(|| {
                PROPS
                    .iter()
                    .position(|prop| *prop == id)
                    .map(|index| Self(Self::PROP + index as u8))
            })
    }

    pub fn as_resident(self) -> Option<usize> {
        (self.0 < 8).then_some(self.0 as usize)
    }

    pub fn as_thing(self) -> Option<usize> {
        (Self::THING..Self::PROP)
            .contains(&self.0)
            .then(|| (self.0 - Self::THING) as usize)
    }

    pub fn as_prop(self) -> Option<&'static str> {
        PROPS
            .get((self.0.checked_sub(Self::PROP)?) as usize)
            .copied()
    }

    pub fn index(self) -> usize {
        self.0 as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_has_one_name_and_answers_to_it() {
        let ids: Vec<_> = RESIDENTS
            .iter()
            .map(|who| who.id)
            .chain(["gull", "whale"])
            .chain(THINGS.iter().map(|thing| thing.id))
            .chain(PROPS)
            .collect();
        assert_eq!(ids.len(), Actor::COUNT);
        for (index, id) in ids.iter().enumerate() {
            assert_eq!(Actor::named(id), Some(Actor(index as u8)), "{id}");
        }
    }
}
