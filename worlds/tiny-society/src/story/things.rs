//! The residents' own stories and the seasons' dilemmas, and what the
//! harbour's stories leave standing in it, by the ids they take.

use super::{table, Node, Spec};
use std::sync::OnceLock;
use world_core::EntityId;

pub(crate) const STALL: EntityId = EntityId::new(410);
pub(crate) const BUNTING: EntityId = EntityId::new(411);
pub(crate) const PIER: EntityId = EntityId::new(412);
pub(crate) const LAMP: EntityId = EntityId::new(413);
pub(crate) const CRATES: EntityId = EntityId::new(414);
pub(crate) const GARDEN: EntityId = EntityId::new(415);
pub(crate) const LANTERNS: EntityId = EntityId::new(416);
pub(crate) const PENNANT: EntityId = EntityId::new(417);
pub(crate) const PARCELS: EntityId = EntityId::new(418);
pub(crate) const NETS: EntityId = EntityId::new(419);
pub(crate) const JAM: EntityId = EntityId::new(420);
pub(crate) const SHELF: EntityId = EntityId::new(421);
pub(crate) const BENCHES: EntityId = EntityId::new(422);
pub(crate) const BUCKET: EntityId = EntityId::new(423);
// What each of the first eight's own stories leaves standing.
pub(crate) const SEAL_SIGN: EntityId = EntityId::new(404);
pub(crate) const WREN: EntityId = EntityId::new(405);
pub(crate) const FINN_BENCH: EntityId = EntityId::new(406);
pub(crate) const QUESTION_BOX: EntityId = EntityId::new(407);
pub(crate) const COST_SHELF: EntityId = EntityId::new(408);
pub(crate) const FATHERS_LIGHT: EntityId = EntityId::new(409);
pub(crate) const EVENING_LAMP: EntityId = EntityId::new(424);
pub(crate) const DAWN_BENCH: EntityId = EntityId::new(425);

/// The first eight residents' own stories, each told over several days:
/// what they are asked first, one of two ways it goes on, and how it ends,
/// which leaves something standing in the harbour. One follows another by
/// marks, so a World that has run for years meets them in turn too.
pub(super) fn stories() -> Vec<Spec> {
    static TREE: OnceLock<Node> = OnceLock::new();
    table(&TREE, include_str!("../../data/stories.json"))
}

/// The choice each season of the first year brings, where either way
/// someone in the harbour goes without.
pub(super) fn dilemmas() -> Vec<Spec> {
    static TREE: OnceLock<Node> = OnceLock::new();
    table(&TREE, include_str!("../../data/dilemmas.json"))
}
