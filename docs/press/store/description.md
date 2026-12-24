# Store description: the handmade town first

The short description for Steam (at most 300 characters) and the opening lines of the long one, in English, Simplified Chinese and Japanese. They lead with the town as it looks: a small place of cut paper and paint on a table, drawn by the game's own code. The voice is not in the short description; the game and its demo are whole without it. The longer text, the features and the system requirements stay in [../store-page.md](../store-page.md), which this replaces at the top.

Checked against the code at `v0.28` (see "Where each claim comes from" below). Leave out any sentence that stops being true.

---

## English

### Short description (249 characters)

A little harbour town of cut paper and paint that grows a day at a time. Answer what its eight neighbours ask, build with your own hands, then say goodnight. When you come back, a morning shows you what changed, and it is the town your answers made.

### Opening of the long description

**A small town on your table, that waits for you.**

The harbour is a diorama of cut paper and gouache, lit by your Mac's own clock: morning light on the quay, lamps along the water at dusk, windows that tell you who is home at night. Everything in it stands where it belongs and at the size of the people who use it, and everything you build stays there, in its own corner of the town.

---

## 简体中文

### 简短描述（81 字）

一座纸艺与水彩般的小小海港，一天一天慢慢长大。回答八位邻居的请求，亲手建造，然后道一声晚安。等你回来，清晨会让你看到哪里变了——而这座小镇，正是由你的回答塑造的。

### 详细描述的开头

**一座放在桌上的小镇，静静等你回来。**

海港像一座用剪纸和水粉做成的微缩景观，光线随你 Mac 的时钟变化：清晨照在码头上的阳光，黄昏时沿着水边亮起的路灯，夜里亮着灯的窗户告诉你谁在家。镇上的每样东西都待在该在的地方，大小和使用它的人相称；你亲手建造的东西也会一直留在那里，留在小镇属于它的角落。

---

## 日本語

### 短い説明（121 文字）

切り紙と絵の具でできたような、一日ずつ育っていく小さな港町。8 人の住人の頼みごとに答え、自分の手でものを作ったら、おやすみを言いましょう。戻ってくると、朝が町の変わったところを見せてくれます。そこにあるのは、あなたの答えが形づくった町です。

### 詳しい説明の書き出し

**テーブルの上の小さな町。あなたが来るのを、待っています。**

港町は、切り紙とガッシュでできたジオラマのよう。光は Mac の時計に合わせて移ろいます。朝の波止場にさす日ざし、夕暮れに水辺に灯るランプ、夜には窓の明かりで誰が家にいるのかがわかります。町のものはどれも、あるべき場所に、使う人に見合った大きさで立っていて、あなたが作ったものは、町の自分の一角にずっと残ります。

---

## What the clock does, and who drew it (v0.29)

Two lines for the long description, after its opening, in each language. Checked against the code again for v2.0: each visit (a new day on the player's calendar) passes up to three World days, six on the very first, and time away adds nothing more; the demo is the first sitting, a second morning and a closing card. The Chinese and Japanese were rewritten from the English to match it in v1.1, and the days a visit in v2.0. **The Chinese and Japanese were written by a model and still need a native reader before the page is public.**

**English**

- **The town keeps its own time.** Each visit opens on a morning, with a letter, today's choice, something looked after and a find. Then up to three days, each ended when you say, and goodnight. Miss a day and nothing is lost; the town waits for you.
- **Every drawing is made by the game's own code.** No image files and no AI-generated art: the town, its people, its sky and its key art are drawn by World Machine itself.
- **The demo** is about half an hour: the whole first sitting, six days to goodnight, then the next morning at once, so you see what a return brings. It ends at dusk on day 7, and your town carries over to the full game.

**简体中文**（需母语者审读）

- **小镇有自己的时间。** 每来一次，先是清晨：一封信、今天的选择、有人帮你照看的东西和一件新发现；接着最多三天，每天何时过去由你决定，最后道晚安。错过一天也什么都不会少，小镇会等你。光线跟着你自己的时钟走，傍晚来看，它正是黄昏。
- **每一幅画都由游戏自己的代码画成。** 没有图片素材，也没有 AI 生成的美术：小镇、镇上的人、天空和宣传图，全都由 World Machine 自己画出来。
- **试玩版** 约半小时：完整的第一次相聚，六天，直到道晚安；随后马上迎来第二天的清晨，让你看看回来时会看到什么。它在第 7 天的黄昏结束，你的小镇可以带进完整版接着玩。

**日本語**（ネイティブの確認が必要）

- **町には町の時間があります。** 訪れるたびに、まず朝。手紙と今日の選択、誰かが見ていてくれたものと小さな見つけものがあります。それから三日まで、一日の終わりはあなたが決めて、最後におやすみ。一日来られなくても何もなくなりません。町はあなたを待っています。光はあなたの時計に合わせて移ろうので、夕方に訪れると町も夕暮れです。
- **絵はすべて、ゲーム自身のコードが描いています。** 画像素材も AI 生成のアートもありません。町も住人も空もキーアートも、World Machine 自身が描いたものです。
- **体験版** は 30 分ほど。最初のひとときの 6 日間をおやすみまで遊んだら、すぐに次の朝が来て、戻ってきたときに何が待っているかがわかります。7 日目の夕暮れで終わり、町は製品版にそのまま引き継げます。

---

## Where each claim comes from

| Claim | Where it is held |
|---|---|
| Cut paper and paint, drawn by the game's own code | [ART_DIRECTION.md](../../ART_DIRECTION.md) ("a lit paper-and-paint diorama"); the drawings are code, not an illustrator's ([KNOWN_ISSUES](../../KNOWN_ISSUES.md)) |
| Light follows the Mac's clock; lamps at dusk; lit windows at night | KNOWN_ISSUES ("The sky follows your clock"); `world-gpui` diorama tests for lamps and windows |
| Everything at human scale, where it belongs | `the_bibles_ladder_holds`, `water_works_stand_on_the_water_line` |
| What you build stays, in its own corner | the named clusters (`days::town`), scaffolding on its own site from the first answer |
| Eight neighbours | Tiny Society's core residents (KNOWN_ISSUES: "Tiny Society's eight") |
| Grows a day at a time | up to three days a visit, six on the first (KNOWN_ISSUES, "Up to three days a sitting") |
| Shows you what happened | the return film |
| A day passes when you let it; up to three a visit | the `PassesTime` command role; `sitting_at` in `crates/world-observer/src/sitting.rs` |
| Every drawing is the game's own code | `world-gpui` (scene), its `key_art` example, `scripts/render_app_icon.py` (icon); no image files in the source but test goldens |
| A 20–30 minute demo that ends at dusk and carries over | `apps/world-machine-desktop/demo/pacing.json`, `tests/demo_walk.rs`; `demo::FAREWELL_HOUR` |

**Character counts** are counted as Steam counts them (characters, not bytes), and each short description is under 300. The Chinese and Japanese were written by a model and have not been read by a native speaker; have each read before the page is public.
