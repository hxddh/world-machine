//! Every word the app says itself, in each language.

use harbour::cast::{RESIDENTS, SPOTS, THINGS};
use harbour::{scenes, Tongue, Words, DAYS};
use harbour_art::Season;

const fn w(zh: &'static str, en: &'static str, ja: &'static str) -> Words {
    Words { zh, en, ja }
}

pub const ALBUM: Words = w("画册", "Album", "アルバム");
pub const SETTINGS: Words = w("设置", "Settings", "設定");
pub const BACK: Words = w("回港口", "Back to the harbour", "港へもどる");
pub const TO_ALBUM: Words = w("回画册", "Back to the album", "アルバムへもどる");
pub const NEXT_DAY: Words = w("第二天", "Next day", "次の日へ");
pub const SKIP: Words = w("跳过", "Skip", "とばす");
pub const AGAIN: Words = w("再看一遍", "Watch again", "もう一度見る");
pub const SAVE_PICTURE: Words = w("存成图片", "Save picture", "画像を保存");
pub const NEXT_SEASON: Words = w("下一季", "Next season", "次の季節へ");
pub const UNSEEN: Words = w("还没见过", "Not seen yet", "まだ見ていない");
pub const PICKY: Words = w("挑地方", "in the right place", "場所しだい");
pub const EARLIER: Words = w("上一页", "Earlier", "前へ");
pub const LATER: Words = w("下一页", "Later", "次へ");
pub const SEA: Words = w("还给大海", "Back to the sea", "海へ返す");
pub const LANGUAGE: Words = w("语言", "Language", "言語");
pub const SOUND: Words = w("声音", "Sound", "音");
pub const MUSIC: Words = w("音乐", "Music", "音楽");
pub const ON: Words = w("开", "On", "オン");
pub const OFF: Words = w("关", "Off", "オフ");
pub const FULL_SCREEN: Words = w("全屏", "Full screen", "全画面");
pub const START_OVER: Words = w("从头开始", "Start over", "最初から");
pub const START_OVER_SURE: Words = w(
    "画册会清空。现在的港口会留在存档文件夹里。",
    "The album will be empty. This harbour stays in the save folder.",
    "アルバムは空になります。今の港は保存フォルダに残ります。",
);
pub const YES_START_OVER: Words = w("清空，从头来", "Yes, start over", "はい、最初から");
pub const CANCEL: Words = w("算了", "Cancel", "やめる");
pub const LICENCES: Words = w("开源许可", "Licences", "ライセンス");
pub const REPORT: Words = w("报告问题", "Report a problem", "問題を報告");
pub const SAVES: Words = w("存档文件夹", "Save folder", "保存フォルダ");
pub const CLOSE: Words = w("关上", "Close", "閉じる");
pub const QUIT: Words = w("退出", "Quit", "終了");
pub const FIRST_DAY: Words = w(
    "潮水送来了三样东西。挑一样，放到港口里。",
    "The tide has brought three things. Pick one and put it in the harbour.",
    "潮が三つのものを運んできた。ひとつ選んで、港に置こう。",
);
pub const WHERE: Words = w("放在哪儿？", "Where shall it go?", "どこに置く？");
pub const HARBOUR: Words = w(
    "港口。按 1 到 3 选东西，左右键选地方，回车放下。",
    "The harbour. Press 1 to 3 to pick a thing, left and right to pick a place, Enter to put it down.",
    "港。1から3でものを選び、左右で場所を選び、Enterで置く。",
);
pub const ALBUM_NOTE: Words = w(
    "没见过的，只看得出要用什么东西。有些还挑地方。",
    "Of what you haven't seen, only the things it takes are shown. Some need the right place.",
    "まだ見ていないものは、使うものの形だけ。場所を選ぶものもある。",
);

pub fn season(season: Season) -> Words {
    match season {
        Season::Spring => w("春", "Spring", "春"),
        Season::Summer => w("夏", "Summer", "夏"),
        Season::Autumn => w("秋", "Autumn", "秋"),
        Season::Winter => w("冬", "Winter", "冬"),
    }
}

/// The corner's two lines: which season, which day.
pub fn today(tongue: Tongue, season: i64, day: i64) -> (String, String) {
    let name = self::season(Season::of(season)).of(tongue);
    match tongue {
        Tongue::Chinese => (
            format!("第 {season} 季 · {name}"),
            format!("第 {day} 天，共 {DAYS} 天"),
        ),
        Tongue::English => (
            format!("{name}, season {season}"),
            format!("Day {day} of {DAYS}"),
        ),
        Tongue::Japanese => (
            format!("第{season}期・{name}"),
            format!("{day}日目／{DAYS}日"),
        ),
    }
}

pub fn count(tongue: Tongue, seen: usize) -> String {
    format!("{} {seen}/{}", ALBUM.of(tongue), scenes().len())
}

/// What an unseen page says of itself: what it takes.
pub fn takes(tongue: Tongue, scene: usize) -> String {
    let scene = &scenes()[scene];
    let names: Vec<_> = scene
        .things
        .iter()
        .map(|thing| THINGS[*thing].name.of(tongue))
        .collect();
    let (and, comma) = match tongue {
        Tongue::Chinese => ("加", "，"),
        Tongue::English => (" + ", ", "),
        Tongue::Japanese => ("と", "、"),
    };
    let mut line = names.join(and);
    if scene.spot.is_some() {
        line.push_str(comma);
        line.push_str(PICKY.of(tongue));
    }
    line
}

/// Someone wondering aloud about a scene still to be seen.
pub fn wondering(tongue: Tongue, scene: usize) -> String {
    let scene = &scenes()[scene];
    let who = RESIDENTS[scene.who[0]].name.of(tongue);
    let thing = |index: usize| THINGS[scene.things[index]].name.of(tongue);
    let first = thing(0);
    let spot = scene.spot.map(|spot| SPOTS[spot].name.of(tongue));
    match (scene.things.len(), spot, tongue) {
        (1, None, Tongue::Chinese) => format!("{who}一直惦记着{first}。"),
        (1, None, Tongue::English) => format!("{who} keeps thinking about the {first}."),
        (1, None, Tongue::Japanese) => format!("{who}は{first}のことが気になっている。"),
        (1, Some(spot), Tongue::Chinese) => format!("{who}在想：{first}要是放在{spot}……"),
        (1, Some(spot), Tongue::English) => {
            format!("{who} wonders about the {first} and {spot}.")
        }
        (1, Some(spot), Tongue::Japanese) => {
            format!("{who}は考えている。{first}を{spot}に置いたら……")
        }
        (_, _, Tongue::Chinese) => {
            format!("{who}在想：{first}旁边要是有{}……", thing(1))
        }
        (_, _, Tongue::English) => {
            format!(
                "{who} wonders about the {first} and the {} together.",
                thing(1)
            )
        }
        (_, _, Tongue::Japanese) => {
            format!(
                "{who}は考えている。{first}のとなりに{}があったら……",
                thing(1)
            )
        }
    }
}

/// When a page was made, and what it came of.
pub fn because(tongue: Tongue, season: i64, day: i64, causes: &[(usize, i64)]) -> String {
    let name = self::season(Season::of(season)).of(tongue);
    let each: Vec<_> = causes
        .iter()
        .map(|(thing, day)| {
            let thing = THINGS[*thing].name.of(tongue);
            match tongue {
                Tongue::Chinese => format!("第 {day} 天放下了{thing}"),
                Tongue::English => format!("the {thing} was put down on day {day}"),
                Tongue::Japanese => format!("{day}日目に{thing}を置いた"),
            }
        })
        .collect();
    match tongue {
        Tongue::Chinese => format!(
            "第 {season} 季（{name}）第 {day} 天。因为{}。",
            each.join("，")
        ),
        Tongue::English => format!(
            "{name}, season {season}, day {day}. Because {}.",
            each.join(" and ")
        ),
        Tongue::Japanese => format!("第{season}期（{name}）{day}日目。{}から。", each.join("、")),
    }
}

/// What the season's picture is called, and what it says under it.
pub fn ending(tongue: Tongue, season: i64, new: usize, seen: usize) -> (String, String) {
    let name = self::season(Season::of(season)).of(tongue);
    let all = scenes().len();
    match tongue {
        Tongue::Chinese => (
            format!("第 {season} 季，{name}"),
            if seen == all {
                format!("这一季看到 {new} 件新事。画册满了，{all} 页，一页不少。")
            } else {
                format!(
                    "这一季看到 {new} 件新事。画册里有 {seen} 页，还差 {} 页。",
                    all - seen
                )
            },
        ),
        Tongue::English => (
            format!("{name}, season {season}"),
            if seen == all {
                format!("{new} new this season. The album is full: all {all} pages.")
            } else {
                format!(
                    "{new} new this season. {seen} pages in the album, {} to go.",
                    all - seen
                )
            },
        ),
        Tongue::Japanese => (
            format!("第{season}期、{name}"),
            if seen == all {
                format!("この季節の新しいページは{new}。アルバムは全{all}ページ、ぜんぶそろった。")
            } else {
                format!(
                    "この季節の新しいページは{new}。アルバムは{seen}ページ、あと{}ページ。",
                    all - seen
                )
            },
        ),
    }
}

pub fn update(tongue: Tongue, version: &str) -> String {
    match tongue {
        Tongue::Chinese => format!("有新版 {version}"),
        Tongue::English => format!("Version {version} is out"),
        Tongue::Japanese => format!("新しい版 {version} があります"),
    }
}

/// The family of the app's own type that has a language's letters.
pub fn typeface(tongue: Tongue) -> &'static str {
    match tongue {
        Tongue::English => "World Text",
        Tongue::Chinese => "World Text SC",
        Tongue::Japanese => "World Text JA",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every scene can be wondered about and asked for, in each language,
    /// and no sentence is left with a hole in it.
    #[test]
    fn every_scene_can_be_wondered_about_in_every_language() {
        for tongue in Tongue::ALL {
            for (index, scene) in scenes().iter().enumerate() {
                assert!(scene.things.len() <= 2, "{} takes three things", scene.id);
                for line in [wondering(tongue, index), takes(tongue, index)] {
                    assert!(!line.contains("  ") && !line.is_empty(), "{line}");
                }
            }
        }
        assert_eq!(
            because(Tongue::English, 1, 5, &[(0, 3), (1, 5)]),
            "Summer, season 1, day 5. Because the bench was put down on day 3 \
             and the jam was put down on day 5."
        );
    }
}
