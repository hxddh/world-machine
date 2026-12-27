//! What is laid over the harbour: the card a new page is shown on, the
//! season's picture, the album and the settings.

use crate::window::{
    button, letters, measure, shade, HarbourWindow, Over, DEEP, FAINT, INK, PAPER,
};
use gpui::{
    div, hsla, img, prelude::*, px, rgb, AnyElement, ClickEvent, ClipboardItem, Context,
    FontWeight, MouseButton, ObjectFit, Role, SharedString, Window,
};
use harbour::{leaves, scenes, Tongue, DAYS, SEASONS};
use world_machine_desktop::album::{self, Picture};
use world_machine_desktop::bottle;
use world_machine_desktop::film::Film;
use world_machine_desktop::game::Phase;
use world_machine_desktop::{platform, release_version, text};

/// The colour of the album's own paper, and of a shape's ground on it.
const LINEN: u32 = 0xe9dcc0;
const GROUND: u32 = 0xccbd98;
/// How wide a photograph is for its height.
const SHAPE: f32 = 1.2;
/// The same for the picture of a whole harbour.
const WHOLE: f32 = harbour::cast::WIDE / harbour::cast::HIGH;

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
    let image = this
        .photos
        .of(picture, size, |this| &mut this.photos, window, cx);
    div()
        .w(px(wide))
        .h(px(high))
        .flex_none()
        .bg(rgb(GROUND))
        .children(image.map(|image| img(image).size_full().object_fit(ObjectFit::Fill)))
        .into_any_element()
}

/// The two buttons that are always there.
pub fn corner(this: &HarbourWindow, k: f32, cx: &mut Context<HarbourWindow>) -> Option<AnyElement> {
    if this.over != Over::Nothing {
        return None;
    }
    let seen = this.table.game.harbour().pages().len();
    let playing = matches!(this.table.game.phase(), Phase::Again(_));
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
    Some(row.into_any_element())
}

/// Whatever is over the harbour now.
pub fn over(
    this: &mut HarbourWindow,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    match this.over {
        Over::Nothing => match *this.table.game.phase() {
            Phase::Page(scene) => new_page(this, scene, k, window, cx),
            // Its photograph is made while it plays, to be there at the end.
            Phase::Scene(scene) => {
                let _ = new_page(this, scene, k, window, cx);
                div().into_any_element()
            }
            Phase::Over => season(this, k, window, cx),
            _ => div().into_any_element(),
        },
        Over::Album(at) => pages(this, at, k, window, cx),
        Over::Picture { scene, from } => picture(this, scene, from, k, window, cx),
        Over::Settings => settings(this, k, cx),
        Over::Licences => licences(this, k, cx),
    }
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
        .child(
            inside
                .bg(rgb(PAPER))
                .text_color(rgb(INK))
                .shadow(shade(10.0)),
        )
        .into_any_element()
}

fn new_page(
    this: &mut HarbourWindow,
    scene: usize,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let tongue = this.tongue;
    let picture = Picture::of(this.table.game.harbour(), scene);
    let wide = 440.0 * k;
    let photo = photo(this, picture, wide, SHAPE, window, cx);
    let told = &scenes()[scene];
    sheet(
        div()
            .p(px(14.0 * k))
            .rounded(px(5.0 * k))
            .w(px(wide + 28.0 * k))
            .flex()
            .flex_col()
            .gap(px(4.0 * k))
            .child(photo)
            .child(
                div()
                    .mt(px(8.0 * k))
                    .text_size(px(23.0 * k))
                    .child(told.title.of(tongue)),
            )
            .child(
                div()
                    .text_size(px(16.0 * k))
                    .text_color(rgb(FAINT))
                    .child(told.caption.of(tongue)),
            )
            .child(div().mt(px(10.0 * k)).flex().justify_end().child(button(
                "next",
                text::NEXT_DAY.of(tongue),
                true,
                k,
                cx,
                |this, _, cx| this.go_on(cx),
            ))),
        0.22,
    )
}

fn season(
    this: &mut HarbourWindow,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let tongue = this.tongue;
    let harbour = this.table.game.harbour();
    let (season, seen) = (harbour.season(), harbour.pages().len());
    let (year, last) = (harbour.year_ends(), harbour.ends());
    let (title, line) = if last {
        text::last(tongue, (season - 1) * DAYS + harbour.day())
    } else if year {
        let new = album::new_in(harbour, SEASONS);
        text::year(tongue, season / SEASONS, new, seen)
    } else {
        text::ending(tongue, season, album::new_in(harbour, 1), seen)
    };
    let picture = Picture::season(harbour);
    let wide = 760.0 * k;
    let photo = photo(this, picture.clone(), wide, WHOLE, window, cx);
    let name = title.clone();
    sheet(
        div()
            .p(px(16.0 * k))
            .rounded(px(5.0 * k))
            .w(px(wide + 32.0 * k))
            .flex()
            .flex_col()
            .gap(px(4.0 * k))
            .child(photo)
            .child(div().mt(px(8.0 * k)).text_size(px(25.0 * k)).child(title))
            .child(
                div()
                    .text_size(px(16.0 * k))
                    .text_color(rgb(FAINT))
                    .child(line),
            )
            .child(
                div()
                    .mt(px(10.0 * k))
                    .flex()
                    .justify_end()
                    .gap(px(10.0 * k))
                    .when(year || last, |row| {
                        row.child(button(
                            "over",
                            text::START_OVER.of(tongue),
                            false,
                            k,
                            cx,
                            |this, window, cx| {
                                this.show(Over::Settings, window, cx);
                                this.sure = true;
                            },
                        ))
                    })
                    .child(button(
                        "save",
                        text::SAVE_PICTURE.of(tongue),
                        false,
                        k,
                        cx,
                        move |_, _, cx| {
                            save(&name, "png", still(picture.clone(), (2400, 1504)), cx)
                        },
                    ))
                    .child(button(
                        "season",
                        if last {
                            text::STAY
                        } else if year {
                            text::ANOTHER_YEAR
                        } else {
                            text::NEXT_SEASON
                        }
                        .of(tongue),
                        true,
                        k,
                        cx,
                        |this, _, cx| this.go_on(cx),
                    )),
            ),
        0.3,
    )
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
    let name: String = name
        .chars()
        .filter(|letter| !"/\\:*?\"<>|".contains(*letter))
        .collect();
    let asked = cx.prompt_for_new_path(&platform::pictures_dir(), Some(&format!("{name}.{kind}")));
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
            Err(error) => eprintln!("world-machine: could not write the picture: {error}"),
        });
    })
    .detach();
}

// ---- the album ----

struct Grid {
    across: usize,
    down: usize,
    wide: f32,
    gap: f32,
}

const HEAD: f32 = 132.0;
const WORDS: f32 = 90.0;

fn grid(k: f32, window: &Window) -> Grid {
    let size = window.viewport_size();
    let (width, height) = (f32::from(size.width), f32::from(size.height));
    let gap = 16.0 * k;
    let (across_room, down_room) = ((width - 72.0 * k).min(1560.0 * k), height - HEAD * k);
    // As many rows as leave a photograph large enough to make out, and as
    // many of that size to a row as fit.
    let of_rows = |down: usize| {
        let high = (down_room - gap * 0.5) / down as f32 - gap - WORDS * k;
        let most = high * SHAPE + 14.0 * k;
        let across = ((across_room + gap) / (most + gap)).ceil().max(2.0);
        let wide = ((across_room + gap) / across - gap).min(most).floor();
        Grid {
            across: across as usize,
            down,
            wide,
            gap,
        }
    };
    (2..=4)
        .rev()
        .map(of_rows)
        .find(|grid| grid.wide >= 170.0 * k)
        .unwrap_or_else(|| of_rows(2))
}

/// Where the album would be open one page on or back.
pub fn turned(this: &HarbourWindow, by: isize, window: &Window) -> Option<Over> {
    match this.over {
        Over::Album(at) => {
            let grid = grid(measure(window), window);
            let last = (leaves() - 1) / (grid.across * grid.down);
            let next = at.min(last).checked_add_signed(by)?;
            (next <= last).then_some(Over::Album(next))
        }
        Over::Picture { scene, from } => {
            let seen: Vec<_> = album::order(this.table.game.harbour())
                .into_iter()
                .filter(|scene| this.table.game.harbour().seen(*scene))
                .collect();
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
    let grid = grid(k, window);
    let each = grid.across * grid.down;
    let order = album::order(this.table.game.harbour());
    let last = (order.len() - 1) / each;
    let at = at.min(last);
    let seen = this.table.game.harbour().pages().len();
    let mut tiles = Vec::new();
    for scene in order.into_iter().skip(at * each).take(each) {
        tiles.push(tile(this, scene, at, &grid, k, window, cx));
    }
    let mut tiles = tiles.into_iter();
    let rows = (0..grid.down).map(|_| {
        let row = tiles.by_ref().take(grid.across).collect::<Vec<_>>();
        div().flex().gap(px(grid.gap)).children(row)
    });
    let rows = rows.collect::<Vec<_>>();
    let wide = grid.across as f32 * (grid.wide + grid.gap) - grid.gap;
    let turn =
        |id: &'static str, words: &'static str, by: isize, cx: &mut Context<HarbourWindow>| {
            let ends = if by < 0 { at == 0 } else { at == last };
            button(id, words, false, k, cx, move |this, window, cx| {
                if let Some(over) = turned(this, by, window) {
                    this.show(over, window, cx);
                }
            })
            .when(ends, |button| button.opacity(0.35))
        };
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
                        .child(text::count(tongue, seen)),
                )
                .child(turn("earlier", text::EARLIER.of(tongue), -1, cx))
                .child(div().px(px(4.0 * k)).text_size(px(15.0 * k)).child(format!(
                    "{}/{}",
                    at + 1,
                    last + 1
                )))
                .child(turn("later", text::LATER.of(tongue), 1, cx))
                .child(button(
                    "harbour-again",
                    text::BACK.of(tongue),
                    true,
                    k,
                    cx,
                    |this, window, cx| this.show(Over::Nothing, window, cx),
                )),
        )
        .child(
            div()
                .w(px(wide))
                .pt(px(8.0 * k))
                .pb(px(12.0 * k))
                .text_size(px(15.0 * k))
                .text_color(rgb(FAINT))
                .child(text::ALBUM_NOTE.of(tongue)),
        )
        .child(
            div()
                .w(px(wide))
                .flex()
                .flex_col()
                .gap(px(grid.gap))
                .children(rows),
        )
        .into_any_element()
}

fn tile(
    this: &mut HarbourWindow,
    scene: usize,
    from: usize,
    grid: &Grid,
    k: f32,
    window: &mut Window,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let tongue = this.tongue;
    let picture = Picture::of(this.table.game.harbour(), scene);
    let seen = matches!(picture, Picture::Seen(_));
    let frame = 7.0 * k;
    // What comes after something not seen yet is nobody's to tell.
    let later = !seen && !this.table.game.harbour().awaits(scene);
    let wide = grid.wide - frame * 2.0 - 4.0;
    let photo = if later {
        div()
            .w(px(wide))
            .h(px((wide / SHAPE).round()))
            .bg(rgb(LINEN))
            .into_any_element()
    } else {
        photo(this, picture, wide, SHAPE, window, cx)
    };
    let told = &scenes()[scene];
    let (title, line): (SharedString, SharedString) = if seen {
        (
            told.title.of(tongue).into(),
            // So narrow a line would leave a full stop on the next by itself.
            told.caption
                .of(tongue)
                .trim_end_matches('。')
                .to_string()
                .into(),
        )
    } else if later {
        (text::LATER_ON.of(tongue).into(), "".into())
    } else {
        (
            text::UNSEEN.of(tongue).into(),
            text::clue(tongue, scene).trim_end_matches('。').into(),
        )
    };
    let words = div()
        .h(px((WORDS - 14.0) * k))
        .overflow_hidden()
        .pt(px(4.0 * k))
        .child(
            div()
                .text_size(px(15.5 * k))
                .line_height(px(21.0 * k))
                .whitespace_nowrap()
                .text_ellipsis()
                .overflow_hidden()
                .when(!seen, |title| title.text_color(rgb(FAINT)))
                .child(title.clone()),
        )
        .child(
            div()
                .text_size(px(12.5 * k))
                .line_height(px(17.0 * k))
                .text_color(rgb(FAINT))
                .text_ellipsis()
                .line_clamp(3)
                .child(line),
        );
    let page = div()
        .id(("page", scene))
        .w(px(grid.wide))
        .p(px(frame))
        .bg(rgb(0xffffff))
        .shadow(shade(1.5 * k))
        .border_2()
        .border_color(rgb(0xffffff))
        .child(photo)
        .child(words);
    if !seen {
        return page.opacity(0.86).into_any_element();
    }
    page.role(Role::Button)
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
    let harbour = this.table.game.harbour();
    let kept = Picture::of(harbour, scene);
    let page = this.table.game.page(scene);
    let when = page
        .as_ref()
        .map(|page| text::because(tongue, page.season, page.day, &harbour.because(scene)));
    let size = window.viewport_size();
    let wide = ((f32::from(size.height) - 210.0 * k) * SHAPE)
        .min(f32::from(size.width) - 400.0 * k)
        .clamp(240.0, 900.0 * k);
    let photo = photo(this, kept.clone(), wide.round(), SHAPE, window, cx);
    let told = &scenes()[scene];
    let sent = page.as_ref().map(bottle::address).unwrap_or_default();
    let name = told.title.of(tongue);
    // An old page can be played again only from a quiet morning.
    let free = matches!(
        this.table.game.phase(),
        Phase::Morning | Phase::Page(_) | Phase::Over
    );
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
                        .children(when)
                        .children(text::elsewhere(tongue, scene).map(|words| div().child(words))),
                )
                .when(free, |side| {
                    side.child(button(
                        "again",
                        text::AGAIN.of(tongue),
                        true,
                        k,
                        cx,
                        move |this, window, cx| {
                            this.show(Over::Nothing, window, cx);
                            this.table.game.play_again(scene);
                            cx.notify();
                        },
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
                    "bottle",
                    if this.copied {
                        text::BOTTLED
                    } else {
                        text::BOTTLE
                    }
                    .of(tongue),
                    false,
                    k,
                    cx,
                    move |this, _, cx| {
                        cx.write_to_clipboard(ClipboardItem::new_string(sent.clone()));
                        this.noise("splash");
                        this.copied = true;
                        cx.notify();
                    },
                ))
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

/// A line of the settings: what it is, and its choices.
fn line(
    name: &'static str,
    choices: Vec<(SharedString, bool, Change)>,
    k: f32,
    cx: &mut Context<HarbourWindow>,
) -> AnyElement {
    let choices: Vec<_> = choices
        .into_iter()
        .map(|(words, on, change)| {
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
                .cursor_pointer()
                .when(on, |choice| choice.bg(rgb(DEEP)).text_color(rgb(PAPER)))
                .when(!on, |choice| choice.hover(|style| style.bg(rgb(LINEN))))
                .focus_visible(|style| style.border_color(rgb(0xe08a3c)))
                .child(words)
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    change(this);
                    this.settle_settings(cx);
                }))
        })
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
    let switch =
        |on: bool, set: fn(&mut HarbourWindow, bool)| -> Vec<(SharedString, bool, Change)> {
            vec![
                (
                    text::ON.of(tongue).into(),
                    on,
                    Box::new(move |this: &mut HarbourWindow| set(this, true)),
                ),
                (
                    text::OFF.of(tongue).into(),
                    !on,
                    Box::new(move |this: &mut HarbourWindow| set(this, false)),
                ),
            ]
        };
    let languages = Tongue::ALL
        .into_iter()
        .map(|other| {
            let change: Change = Box::new(move |this: &mut HarbourWindow| {
                this.settings.language = Some(other.id().into());
            });
            (other.name().into(), other == tongue, change)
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
