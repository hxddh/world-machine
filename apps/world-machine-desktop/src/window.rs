//! The one window: the harbour, the hand that moves things about in it, and
//! the words over it.

use crate::paint::{self, Backdrop, Glows, Photos};
use crate::panels;
use gpui::{
    actions, canvas, div, hsla, img, prelude::*, px, rgb, size, App, Bounds, BoxShadow, ClickEvent,
    ClipboardItem, Context, CursorStyle, FocusHandle, FontWeight, IntoElement, KeyBinding,
    KeyDownEvent, Menu, MenuItem, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, Render, Role, SharedString, Stateful, TitlebarOptions, Window, WindowBounds,
    WindowOptions,
};
use harbour::cast::{SPOTS, THINGS};
use harbour::play::{Part, Sound};
use harbour::{scenes, Harbour, Tongue, Words};
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};
use world_machine_desktop::files::{Files, Place, Settings};
use world_machine_desktop::game::{Game, Phase};
use world_machine_desktop::hearing::{self, Speaker};
use world_machine_desktop::table::{Fit, Table, Touch, NEAR};
use world_machine_desktop::updates::AvailableUpdate;
use world_machine_desktop::{invite, platform, text, updates};

actions!(
    world_machine,
    [
        ShowAlbum,
        ShowSettings,
        Paste,
        FullScreen,
        Quit,
        NextControl,
        LastControl
    ]
);

/// Seconds between pictures while nothing much is moving.
const IDLE: f32 = 1.0 / 22.0;
pub const PAPER: u32 = 0xfbf5e6;
pub const INK: u32 = 0x33292d;
pub const FAINT: u32 = 0x75686a;
pub const DEEP: u32 = 0x2c5f68;

/// The app's own type: in each language, plain and strong.
const FONTS: [&[u8]; 6] = [
    include_bytes!("../fonts/WorldText-400.ttf"),
    include_bytes!("../fonts/WorldText-700.ttf"),
    include_bytes!("../fonts/WorldTextSC-400.ttf"),
    include_bytes!("../fonts/WorldTextSC-700.ttf"),
    include_bytes!("../fonts/WorldTextJA-400.ttf"),
    include_bytes!("../fonts/WorldTextJA-700.ttf"),
];

/// Opens the window, with the harbour as it was left.
pub fn open(files: Files, cx: &mut App) {
    let fonts = FONTS.iter().map(|font| Cow::Borrowed(*font)).collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        eprintln!("world-machine: its type could not be loaded: {error}");
    }
    cx.bind_keys([
        KeyBinding::new("secondary-q", Quit, None),
        KeyBinding::new("secondary-,", ShowSettings, None),
        KeyBinding::new("secondary-l", ShowAlbum, None),
        KeyBinding::new("secondary-v", Paste, None),
        KeyBinding::new("tab", NextControl, None),
        KeyBinding::new("shift-tab", LastControl, None),
        #[cfg(target_os = "macos")]
        KeyBinding::new("ctrl-cmd-f", FullScreen, None),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("f11", FullScreen, None),
    ]);
    let settings = files.settings();
    let displays: Vec<_> = cx
        .displays()
        .iter()
        .map(|display| place_of(display.bounds()))
        .collect();
    let kept = settings.window.filter(|place| place.reachable(&displays));
    let bounds = match kept {
        Some(place) => {
            let screen = displays.iter().find(|display| place.reachable(&[**display]));
            let (width, height) = match screen {
                Some(display) => (
                    place.width.min(display.width).max(760.0),
                    place.height.min(display.height).max(500.0),
                ),
                None => (place.width, place.height),
            };
            Bounds::new(
                gpui::point(px(place.x), px(place.y)),
                size(px(width), px(height)),
            )
        }
        None => {
            // As much of the screen as a picture wants, whatever it is.
            let room = cx
                .primary_display()
                .map_or(size(px(1280.0), px(832.0)), |display| display.bounds().size);
            let wide = (f32::from(room.width) * 0.86).clamp(800.0, 1500.0);
            let high = (f32::from(room.height) * 0.82).clamp(520.0, 960.0);
            Bounds::centered(None, size(px(wide), px(high)), cx)
        }
    };
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(760.0), px(500.0))),
        titlebar: Some(TitlebarOptions {
            title: Some("World Machine".into()),
            ..Default::default()
        }),
        app_id: Some("world-machine".into()),
        ..Default::default()
    };
    let opened = cx.open_window(options, |window, cx| {
        cx.new(|cx| HarbourWindow::new(files, settings, window, cx))
    });
    let root = match opened.and_then(|window| window.entity(cx)) {
        Ok(root) => root,
        Err(error) => {
            eprintln!("world-machine: no window: {error}");
            cx.quit();
            return;
        }
    };
    cx.on_action(|_: &Quit, cx| cx.quit());
    let leaving = root.clone();
    cx.on_app_quit(move |cx| {
        leaving.update(cx, |root, _| {
            root.files.keep_settings(&root.settings);
            root.files.finish();
        });
        async {}
    })
    .detach();
    cx.on_window_closed(|cx, _| cx.quit()).detach();
    menus(root.read(cx).tongue, cx);
    cx.activate(true);
}

/// The menu bar, on a system that has one.
fn menus(tongue: Tongue, cx: &App) {
    cx.set_menus([Menu {
        name: "World Machine".into(),
        disabled: false,
        items: vec![
            MenuItem::action(text::ALBUM.of(tongue), ShowAlbum),
            MenuItem::action(text::SETTINGS.of(tongue), ShowSettings),
            MenuItem::separator(),
            MenuItem::action(text::FULL_SCREEN.of(tongue), FullScreen),
            MenuItem::separator(),
            MenuItem::action(text::QUIT.of(tongue), Quit),
        ],
    }]);
}

fn place_of(bounds: Bounds<Pixels>) -> Place {
    Place {
        x: bounds.origin.x.into(),
        y: bounds.origin.y.into(),
        width: bounds.size.width.into(),
        height: bounds.size.height.into(),
    }
}

/// What is laid over the harbour.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Over {
    #[default]
    Nothing,
    /// The album, open at this page of pages.
    Album(usize),
    /// One picture of it.
    Picture {
        scene: usize,
        from: usize,
    },
    Settings,
    Licences,
}

pub struct HarbourWindow {
    pub table: Table,
    pub files: Files,
    pub settings: Settings,
    pub tongue: Tongue,
    pub over: Over,
    /// Whether starting over has been asked for once.
    pub sure: bool,
    /// Whether the link to today has been copied.
    pub copied: bool,
    /// What could not be done, and until when that is said.
    pub sorry: Option<(Words, f32)>,
    pub update: Option<AvailableUpdate>,
    pub photos: Photos,
    pub focus: FocusHandle,
    speaker: Speaker,
    backdrop: Backdrop,
    /// The same, painted for as near as it is looked at.
    close: Backdrop,
    glows: Rc<RefCell<Glows>>,
    last: Instant,
    waiting: bool,
}

impl HarbourWindow {
    fn new(files: Files, settings: Settings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let harbour = files.harbour().unwrap_or_else(fresh);
        let tongue = settings.tongue();
        let calm = platform::reduce_motion();
        cx.set_reduce_motion(calm);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        cx.observe_window_activation(window, |this, _, cx| {
            this.last = Instant::now();
            cx.notify();
        })
        .detach();
        cx.observe_window_bounds(window, |this, window, _| {
            if let WindowBounds::Windowed(bounds) = window.window_bounds() {
                this.settings.window = Some(place_of(bounds));
            }
        })
        .detach();
        let mut window = Self {
            table: Table::new(Game::new(harbour), calm),
            files,
            tongue,
            over: Over::Nothing,
            sure: false,
            copied: false,
            sorry: None,
            update: None,
            photos: Photos::default(),
            focus,
            speaker: Speaker::default(),
            backdrop: Backdrop::default(),
            close: Backdrop::default(),
            glows: Rc::default(),
            last: Instant::now(),
            waiting: false,
            settings,
        };
        window.keep(cx);
        window.speaker.set_levels(hearing::levels(
            window.settings.sound,
            window.settings.music,
        ));
        let asked = cx.background_executor().spawn(async { updates::check() });
        cx.spawn(async move |this, cx| {
            if let Some(update) = asked.await {
                let _ = this.update(cx, |this, cx| {
                    this.update = Some(update);
                    cx.notify();
                });
            }
        })
        .detach();
        window
    }

    /// Has what the hand did heard, and the harbour written down if it has
    /// changed.
    pub fn keep(&mut self, cx: &mut Context<Self>) {
        for name in self.table.take_noises() {
            self.noise(name);
        }
        if self.table.game.take_unsaved() {
            self.files.keep_harbour(self.table.game.own());
        }
        cx.notify();
    }

    pub fn settle_settings(&mut self, cx: &mut Context<Self>) {
        self.files.keep_settings(&self.settings);
        self.speaker
            .set_levels(hearing::levels(self.settings.sound, self.settings.music));
        let tongue = self.settings.tongue();
        if tongue != self.tongue {
            self.tongue = tongue;
            menus(tongue, cx);
        }
        cx.notify();
    }

    pub fn noise(&mut self, name: &'static str) {
        self.speaker.noise(name, 750.0);
    }

    pub fn show(&mut self, over: Over, window: &mut Window, cx: &mut Context<Self>) {
        if self.over != over {
            self.noise("page");
        }
        self.table.let_go();
        self.over = over;
        self.sure = false;
        self.sorry = None;
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copied = false;
        self.files.put_harbour_aside();
        self.table = Table::new(Game::new(fresh()), self.table.calm);
        self.keep(cx);
        self.files.keep_settings(&self.settings);
        self.show(Over::Nothing, window, cx);
    }

    pub fn home(&mut self, cx: &mut Context<Self>) {
        self.copied = false;
        self.table.game.home();
        self.keep(cx);
    }

    pub fn import_harbour(&mut self, content: &str, window: &mut Window, cx: &mut Context<Self>) {
        let parsed = world_persistence::read(content)
            .ok()
            .map(Harbour::from_world)
            .filter(Harbour::is_whole);
        match parsed {
            Some(harbour) => {
                self.copied = false;
                self.files.put_harbour_aside();
                self.table = Table::new(Game::new(harbour), self.table.calm);
                self.keep(cx);
                self.show(Over::Nothing, window, cx);
            }
            None => {
                self.sorry = Some((text::IMPORT_BAD, self.table.t + 9.0));
                cx.notify();
            }
        }
    }

    pub fn go_on(&mut self, cx: &mut Context<Self>) {
        self.copied = false;
        self.table.game.go_on();
        self.keep(cx);
    }

    /// Today again, for something else.
    pub fn once_more(&mut self, cx: &mut Context<Self>) {
        self.copied = false;
        self.table.game.once_more();
        self.keep(cx);
    }

    /// Plays an old page again, unless something else is happening.
    pub fn play_again(&mut self, scene: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.table.game.can_play_again() {
            self.show(Over::Nothing, window, cx);
            self.table.game.play_again(scene);
        }
    }

    /// Has the link that shows a friend today ready to be sent.
    pub fn copy_link(&mut self, cx: &mut Context<Self>) {
        if let Some(sent) = invite::address(self.table.game.harbour()) {
            cx.write_to_clipboard(ClipboardItem::new_string(sent));
            self.noise("splash");
            self.copied = true;
            cx.notify();
        }
    }

    /// Goes to the harbour of the link that was copied, if one was.
    pub fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let copied = cx.read_from_clipboard().and_then(|it| it.text());
        let copied = copied.unwrap_or_default();
        match invite::read(&copied) {
            Some(invite) => {
                self.show(Over::Nothing, window, cx);
                self.copied = false;
                self.table.game.open_invite(&invite);
                self.keep(cx);
            }
            None => {
                let ours = copied.contains(text::PAGE);
                let words = if ours { text::BAD_LINK } else { text::NO_LINK };
                self.sorry = Some((words, self.table.t + 9.0));
                cx.notify();
            }
        }
    }

    // ---- the hand ----

    fn hand(&mut self, touch: Touch, on: Point<Pixels>, cx: &mut Context<Self>) {
        self.table.touch(touch, (on.x.into(), on.y.into()), false);
        self.keep(cx);
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if self.over == Over::Nothing {
            self.hand(Touch::Down, event.position, cx);
        }
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        let pressed = event.pressed_button == Some(MouseButton::Left);
        if let Some(held) = &mut self.table.held {
            // Let go outside the window: it is still in the hand.
            held.down &= pressed;
        }
        if pressed || self.table.held.is_some() {
            self.hand(Touch::Moved, event.position, cx);
        }
    }

    fn mouse_up(&mut self, event: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.hand(Touch::Up, event.position, cx);
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() && !event.keystroke.modifiers.shift {
            return;
        }
        let key = event.keystroke.key.as_str();
        if self.over != Over::Nothing {
            self.panel_key(key, window, cx);
            return;
        }
        // A button being pressed with the keyboard answers for itself.
        let mine = self.focus.is_focused(window);
        match key {
            "a" if self.table.game.visiting().is_none() => self.show(Over::Album(0), window, cx),
            "escape" if self.table.held.is_some() => {
                self.table.let_go();
                cx.notify();
            }
            "escape" => self.show(Over::Settings, window, cx),
            "space" | "enter" if mine && !event.is_held => {
                if self.table.target.is_some() {
                    self.table.drop_here();
                    self.keep(cx);
                } else {
                    self.go_on(cx);
                }
            }
            "c" => self.copy_link(cx),
            "r" if self.table.game.visiting().is_none() => self.once_more(cx),
            "left" | "up" => self.turn_to(-1, cx),
            "right" | "down" => self.turn_to(1, cx),
            _ => {
                let number = key.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
                if let Some(number) = number {
                    self.table.take_number(number);
                    self.keep(cx);
                }
            }
        }
    }

    fn turn_to(&mut self, by: isize, cx: &mut Context<Self>) {
        self.table.turn_to(by);
        cx.notify();
    }

    fn panel_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let by = match key {
            "left" | "pageup" => -1,
            "right" | "pagedown" => 1,
            _ => 0,
        };
        let mine = self.focus.is_focused(window);
        match (self.over, key) {
            (Over::Picture { from, .. }, "escape") => self.show(Over::Album(from), window, cx),
            (Over::Picture { scene, .. }, "enter") if mine => self.play_again(scene, window, cx),
            (Over::Licences, "escape") => self.show(Over::Settings, window, cx),
            (_, "escape") => self.show(Over::Nothing, window, cx),
            (Over::Album(_), "a") => self.show(Over::Nothing, window, cx),
            (Over::Album(_) | Over::Picture { .. }, _) if by != 0 => {
                if let Some(over) = panels::turned(self, by, window) {
                    self.show(over, window, cx);
                }
            }
            _ => {}
        }
    }

    // ---- time ----

    fn pass_time(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        let seconds = now.duration_since(self.last).as_secs_f32().min(0.1);
        self.last = now;
        self.sorry = self.sorry.filter(|(_, until)| self.table.t < *until);
        for sound in self.table.tick(seconds) {
            match sound {
                Sound::Once(name) => self.noise(name),
                Sound::Music(_) => {}
                Sound::Speak(who, syllables) => {
                    let x = self.table.game.frame().stage.get(who).get(Part::X);
                    self.speaker.speak(who, syllables, x);
                }
            }
        }
        if self.table.game.take_unsaved() {
            self.files.keep_harbour(self.table.game.own());
            cx.notify();
        }
    }

    /// Asks to be drawn again: at once while something is happening, and a
    /// little later while the harbour only breathes.
    fn again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.table.moves()
            || self.table.game.lively()
            || self.table.held.is_some_and(|held| held.down)
        {
            window.request_animation_frame();
        } else if !self.waiting {
            self.waiting = true;
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_secs_f32(IDLE))
                    .await;
                let _ = this.update(cx, |this, cx| {
                    this.waiting = false;
                    cx.notify();
                });
            })
            .detach();
        }
    }

    // ---- the picture ----

    /// What someone who cannot see the picture is told of it.
    fn told(&self) -> String {
        let tongue = self.tongue;
        let (sep, end) = match tongue {
            Tongue::English => (", ", ". "),
            Tongue::Chinese | Tongue::Japanese => ("、", "。"),
        };
        if let Some(held) = self.table.held {
            let thing = THINGS[held.thing].name.of(tongue);
            return match self.table.target {
                Some(spot) => format!("{thing}{sep}{}", SPOTS[spot].name.of(tongue)),
                None => format!("{thing}{end}{}", text::WHERE.of(tongue)),
            };
        }
        let said: Vec<_> = self
            .table
            .game
            .frame()
            .lines
            .iter()
            .map(|line| line.what.1.of(tongue))
            .collect();
        match self.table.game.phase() {
            Phase::Again(scene) if said.is_empty() => scenes()[*scene].title.of(tongue).into(),
            _ if !said.is_empty() => said.join(" "),
            Phase::Done => {
                let said = text::said(tongue, &self.table.game);
                let trail = said.trail.join(sep);
                format!("{}{end}{} {trail}", said.title, said.page)
            }
            _ => text::HARBOUR.of(tongue).into(),
        }
    }
}

fn fresh() -> Harbour {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    Harbour::new(since.map_or(1, |since| since.as_nanos() as u64))
}

/// The file of a language's type.
pub fn letters(tongue: Tongue) -> &'static [u8] {
    match tongue {
        Tongue::English => FONTS[0],
        Tongue::Chinese => FONTS[2],
        Tongue::Japanese => FONTS[4],
    }
}

fn point_at((x, y): (f32, f32)) -> Point<Pixels> {
    gpui::point(px(x), px(y))
}

// ---- the furniture every panel is made of ----

/// How much larger or smaller than usual words are, by the window.
pub fn measure(window: &Window) -> f32 {
    let size = window.viewport_size();
    (f32::from(size.height) / 860.0)
        .min(f32::from(size.width) / 1280.0)
        .clamp(0.82, 1.6)
}

pub fn shade(depth: f32) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color: hsla(0.05, 0.3, 0.15, 0.24),
        offset: gpui::point(px(0.0), px(depth)),
        blur_radius: px(depth * 1.6),
        spread_radius: px(0.0),
        inset: false,
    }]
}

pub fn card(k: f32) -> gpui::Div {
    div()
        .bg(rgb(PAPER))
        .text_color(rgb(INK))
        .rounded(px(7.0 * k))
        .shadow(shade(2.0 * k))
}

/// A button: `strong` for the one most likely wanted.
pub fn button(
    id: impl Into<SharedString>,
    words: impl Into<SharedString>,
    strong: bool,
    k: f32,
    cx: &mut Context<HarbourWindow>,
    then: impl Fn(&mut HarbourWindow, &mut Window, &mut Context<HarbourWindow>) + 'static,
) -> Stateful<gpui::Div> {
    let (id, words) = (id.into(), words.into());
    let (back, over, ink) = if strong {
        (DEEP, 0x36717b, PAPER)
    } else {
        (PAPER, 0xfffcf2, INK)
    };
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(words.clone())
        .focusable()
        .tab_index(0)
        .flex_none()
        .px(px(15.0 * k))
        .h(px(40.0 * k))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(7.0 * k))
        .border_2()
        .border_color(rgb(back))
        .bg(rgb(back))
        .text_color(rgb(ink))
        .text_size(px(16.0 * k))
        .shadow(shade(2.0 * k))
        .cursor_pointer()
        .hover(|style| style.bg(rgb(over)).border_color(rgb(over)))
        .focus_visible(|style| style.border_color(rgb(0xe08a3c)))
        .child(words)
        // A press on a button is not a press on the harbour behind it.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| then(this, window, cx)))
}

/// Something pinned over a point of the harbour, in the middle, its foot
/// `up` from it.
fn pinned(at: Point<Pixels>, wide: f32, window: &Window) -> gpui::Div {
    let size = window.viewport_size();
    let most = f32::from(size.width) - wide - 6.0;
    let left = (f32::from(at.x) - wide / 2.0).clamp(6.0, most.max(6.0));
    // Kept over the point even when the box is kept in the window.
    let slip = (f32::from(at.x) - wide / 2.0 - left).clamp(-wide / 2.0, wide / 2.0);
    let row = div().absolute().left(px(left)).w(px(wide)).flex();
    if slip < -1.0 {
        row.justify_start()
    } else if slip > 1.0 {
        row.justify_end()
    } else {
        row.justify_center()
    }
}

impl HarbourWindow {
    fn labels(
        &self,
        fit: Fit,
        k: f32,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let mut all = Vec::new();
        let small = |words: &'static str, strong: bool| {
            card(k)
                .px(px(9.0 * k))
                .py(px(2.0 * k))
                .text_size(px(14.5 * k))
                .whitespace_nowrap()
                .when(strong, |label| {
                    label.bg(rgb(0xd9503f)).text_color(rgb(0xffffff))
                })
                .child(words)
        };
        if self.table.game.open() {
            for (index, thing) in self.table.game.harbour().offer().into_iter().enumerate() {
                let (x, _) = self.table.raft(index, 0.0);
                let at = point_at(fit.on_screen((x, 896.0)));
                let name = THINGS[thing].name.of(self.tongue);
                let held = self.table.held.is_some_and(|held| held.thing == thing);
                let open = self.over == Over::Nothing;
                all.push(
                    pinned(at, 220.0 * k, window)
                        .top(at.y)
                        .child(
                            small(name, false)
                                .id(("offer", index))
                                .role(Role::Button)
                                .aria_label(name)
                                .when(open, |label| label.focusable().tab_index(0))
                                .border_2()
                                .border_color(rgb(PAPER))
                                .focus_visible(|style| style.border_color(rgb(0xe08a3c)))
                                .when(held, |label| label.opacity(0.55))
                                .cursor_pointer()
                                .on_click(cx.listener(
                                    move |this, event: &ClickEvent, window, cx| {
                                        // The hand answers the mouse itself.
                                        if event.is_keyboard() && this.over == Over::Nothing {
                                            this.focus.focus(window, cx);
                                            this.table.take(thing);
                                            this.keep(cx);
                                        }
                                    },
                                )),
                        )
                        .into_any_element(),
                );
            }
            if let Some(spot) = self.table.target {
                let spot = &SPOTS[spot];
                let at = point_at(fit.on_screen((spot.x, spot.y + 24.0)));
                all.push(
                    pinned(at, 260.0 * k, window)
                        .top(at.y)
                        .child(small(spot.name.of(self.tongue), true))
                        .into_any_element(),
                );
            }
        }
        // What is being said.
        let frame = self.table.game.frame();
        for line in &frame.lines {
            let (who, words) = line.what;
            let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
            let at = point_at(fit.on_screen((x, y - 12.0)));
            let up = f32::from(window.viewport_size().height) - f32::from(at.y);
            all.push(
                pinned(at, 330.0 * k, window)
                    .bottom(px(up))
                    .child(
                        card(k)
                            .rounded(px(12.0 * k))
                            .px(px(12.0 * k))
                            .py(px(5.0 * k))
                            .text_size(px(17.0 * k))
                            .child(words.of(self.tongue)),
                    )
                    .into_any_element(),
            );
        }
        all
    }

    fn corner(&self, k: f32) -> impl IntoElement {
        let harbour = self.table.game.harbour();
        let visiting = self.table.game.visiting().is_some();
        let day = text::today(self.tongue, harbour.day());
        // A friend's harbour says whose it is, and then the day.
        let (day, under) = if visiting {
            (text::FRIENDS_HARBOUR.of(self.tongue).into(), day)
        } else {
            (day, String::new())
        };
        card(k)
            .absolute()
            .top(px(14.0 * k))
            .left(px(14.0 * k))
            .px(px(14.0 * k))
            .py(px(7.0 * k))
            .child(div().text_size(px(19.0 * k)).child(day))
            .when(!under.is_empty(), |corner| {
                corner.child(
                    div()
                        .text_size(px(13.0 * k))
                        .text_color(rgb(FAINT))
                        .child(under),
                )
            })
    }
}

impl Render for HarbourWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let awake = window.is_window_active();
        let shown = !matches!(self.over, Over::Album(_) | Over::Picture { .. });
        let runs = awake && self.over == Over::Nothing;
        let size = window.viewport_size();
        self.table.resize((size.width.into(), size.height.into()));
        let whole = self.table.around();
        if runs {
            self.pass_time(cx);
        }
        self.last = Instant::now();
        let season = self.table.game.season();
        let view = self.table.view();
        let k = measure(window);
        let night = self.table.game.frame().stage.night;
        self.speaker.set_scene(
            awake.then(|| hearing::scene(season, night > 0.5, self.table.music && runs)),
        );
        let backdrop = self
            .backdrop
            .of(season, whole, |this| &mut this.backdrop, window, cx);
        // Enlarged, the backdrop is soft where dots are large: there is
        // another for that.
        let there = Fit {
            scale: whole.scale * NEAR,
            ..whole
        };
        let close = (window.scale_factor() < 1.5)
            .then(|| {
                self.close
                    .of(season, there, |this| &mut this.close, window, cx)
            })
            .flatten()
            .filter(|(fit, _)| *fit == there && view.scale > whole.scale * 1.04);
        if runs && self.backdrop.ready() {
            self.again(window, cx);
        }
        let hand = match self.table.held {
            Some(_) => CursorStyle::ClosedHand,
            None => CursorStyle::Arrow,
        };
        let root =
            div()
                .id("harbour")
                .size_full()
                .relative()
                .overflow_hidden()
                .bg(rgb(0xb9dfec))
                .font_family(text::typeface(self.tongue))
                .font_weight(FontWeight::NORMAL)
                .text_color(rgb(INK))
                .role(Role::Group)
                .aria_label(self.told())
                .track_focus(&self.focus)
                .on_key_down(cx.listener(Self::key))
                .on_action(cx.listener(|this, _: &ShowAlbum, window, cx| {
                    if this.table.game.visiting().is_none() {
                        this.show(Over::Album(0), window, cx);
                    }
                }))
                .on_action(cx.listener(|this, _: &ShowSettings, window, cx| {
                    this.show(Over::Settings, window, cx)
                }))
                .on_action(cx.listener(|this, _: &Paste, window, cx| this.paste(window, cx)))
                .on_action(|_: &FullScreen, window, _| window.toggle_fullscreen())
                .on_action(|_: &NextControl, window, cx| window.focus_next(cx))
                .on_action(|_: &LastControl, window, cx| window.focus_prev(cx));
        if !shown {
            return root.child(panels::over(self, k, window, cx));
        }
        let Some(backdrop) = backdrop else {
            return root;
        };
        let sides = (
            view.left.min(whole.left),
            view.right.max(whole.right),
            view.foot.max(whole.foot),
        );
        let ops = self.table.moving(sides, self.over != Over::Nothing).ops;
        let glows = self.glows.clone();
        let canvas = canvas(
            |_, _, _| (),
            move |bounds, (), window, cx| {
                paint::paint(
                    &ops,
                    view,
                    bounds.origin,
                    &mut glows.borrow_mut(),
                    window,
                    cx,
                )
            },
        );
        let sorry = self.sorry.filter(|_| self.over == Over::Nothing);
        let sorry = sorry.map(|(words, _)| words.of(self.tongue).into());
        let strip = sorry.or_else(|| self.table.strip(self.tongue));
        root.cursor(hand)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .children(std::iter::once(backdrop).chain(close).flat_map(|laid| {
                let (at, [day, dark]) = laid;
                let corner = point_at(view.on_screen((at.left, at.top)));
                let far = point_at(view.on_screen((at.right, at.foot)));
                let lay = move |image| {
                    img(image)
                        .absolute()
                        .left(corner.x)
                        .top(corner.y)
                        .w(far.x - corner.x)
                        .h(far.y - corner.y)
                };
                let dark = (night > 0.004).then(|| lay(dark).opacity(night.min(1.0)));
                std::iter::once(lay(day)).chain(dark)
            }))
            .child(canvas.absolute().inset_0().size_full())
            .children(self.labels(view, k, window, cx))
            .child(self.corner(k))
            .children(strip.map(|words| {
                div()
                    .absolute()
                    .w_full()
                    .top(px(18.0 * k))
                    .flex()
                    .justify_center()
                    .child(
                        card(k)
                            .px(px(16.0 * k))
                            .py(px(7.0 * k))
                            .max_w(gpui::relative(0.5))
                            .text_size(px(17.0 * k))
                            .child(words),
                    )
            }))
            .children(panels::corner(self, k, cx))
            .child(panels::over(self, k, window, cx))
    }
}
