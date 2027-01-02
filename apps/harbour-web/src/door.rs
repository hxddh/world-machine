//! What the page calls. Text and numbers are left where the page can read
//! them: a call returns where they begin, and `told_size`, `floats_size` or
//! `bytes_size` how many there are, until the next call.

use crate::app::App;
use harbour::Tongue;
use std::cell::RefCell;
use world_machine_desktop::table::Touch;

thread_local!(static APP: RefCell<Option<App>> = const { RefCell::new(None) });

fn with<T>(run: impl FnOnce(&mut App) -> T) -> T {
    APP.with(|app| run(app.borrow_mut().as_mut().expect("begin comes first")))
}

fn tongue(id: usize) -> Tongue {
    Tongue::ALL[id % Tongue::ALL.len()]
}

fn say(words: impl FnOnce(&mut App) -> String) -> *const u8 {
    with(|app| {
        app.told = words(app);
        app.told.as_ptr()
    })
}

/// Room for the page to write `size` bytes in, for the call that takes them.
#[no_mangle]
pub extern "C" fn room(size: usize) -> *mut u8 {
    Box::leak(vec![0_u8; size].into_boxed_slice()).as_mut_ptr()
}

/// What the page wrote in the `size` bytes of room it was given at `at`.
fn written(at: *mut u8, size: usize) -> Vec<u8> {
    if size == 0 || at.is_null() {
        return Vec::new();
    }
    // SAFETY: the page passes on what `room` returned for this size, once.
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, size)) }.into_vec()
}

fn install(seed: f64, save: *mut u8, size: usize, words: usize, calm: u32, wake: bool) {
    let raw = written(save, size);
    let mut app = App::open_bytes(seed as u64, raw, tongue(words), calm != 0, wake);
    APP.with(|held| {
        if let Some(old) = held.borrow_mut().take() {
            app.table.resize(old.table.size());
            app.sound = old.sound;
        }
        *held.borrow_mut() = Some(app);
    });
}

/// Begins the game in the save the page wrote, or a new one.
#[no_mangle]
pub extern "C" fn begin(seed: f64, save: *mut u8, size: usize, words: usize, calm: u32) {
    install(seed, save, size, words, calm, true);
}

/// Syncs the game from another window's save without advancing a finished day.
#[no_mangle]
pub extern "C" fn reload(seed: f64, save: *mut u8, size: usize, words: usize, calm: u32) {
    install(seed, save, size, words, calm, false);
}

#[no_mangle]
pub extern "C" fn resize(width: f32, height: f32) {
    with(|app| app.table.resize((width, height)));
}

/// `kind`: 0 down, 1 moved, 2 up, 3 lost.
#[no_mangle]
pub extern "C" fn touch(kind: u32, x: f32, y: f32, finger: u32) {
    let touch = match kind {
        0 => Touch::Down,
        1 => Touch::Moved,
        2 => Touch::Up,
        _ => Touch::Lost,
    };
    with(|app| app.table.touch(touch, (x, y), finger != 0));
}

#[no_mangle]
pub extern "C" fn key(key: u32) {
    with(|app| app.key(key));
}

#[no_mangle]
pub extern "C" fn speak(words: usize) {
    with(|app| app.tongue = tongue(words));
}

#[no_mangle]
pub extern "C" fn cover(on: u32) {
    with(|app| app.cover(on != 0));
}

#[no_mangle]
pub extern "C" fn go_on() {
    with(|app| app.table.game.go_on());
}

#[no_mangle]
pub extern "C" fn again(scene: usize) {
    with(|app| app.table.game.play_again(scene));
}

/// Has today again.
#[no_mangle]
pub extern "C" fn once_more() {
    with(|app| app.table.game.once_more());
}

/// Goes to the harbour a friend sent the address of, which the page wrote.
#[no_mangle]
pub extern "C" fn visit(address: *mut u8, size: usize) -> u32 {
    let address = String::from_utf8(written(address, size)).unwrap_or_default();
    with(|app| app.visit(&address).into())
}

/// Whether the save the page wrote could not be read.
#[no_mangle]
pub extern "C" fn lost() -> u32 {
    with(|app| app.lost.into())
}

#[no_mangle]
pub extern "C" fn home() {
    with(|app| app.table.game.home());
}

/// What comes after the `#` of the address that shows a friend today.
#[no_mangle]
pub extern "C" fn invite() -> *const u8 {
    say(|app| app.invite())
}

#[no_mangle]
pub extern "C" fn unsaved() -> u32 {
    with(|app| app.table.game.take_unsaved().into())
}

#[no_mangle]
pub extern "C" fn told_size() -> usize {
    with(|app| app.told.len())
}

#[no_mangle]
pub extern "C" fn floats_size() -> usize {
    with(|app| app.floats.len())
}

#[no_mangle]
pub extern "C" fn bytes_size() -> usize {
    with(|app| app.bytes.len())
}

/// The save, packed, `bytes_size` of it: a page is given little room to
/// keep things in.
#[no_mangle]
pub extern "C" fn save() -> *const u8 {
    with(|app| {
        app.pack();
        app.bytes.as_ptr()
    })
}

/// Portable `.world` save JSON in `bytes`.
#[no_mangle]
pub extern "C" fn export_save() -> *const u8 {
    with(|app| {
        app.export_save();
        app.bytes.as_ptr()
    })
}

/// Imports a `.world` save written by the page; returns 1 on success.
#[no_mangle]
pub extern "C" fn import_save(data: *mut u8, size: usize) -> u32 {
    let raw = written(data, size);
    with(|app| app.import_save(raw).into())
}

/// Paints the whole harbour as a PNG keepsake postcard in `bytes`.
#[no_mangle]
pub extern "C" fn postcard(width: u32, height: u32) -> *const u8 {
    with(|app| {
        app.postcard(width, height);
        app.bytes.as_ptr()
    })
}

#[no_mangle]
pub extern "C" fn state() -> *const u8 {
    say(|app| app.state().to_string())
}

#[no_mangle]
pub extern "C" fn page(scene: usize) -> *const u8 {
    say(|app| app.page(scene).to_string())
}

#[no_mangle]
pub extern "C" fn words() -> *const u8 {
    say(|app| app.words().to_string())
}

#[no_mangle]
pub extern "C" fn album() -> *const u8 {
    say(|app| app.album().to_string())
}

/// Lets `seconds` go by; the strokes of everything that moves.
#[no_mangle]
pub extern "C" fn tick(seconds: f32) -> *const f32 {
    with(|app| {
        app.tick(seconds);
        app.floats.as_ptr()
    })
}

/// The strokes of the place that stands still.
#[no_mangle]
pub extern "C" fn place(night: u32, left: f32, top: f32, right: f32, foot: f32) -> *const f32 {
    with(|app| {
        app.place(night != 0, (left, top, right, foot));
        app.floats.as_ptr()
    })
}

/// A page's picture.
#[no_mangle]
pub extern "C" fn picture(scene: usize, width: u32, height: u32) -> *const u8 {
    with(|app| {
        app.picture(scene, width, height);
        app.bytes.as_ptr()
    })
}

/// Begins a page's moving picture, with the typeface the page wrote.
#[no_mangle]
pub extern "C" fn film(scene: usize, letters: *mut u8, size: usize) {
    let letters = written(letters, size);
    with(|app| app.film(scene, letters));
}

/// Makes a little more of it; at one, the file is at `film_file`.
#[no_mangle]
pub extern "C" fn roll() -> f32 {
    with(App::roll)
}

#[no_mangle]
pub extern "C" fn film_file() -> *const u8 {
    with(|app| app.bytes.as_ptr())
}

#[no_mangle]
pub extern "C" fn listen(rate: f32, sound: u32, music: u32) {
    with(|app| app.sound.listen(rate, sound != 0, music != 0));
}

/// The next `frames` of what is heard: left and right in turn.
#[no_mangle]
pub extern "C" fn hear(frames: usize) -> *const f32 {
    with(|app| {
        app.floats.resize(frames * 2, 0.0);
        app.sound.hear(&mut app.floats);
        app.floats.as_ptr()
    })
}
