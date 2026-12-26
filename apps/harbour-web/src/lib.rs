//! The harbour in a web page. The page draws the strokes it is given and
//! says where it was touched; everything else is decided here, by the same
//! code the app runs.

// `door` is what the page calls: it hands memory across.
#![deny(unsafe_code)]

mod app;
#[allow(unsafe_code)]
mod door;
mod strokes;

pub use app::App;
