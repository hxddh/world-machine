//! The one window: the harbour, the hand that moves things about in it, and
//! the words over it.

use crate::paint::{self, Backdrop, Fit, Glows, Photos};
use crate::panels;
use gpui::{
    actions, canvas, div, hsla, img, prelude::*, px, rgb, size, App, Bounds, BoxShadow, ClickEvent,
    Context, CursorStyle, FocusHandle, FontWeight, IntoElement, KeyBinding, KeyDownEvent, Menu,
    MenuItem, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point, Render,
    Role, SharedString, Stateful, TitlebarOptions, Window, WindowBounds, WindowOptions,
};
use harbour::cast::{Actor, SPOTS, THINGS};
use harbour::play::{Mood, Part, Shown, Sound};
use harbour::{scenes, Harbour, Tongue, Words};
use harbour_art::Season;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use world_machine_desktop::files::{Files, Place, Settings};
use world_machine_desktop::game::{Game, Phase};
use world_machine_desktop::hearing::{self, Speaker};
use world_machine_desktop::updates::AvailableUpdate;
use world_machine_desktop::{platform, text, updates};
use world_paint::{hex, Colour, Path, Pen};

actions!(
    world_machine,
    [
        ShowAlbum,
        ShowSettings,
        FullScreen,
        Quit,
        NextControl,
        LastControl
    ]
);

/// Seconds between pictures while nothing much is moving.
const IDLE: f32 = 1.0 / 22.0;
/// How far the hand goes before a press is a drag, in the window's points.
const DRAG: f32 = 6.0;

pub const PAPER: u32 = 0xfbf5e6;
pub const INK: u32 = 0x33292d;
pub const FAINT: u32 = 0x75686a;
pub const DEEP: u32 = 0x2c5f68;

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
        Some(place) => Bounds::new(
            gpui::point(px(place.x), px(place.y)),
            size(px(place.width), px(place.height)),
        ),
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
        leaving.update(cx, |root, _| root.files.finish());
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

/// A thing in the hand.
#[derive(Clone, Copy, Debug)]
struct Held {
    thing: usize,
    /// Where it is, in the harbour.
    at: (f32, f32),
    pressed: Point<Pixels>,
    down: bool,
    dragged: bool,
}

pub struct HarbourWindow {
    pub game: Game,
    pub files: Files,
    pub settings: Settings,
    pub tongue: Tongue,
    pub over: Over,
    /// Whether starting over has been asked for once.
    pub sure: bool,
    pub update: Option<AvailableUpdate>,
    pub photos: Photos,
    pub focus: FocusHandle,
    speaker: Speaker,
    backdrop: Backdrop,
    /// The same, painted for where a scene is looked at from.
    close: Backdrop,
    /// How near the harbour is looked at, and around where.
    zoom: f32,
    about: (f32, f32),
    glows: Rc<RefCell<Glows>>,
    held: Option<Held>,
    target: Option<usize>,
    music: bool,
    /// Seconds, for whatever sways.
    t: f32,
    last: Instant,
    waiting: bool,
    calm: bool,
}

fn half_and_high(thing: usize) -> (f32, f32) {
    static SIZES: OnceLock<Vec<(f32, f32)>> = OnceLock::new();
    SIZES.get_or_init(|| (0..THINGS.len()).map(harbour_art::size).collect())[thing]
}

/// Where the raft with today's thing number `index` floats.
fn raft(index: usize, t: f32) -> (f32, f32) {
    let index = index as f32;
    (
        560.0 + index * 190.0,
        882.0 + (t * 1.5 + index * 2.0).sin() * 3.0,
    )
}

/// How large a thing is on its raft: tall ones sit smaller, not to hide
/// the quay.
fn on_raft(thing: usize) -> f32 {
    let (half, high) = half_and_high(thing);
    (88.0 / high).min(66.0 / half).min(1.0)
}

impl HarbourWindow {
    fn new(files: Files, settings: Settings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let harbour = files.harbour().unwrap_or_else(fresh);
        let tongue = settings.tongue();
        let mut game = Game::new(harbour);
        let calm = platform::reduce_motion();
        cx.set_reduce_motion(calm);
        game.calm = calm;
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
        let this = cx.entity();
        window.on_window_should_close(cx, move |_, cx| {
            this.update(cx, |this, _| this.files.keep_settings(&this.settings));
            true
        });
        let mut window = Self {
            game,
            files,
            tongue,
            over: Over::Nothing,
            sure: false,
            update: None,
            photos: Photos::default(),
            focus,
            speaker: Speaker::default(),
            backdrop: Backdrop::default(),
            close: Backdrop::default(),
            zoom: 1.0,
            about: (0.0, 0.0),
            glows: Rc::default(),
            held: None,
            target: None,
            music: false,
            t: 0.0,
            last: Instant::now(),
            waiting: false,
            calm,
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

    /// Has the harbour written down if it has changed.
    pub fn keep(&mut self, cx: &mut Context<Self>) {
        if self.game.take_unsaved() {
            self.files.keep_harbour(self.game.harbour());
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
        self.let_go();
        self.over = over;
        self.sure = false;
        self.focus.focus(window, cx);
        cx.notify();
    }

    pub fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.files.put_harbour_aside();
        self.game = Game::new(fresh());
        self.game.calm = self.calm;
        self.keep(cx);
        self.files.keep_settings(&self.settings);
        self.show(Over::Nothing, window, cx);
    }

    pub fn go_on(&mut self, cx: &mut Context<Self>) {
        self.game.go_on();
        self.keep(cx);
    }

    fn let_go(&mut self) {
        self.held = None;
        self.target = None;
    }

    // ---- the hand ----

    /// What can be picked up at `at`, the nearest to the front first.
    fn under(&self, (x, y): (f32, f32)) -> Option<usize> {
        let within = |thing: usize, (left, foot): (f32, f32), size: f32, below: f32| {
            let (half, high) = half_and_high(thing);
            (x - left).abs() < (half * size).max(30.0) + 10.0
                && y < foot + below
                && y > foot - (high * size).max(36.0) - 12.0
        };
        for (index, thing) in self.game.harbour().offer().into_iter().enumerate() {
            let (left, foot) = raft(index, self.t);
            if (x - left).abs() < 74.0 && y > foot - 14.0 && y < foot + 40.0 {
                return Some(thing);
            }
            if within(thing, (left, foot), on_raft(thing), 14.0) {
                return Some(thing);
            }
        }
        let frame = self.game.frame();
        let mut standing: Vec<_> = self
            .game
            .harbour()
            .standing()
            .into_iter()
            .map(|(thing, _)| {
                let being = frame.stage.get(Actor::thing(thing));
                (thing, (being.get(Part::X), being.get(Part::Y)))
            })
            .filter(|(thing, foot)| within(*thing, *foot, 1.0, 12.0))
            .collect();
        standing.sort_by(|a, b| a.1 .1.total_cmp(&b.1 .1));
        standing.last().map(|(thing, _)| *thing)
    }

    fn stands(&self, thing: usize) -> Option<usize> {
        let standing = self.game.harbour().standing();
        standing
            .into_iter()
            .find(|(other, _)| *other == thing)
            .map(|(_, spot)| spot)
    }

    /// The spots `thing` may go to, from left to right.
    fn free(&self, thing: usize) -> Vec<usize> {
        let harbour = self.game.harbour();
        let from = self.stands(thing);
        let mut free: Vec<_> = (0..SPOTS.len())
            .filter(|spot| Some(*spot) != from && harbour.room(*spot, Some(thing)))
            .collect();
        free.sort_by(|a, b| SPOTS[*a].x.total_cmp(&SPOTS[*b].x));
        free
    }

    fn aim(&mut self) {
        let Some(held) = self.held else { return };
        let (x, y) = held.at;
        let near = |spot: usize| {
            let spot = &SPOTS[spot];
            // A thing in the hand is held by its middle.
            ((spot.x - x) / 1.5).hypot(spot.y - y - 24.0)
        };
        self.target = self
            .free(held.thing)
            .into_iter()
            .filter(|spot| near(*spot) < 86.0)
            .min_by(|a, b| near(*a).total_cmp(&near(*b)));
    }

    fn pick(&mut self, thing: usize, at: (f32, f32), pressed: Point<Pixels>, down: bool) {
        self.noise("lift");
        self.held = Some(Held {
            thing,
            at,
            pressed,
            down,
            dragged: false,
        });
        self.aim();
    }

    fn put(&mut self, thing: usize, spot: usize, cx: &mut Context<Self>) {
        self.let_go();
        if let Err(error) = self.game.put(thing, spot) {
            eprintln!("world-machine: {error}");
        }
        self.keep(cx);
    }

    /// Lets go of the thing where it is: at a spot, over the sea, or
    /// nowhere, and then it goes back where it was.
    fn drop_here(&mut self, cx: &mut Context<Self>) {
        let Some(held) = self.held else { return };
        if let Some(spot) = self.target {
            self.put(held.thing, spot, cx);
        } else if self.stands(held.thing).is_some() && held.at.1 > harbour_art::SEA + 24.0 {
            self.give_back(held.thing, cx);
        } else {
            self.let_go();
            cx.notify();
        }
    }

    fn give_back(&mut self, thing: usize, cx: &mut Context<Self>) {
        self.let_go();
        self.noise("wave");
        if let Err(error) = self.game.give_back(thing) {
            eprintln!("world-machine: {error}");
        }
        self.keep(cx);
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if self.over != Over::Nothing {
            return;
        }
        let at = self.view(window).in_harbour(event.position);
        if !self.game.open() {
            // A press anywhere hurries the night along, never a scene.
            if matches!(self.game.phase(), Phase::Quiet | Phase::Dusk | Phase::Dawn) {
                self.go_on(cx);
            }
            return;
        }
        match self.held {
            Some(held) => {
                let on = self.under(at);
                self.held = Some(Held {
                    at,
                    down: true,
                    pressed: event.position,
                    ..held
                });
                self.aim();
                if self.target.is_some() || on == Some(held.thing) || on.is_none() {
                    self.drop_here(cx);
                } else if let Some(other) = on {
                    self.pick(other, at, event.position, true);
                }
            }
            None => {
                if let Some(thing) = self.under(at) {
                    self.pick(thing, at, event.position, true);
                }
            }
        }
        cx.notify();
    }

    fn mouse_move(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        let at = self.view(window).in_harbour(event.position);
        let pressed = event.pressed_button == Some(MouseButton::Left);
        let Some(held) = &mut self.held else { return };
        // Let go outside the window: it is still in the hand.
        held.down &= pressed;
        let gone = event.position - held.pressed;
        if held.down && f32::from(gone.x).hypot(f32::from(gone.y)) > DRAG {
            held.dragged = true;
        }
        held.at = at;
        self.aim();
        cx.notify();
    }

    fn mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        let Some(held) = &mut self.held else { return };
        held.down = false;
        // A press that never moved leaves it in the hand, for a second
        // press to put down.
        if held.dragged {
            self.drop_here(cx);
        }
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
            "a" => self.show(Over::Album(0), window, cx),
            "escape" if self.held.is_some() => {
                self.let_go();
                cx.notify();
            }
            "escape" => self.show(Over::Settings, window, cx),
            "space" | "enter" if mine && !event.is_held => {
                if let (Some(held), Some(spot)) = (self.held, self.target) {
                    self.put(held.thing, spot, cx);
                } else {
                    self.go_on(cx);
                }
            }
            "backspace" | "delete" => {
                if let Some(held) = self.held.filter(|held| self.stands(held.thing).is_some()) {
                    self.give_back(held.thing, cx);
                }
            }
            "left" | "up" => self.turn_to(-1, cx),
            "right" | "down" => self.turn_to(1, cx),
            _ => {
                let number = key.parse::<usize>().ok().and_then(|n| n.checked_sub(1));
                let mut all = self.game.harbour().offer();
                all.extend(
                    self.game
                        .harbour()
                        .standing()
                        .iter()
                        .map(|(thing, _)| *thing),
                );
                if let Some(thing) = number.and_then(|number| all.get(number).copied()) {
                    self.take_by_key(thing, cx);
                }
            }
        }
    }

    pub fn take_by_key(&mut self, thing: usize, cx: &mut Context<Self>) {
        if self.game.open() {
            self.pick(thing, (750.0, 900.0), Point::default(), false);
            self.target = None;
            self.turn_to(1, cx);
        }
    }

    /// The next free spot along, for the thing in the hand.
    fn turn_to(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(held) = self.held else { return };
        let free = self.free(held.thing);
        if free.is_empty() {
            return;
        }
        let now = free.iter().position(|spot| Some(*spot) == self.target);
        let next = match now {
            Some(now) => (now as isize + by).rem_euclid(free.len() as isize) as usize,
            None if by > 0 => 0,
            None => free.len() - 1,
        };
        let spot = &SPOTS[free[next]];
        self.target = Some(free[next]);
        if let Some(held) = &mut self.held {
            held.at = (spot.x, spot.y - 40.0);
        }
        cx.notify();
    }

    fn panel_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let by = match key {
            "left" | "pageup" => -1,
            "right" | "pagedown" => 1,
            _ => 0,
        };
        match (self.over, key) {
            (Over::Picture { from, .. }, "escape") => self.show(Over::Album(from), window, cx),
            (Over::Picture { scene, .. }, "enter") => {
                self.show(Over::Nothing, window, cx);
                self.game.play_again(scene);
                cx.notify();
            }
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

    fn pass_time(&mut self, whole: Fit, cx: &mut Context<Self>) {
        let now = Instant::now();
        let seconds = now.duration_since(self.last).as_secs_f32().min(0.1);
        self.last = now;
        self.t += seconds;
        self.look(seconds, whole);
        for sound in self.game.tick(seconds) {
            match sound {
                Sound::Once(name) => self.noise(name),
                Sound::Music(on) => self.music = on,
                Sound::Speak(who, syllables) => {
                    let x = self.game.frame().stage.get(who).get(Part::X);
                    self.speaker.speak(who, syllables, x);
                }
            }
        }
        if !self.game.open() {
            self.let_go();
        }
        if self.game.take_unsaved() {
            self.files.keep_harbour(self.game.harbour());
            cx.notify();
        }
    }

    /// Where a scene that is playing is looked at from: how near, and what.
    fn aimed(&self, whole: Fit) -> Option<(f32, (f32, f32))> {
        let (x, y, width) = self.game.close().filter(|_| !self.calm)?;
        // A small window has more to gain.
        let most = (1.4 / whole.scale).clamp(1.75, 2.4);
        let zoom = (whole.right - whole.left) / (width * 1.7);
        Some((zoom.clamp(1.2, most), (x, y)))
    }

    /// Moves in on what is happening, and back out when it is over.
    fn look(&mut self, seconds: f32, whole: Fit) {
        let aimed = self.aimed(whole);
        let step = 1.0 - (-2.6 * seconds).exp();
        if let Some((_, about)) = aimed {
            if self.zoom < 1.02 {
                self.about = about;
            }
            self.about.0 += (about.0 - self.about.0) * step;
            self.about.1 += (about.1 - self.about.1) * step;
        }
        let zoom = aimed.map_or(1.0, |(zoom, _)| zoom);
        self.zoom += (zoom - self.zoom) * step;
        if (self.zoom - zoom).abs() < 0.002 {
            self.zoom = zoom;
        }
    }

    /// How the harbour sits in the window at this moment.
    fn view(&self, window: &Window) -> Fit {
        fit(window).closer(self.zoom, self.about)
    }

    /// Asks to be drawn again: at once while something is happening, and a
    /// little later while the harbour only breathes.
    fn again(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let moving = self.aimed(fit(window)).map_or(1.0, |(zoom, _)| zoom) != self.zoom;
        if moving || self.game.lively() || self.held.is_some_and(|held| held.down) {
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

    /// Everything that moves, in the harbour's own coordinates.
    fn moving(&self, fit: Fit, season: Season) -> Pen {
        let mut pen = Pen::new();
        let mut frame = self.game.frame();
        let night = frame.stage.night;
        harbour_art::water(&mut pen, night, self.t, fit.left, fit.right, fit.foot);
        let open = self.game.open() && self.over == Over::Nothing;
        if let (true, Some(held)) = (open, self.held) {
            for spot in self.free(held.thing) {
                let chosen = self.target == Some(spot);
                let colour = if chosen { hex(0xd9503f) } else { hex(PAPER) };
                let beat = 0.72 + 0.22 * (self.t * 5.0).sin();
                let spot = &SPOTS[spot];
                dashes(&mut pen, spot.x, spot.y + 2.0, chosen, colour.fade(beat));
            }
            // It is in the hand, not where it stood.
            let being = &mut frame.stage.beings[Actor::thing(held.thing).index()];
            being.0[Part::Show as usize] = 0.0;
        }
        // What is on people's minds, now and then.
        let mut minds = Vec::new();
        let beat = (self.game.morning() - 1.2).rem_euclid(11.0);
        if open && self.held.is_none() && self.game.morning() > 1.2 && (beat < 7.0 || self.calm) {
            let age = if self.calm {
                1.0
            } else {
                beat.min((7.0 - beat) * 1.2)
            };
            for (who, thing) in self.game.minds() {
                let who = Actor::resident(who);
                let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
                minds.push(((x + 10.0, y - 10.0), thing, age));
            }
        }
        // Whoever it would mean something to pricks up their ears.
        let mut ears = Vec::new();
        if let (true, Some(held), Some(spot)) = (open, self.held, self.target) {
            if let Some((scene, at)) = self.game.harbour().comes_of(held.thing, spot) {
                let scene = &scenes()[scene];
                let ear = |who: usize, mood: Mood| Shown {
                    start: frame.at - 1.0,
                    end: frame.at + 9.0,
                    what: (Actor::resident(who), mood),
                };
                match scene.wish {
                    // They have somewhere else in mind for it.
                    Some((who, _)) if at != spot => ears.push(ear(who, Mood::Idea)),
                    _ => ears.extend(
                        scene
                            .who
                            .iter()
                            .take(2)
                            .map(|who| ear(*who, Mood::Surprise)),
                    ),
                }
            }
        }
        frame.moods.extend(ears.iter());
        harbour_art::frame(&mut pen, season, &frame, self.t);
        for (at, thing, age) in minds {
            harbour_art::thought(&mut pen, at, thing, age);
        }
        for line in &frame.lines {
            let (who, _) = line.what;
            let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
            pen.poly(
                &[(x - 7.0, y - 13.0), (x + 7.0, y - 13.0), (x, y - 1.0)],
                hex(PAPER),
            );
        }
        if self.game.open() {
            for (index, thing) in self.game.harbour().offer().into_iter().enumerate() {
                let (x, y) = raft(index, self.t);
                pen.oval(x, y + 14.0, 70.0, 9.0, hex(0x0f3f55).fade(0.4));
                pen.card(x - 56.0, y - 5.0, 112.0, 17.0, 4.0, hex(0xa97f54));
                for plank in 0..4 {
                    let x = x - 56.0 + 28.0 * plank as f32;
                    pen.rect(x, y - 5.0, 2.0, 17.0, hex(0x4c3530).fade(0.27));
                }
                pen.rect(x - 62.0, y + 11.0, 124.0, 2.5, hex(0xd9eef2).fade(0.66));
                if self.held.is_some_and(|held| held.thing == thing) {
                    continue;
                }
                let how = harbour_art::Still {
                    t: self.t,
                    night,
                    ..Default::default()
                };
                pen.at((x, y - 3.0), |pen| {
                    let size = on_raft(thing);
                    pen.scale(size, size);
                    pen.turn((self.t * 1.5 + index as f32 * 2.0).sin() * 0.02);
                    harbour_art::thing(pen, thing, how);
                });
            }
        }
        if !self.calm {
            harbour_art::air(&mut pen, season, night, self.t, fit.left, fit.right);
        }
        if let (true, Some(held)) = (open, self.held) {
            let (_, high) = half_and_high(held.thing);
            let (x, y) = held.at;
            let how = harbour_art::Still {
                t: self.t,
                lift: 40.0,
                night,
                ..Default::default()
            };
            pen.at((x, y + high * 0.5), |pen| {
                pen.turn((self.t * 6.0).sin() * 0.03);
                pen.scale(1.06, 1.06);
                harbour_art::thing(pen, held.thing, how);
            });
        }
        pen
    }

    /// What someone who cannot see the picture is told of it.
    fn told(&self) -> String {
        let tongue = self.tongue;
        if let Some(held) = self.held {
            let thing = THINGS[held.thing].name.of(tongue);
            return match self.target {
                Some(spot) => format!("{thing} → {}", SPOTS[spot].name.of(tongue)),
                None => format!("{thing}. {}", text::WHERE.of(tongue)),
            };
        }
        let said: Vec<_> = self
            .game
            .frame()
            .lines
            .iter()
            .map(|line| line.what.1.of(tongue))
            .collect();
        match self.game.phase() {
            Phase::Scene(scene) | Phase::Again(scene) if said.is_empty() => {
                scenes()[*scene].title.of(tongue).into()
            }
            _ if !said.is_empty() => said.join(" "),
            Phase::Morning => {
                let mut told = vec![text::HARBOUR.of(tongue).to_string()];
                for (who, thing) in self.game.minds() {
                    told.push(text::mind(tongue, who, thing));
                }
                told.join(" ")
            }
            _ => text::HARBOUR.of(tongue).into(),
        }
    }
}

fn fresh() -> Harbour {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    Harbour::new(since.map_or(1, |since| since.as_nanos() as u64))
}

pub fn fit(window: &Window) -> Fit {
    let size = window.viewport_size();
    Fit::new(size.width.into(), size.height.into())
}

fn dashes(pen: &mut Pen, x: f32, y: f32, chosen: bool, colour: Colour) {
    let (rx, ry) = if chosen { (66.0, 16.0) } else { (60.0, 14.0) };
    let at = |step: f32| {
        let (s, c) = (step / 48.0 * std::f32::consts::TAU).sin_cos();
        (x + rx * c, y + ry * s)
    };
    let mut path = Path::default();
    for dash in 0..16 {
        let from = dash as f32 * 3.0;
        path.0.push(world_paint::Seg::Move(at(from)));
        path.0.push(world_paint::Seg::Line(at(from + 0.9)));
        path.0.push(world_paint::Seg::Line(at(from + 1.8)));
    }
    pen.stroke(path, if chosen { 4.0 } else { 3.2 }, colour);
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
        if self.game.open() {
            for (index, thing) in self.game.harbour().offer().into_iter().enumerate() {
                let (x, _) = raft(index, 0.0);
                let at = fit.on_screen((x, 896.0));
                let name = THINGS[thing].name.of(self.tongue);
                let held = self.held.is_some_and(|held| held.thing == thing);
                all.push(
                    pinned(at, 220.0 * k, window)
                        .top(at.y)
                        .child(
                            small(name, false)
                                .id(("offer", index))
                                .role(Role::Button)
                                .aria_label(name)
                                .focusable()
                                .tab_index(0)
                                .border_2()
                                .border_color(rgb(PAPER))
                                .focus_visible(|style| style.border_color(rgb(0xe08a3c)))
                                .when(held, |label| label.opacity(0.55))
                                .cursor_pointer()
                                .on_click(cx.listener(
                                    move |this, event: &ClickEvent, window, cx| {
                                        // The hand answers the mouse itself.
                                        if event.is_keyboard() {
                                            this.focus.focus(window, cx);
                                            this.take_by_key(thing, cx);
                                        }
                                    },
                                )),
                        )
                        .into_any_element(),
                );
            }
            if let (Some(held), over) = (self.held, self.target) {
                if let Some(spot) = over {
                    let spot = &SPOTS[spot];
                    let at = fit.on_screen((spot.x, spot.y + 24.0));
                    all.push(
                        pinned(at, 260.0 * k, window)
                            .top(at.y)
                            .child(small(spot.name.of(self.tongue), true))
                            .into_any_element(),
                    );
                } else if self.stands(held.thing).is_some() {
                    let sea = held.at.1 > harbour_art::SEA + 24.0;
                    let at = fit.on_screen((1130.0, 880.0));
                    all.push(
                        pinned(at, 260.0 * k, window)
                            .top(at.y)
                            .child(small(text::SEA.of(self.tongue), sea))
                            .into_any_element(),
                    );
                }
            }
        }
        // What is being said.
        let frame = self.game.frame();
        for line in &frame.lines {
            let (who, words) = line.what;
            let (x, y) = harbour_art::mouth(who, frame.stage.get(who));
            let at = fit.on_screen((x, y - 12.0));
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

    /// Words along the foot of the window, when there is something to say.
    fn strip(&self) -> Option<String> {
        let tongue = self.tongue;
        match self.game.phase() {
            Phase::Quiet => self
                .game
                .hint()
                .filter(|_| !self.game.lively())
                .map(|scene| text::clue(tongue, scene).into()),
            Phase::Morning
                if self.game.harbour().day() == 1 && self.game.harbour().season() == 1 =>
            {
                let words: Words = if self.held.is_some() {
                    text::WHERE
                } else {
                    text::FIRST_DAY
                };
                Some(words.of(tongue).into())
            }
            _ => None,
        }
    }

    fn corner(&self, k: f32) -> impl IntoElement {
        let harbour = self.game.harbour();
        let (season, day) = text::today(self.tongue, harbour.season(), harbour.day());
        card(k)
            .absolute()
            .top(px(14.0 * k))
            .left(px(14.0 * k))
            .px(px(14.0 * k))
            .py(px(7.0 * k))
            .child(div().text_size(px(19.0 * k)).child(season))
            .child(
                div()
                    .text_size(px(13.0 * k))
                    .text_color(rgb(FAINT))
                    .child(day),
            )
    }
}

impl Render for HarbourWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let awake = window.is_window_active();
        let shown = !matches!(self.over, Over::Album(_) | Over::Picture { .. });
        let runs = awake && self.over == Over::Nothing;
        let whole = fit(window);
        if runs {
            self.pass_time(whole, cx);
        }
        self.last = Instant::now();
        let season = self.game.season();
        let view = self.view(window);
        let k = measure(window);
        let night = self.game.frame().stage.night;
        self.speaker
            .set_scene(awake.then(|| hearing::scene(season, night > 0.5, self.music && runs)));
        let backdrop = self
            .backdrop
            .of(season, whole, |this| &mut this.backdrop, window, cx);
        // Enlarged, the backdrop is soft: another is painted for the scene.
        let close = self.aimed(whole).and_then(|(zoom, about)| {
            let there = whole.closer(zoom, about);
            self.close
                .of(season, there, |this| &mut this.close, window, cx)
                .filter(|(fit, _)| *fit == there)
        });
        if runs && self.backdrop.ready() {
            self.again(window, cx);
        }
        let hand = match self.held {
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
                    this.show(Over::Album(0), window, cx)
                }))
                .on_action(cx.listener(|this, _: &ShowSettings, window, cx| {
                    this.show(Over::Settings, window, cx)
                }))
                .on_action(|_: &FullScreen, window, _| window.toggle_fullscreen())
                .on_action(|_: &NextControl, window, cx| window.focus_next(cx))
                .on_action(|_: &LastControl, window, cx| window.focus_prev(cx));
        if !shown {
            return root.child(panels::over(self, k, window, cx));
        }
        let Some(backdrop) = backdrop else {
            return root;
        };
        let ops = self.moving(whole, season).ops;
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
        let quiet = matches!(self.game.phase(), Phase::Morning | Phase::Quiet)
            && self.over == Over::Nothing;
        root.cursor(hand)
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(cx.listener(Self::mouse_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::mouse_up))
            .children(std::iter::once(backdrop).chain(close).flat_map(|laid| {
                let (at, [day, dark]) = laid;
                let corner = view.on_screen((at.left, at.top));
                let far = view.on_screen((at.right, at.foot));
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
            .children(self.strip().filter(|_| quiet).map(|words| {
                let up = if self.game.open() { 0.79 } else { 0.9 };
                div()
                    .absolute()
                    .w_full()
                    .top(gpui::relative(if self.game.open() { 0.0 } else { up }))
                    .pt(px(if self.game.open() { 18.0 * k } else { 0.0 }))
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
