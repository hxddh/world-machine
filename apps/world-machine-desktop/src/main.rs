#![forbid(unsafe_code)]
// A release build on Windows is a windowed program: no console window opens
// beside it. Debug builds keep the console for what the app prints.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(gui)]
mod paint;
#[cfg(gui)]
mod panels;
#[cfg(gui)]
mod window;

#[cfg(gui)]
fn main() {
    // Before any thread starts: the pictures the window lets go are handed
    // back to the system, not kept by the allocator.
    world_machine_desktop::allocator::hand_back_large_blocks();
    world_machine_desktop::files::write_down_crashes();
    let Some(folder) = world_machine_desktop::platform::support_dir() else {
        eprintln!("world-machine: this computer has nowhere to keep a save");
        std::process::exit(1);
    };
    // Two of them would undo each other's days: the first one stays.
    let Some(_alone) = world_machine_desktop::files::alone(&folder) else {
        eprintln!("world-machine: it is open already");
        return;
    };
    let files = world_machine_desktop::files::Files::new(folder);
    gpui_platform::application().run(move |cx| window::open(files, cx));
}

#[cfg(not(gui))]
fn main() {
    eprintln!(
        "World Machine's window is built on a Mac, on Windows, or with --features linux-window."
    );
}
