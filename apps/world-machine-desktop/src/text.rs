//! Every word the app says itself, in each language.

use crate::game::{Game, Outcome};
use harbour::cast::{Actor, RESIDENTS, THINGS};
use harbour::{scenes, Tongue, Words};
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
pub const TOMORROW: Words = w("明天", "Tomorrow", "明日へ");
pub const ONCE_MORE: Words = w("今天重来", "Same day again", "今日をもう一度");
pub const SKIP: Words = w("跳过", "Skip", "とばす");
pub const AGAIN: Words = w("再看一遍", "Watch again", "もう一度見る");
pub const SAVE_PICTURE: Words = w("存成图片", "Save as picture", "画像を保存");
pub const SAVE_MOVING: Words = w("存成动图", "Save as moving picture", "動く画像を保存");
pub const SEND: Words = w("发给朋友", "Send to a friend", "友だちに送る");
/// A friend sees what happened, and may try the same morning.
pub const INVITE: Words = w("让朋友试试", "Let a friend try", "友だちにもすすめる");
pub const INVITED: Words = w("链接已复制", "Link copied", "リンクをコピーしました");
/// On what a friend sends back.
pub const REPLY: Words = w("发回去", "Send it back", "送り返す");
/// Where the app takes the link a friend sent.
pub const PASTE: Words = w(
    "粘贴朋友的链接",
    "Paste a friend’s link",
    "友だちのリンクを貼る",
);
pub const NO_LINK: Words = w(
    "还没复制链接",
    "No link copied yet",
    "まだコピーしていません",
);
/// When the link a friend sent leads nowhere.
pub const BAD_LINK: Words = w(
    "这个链接到不了朋友的港口，也许少了一截。",
    "This link doesn’t reach a friend’s harbour. Perhaps the end is missing.",
    "このリンクでは友だちの港に行けません。途中で切れているのかも。",
);
/// Over a friend's harbour, and after what they put down in it.
pub const FROM_A_FRIEND: Words = w(
    "这是朋友的港口，看朋友放下了什么。",
    "A friend’s harbour, and what they put in it.",
    "友だちの港。何を置いたのかな。",
);
pub const YOUR_TURN: Words = w(
    "同一天，同样三样东西。换你放一样。",
    "The same day, the same three things. Your turn to pick one.",
    "同じ日の、同じ三つのもの。こんどはあなたが置く番。",
);
pub const MY_TURN: Words = w("换我来", "My turn", "わたしの番");
pub const FRIENDS_HARBOUR: Words = w("朋友的港口", "A friend’s harbour", "友だちの港");
pub const YOUR_HARBOUR: Words = w("去我的港口", "To my harbour", "自分の港へ");
pub const HOME_SCREEN: Words = w("主屏幕", "Home screen", "ホーム画面");
pub const ADD: Words = w("添加", "Add", "追加");
/// Where the browser has no button of its own for it.
pub const HOME_SCREEN_HOW: Words = w(
    "在浏览器的分享菜单里选“添加到主屏幕”，没网也能玩。在 iPhone 上，那里会是一个新的港口。",
    "In the browser’s share menu, choose “Add to Home Screen” to play offline. \
     On an iPhone, a new harbour begins there.",
    "ブラウザの共有メニューから「ホーム画面に追加」を選ぶと、通信なしでも遊べます。iPhoneでは、新しい港から始まります。",
);
/// Where nothing can be saved: a private window, or no room left.
pub const NOT_KEPT: Words = w(
    "这儿留不住港口。关上以后，今天就不见了。",
    "The harbour can’t be kept here. Close it, and today is gone.",
    "ここには港を残しておけません。閉じると、今日のことは消えます。",
);
pub const EARLIER: Words = w("上一页", "Previous", "前へ");
pub const LATER: Words = w("下一页", "Next", "次へ");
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
/// Before starting over, where nothing of the old harbour is kept.
pub const OVER_SURE: Words = w(
    "港口和画册都从头开始，现在的就没有了。",
    "The harbour and the album begin again, and the ones you have now are gone.",
    "港もアルバムも最初から始まります。今のものは、なくなります。",
);
pub const YES_START_OVER: Words = w("清空，从头来", "Yes, start over", "はい、最初から");
pub const CANCEL: Words = w("算了", "Cancel", "やめる");
pub const LICENCES: Words = w("开源许可", "Licences", "ライセンス");
pub const REPORT: Words = w("报告问题", "Report a problem", "問題を報告");
pub const SAVES: Words = w("存档文件夹", "Save folder", "保存フォルダ");
pub const EXPORT_HARBOUR: Words = w("导出港口", "Export harbour", "港を書き出す");
pub const IMPORT_HARBOUR: Words = w("读入港口", "Import harbour", "港を読み込む");
pub const IMPORT_BAD: Words = w(
    "这个文件不是有效的港口存档。",
    "That file is not a valid harbour save.",
    "このファイルは有効な港のデータではありません。",
);
pub const POSTCARD: Words = w("拍下此刻的港口", "Harbour postcard", "いまの港を撮る");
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
    "没见过的，只有个影子，和一点风声。",
    "Of what you haven’t seen, there are only shapes and rumours.",
    "まだ見ていないものは、使うものの形と、うわさ話だけ。",
);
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

/// The corner's line: which day, and in which season.
pub fn today(tongue: Tongue, day: i64) -> String {
    let name = season(Season::of(harbour::season(day))).of(tongue);
    match tongue {
        Tongue::Chinese => format!("第 {day} 天 · {name}"),
        Tongue::English => format!("Day {day} · {name}"),
        Tongue::Japanese => format!("{day}日目・{name}"),
    }
}

pub fn count(tongue: Tongue, seen: usize) -> String {
    format!("{} {seen}/{}", ALBUM.of(tongue), scenes().len())
}

/// While one thing sets off another.
pub fn going(tongue: Tongue, links: usize) -> String {
    match tongue {
        Tongue::Chinese => format!("一连 {links} 下"),
        Tongue::English => format!("{links} in a row"),
        Tongue::Japanese => format!("{links}回続いた"),
    }
}

/// After it: how far it went.
pub fn went(tongue: Tongue, outcome: &Outcome) -> String {
    if outcome.links == 0 {
        return NOTHING.of(tongue).into();
    }
    if outcome.links == 1 {
        return ONE.of(tongue).into();
    }
    going(tongue, outcome.links)
}

const ONE: Words = w("只动了一下", "Just the one", "ひとつだけ動いた");
const NOTHING: Words = w("什么也没动", "Nothing stirred", "なにも動かなかった");

/// In a friend's harbour: how far the friend's thing went, and one's own.
pub fn versus(tongue: Tongue, theirs: usize, ours: usize) -> String {
    match tongue {
        Tongue::Chinese => format!("你 {ours} 下，朋友 {theirs} 下"),
        Tongue::English => format!("You {ours}, your friend {theirs}"),
        Tongue::Japanese => format!("あなたは{ours}回、友だちは{theirs}回"),
    }
}

/// What is said after everything has happened.
pub struct Said {
    pub title: String,
    /// What the new page says, if there is one.
    pub page: &'static str,
    pub trail: Vec<&'static str>,
    pub scene: Option<usize>,
}

pub fn said(tongue: Tongue, game: &Game) -> Said {
    let visiting = game.visiting();
    let Some(outcome) = game.outcome() else {
        return Said {
            title: String::new(),
            page: "",
            trail: Vec::new(),
            scene: None,
        };
    };
    let went = went(tongue, outcome);
    // A page of a friend's is no page of one's own.
    let scene = outcome.scene.filter(|_| visiting.is_none());
    let (title, page) = match (visiting, outcome.scene) {
        (Some((theirs, Some(ours))), _) => (versus(tongue, theirs, ours), ""),
        (_, Some(scene)) => {
            // A scene speaks for itself.
            let scene = &scenes()[scene];
            let title = scene.title.of(tongue).into();
            (title, scene.caption.of(tongue))
        }
        (_, None) => (went, ""),
    };
    Said {
        title,
        page,
        trail: if outcome.links < 2 || !page.is_empty() {
            Vec::new()
        } else {
            trail(tongue, &outcome.trail)
        },
        scene,
    }
}

/// How many pages come after others not seen yet: nobody tells of those.
pub fn later(tongue: Tongue, pages: usize) -> String {
    match tongue {
        Tongue::Chinese => format!("还有 {pages} 张，是后来的事。"),
        Tongue::English => format!("And {pages} more, for later on."),
        Tongue::Japanese => format!("あと{pages}枚は、それからのこと。"),
    }
}

/// Who and what set each other off, in turn.
pub fn trail(tongue: Tongue, trail: &[Actor]) -> Vec<&'static str> {
    let name = |who: &Actor| {
        if let Some(who) = who.as_resident() {
            return RESIDENTS[who].name.of(tongue);
        }
        let thing = who.as_thing().map(|thing| THINGS[thing].name.of(tongue));
        thing.unwrap_or(GULL.of(tongue))
    };
    trail.iter().map(name).collect()
}

const GULL: Words = w("海鸥", "Gull", "カモメ");

/// What there is to go on about a scene not seen yet.
pub fn clue(tongue: Tongue, scene: usize) -> &'static str {
    scenes()[scene].clue.of(tongue)
}

/// When a page was made, and what it began with.
pub fn because(tongue: Tongue, day: i64, began: Option<usize>) -> String {
    let when = today(tongue, day);
    let Some(thing) = began.map(|thing| THINGS[thing].name.of(tongue)) else {
        return when;
    };
    match tongue {
        Tongue::Chinese => format!("{when}。那天放下的是{thing}。"),
        Tongue::English => format!("{when}. It began with the {}.", thing.to_lowercase()),
        Tongue::Japanese => format!("{when}。その日に置いたのは{thing}。"),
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
    }

    #[test]
    fn a_day_is_told_in_a_few_words() {
        let mut outcome = Outcome {
            links: 9,
            trail: vec![Actor::thing(0), Actor::GULL, Actor::resident(0)],
            ..Outcome::default()
        };
        assert_eq!(went(Tongue::English, &outcome), "9 in a row");
        assert_eq!(trail(Tongue::Chinese, &outcome.trail)[1], "海鸥");
        outcome.links = 0;
        assert_eq!(went(Tongue::English, &outcome), "Nothing stirred");
        assert_eq!(today(Tongue::English, 15), "Day 15 · Autumn");
    }
}
