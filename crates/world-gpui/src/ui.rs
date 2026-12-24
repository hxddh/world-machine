//! The small set of pieces every World surface is built from.
//!
//! A screen assembled from raw `div`s with a colour literal on each one drifts:
//! the same "secondary text" ends up in four greys, every clickable thing is a
//! bordered box that looks like every non-clickable one, and nothing answers
//! the pointer. These helpers fix one type scale, one set of colour roles
//! (`world_theme::tokens`), and one way of looking pressable, so a new panel
//! looks like the rest of the app by default.

use crate::typeface::Typeset;
use gpui::{
    accesskit, div, prelude::*, px, relative, rgb, Div, Element, ElementId, FontWeight, Rgba, Role,
    SharedString, SpringAnimation, SpringAnimationElement, SpringConfig, Stateful,
};
use world_theme::tokens::{self, Token};

static INCREASE_CONTRAST: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether colours are drawn with more contrast, as the Mac's Increase
/// Contrast setting (or the app's own) asks.
pub fn set_increase_contrast(on: bool) {
    INCREASE_CONTRAST.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn increase_contrast() -> bool {
    INCREASE_CONTRAST.load(std::sync::atomic::Ordering::Relaxed)
}

static DEVELOPER: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether a World's inner workings (its raw records, counters and
/// inspectors) are shown, for someone making Worlds. Off for players: a
/// player reads the World's own words, never its engine's.
pub fn set_developer(on: bool) {
    DEVELOPER.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn developer() -> bool {
    DEVELOPER.load(std::sync::atomic::Ordering::Relaxed)
}

static PLAY_FREELY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

thread_local! {
    /// This thread's own answer, for tests that each want their own.
    static PLAY_FREELY_HERE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// Whether the player chose to play freely (1.0 P2; off unless they turn
/// it on in Settings): Goodnight offers "Sleep now", and the next day
/// comes at once. A preference of the app's, never a World's.
pub fn set_play_freely(on: bool) {
    PLAY_FREELY.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub fn play_freely() -> bool {
    PLAY_FREELY_HERE
        .get()
        .unwrap_or_else(|| PLAY_FREELY.load(std::sync::atomic::Ordering::Relaxed))
}

/// Play freely on this thread only (`None`: as the app says), so tests
/// running side by side do not see each other's.
pub fn set_thread_play_freely(on: Option<bool>) {
    PLAY_FREELY_HERE.set(on);
}

/// The colour a token stands for with contrast increased: quiet text and
/// hairlines step up to the next stronger role.
pub fn contrasted(token: Token) -> Token {
    if !increase_contrast() {
        return token;
    }
    if token == tokens::TEXT_SECONDARY || token == tokens::TEXT_TERTIARY {
        tokens::TEXT
    } else if token == tokens::BORDER {
        tokens::BORDER_STRONG
    } else if token == tokens::BORDER_STRONG {
        tokens::TEXT_SECONDARY
    } else {
        token
    }
}

/// The colour for a token in the current appearance.
pub fn color(token: Token) -> Rgba {
    rgb(contrasted(token).hex())
}

/// Text in the language the app is shown in.
pub fn t(text: impl Into<SharedString>) -> SharedString {
    let text: SharedString = text.into();
    let shown: SharedString = match world_i18n::tr(&text) {
        std::borrow::Cow::Borrowed(_) => text,
        std::borrow::Cow::Owned(translated) => translated.into(),
    };
    if shown.contains('⌘') {
        keys_here(&shown).into()
    } else {
        shown
    }
}

/// A shortcut as this computer's keyboard has it: ⌘ on a Mac, Ctrl on
/// Linux and Windows ("⌘I" is "Ctrl+I", "⌥⌘S" is "Ctrl+Alt+S").
pub fn keys_here(text: &str) -> String {
    keys_on(text, cfg!(target_os = "macos"))
}

fn keys_on(text: &str, mac: bool) -> String {
    if mac {
        return text.to_string();
    }
    text.replace("⌥⌘", "Ctrl+Alt+")
        .replace("⇧⌘", "Ctrl+Shift+")
        .replace('⌘', "Ctrl+")
}

#[cfg(test)]
mod keys_tests {
    #[test]
    fn the_command_key_is_shown_only_on_a_mac() {
        let tip = "The notebook: story, letters, keepsakes and the book (⌘I)";
        assert_eq!(super::keys_on(tip, true), tip);
        assert_eq!(
            super::keys_on(tip, false),
            "The notebook: story, letters, keepsakes and the book (Ctrl+I)"
        );
        assert_eq!(super::keys_on("(⌥⌘S)", false), "(Ctrl+Alt+S)");
    }
}

/// The largest text on a screen: what this page is about.
pub fn page_title(text: impl Into<SharedString>) -> Div {
    div()
        .text_2xl()
        .titled()
        .line_height(relative(1.25))
        .text_color(color(tokens::TEXT))
        .child(crate::wrap::text(t(text)))
}

/// A heading inside a page: a panel title or a story beat.
pub fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .text_lg()
        .titled()
        .line_height(relative(1.35))
        .text_color(color(tokens::TEXT))
        .child(crate::wrap::text(t(text)))
}

/// A short heading for a row or card.
pub fn row_title(text: impl Into<SharedString>) -> Div {
    div()
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .line_height(relative(1.4))
        .text_color(color(tokens::TEXT))
        .child(crate::wrap::text(t(text)))
}

/// Running text under a heading.
pub fn body(text: impl Into<SharedString>) -> Div {
    div()
        .text_sm()
        .line_height(relative(1.55))
        .text_color(color(tokens::TEXT_SECONDARY))
        .child(crate::wrap::text(t(text)))
}

/// Small supporting text: a row's second line.
pub fn detail(text: impl Into<SharedString>) -> Div {
    div()
        .text_xs()
        .line_height(relative(1.5))
        .text_color(color(tokens::TEXT_SECONDARY))
        .child(crate::wrap::text(t(text)))
}

/// A section label: names a region without competing with its content.
pub fn section_label(text: impl Into<SharedString>) -> Div {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color(tokens::TEXT_TERTIARY))
        .child(t(text))
}

/// Timestamps, counts, and other text that should recede.
pub fn caption(text: impl Into<SharedString>) -> Div {
    div()
        .text_xs()
        .text_color(color(tokens::TEXT_TERTIARY))
        .child(crate::wrap::text(t(text)))
}

/// A raised card on the window.
pub fn card() -> Div {
    div()
        .bg(color(tokens::SURFACE))
        .border_1()
        .border_color(color(tokens::BORDER))
        .rounded_md()
        .p_4()
}

/// A one-pixel rule between regions.
pub fn divider() -> Div {
    div().w_full().h(px(1.0)).bg(color(tokens::BORDER))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ButtonKind {
    /// The one thing this screen most wants you to do.
    Primary,
    /// Anything else you can do here.
    Secondary,
}

/// A control that looks pressable and answers the pointer.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    kind: ButtonKind,
) -> Stateful<Div> {
    let label = t(label);
    let base = div()
        .id(id)
        .role(Role::Button)
        .aria_label(label.clone())
        .flex_shrink_0()
        .px_3()
        .py(px(6.0))
        .rounded(px(5.0))
        .text_sm()
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .child(label);
    match kind {
        ButtonKind::Primary => base
            .bg(color(tokens::ACCENT))
            .text_color(color(tokens::ON_ACCENT))
            .hover(|style| style.bg(color(tokens::ACCENT_HOVER))),
        ButtonKind::Secondary => base
            .bg(color(tokens::SURFACE))
            .border_1()
            .border_color(color(tokens::BORDER_STRONG))
            .text_color(color(tokens::TEXT))
            .hover(|style| style.bg(color(tokens::ROW_HOVER))),
    }
}

/// How long the pointer rests on a control before its name shows.
pub const TIP_DELAY: std::time::Duration = std::time::Duration::from_millis(450);

/// A control's name, shown in a small dark label while the pointer rests
/// on it: what an icon means, for everyone, not only a screen reader.
pub struct Tip {
    text: SharedString,
}

impl gpui::Render for Tip {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
        let text = self.text.clone();
        div()
            .id("tip")
            .role(Role::Tooltip)
            .aria_label(text.clone())
            .debug_selector(|| format!("tip: {text}"))
            .in_text()
            .max_w(px(280.0))
            .px_2()
            .py_1()
            .rounded_md()
            .bg(color(tokens::TEXT).opacity(0.92))
            .text_xs()
            .text_color(color(tokens::SURFACE))
            .child(crate::wrap::text(self.text.clone()))
    }
}

/// The builder GPUI asks for a tooltip naming a control, in the app's
/// language.
pub fn tip(
    text: impl Into<SharedString>,
) -> impl Fn(&mut gpui::Window, &mut gpui::App) -> gpui::AnyView {
    let text = t(text);
    move |_, cx| {
        let text = text.clone();
        cx.new(|_| Tip { text }).into()
    }
}

/// Names an icon-like control twice from the same words: for a screen
/// reader (its label) and for the eye (a tooltip after [`TIP_DELAY`]).
pub fn named(element: Stateful<Div>, name: impl Into<SharedString>) -> Stateful<Div> {
    let name = t(name);
    let selector = format!("named: {name}");
    element
        .aria_label(name.clone())
        .debug_selector(|| selector)
        .tooltip(tip(name))
        .tooltip_show_delay(TIP_DELAY)
}

/// A selectable row in a list or sidebar.
pub fn list_row(id: impl Into<ElementId>, selected: bool) -> Stateful<Div> {
    let row = div()
        .id(id)
        .w_full()
        .px_3()
        .py_2()
        .rounded_md()
        .cursor_pointer()
        .flex()
        .flex_col()
        .gap(px(2.0));
    if selected {
        row.bg(color(tokens::ROW_SELECTED))
    } else {
        row.hover(|style| style.bg(color(tokens::ROW_HOVER)))
    }
}

/// Up to two initials for a name: "Nia Chen" → "NC", "K-88 Radio" → "KR".
pub fn initials(name: &str) -> String {
    let words = name
        .split(|c: char| c.is_whitespace() || c == '-' || c == '·' || c == '↔')
        .filter_map(|word| word.chars().find(|c| c.is_alphanumeric()))
        .collect::<Vec<_>>();
    match words.as_slice() {
        [] => "?".into(),
        [only] => only.to_uppercase().collect(),
        [first, .., last] => first.to_uppercase().chain(last.to_uppercase()).collect(),
    }
}

/// A person's face until there are faces: their initials on a colour that
/// is always theirs.
pub fn avatar(name: &str, size: f32) -> Div {
    let (background, foreground) = tokens::avatar(tokens::seed(name));
    div()
        .flex_shrink_0()
        .size(px(size))
        .rounded_full()
        .bg(color(background))
        .text_color(color(foreground))
        .flex()
        .items_center()
        .justify_center()
        .text_size(px((size * 0.38).round()))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initials(name))
}

/// A small landscape that stands for one World. Its name picks the colours
/// and its identity the shape of the hills and where the sun sits, so a
/// Mars colony and a 1987 town from the same Pack never look alike, and the
/// same World always looks the same.
pub fn cover(name: &str, identity: &str) -> gpui::Canvas<()> {
    let hue = (tokens::seed(name) % 360) as f32 / 360.0;
    let shape = tokens::seed(identity);
    let dark = world_theme::is_dark();
    let (sky_top, sky_bottom, far, near, sun) = if dark {
        (
            gpui::hsla(hue, 0.30, 0.20, 1.0),
            gpui::hsla(hue, 0.28, 0.28, 1.0),
            gpui::hsla((hue + 0.08) % 1.0, 0.25, 0.32, 1.0),
            gpui::hsla((hue + 0.12) % 1.0, 0.30, 0.24, 1.0),
            gpui::hsla((hue + 0.5) % 1.0, 0.55, 0.70, 0.9),
        )
    } else {
        (
            gpui::hsla(hue, 0.45, 0.90, 1.0),
            gpui::hsla(hue, 0.40, 0.82, 1.0),
            gpui::hsla((hue + 0.08) % 1.0, 0.26, 0.74, 1.0),
            gpui::hsla((hue + 0.12) % 1.0, 0.28, 0.60, 1.0),
            gpui::hsla((hue + 0.5) % 1.0, 0.75, 0.80, 0.95),
        )
    };
    landscape([sky_top, sky_bottom, far, near, sun], shape, Vec::new())
}

/// A World's own landscape, in the colours its Pack chose for it: red dust
/// for a Mars colony, a street at night for 1987. Art rather than interface,
/// so it looks the same in either appearance.
pub fn scenery_cover(scenery: &world_projection::Scenery, identity: &str) -> gpui::Canvas<()> {
    scenery_landscape(scenery, identity, Vec::new())
}

fn scenery_landscape(
    scenery: &world_projection::Scenery,
    identity: &str,
    marks: Vec<world_projection::MarkShape>,
) -> gpui::Canvas<()> {
    let colour = |hex: u32| -> gpui::Hsla { gpui::rgb(hex).into() };
    landscape(
        [
            colour(scenery.sky_top),
            colour(scenery.sky_bottom),
            colour(scenery.far),
            colour(scenery.near),
            colour(scenery.sun),
        ],
        tokens::seed(identity),
        marks,
    )
}

/// The most a cover shows of what a World has built: the newest, so a
/// long-lived World still reads as a skyline, not a fence.
const COVER_MARKS: usize = 10;

/// A World's cover as it stands now: its own landscape with what it has
/// built standing on the near ridge, so a colony a week old looks it on
/// Home too.
pub fn living_cover(
    scenery: Option<&world_projection::Scenery>,
    name: &str,
    identity: &str,
    marks: &[world_projection::MarkShape],
) -> gpui::Canvas<()> {
    match scenery {
        Some(scenery) => scenery_landscape(
            scenery,
            identity,
            marks[marks.len().saturating_sub(COVER_MARKS)..].to_vec(),
        ),
        None => cover(name, identity),
    }
}

/// A cover in a World's own colours when its Pack gives them, and in
/// colours picked from its name otherwise.
pub fn cover_for(
    scenery: Option<&world_projection::Scenery>,
    name: &str,
    identity: &str,
) -> gpui::Canvas<()> {
    match scenery {
        Some(scenery) => scenery_cover(scenery, identity),
        None => cover(name, identity),
    }
}

/// Sky, sun and two ridges; `shape` places the sun and shapes the hills.
fn landscape(
    colours: [gpui::Hsla; 5],
    shape: u64,
    marks: Vec<world_projection::MarkShape>,
) -> gpui::Canvas<()> {
    let [sky_top, sky_bottom, far, near, sun] = colours;
    let bit = |shift: u32, range: f32| ((shape >> shift) & 0xff) as f32 / 255.0 * range;
    let sun_x = 0.2 + bit(0, 0.6);
    let far_rise = 0.42 + bit(8, 0.18);
    let far_fall = 0.50 + bit(16, 0.18);
    let near_rise = 0.62 + bit(24, 0.14);
    let near_fall = 0.70 + bit(32, 0.14);
    gpui::canvas(
        |_, _, _| (),
        move |bounds: gpui::Bounds<gpui::Pixels>, _, window, _| {
            use gpui::{point, px, PathBuilder};
            let o = bounds.origin;
            let w = bounds.size.width;
            let h = bounds.size.height;
            let at = |x: f32, y: f32| point(o.x + w * x, o.y + h * y);
            window.paint_quad(gpui::fill(
                bounds,
                gpui::linear_gradient(
                    180.0,
                    gpui::linear_color_stop(sky_top, 0.0),
                    gpui::linear_color_stop(sky_bottom, 1.0),
                ),
            ));
            // Sized by the smaller side, so a tall picture keeps a sun.
            let radius = f32::from(h.min(w * 0.6)) * 0.14;
            let centre = at(sun_x, 0.30);
            window.paint_quad(gpui::quad(
                gpui::Bounds::new(
                    point(centre.x - px(radius), centre.y - px(radius)),
                    gpui::size(px(radius * 2.0), px(radius * 2.0)),
                ),
                px(radius),
                sun,
                px(0.0),
                sun,
                gpui::BorderStyle::default(),
            ));
            for (rise, fall, colour) in [(far_rise, far_fall, far), (near_rise, near_fall, near)] {
                let mut hill = PathBuilder::fill();
                hill.move_to(at(0.0, rise));
                hill.curve_to(at(0.5, (rise + fall) / 2.0), at(0.25, rise - 0.16));
                hill.curve_to(at(1.0, fall), at(0.75, fall + 0.12));
                hill.line_to(at(1.0, 1.0));
                hill.line_to(at(0.0, 1.0));
                hill.close();
                if let Ok(path) = hill.build() {
                    window.paint_path(path, colour);
                }
            }
            // What the World built stands on the near ridge, spread evenly
            // along it, a little sunk so it stands in the ground.
            let count = marks.len();
            let mark_height = f32::from(h) * 0.2;
            let mark_width = mark_height * 0.75;
            for (index, shape) in marks.iter().enumerate() {
                let x = 0.08 + 0.84 * (index as f32 + 0.5) / count as f32;
                let ground = ridge_y(near_rise, near_fall, x) + 0.02;
                let foot = at(x, ground);
                paint_mark(
                    window,
                    gpui::Bounds::new(
                        point(foot.x - px(mark_width / 2.0), foot.y - px(mark_height)),
                        gpui::size(px(mark_width), px(mark_height)),
                    ),
                    *shape,
                    near,
                    sun,
                );
            }
        },
    )
}

/// Where a ridge drawn by `landscape` is at `x`: two quadratic curves
/// meeting half way, from `rise` on the left to `fall` on the right.
fn ridge_y(rise: f32, fall: f32, x: f32) -> f32 {
    let quadratic = |start: f32, control: f32, end: f32, t: f32| {
        (1.0 - t) * (1.0 - t) * start + 2.0 * t * (1.0 - t) * control + t * t * end
    };
    let middle = (rise + fall) / 2.0;
    if x <= 0.5 {
        quadratic(rise, rise - 0.16, middle, x / 0.5)
    } else {
        quadratic(middle, fall + 0.12, fall, (x - 0.5) / 0.5)
    }
}

/// A built thing as a small silhouette standing on the bottom edge of
/// `bounds`: a house, a dome, a mast, a tree, a lamp, a shopfront or a
/// bridge. A mast has a light at its tip and a lamp its lamp.
pub fn paint_mark(
    window: &mut dyn crate::brush::Brush,
    bounds: gpui::Bounds<gpui::Pixels>,
    shape: world_projection::MarkShape,
    colour: gpui::Hsla,
    light: gpui::Hsla,
) {
    use world_projection::MarkShape;

    let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    let at = |x: f32, y: f32| (ox + width * x, oy + height * y);
    let mut body = crate::brush::Shape::new();
    match shape {
        MarkShape::House => {
            body.move_p(at(0.15, 1.0));
            body.line_p(at(0.15, 0.55));
            body.line_p(at(0.5, 0.25));
            body.line_p(at(0.85, 0.55));
            body.line_p(at(0.85, 1.0));
        }
        MarkShape::Dome => {
            body.move_p(at(0.0, 1.0));
            body.curve_p(at(0.5, 0.45), at(0.02, 0.45));
            body.curve_p(at(1.0, 1.0), at(0.98, 0.45));
        }
        MarkShape::Tower => {
            body.move_p(at(0.38, 1.0));
            body.line_p(at(0.46, 0.2));
            body.line_p(at(0.54, 0.2));
            body.line_p(at(0.62, 1.0));
        }
        MarkShape::Tree => {
            body.move_p(at(0.45, 1.0));
            body.line_p(at(0.45, 0.8));
            body.line_p(at(0.15, 0.8));
            body.line_p(at(0.5, 0.15));
            body.line_p(at(0.85, 0.8));
            body.line_p(at(0.55, 0.8));
            body.line_p(at(0.55, 1.0));
        }
        MarkShape::Lamp => {
            body.move_p(at(0.46, 1.0));
            body.line_p(at(0.46, 0.3));
            body.line_p(at(0.54, 0.3));
            body.line_p(at(0.54, 1.0));
        }
        MarkShape::Shop => {
            // A flat-roofed front with an awning that overhangs it.
            body.move_p(at(0.15, 1.0));
            body.line_p(at(0.15, 0.55));
            body.line_p(at(0.05, 0.55));
            body.line_p(at(0.15, 0.35));
            body.line_p(at(0.85, 0.35));
            body.line_p(at(0.95, 0.55));
            body.line_p(at(0.85, 0.55));
            body.line_p(at(0.85, 1.0));
        }
        MarkShape::Bridge => {
            // A deck on two piers with an arch between them.
            body.move_p(at(0.0, 1.0));
            body.line_p(at(0.0, 0.5));
            body.line_p(at(1.0, 0.5));
            body.line_p(at(1.0, 1.0));
            body.line_p(at(0.84, 1.0));
            body.curve_p(at(0.16, 1.0), at(0.5, 0.45));
        }
        MarkShape::Rover => {
            // A low body with a cab, standing on its wheels.
            body.move_p(at(0.05, 0.88));
            body.line_p(at(0.05, 0.62));
            body.line_p(at(0.45, 0.62));
            body.line_p(at(0.55, 0.45));
            body.line_p(at(0.85, 0.45));
            body.line_p(at(0.95, 0.62));
            body.line_p(at(0.95, 0.88));
        }
        MarkShape::Boat => {
            // A hull with a mast and a sail.
            body.move_p(at(0.0, 0.72));
            body.line_p(at(1.0, 0.72));
            body.line_p(at(0.82, 1.0));
            body.line_p(at(0.18, 1.0));
            body.line_p(at(0.0, 0.72));
            body.move_p(at(0.5, 0.7));
            body.line_p(at(0.5, 0.1));
            body.line_p(at(0.82, 0.62));
            body.line_p(at(0.5, 0.7));
        }
        MarkShape::Parcel => {
            body.move_p(at(0.2, 1.0));
            body.line_p(at(0.2, 0.6));
            body.line_p(at(0.8, 0.6));
            body.line_p(at(0.8, 1.0));
        }
        MarkShape::Stall | MarkShape::Tent => {
            body.move_p(at(0.1, 1.0));
            body.line_p(at(0.5, 0.45));
            body.line_p(at(0.9, 1.0));
        }
        MarkShape::Bunting
        | MarkShape::Flag
        | MarkShape::Lantern
        | MarkShape::Signpost
        | MarkShape::Birdhouse
        | MarkShape::Postbox
        | MarkShape::Statue
        | MarkShape::Swing => {
            body.move_p(at(0.45, 1.0));
            body.line_p(at(0.45, 0.2));
            body.line_p(at(0.55, 0.2));
            body.line_p(at(0.55, 1.0));
        }
        MarkShape::Pier
        | MarkShape::Garden
        | MarkShape::Bench
        | MarkShape::Sprouts
        | MarkShape::Well
        | MarkShape::Fountain
        | MarkShape::Planter => {
            body.move_p(at(0.0, 1.0));
            body.line_p(at(0.0, 0.8));
            body.line_p(at(1.0, 0.8));
            body.line_p(at(1.0, 1.0));
        }
    }
    body.close();
    window.fill(&body, colour);
    // A mast has a light at its tip and a lamp its lamp.
    if matches!(shape, MarkShape::Lamp | MarkShape::Tower) {
        let radius = width * if shape == MarkShape::Lamp { 0.16 } else { 0.1 };
        let centre = at(0.5, if shape == MarkShape::Lamp { 0.24 } else { 0.16 });
        window.rect(
            centre.0 - radius,
            centre.1 - radius,
            radius * 2.0,
            radius * 2.0,
            radius,
            light,
        );
    }
}

/// How long something new takes to settle into place.
pub const ENTRANCE: std::time::Duration = std::time::Duration::from_millis(620);

/// An easing for the `index`th of several things arriving together: each
/// waits a little longer than the one before it, then settles quickly and
/// softly, so a list reads as arriving in order rather than all at once.
pub fn staggered(index: usize) -> impl Fn(f32) -> f32 {
    let delay = (index as f32 * 0.11).min(0.55);
    move |t| {
        if t <= delay {
            return 0.0;
        }
        let u = ((t - delay) / (1.0 - delay)).clamp(0.0, 1.0);
        1.0 - (1.0 - u).powi(4)
    }
}

/// Something new arriving: it fades in and rises the last few pixels into
/// place. Keyed by `key`, so it plays again only when what it shows changes.
/// Honours the system's reduce-motion setting, as every GPUI animation does.
pub fn arrive<E>(
    element: E,
    key: impl Into<SharedString>,
    index: usize,
) -> gpui::AnimationElement<E>
where
    E: IntoElement + Styled + 'static,
{
    use gpui::{Animation, AnimationExt};
    element.with_animation(
        ElementId::Name(key.into()),
        Animation::new(ENTRANCE).with_easing(staggered(index)),
        |element, t| element.opacity(t).mt(px((1.0 - t) * 10.0)),
    )
}

/// Slides an element up into place without fading it, for words that must
/// be readable from the first frame, whenever a screenshot is taken.
pub fn slide_in<E>(element: E, key: impl Into<SharedString>) -> gpui::AnimationElement<E>
where
    E: IntoElement + Styled + 'static,
{
    use gpui::{Animation, AnimationExt};
    element.with_animation(
        ElementId::Name(key.into()),
        Animation::new(ENTRANCE).with_easing(staggered(0)),
        |element, t| element.mt(px((1.0 - t) * 10.0)),
    )
}

/// The spring a card rises into place on: a little under critically
/// damped (a damping ratio near 0.75), so it settles with a hint of give
/// and no wobble, in about half a second.
pub const ENTRANCE_SPRING: SpringConfig = SpringConfig::new(260.0, 24.0, 1.0);

/// A card arriving on a spring: it fades in and rises the last few pixels
/// into place, with a little give. Keyed by `key`, so it plays again only
/// when what it shows changes. With Reduce Motion on (`still`, and GPUI's
/// own setting) it is simply there: no spring, no frames asked for.
pub fn spring_in<E>(
    element: E,
    key: impl Into<SharedString>,
    still: bool,
) -> SpringAnimationElement<E>
where
    E: IntoElement + Styled + 'static,
{
    use gpui::AnimationExt;
    element.with_spring(
        ElementId::Name(key.into()),
        SpringAnimation::new(ENTRANCE_SPRING)
            .to(1.0_f32)
            .from(if still { 1.0 } else { 0.0 }),
        |element, t| element.opacity(t.clamp(0.0, 1.0)).mt(px((1.0 - t) * 14.0)),
    )
}

/// A part of a screen a screen reader can find and name: a list of
/// letters, a shelf of the book, a panel.
pub fn region(
    id: impl Into<ElementId>,
    role: Role,
    label: impl Into<SharedString>,
) -> Stateful<Div> {
    div().id(id).role(role).aria_label(t(label))
}

/// What a screen reader is told about `element`: its role (none: it is
/// not in the accessibility tree) and the properties GPUI would report.
pub fn accessible(element: &impl Element) -> (Option<Role>, accesskit::Node) {
    let role = element.a11y_role();
    let mut node = accesskit::Node::new(role.unwrap_or(Role::Unknown));
    element.write_a11y_info(&mut node);
    (role, node)
}

#[cfg(test)]
mod tests {
    use super::{accessible, button, initials, region, staggered, ButtonKind, Role};

    #[test]
    fn buttons_and_regions_are_named_for_a_screen_reader() {
        let (role, node) = accessible(&button("open", "Open", ButtonKind::Primary));
        assert_eq!(role, Some(Role::Button));
        assert_eq!(node.label(), Some("Open"));
        let (role, node) = accessible(&region("letters", Role::List, "Letters · 2"));
        assert_eq!(role, Some(Role::List));
        assert_eq!(node.label(), Some("Letters · 2"));
        // A plain div is not in the tree at all.
        use gpui::InteractiveElement;
        assert_eq!(accessible(&gpui::div().id("plain")).0, None);
    }

    /// The entrance spring settles in well under a second from nothing to
    /// in place, overshooting only a little, so a card never wobbles.
    #[test]
    fn the_entrance_spring_settles_quickly_with_a_little_give() {
        use gpui::SpringState;
        let spring = super::ENTRANCE_SPRING;
        let start = SpringState {
            position: 0.0,
            velocity: 0.0,
        };
        let settles = spring.settle_time(start, 1.0, 0.001);
        assert!(
            settles < std::time::Duration::from_millis(900),
            "{settles:?}"
        );
        let highest = (0..120)
            .map(|frame| spring.step(start, 1.0, frame as f32 / 120.0).position)
            .fold(0.0_f32, f32::max);
        assert!(highest > 1.0 && highest < 1.05, "overshoots to {highest}");
    }

    #[test]
    fn later_arrivals_wait_their_turn_and_everything_settles() {
        let first = staggered(0);
        let fourth = staggered(3);
        assert_eq!(fourth(0.2), 0.0);
        assert!(first(0.2) > 0.0);
        for ease in [first, fourth, staggered(20)] {
            assert!((ease(1.0) - 1.0).abs() < 1e-6);
        }
    }

    #[test]
    fn initials_take_the_first_and_last_word() {
        assert_eq!(initials("Nia Chen"), "NC");
        assert_eq!(initials("Kestrel"), "K");
        assert_eq!(initials("K-88 Radio"), "KR");
        assert_eq!(initials("Nia ↔ Tomas"), "NT");
        assert_eq!(initials(""), "?");
    }
}
