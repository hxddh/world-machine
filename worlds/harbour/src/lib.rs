//! The harbour. Each day the tide brings three things; the player puts one
//! of them somewhere, and something happens.
//!
//! [`Harbour`] is the World: actions, events and state in `world-core`, and
//! nothing about how any of it looks. [`script`] holds the little scenes,
//! written one move to a line in `scenes/*.txt`, and [`play`] turns one into
//! a [`play::Timeline`] that can be read at any moment. A scene seen once is
//! kept as a page of the album, and is played again from that page alone.

#![forbid(unsafe_code)]

pub mod cast;
pub mod chain;
mod marks;
pub mod play;
pub mod rules;
pub mod script;
#[cfg(test)]
mod tests;
mod words;

pub use cast::{Actor, Spot, Thing, SPOTS, THINGS};
pub use rules::{season, Harbour, HarbourError, Invite, Page, DAYS};
pub use script::{scenes, small_talk, talk, Scene};
pub use words::{Tongue, Words};
