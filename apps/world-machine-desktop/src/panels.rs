//! What is laid over the harbour: what came of the day, the album and the
//! settings.

use crate::window::{
    button, card, letters, measure, shade, HarbourWindow, Over, DEEP, FAINT, INK, PAPER,
};
use gpui::{
    div, ease_out_quint, hsla, img, prelude::*, px, rgb, Animation, AnimationExt, AnyElement,
    ClickEvent, Context, FontWeight, MouseButton, ObjectFit, Role, SharedString, Window,
};
use harbour::{scenes, Tongue};
use std::time::Duration;
use world_machine_desktop::album::{Picture, Shelves};
use world_machine_desktop::film::Film;
use world_machine_desktop::game::Phase;
use world_machine_desktop::{platform, release_version, text};

/// The colour of the album's own paper, and of a shape's ground on it.
const LINEN: u32 = 0xe9dcc0;
const GROUND: u32 = 0xccbd98;
/// How wide a photograph is for its height.
const SHAPE: f32 = 1.2;
fn dots(points: f32, window: &Window) -> u32 {
    (points * window.scale_factor()).round().max(1.0) as u32
}

/// A picture `wide` points across, or its ground until it is painted.
fn photo(
    this: &mut HarbourWindow,
    picture: Picture,
    wide: f32,
    shape: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let high = (wide / shape).round();
    let size = (dots(wide, window), dots(high, window));
    let ground = matches!(picture, Picture::Seen(_));
    let image = this
        .photos
        .of(picture, size, |this| &mut this.photos, window, cx);
    div()
        .w(px(wide))
        .h(px(high))
        .flex_none()
        .when(ground, |photo| photo.bg(rgb(GROUND)))
        .children(image.map(|image| img(image).size_full().object_fit(ObjectFit::Fill)))
        .into_any_element()
}

/// The two buttons that are always there.
pub fn corner(this: &HarbourWindow, k: f32, cx: &mut Context<HarbourWindow>) -> Option<AnyElement> {
    if this.over != Over::Nothing {
        return None;
    }
    let game = &this.table.game;
    let seen = game.seen();
    let playing = matches!(game.phase(), Phase::Again(_));
    let skips = matches!(game.phase(), Phase::Chain | Phase::Last);
    let row = div()
        .absolute()
        .top(px(14.0 * k))
        .right(px(14.0 * k))
        .flex()
        .gap(px(9.0 * k));
    let row = if playing {
        row.child(button(
            "back",
            text::BACK.of(this.tongue),
            false,
            k,
            cx,
            |this, _, cx| this.go_on(cx),
        ))
    } else if game.visiting().is_some() {
        row.child(button(
            "home",
            text::YOUR_HARBOUR.of(this.tongue),
            false,
            k,
            cx,
            |this, _, cx| this.home(cx),
        ))
    } else {
        row.child(button(
            "settings",
            text::SETTINGS.of(this.tongue),
            false,
            k,
            cx,
            |this, window, cx| this.show(Over::Settings, window, cx),
        ))
        .child(button(
            "album",
            text::count(this.tongue, seen),
            false,
            k,
            cx,
            |this, window, cx| this.show(Over::Album(0), window, cx),
        ))
    };
    let skip = skips.then(|| {
        button(
            "skip",
            text::SKIP.of(this.tongue),
            false,
            k,
            cx,
            |this, _, cx| this.go_on(cx),
        )
        .absolute()
        .right(px(14.0 * k))
        .bottom(px(14.0 * k))
    });
    let all = div().absolute().inset_0().child(row).children(skip);
    Some(all.into_any_element())
}

/// Whatever is over the harbour now.
pub fn over(
    this: &mut HarbourWindow,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    match this.over {
        Over::Nothing => match this.table.game.phase() {
            Phase::Done => came_of_it(this, k, window, cx),
            _ => div().into_any_element(),
        },
        Over::Album(at) => pages(this, at, k, window, cx),
        Over::Picture { scene, from } => picture(this, scene, from, k, window, cx),
        Over::Settings => settings(this, k, cx),
        Over::Licences => licences(this, k, cx),
    }
}

/// Comes in softly, rising `from` below; again whenever `id` is another.
fn softly(id: impl Into<gpui::ElementId>, from: f32, what: gpui::Div) -> AnyElement {
    let how = Animation::new(Duration::from_millis(260)).with_easing(ease_out_quint());
    what.with_animation(id, how, move |what, done| {
        what.opacity(done).mt(px(from * (1.0 - done)))
    })
    .into_any_element()
}

/// A sheet of paper in the middle of a dimmed harbour.
fn sheet(inside: gpui::Div, dim: f32) -> AnyElement {
    div()
        .absolute()
        .inset_0()
        .flex()
        .items_center()
        .justify_center()
        .bg(hsla(0.6, 0.4, 0.12, dim))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(softly(
            "sheet",
            16.0,
            inside
                .bg(rgb(PAPER))
                .text_color(rgb(INK))
                .shadow(shade(10.0)),
        ))
        .into_any_element()
}

fn came_of_it(
    this: &mut HarbourWindow,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let tongue = this.tongue;
    let said = text::said(tongue, &this.table.game);
    let photo = said.scene.map(|scene| {
        let picture = Picture::of(this.table.game.own(), scene);
        let photo = photo(this, picture, 132.0 * k, SHAPE, window, cx);
        div()
            .flex_none()
            .p(px(5.0 * k))
            .bg(rgb(0xffffff))
            .shadow(shade(2.0 * k))
            .child(photo)
    });
    let trail = said.trail.iter().enumerate().map(|(index, name)| {
        div()
            .flex()
            .children((index > 0).then(|| div().px(px(5.0 * k)).opacity(0.6).child("›")))
            .child(*name)
    });
    let words = div()
        .flex_1()
        .min_w_0()
        .child(div().text_size(px(22.0 * k)).child(said.title))
        .when(!said.page.is_empty(), |words| {
            words.child(div().text_size(px(16.0 * k)).child(said.page))
        })
        .child(
            div()
                .flex()
                .flex_wrap()
                .text_size(px(14.0 * k))
                .text_color(rgb(FAINT))
                .children(trail),
        );
    let visiting = this.table.game.visiting();
    let row = div().flex_none().flex().gap(px(9.0 * k));
    let theirs = matches!(visiting, Some((_, None)));
    let row = if visiting.is_none() {
        row.child(button(
            "once-more",
            text::ONCE_MORE.of(tongue),
            false,
            k,
            cx,
            |this, _, cx| this.once_more(cx),
        ))
    } else {
        row
    };
    let row = row
        .when(!theirs, |row| {
            let words = match (this.copied, visiting) {
                (true, _) => text::INVITED,
                (_, None) => text::INVITE,
                _ => text::REPLY,
            };
            row.child(button(
                "invite",
                words.of(tongue),
                false,
                k,
                cx,
                |this, _, cx| this.copy_link(cx),
            ))
        })
        .child(button(
            "next",
            match visiting {
                None => text::TOMORROW,
                Some((_, None)) => text::MY_TURN,
                Some(_) => text::YOUR_HARBOUR,
            }
            .of(tongue),
            true,
            k,
            cx,
            |this, _, cx| this.go_on(cx),
        ));
    let all = div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(px(16.0 * k))
        .flex()
        .justify_center()
        .child(
            card(k)
                .w(gpui::relative(0.94))
                .max_w(px(920.0 * k))
                .p(px(14.0 * k))
                .flex()
                .items_center()
                .gap(px(18.0 * k))
                .shadow(shade(6.0 * k))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .children(photo)
                .child(words)
                .child(row),
        );
    softly("came-of-it", 0.0, all)
}

/// A picture painted large, as a file.
fn still(picture: Picture, size: (u32, u32)) -> impl FnOnce() -> Result<Vec<u8>, String> {
    move || {
        let painted = picture.paint(size.0, size.1);
        painted.encode_png().map_err(|error| error.to_string())
    }
}

/// Makes a file away from the window, and writes it wherever the player says.
fn save(
    name: &str,
    kind: &str,
    make: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static,
    cx: &mut Context<HarbourWindow>,
) {
    save_in(&platform::pictures_dir(), name, kind, make, cx);
}

fn save_in(
    folder: &std::path::Path,
    name: &str,
    kind: &str,
    make: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static,
    cx: &mut Context<HarbourWindow>,
) {
    let name: String = name
        .chars()
        .filter(|letter| !"/\\:*?\"<>|".contains(*letter))
        .collect();
    let asked = cx.prompt_for_new_path(folder, Some(&format!("{name}.{kind}")));
    cx.spawn(async move |this, cx| {
        let Ok(Ok(Some(path))) = asked.await else {
            return;
        };
        let written = cx
            .background_executor()
            .spawn(async move {
                make()
                    .and_then(|file| std::fs::write(&path, file).map_err(|error| error.to_string()))
            })
            .await;
        let _ = this.update(cx, |this, _| match written {
            Ok(()) => this.noise("shutter"),
            Err(error) => eprintln!("world-machine: could not write the file: {error}"),
        });
    })
    .detach();
}

/// Asks for a `.world` file to bring in, reads it off the window thread, and
/// switches to it if it is whole.
fn import_file(window: &mut Window, cx: &mut Context<HarbourWindow>) {
    let asked = cx.prompt_for_paths(gpui::PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: None,
    });
    cx.spawn_in(window, async move |this, cx| {
        let Ok(Ok(Some(paths))) = asked.await else {
            return;
        };
        let Some(path) = paths.into_iter().next() else {
            return;
        };
        let read = cx
            .background_executor()
            .spawn(async move { std::fs::read_to_string(&path).ok() })
            .await;
        let _ = this.update_in(cx, |this, window, cx| match read {
            Some(content) => this.import_harbour(&content, window, cx),
            None => {
                this.sorry = Some((text::IMPORT_BAD, this.table.t + 9.0));
                cx.notify();
            }
        });
    })
    .detach();
}

// ---- the album ----

/// How much of the window is above the pages, and how much of a page is
/// words.
const HEAD: f32 = 92.0;
const WORDS: f32 = 86.0;

/// The album as this window has it: so many pages of photographs, and then
/// of rumours.
struct Book {
    shelves: Shelves,
    /// How many photographs go across and down, and how wide each is.
    photos: (usize, usize, f32),
    /// The same of what is only told of.
    rumours: (usize, usize, f32),
    gap: f32,
}

impl Book {
    fn of(this: &HarbourWindow, k: f32, window: &Window) -> Self {
        let size = window.viewport_size();
        let (width, height) = (f32::from(size.width), f32::from(size.height));
        let gap = 16.0 * k;
        let (across_room, down_room) = (
            (width - 72.0 * k).min(1560.0 * k).max(1.0),
            (height - HEAD * k).max(1.0),
        );
        // As many rows as leave a photograph large enough to look at, and as
        // many of that size to a row as fit.
        let of_rows = |down: usize| {
            let high = ((down_room - gap * 0.5) / down as f32 - gap - WORDS * k).max(1.0);
            let most = (high * SHAPE + 14.0 * k).max(1.0);
            let across = ((across_room + gap) / (most + gap)).ceil().max(2.0);
            let wide = ((across_room + gap) / across - gap)
                .min(most)
                .floor()
                .max(1.0);
            (across as usize, down, wide)
        };
        let photos = (1..=3)
            .rev()
            .map(of_rows)
            .find(|(.., wide)| *wide >= 240.0 * k)
            .unwrap_or_else(|| of_rows(1));
        let across = ((across_room + gap) / (330.0 * k + gap)).floor().max(1.0);
        let down = ((down_room - 64.0 * k) / (RUMOUR * k)).floor().max(1.0);
        let wide = ((across_room + gap) / across - gap).floor().max(1.0);
        Self {
            shelves: Shelves::of_game(&this.table.game),
            photos,
            rumours: (across as usize, down as usize, wide),
            gap,
        }
    }

    /// How many pages are photographs, and how many there are.
    fn pages(&self) -> (usize, usize) {
        let of = |all: usize, (across, down, _): (usize, usize, f32)| all.div_ceil(across * down);
        let seen = of(self.shelves.seen.len(), self.photos);
        (
            seen,
            (seen + of(self.shelves.unseen.len(), self.rumours)).max(1),
        )
    }
}

/// How high a line of what is only told of is.
const RUMOUR: f32 = 92.0;

/// Where the album would be open one page on or back.
pub fn turned(this: &HarbourWindow, by: isize, window: &Window) -> Option<Over> {
    match this.over {
        Over::Album(at) => {
            let (_, all) = Book::of(this, measure(window), window).pages();
            let next = at.min(all - 1).checked_add_signed(by)?;
            (next < all).then_some(Over::Album(next))
        }
        Over::Picture { scene, from } => {
            let seen = Shelves::of_game(&this.table.game).seen;
            let at = seen.iter().position(|other| *other == scene)?;
            let scene = *seen.get(at.checked_add_signed(by)?)?;
            Some(Over::Picture { scene, from })
        }
        _ => None,
    }
}

fn pages(
    this: &mut HarbourWindow,
    at: usize,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let tongue = this.tongue;
    let book = Book::of(this, k, window);
    let (photos, all) = book.pages();
    let at = at.min(all - 1);
    let told = at >= photos;
    let (scenes, (across, down, wide), page) = if told {
        (&book.shelves.unseen, book.rumours, at - photos)
    } else {
        (&book.shelves.seen, book.photos, at)
    };
    let each = across * down;
    let mut tiles = Vec::new();
    for scene in scenes.iter().skip(page * each).take(each) {
        tiles.push(if told {
            rumour(this, *scene, wide, k, window, cx)
        } else {
            tile(this, *scene, at, wide, k, window, cx)
        });
    }
    let mut tiles = tiles.into_iter();
    let rows = (0..down).map(|_| {
        let row = tiles.by_ref().take(across).collect::<Vec<_>>();
        div().flex().gap(px(book.gap)).children(row)
    });
    let rows = rows.collect::<Vec<_>>();
    let wide = across as f32 * (wide + book.gap) - book.gap;
    let turn =
        |id: &'static str, words: &'static str, by: isize, cx: &mut Context<HarbourWindow>| {
            let ends = if by < 0 { at == 0 } else { at == all - 1 };
            button(id, words, false, k, cx, move |this, window, cx| {
                if let Some(over) = turned(this, by, window) {
                    this.show(over, window, cx);
                }
            })
            .when(ends, |button| button.opacity(0.35))
        };
    // What comes after something not seen yet is nobody's to tell.
    let later = (told && at == all - 1 && book.shelves.later > 0)
        .then(|| text::later(tongue, book.shelves.later));
    let note = told.then(|| {
        let note = text::ALBUM_NOTE.of(tongue).to_string();
        note + if tongue == Tongue::English { " " } else { "" } + &later.unwrap_or_default()
    });
    let shown = div()
        .w(px(wide))
        .flex()
        .flex_col()
        .gap(px(if told { 0.0 } else { book.gap }))
        .children(rows);
    div()
        .absolute()
        .inset_0()
        .bg(rgb(LINEN))
        .flex()
        .flex_col()
        .items_center()
        .pt(px(24.0 * k))
        .child(
            div()
                .w(px(wide))
                .flex()
                .items_center()
                .gap(px(9.0 * k))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(28.0 * k))
                        .child(text::count(tongue, book.shelves.seen.len())),
                )
                .when(all > 1, |head| {
                    head.child(turn("earlier", text::EARLIER.of(tongue), -1, cx))
                        .child(
                            div()
                                .px(px(4.0 * k))
                                .text_size(px(15.0 * k))
                                .child(format!("{}/{all}", at + 1)),
                        )
                        .child(turn("later", text::LATER.of(tongue), 1, cx))
                })
                .child(button(
                    "postcard",
                    text::POSTCARD.of(tongue),
                    false,
                    k,
                    cx,
                    |this, _, cx| {
                        let harbour = this.table.game.own();
                        let season = harbour_art::Season::of(harbour::season(harbour.day()));
                        let placed = harbour.standing();
                        let marks = harbour.marks();
                        let make = move || {
                            let refs: Vec<&str> = marks.iter().map(String::as_str).collect();
                            harbour_art::postcard(season, &placed, &refs, 1920, 1080)
                                .encode_png()
                                .map_err(|error| error.to_string())
                        };
                        save("Harbour", "png", make, cx);
                    },
                ))
                .child(button(
                    "harbour-again",
                    text::BACK.of(tongue),
                    true,
                    k,
                    cx,
                    |this, window, cx| this.show(Over::Nothing, window, cx),
                )),
        )
        .children(note.map(|note| {
            div()
                .w(px(wide))
                .pt(px(8.0 * k))
                .text_size(px(15.0 * k))
                .text_color(rgb(FAINT))
                .child(note)
        }))
        .child(div().h(px(16.0 * k)))
        .child(softly(("shown", at), 0.0, shown))
        .into_any_element()
}

/// A line of words on a page of the album, `lines` of it at most.
fn told(words: &'static str, lines: usize, k: f32) -> gpui::Div {
    div()
        .text_size(px(13.5 * k))
        .line_height(px(18.0 * k))
        .text_color(rgb(FAINT))
        .text_ellipsis()
        .line_clamp(lines)
        // So narrow a line would leave a full stop on the next by itself.
        .child(words.trim_end_matches('。'))
}

/// What there is to go on about a scene not seen yet.
fn rumour(
    this: &mut HarbourWindow,
    scene: usize,
    wide: f32,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let shape = photo(this, Picture::Unseen(scene), 84.0 * k, SHAPE, window, cx);
    div()
        .w(px(wide))
        .h(px(RUMOUR * k))
        .flex()
        .items_center()
        .gap(px(14.0 * k))
        .border_b_1()
        .border_color(rgb(0xd4c39d))
        .child(div().flex_none().opacity(0.66).child(shape))
        .child(
            told(text::clue(this.tongue, scene), 4, k)
                .flex_1()
                .min_w_0(),
        )
        .into_any_element()
}

fn tile(
    this: &mut HarbourWindow,
    scene: usize,
    from: usize,
    wide: f32,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let tongue = this.tongue;
    let picture = Picture::of(this.table.game.own(), scene);
    let frame = 8.0 * k;
    let photo = photo(this, picture, wide - frame * 2.0 - 4.0, SHAPE, window, cx);
    let title = scenes()[scene].title.of(tongue);
    let words = div()
        .h(px((WORDS - 16.0) * k))
        .overflow_hidden()
        .pt(px(5.0 * k))
        .child(
            div()
                .text_size(px(17.0 * k))
                .line_height(px(23.0 * k))
                .whitespace_nowrap()
                .text_ellipsis()
                .overflow_hidden()
                .child(title),
        )
        .child(told(scenes()[scene].caption.of(tongue), 2, k));
    div()
        .id(("page", scene))
        .w(px(wide))
        .p(px(frame))
        .bg(rgb(0xffffff))
        .shadow(shade(1.5 * k))
        .border_2()
        .border_color(rgb(0xffffff))
        .child(photo)
        .child(words)
        .role(Role::Button)
        .aria_label(title)
        .focusable()
        .tab_index(0)
        .cursor_pointer()
        .hover(|style| style.border_color(rgb(0xf0c56b)))
        .focus_visible(|style| style.border_color(rgb(0xe08a3c)))
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
            this.show(Over::Picture { scene, from }, window, cx)
        }))
        .into_any_element()
}

fn picture(
    this: &mut HarbourWindow,
    scene: usize,
    from: usize,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let tongue = this.tongue;
    let harbour = this.table.game.own();
    let kept = Picture::of(harbour, scene);
    let began = harbour.began(scene);
    let page = this.table.game.page(scene);
    let when = page
        .as_ref()
        .map(|page| text::because(tongue, page.day, began));
    let size = window.viewport_size();
    let wide = ((f32::from(size.height) - 210.0 * k) * SHAPE)
        .min(f32::from(size.width) - 400.0 * k)
        .clamp(240.0, 900.0 * k);
    let photo = photo(this, kept.clone(), wide.round(), SHAPE, window, cx);
    let told = &scenes()[scene];
    let name = told.title.of(tongue);
    let free = this.table.game.can_play_again();
    div()
        .absolute()
        .inset_0()
        .bg(rgb(LINEN))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(34.0 * k))
        .child(
            div()
                .flex_none()
                .p(px(14.0 * k))
                .bg(rgb(0xffffff))
                .shadow(shade(4.0 * k))
                .child(photo),
        )
        .child(
            div()
                .w(px(268.0 * k))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(10.0 * k))
                .child(div().text_size(px(27.0 * k)).child(name))
                .child(div().text_size(px(17.0 * k)).child(told.caption.of(tongue)))
                .child(
                    div()
                        .mb(px(12.0 * k))
                        .text_size(px(14.0 * k))
                        .text_color(rgb(FAINT))
                        .children(when),
                )
                .when(free, |side| {
                    side.child(button(
                        "again",
                        text::AGAIN.of(tongue),
                        true,
                        k,
                        cx,
                        move |this, window, cx| this.play_again(scene, window, cx),
                    ))
                })
                .child(button(
                    "save",
                    text::SAVE_PICTURE.of(tongue),
                    false,
                    k,
                    cx,
                    move |_, _, cx| save(name, "png", still(kept.clone(), (1800, 1500)), cx),
                ))
                .when_some(page, |side, page| {
                    side.child(button(
                        "save-moving",
                        text::SAVE_MOVING.of(tongue),
                        false,
                        k,
                        cx,
                        move |_, _, cx| {
                            let page = page.clone();
                            let make =
                                move || Film::new(&page, tongue, letters(tongue), 600)?.finish();
                            save(name, "gif", make, cx);
                        },
                    ))
                })
                .child(button(
                    "album-again",
                    text::TO_ALBUM.of(tongue),
                    false,
                    k,
                    cx,
                    move |this, window, cx| this.show(Over::Album(from), window, cx),
                )),
        )
        .into_any_element()
}

// ---- settings ----

struct Choice {
    words: SharedString,
    face: Option<&'static str>,
    on: bool,
    change: Change,
}

/// A line of the settings: what it is, and its choices.
fn line(
    name: &'static str,
    choices: Vec<Choice>,
    k: f32,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let choices: Vec<_> = choices
        .into_iter()
        .map(
            |Choice {
                 words,
                 face,
                 on,
                 change,
             }| {
                div()
                    .id(SharedString::from(format!("{name}-{words}")))
                    .role(Role::RadioButton)
                    .aria_label(words.clone())
                    .aria_selected(on)
                    .focusable()
                    .tab_index(0)
                    .px(px(12.0 * k))
                    .h(px(32.0 * k))
                    .flex()
                    .items_center()
                    .rounded(px(6.0 * k))
                    .border_2()
                    .border_color(gpui::transparent_black())
                    .text_size(px(15.0 * k))
                    .when_some(face, |choice, face| choice.font_family(face))
                    .cursor_pointer()
                    .when(on, |choice| choice.bg(rgb(DEEP)).text_color(rgb(PAPER)))
                    .when(!on, |choice| choice.hover(|style| style.bg(rgb(LINEN))))
                    .focus_visible(|style| style.border_color(rgb(0xe08a3c)))
                    .child(words)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        change(this);
                        this.settle_settings(cx);
                    }))
            },
        )
        .collect();
    div()
        .flex()
        .items_center()
        .h(px(42.0 * k))
        .child(div().w(px(120.0 * k)).text_size(px(16.0 * k)).child(name))
        .child(div().flex().gap(px(4.0 * k)).children(choices))
        .into_any_element()
}

type Change = Box<dyn Fn(&mut HarbourWindow)>;

fn settings(this: &mut HarbourWindow, k: f32, cx: &mut Context<HarbourWindow>) -> AnyElement {
    let tongue = this.tongue;
    let switch = |on: bool, set: fn(&mut HarbourWindow, bool)| -> Vec<Choice> {
        vec![
            Choice {
                words: text::ON.of(tongue).into(),
                face: None,
                on,
                change: Box::new(move |this: &mut HarbourWindow| set(this, true)),
            },
            Choice {
                words: text::OFF.of(tongue).into(),
                face: None,
                on: !on,
                change: Box::new(move |this: &mut HarbourWindow| set(this, false)),
            },
        ]
    };
    let languages = Tongue::ALL
        .into_iter()
        .map(|other| {
            let change: Change = Box::new(move |this: &mut HarbourWindow| {
                this.settings.language = Some(other.id().into());
            });
            Choice {
                words: other.name().into(),
                face: Some(text::typeface(other)),
                on: other == tongue,
                change,
            }
        })
        .collect();
    let sound = switch(this.settings.sound, |this, on| this.settings.sound = on);
    let music = switch(this.settings.music, |this, on| this.settings.music = on);
    let rule = || div().h(px(1.0)).my(px(8.0 * k)).bg(rgb(LINEN));
    let row = || div().flex().flex_wrap().gap(px(9.0 * k));
    let below = if this.sure {
        div()
            .flex()
            .flex_col()
            .gap(px(10.0 * k))
            .child(
                div()
                    .text_size(px(15.0 * k))
                    .child(text::START_OVER_SURE.of(tongue)),
            )
            .child(
                row()
                    .child(button(
                        "sure",
                        text::YES_START_OVER.of(tongue),
                        true,
                        k,
                        cx,
                        |this, window, cx| this.start_over(window, cx),
                    ))
                    .child(button(
                        "cancel",
                        text::CANCEL.of(tongue),
                        false,
                        k,
                        cx,
                        |this, _, cx| {
                            this.sure = false;
                            cx.notify();
                        },
                    )),
            )
    } else {
        row()
            .child(button(
                "full",
                text::FULL_SCREEN.of(tongue),
                false,
                k,
                cx,
                |_, window, _| window.toggle_fullscreen(),
            ))
            .child(button(
                "paste",
                text::PASTE.of(tongue),
                false,
                k,
                cx,
                |this, window, cx| this.paste(window, cx),
            ))
            .child(button(
                "export",
                text::EXPORT_HARBOUR.of(tongue),
                false,
                k,
                cx,
                |this, _, cx| {
                    let bytes =
                        world_persistence::write(this.table.game.own().world()).into_bytes();
                    let folder = platform::support_dir().unwrap_or_else(platform::pictures_dir);
                    save_in(&folder, "Harbour", "world", move || Ok(bytes), cx);
                },
            ))
            .child(button(
                "import",
                text::IMPORT_HARBOUR.of(tongue),
                false,
                k,
                cx,
                |_, window, cx| import_file(window, cx),
            ))
            .child(button(
                "saves",
                text::SAVES.of(tongue),
                false,
                k,
                cx,
                |_, _, cx| {
                    if let Some(folder) = platform::support_dir() {
                        cx.reveal_path(&folder);
                    }
                },
            ))
            .child(button(
                "licences",
                text::LICENCES.of(tongue),
                false,
                k,
                cx,
                |this, window, cx| this.show(Over::Licences, window, cx),
            ))
            .child(button(
                "report",
                text::REPORT.of(tongue),
                false,
                k,
                cx,
                |_, _, cx| cx.open_url("https://github.com/hxddh/world-machine/issues/new"),
            ))
            .child(button(
                "over",
                text::START_OVER.of(tongue),
                false,
                k,
                cx,
                |this, _, cx| {
                    this.sure = true;
                    cx.notify();
                },
            ))
            .child(button(
                "quit",
                text::QUIT.of(tongue),
                false,
                k,
                cx,
                |_, _, cx| cx.quit(),
            ))
    };
    let update = this.update.clone().map(|update| {
        button(
            "update",
            text::update(tongue, &update.version),
            true,
            k,
            cx,
            move |_, _, cx| cx.open_url(&update.url),
        )
    });
    sheet(
        div()
            .w(px(520.0 * k))
            .p(px(22.0 * k))
            .rounded(px(8.0 * k))
            .child(
                div()
                    .flex()
                    .items_center()
                    .mb(px(8.0 * k))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(24.0 * k))
                            .child(text::SETTINGS.of(tongue)),
                    )
                    .child(button(
                        "close",
                        text::CLOSE.of(tongue),
                        true,
                        k,
                        cx,
                        |this, window, cx| this.show(Over::Nothing, window, cx),
                    )),
            )
            .child(line(text::LANGUAGE.of(tongue), languages, k, cx))
            .child(line(text::SOUND.of(tongue), sound, k, cx))
            .child(line(text::MUSIC.of(tongue), music, k, cx))
            .child(rule())
            .child(below)
            .children(this.sorry.map(|(words, _)| {
                div()
                    .mt(px(12.0 * k))
                    .text_size(px(15.0 * k))
                    .child(words.of(tongue))
            }))
            .child(
                div()
                    .mt(px(14.0 * k))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(13.0 * k))
                    .text_color(rgb(FAINT))
                    .child(format!("World Machine {}", release_version()))
                    .children(update),
            ),
        0.3,
    )
}

fn licences(this: &mut HarbourWindow, k: f32, cx: &mut Context<HarbourWindow>) -> AnyElement {
    let tongue = this.tongue;
    let type_ = include_str!("../fonts/OFL.txt").lines();
    let crates = include_str!("../acknowledgements.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'));
    // Lines of one height, a blank one keeping it.
    let row = move |line: &'static str| div().min_h(px(17.0 * k)).child(line.replace('\t', "   "));
    sheet(
        div()
            .w(px(760.0 * k))
            .h(gpui::relative(0.86))
            .p(px(22.0 * k))
            .rounded(px(8.0 * k))
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .mb(px(10.0 * k))
                    .child(
                        div()
                            .flex_1()
                            .text_size(px(24.0 * k))
                            .child(text::LICENCES.of(tongue)),
                    )
                    .child(button(
                        "back-to-settings",
                        text::SETTINGS.of(tongue),
                        true,
                        k,
                        cx,
                        |this, window, cx| this.show(Over::Settings, window, cx),
                    )),
            )
            .child(
                div()
                    .id("licences")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .font_family("World Text")
                    .font_weight(FontWeight::NORMAL)
                    .text_size(px(12.0 * k))
                    .line_height(px(17.0 * k))
                    .children(type_.map(row))
                    .child(div().h(px(24.0 * k)))
                    .children(crates.map(row)),
            ),
        0.3,
    )
}
