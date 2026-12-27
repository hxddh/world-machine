//! Every word the app says itself, in each language.

use harbour::cast::{RESIDENTS, SPOTS, THINGS};
use harbour::{leaves, scenes, Tongue, Words, DAYS};
use harbour_art::Season;

const fn w(zh: &'static str, en: &'static str, ja: &'static str) -> Words {
    Words { zh, en, ja }
}

/// Where anyone can open the game in a browser.
pub const PAGE: &str = "hxddh.github.io/world-machine/";

/// What the web page is called.
pub const TITLE: Words = w(
    "潮水送来三样东西",
    "The tide brings three things",
    "潮が運ぶ三つのもの",
);
pub const ALBUM: Words = w("画册", "Album", "アルバム");
pub const SETTINGS: Words = w("设置", "Settings", "設定");
pub const BACK: Words = w("回港口", "Back to the harbour", "港へもどる");
pub const TO_ALBUM: Words = w("回画册", "Back to the album", "アルバムへもどる");
pub const NEXT_DAY: Words = w("第二天", "Next day", "次の日へ");
pub const SKIP: Words = w("跳过", "Skip", "とばす");
pub const AGAIN: Words = w("再看一遍", "Watch again", "もう一度見る");
pub const SAVE_PICTURE: Words = w("存成图片", "Save picture", "画像を保存");
pub const SAVE_MOVING: Words = w("存成动图", "Save moving picture", "動く画像を保存");
pub const SEND: Words = w("发给朋友", "Send to a friend", "友だちに送る");
/// A friend's tide brings what the page is about.
pub const BOTTLE: Words = w("装进漂流瓶", "Put it in the sea", "海に流す");
pub const BOTTLED: Words = w(
    "链接已复制，发给朋友吧",
    "Link copied: send it to a friend",
    "リンクをコピーしました",
);
/// Over a scene from a friend's harbour, and under it.
pub const FROM_A_FRIEND: Words = w(
    "这是朋友港口里的一幕。",
    "This is from a friend's harbour.",
    "これは友だちの港のひとこま。",
);
pub const YOUR_HARBOUR: Words = w("去我的港口", "To my harbour", "自分の港へ");
pub const HOME_SCREEN: Words = w("主屏幕", "Home screen", "ホーム画面");
pub const ADD: Words = w("添加", "Add", "追加");
/// Where the browser has no button of its own for it.
pub const HOME_SCREEN_HOW: Words = w(
    "在浏览器的分享菜单里选“添加到主屏幕”，没网也能玩。在 iPhone 上，那里会是一个新的港口。",
    "Choose Add to Home Screen in the browser's share menu to play without a connection. \
     On an iPhone, the harbour there is a new one.",
    "ブラウザの共有メニューから「ホーム画面に追加」を選ぶと、通信なしでも遊べます。iPhoneでは、新しい港から始まります。",
);
pub const WASHED_UP: Words = w(
    "带瓶子的那样，是朋友放进海里的。",
    "The one with the bottle was put in the sea by a friend.",
    "瓶がついているのは、友だちが海に流したもの。",
);
pub const NEXT_SEASON: Words = w("下一季", "Next season", "次の季節へ");
pub const UNSEEN: Words = w("还没见过", "Not seen yet", "まだ見ていない");
pub const LATER_ON: Words = w("后来的事", "Later on", "それからのこと");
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
/// The same for someone a friend has brought here.
pub const FIRST_BOTTLE: Words = w(
    "潮水送来了三样东西，带瓶子的是朋友送的。挑一样，放到港口里。",
    "The tide has brought three things, and the one with the bottle is from a friend. \
     Pick one and put it in the harbour.",
    "潮が三つのものを運んできた。瓶がついているのは友だちから。ひとつ選んで、港に置こう。",
);
pub const WHERE: Words = w("放在哪儿？", "Where shall it go?", "どこに置く？");
pub const HARBOUR: Words = w(
    "港口。按 1 到 3 选东西，左右键选地方，回车放下。",
    "The harbour. Press 1 to 3 to pick a thing, left and right to pick a place, Enter to put it down.",
    "港。1から3でものを選び、左右で場所を選び、Enterで置く。",
);
pub const ALBUM_NOTE: Words = w(
    "没见过的，看得出要用什么东西，还有一点风声。",
    "Of what you haven't seen: the things it takes, and what people are saying.",
    "まだ見ていないものは、使うものの形と、うわさ話だけ。",
);
pub const ANOTHER_YEAR: Words = w("再过一年", "Another year", "もう一年");
pub const STAY: Words = w("再住些日子", "Stay a while", "もうしばらくいる");
pub const LAST_NIGHT: Words = w(
    "画册满了。今晚谁也不回家。",
    "The album is full. Nobody is going home tonight.",
    "アルバムがいっぱいになった。今夜はだれも帰らない。",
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
    format!("{} {seen}/{}", ALBUM.of(tongue), leaves())
}

/// What there is to go on about a scene not seen yet.
pub fn clue(tongue: Tongue, scene: usize) -> &'static str {
    scenes()[scene].clue.map_or("", |clue| clue.of(tongue))
}

/// What is on someone's mind, for whoever cannot see it over their head.
pub fn mind(tongue: Tongue, who: usize, things: &[usize]) -> String {
    let who = RESIDENTS[who].name.of(tongue);
    let things: Vec<_> = things
        .iter()
        .map(|thing| THINGS[*thing].name.of(tongue))
        .collect();
    match tongue {
        Tongue::Chinese => format!("{who}惦记着{}。", things.join("和")),
        Tongue::English => format!("{who} is thinking of the {}.", things.join(" and the ")),
        Tongue::Japanese => format!("{who}は{}のことを考えている。", things.join("と")),
    }
}

/// Under a page whose story could have ended another way: where.
pub fn elsewhere(tongue: Tongue, scene: usize) -> Option<String> {
    let other = &scenes()[scenes()[scene].other?];
    let place = other.spot.map(|spot| SPOTS[spot].name.of(tongue));
    Some(match (tongue, place) {
        (Tongue::Chinese, Some(place)) => format!("要是放在{place}，就是另一个结局了。"),
        (Tongue::Chinese, None) => "要是放在别处，就是另一个结局了。".into(),
        (Tongue::English, Some(place)) => format!("At {place}, it would have ended another way."),
        (Tongue::English, None) => "Anywhere else, it would have ended another way.".into(),
        (Tongue::Japanese, Some(place)) => format!("{place}に置いていたら、別の結末だった。"),
        (Tongue::Japanese, None) => "ほかの場所に置いていたら、別の結末だった。".into(),
    })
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
    let all = leaves();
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

/// The same for the picture of everyone, when a year has gone by.
pub fn year(tongue: Tongue, year: i64, new: usize, seen: usize) -> (String, String) {
    let all = leaves();
    match tongue {
        Tongue::Chinese => (
            format!("第 {year} 年，全体合影"),
            format!("这一年出了 {new} 件事，画册里有 {seen}/{all} 页。港口成了这个样子，都是你放的。"),
        ),
        Tongue::English => (
            format!("Everyone, year {year}"),
            format!(
                "{new} things happened this year, and the album has {seen} of {all} pages. \
                 The harbour is as you put it."
            ),
        ),
        Tongue::Japanese => (
            format!("{year}年目、みんなで"),
            format!("この一年の出来事は{new}。アルバムは{seen}/{all}ページ。港がこうなったのは、あなたが置いたから。"),
        ),
    }
}

/// And for the last picture there is, `days` after the first tide.
pub fn last(tongue: Tongue, days: i64) -> (String, String) {
    let all = leaves();
    let forks = scenes().len() - all;
    match tongue {
        Tongue::Chinese => (
            "最后一张".into(),
            format!("{all} 页，一页不少，用了 {days} 天。照片里少了一个人：按快门的是你。有 {forks} 个故事，换个地方放就是另一个结局。"),
        ),
        Tongue::English => (
            "The last picture".into(),
            format!(
                "All {all} pages, in {days} days. Someone is missing from this one: \
                 you were holding the camera. {forks} of the stories would have \
                 ended another way somewhere else."
            ),
        ),
        Tongue::Japanese => (
            "最後の一枚".into(),
            format!("{days}日で、全{all}ページ。この写真には一人足りない。シャッターを押した、あなただ。{forks}つの話は、置く場所がちがえば別の結末だった。"),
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

    /// Every scene has a clue of its own, in each language.
    #[test]
    fn every_scene_has_something_to_go_on_in_every_language() {
        for tongue in Tongue::ALL {
            for (index, scene) in scenes().iter().enumerate() {
                assert!(scene.things.len() <= 2, "{} takes three things", scene.id);
                assert!(!clue(tongue, index).is_empty(), "{}", scene.id);
            }
        }
        assert_eq!(
            because(Tongue::English, 1, 5, &[(0, 3), (1, 5)]),
            "Summer, season 1, day 5. Because the bench was put down on day 3 \
             and the jam was put down on day 5."
        );
    }
}
