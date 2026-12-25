//! The streets of a town on a hill (2.1): where everything the Pack laid
//! out along the panorama stands, so that an old town still reads as
//! streets and not as a heap.
//!
//! The Pack gives each place a point along the panorama and one of its
//! rows. Read literally, a town of eighty works came out as four rows of
//! four sizes, each house behind or over another. Here the hill has two
//! streets: the upper one on its terrace, behind the wall, and the front
//! one below it, where the plots are. On each street everything of a kind
//! is the same size, stands on the street's own line with a gap between
//! it and its neighbours, and small things stand beside a building rather
//! than out by themselves. What the player built and the plots they may
//! build on stand exactly where the World has them, and everything else
//! gives way to those: nothing hides more than about a third of a building
//! or its door, and a work in its scaffolding stands clear of the houses
//! behind it.
//!
//! What stands where is worked out from the first of the town to the
//! last, so a house keeps its place when another is built. Only where
//! things are drawn is settled here; the World knows nothing of it.

use super::*;
use std::collections::BTreeMap;
use world_projection::{CanvasItem, CanvasItemKind};

/// The upper street's row and the front one's, as a Pack's rows
/// ([`ROWS`]).
pub(super) const UPPER: f32 = 0.38;
pub(super) const FRONT_STREET: f32 = 0.68;
/// Where the waterfront begins, below both streets: what stands there and at the
/// water's edge is the composition pass's to place.
pub(super) const WATERFRONT: f32 = 0.72;

/// The most of a building's front that may be hidden by what stands
/// nearer.
const HIDDEN_MOST: f32 = 0.34;

/// Something to stand, as the plan sees it: how wide and tall it is, and
/// the line its foot is on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Size {
    pub w: f32,
    pub h: f32,
    pub foot: f32,
}

/// Something standing: its middle, its size and its street.
#[derive(Clone, Copy, Debug)]
struct Stood {
    x: f32,
    size: Size,
    row: i32,
    building: bool,
    /// In scaffolding, not yet what it will be.
    site: bool,
    /// Scaffolding stands here, the town's or the player's: the houses
    /// behind keep off it.
    raised: bool,
}

impl Stood {
    fn left(&self) -> f32 {
        self.x - self.size.w / 2.0
    }
    fn right(&self) -> f32 {
        self.x + self.size.w / 2.0
    }
    fn top(&self) -> f32 {
        self.size.foot - self.size.h
    }
    /// How far across the two overlap.
    fn across(&self, other: &Stood) -> f32 {
        (self.right().min(other.right()) - self.left().max(other.left())).max(0.0)
    }
    /// The share of this one `nearer` hides, and whether its door is
    /// behind it: the middle of its front, down by its foot.
    fn behind(&self, nearer: &Stood) -> (f32, bool) {
        if nearer.size.foot <= self.size.foot + 1.0 {
            return (0.0, false);
        }
        let down = (self.size.foot - nearer.top()).clamp(0.0, self.size.h);
        let share = self.across(nearer) * down / (self.size.w * self.size.h).max(1.0);
        let door = Stood {
            size: Size {
                w: self.size.w * 0.3,
                ..self.size
            },
            ..*self
        };
        let shut = down > self.size.h * 0.2 && door.across(nearer) > door.size.w * 0.34;
        (share, shut)
    }
}

/// The gap two neighbours keep, for people `1.0` tall: a passage between
/// two houses, more beside anything smaller, so each still shows by itself
/// from as far out as the camera goes.
fn gap_between(a: &Stood, b: &Stood) -> f32 {
    if a.building && b.building {
        0.2
    } else {
        0.37
    }
}

/// Everything standing so far.
struct Street<'a> {
    stood: Vec<Stood>,
    /// How much of the gaps between neighbours is kept: all of it, or less
    /// for the last things into a full town.
    ease: f32,
    width: f32,
    p: f32,
    /// How big something is in a row.
    size: &'a dyn Fn(usize, f32) -> Size,
}

fn key(row: f32) -> i32 {
    (row * 100.0).round() as i32
}

impl Street<'_> {
    /// Whether `new` has room where it is: a gap to its neighbours on its
    /// street, and nothing hidden that should be seen.
    fn takes(&self, new: &Stood) -> bool {
        let gap = |other: &Stood| self.p * self.ease * gap_between(new, other);
        if new.left() < 0.0 || new.right() > self.width {
            return false;
        }
        let hidden = |of: &Stood, extra: Option<&Stood>| {
            let mut all = 0.0;
            for other in self.stood.iter().chain(extra) {
                let (share, shut) = of.behind(other);
                if shut && share > 0.0 {
                    return true;
                }
                all += share;
            }
            all > HIDDEN_MOST
        };
        for other in &self.stood {
            if other.row == new.row {
                if other.across(new) > 0.0
                    || (other.left() - new.right()).max(new.left() - other.right()) < gap(other)
                {
                    return false;
                }
                continue;
            }
            // Things are painted over the buildings, so none stands behind
            // one that is nearer.
            let (back, front) = if new.size.foot < other.size.foot {
                (new, other)
            } else {
                (other, new)
            };
            if !back.building
                && (front.building || front.site)
                && back.size.foot < front.size.foot - 1.0
                && back.size.foot > front.top()
                && back.across(front) > 0.0
            {
                return false;
            }
            // Scaffolding with a house's foot just over its top reads as a
            // house built on the scaffolding: they stand apart.
            let (site, house) = match (new.raised, other.raised) {
                (true, _) => (new, other),
                (_, true) => (other, new),
                _ => continue,
            };
            if house.building
                && !house.raised
                && house.size.foot < site.size.foot
                && house.size.foot > site.top() - self.p * 0.8
                && (site.x - house.x).abs() < (site.size.w + house.size.w) / 2.0 + self.p * 0.3
            {
                return false;
            }
        }
        if new.building && hidden(new, None) {
            return false;
        }
        // A bush in front of a doorstep hides nothing; a stall does.
        (!new.building && new.size.h < self.p * 0.8)
            || !self
                .stood
                .iter()
                .filter(|other| other.building && !other.site)
                .any(|other| other.behind(new).0 > 0.0 && hidden(other, Some(new)))
    }

    /// The nearest place to `x` that takes `index` in `row`, no further
    /// than `reach`.
    fn nearest(
        &self,
        index: usize,
        (x, row): (f32, f32),
        (building, site): (bool, bool),
        reach: f32,
    ) -> Option<Stood> {
        let at = |x: f32| Stood {
            x,
            size: (self.size)(index, row),
            row: key(row),
            building,
            site,
            raised: site,
        };
        // Beside something first, the nearest side of it that is free: a
        // small thing keeps to its building, and houses close up into a
        // street rather than leaving gaps nothing fits.
        let half = (self.size)(index, row).w / 2.0;
        let near = |a: &Stood, b: &Stood| (a.x - x).abs().total_cmp(&(b.x - x).abs());
        let beside = self
            .stood
            .iter()
            .filter(|other| other.row == key(row) && (other.building || building))
            .flat_map(|other| {
                let gap = self.p * (self.ease * gap_between(&at(x), other) + 0.01);
                [other.left() - gap - half, other.right() + gap + half]
            })
            .filter(|at| (at - x).abs() <= reach)
            .map(at)
            .filter(|new| self.takes(new))
            .min_by(near);
        let step = self.p * 0.1;
        let open = (0..=(reach / step) as i32)
            .flat_map(|n| [n as f32 * step, n as f32 * -step])
            .map(|dx| at(x + dx))
            .find(|new| self.takes(new));
        match (beside, open) {
            (Some(beside), Some(open)) => {
                // Out in the open only where it is much nearer.
                let further = (beside.x - x).abs() - (open.x - x).abs();
                Some(if further <= self.p * if building { 0.9 } else { 2.5 } {
                    beside
                } else {
                    open
                })
            }
            (beside, open) => beside.or(open),
        }
    }
}

/// Where everything of `slots` (item: point along the stage) stands, each
/// moved along its street to where there is room, and the row it stands in
/// where that is not the one it had; and which of them found room. (The
/// rest are left to the composition pass.) `row_of` is the Pack's row for it and
/// `size` how big it is in a row; `plots` are the plots the World offers,
/// in stage pixels across.
pub(super) fn settle(
    items: &[CanvasItem],
    slots: &mut BTreeMap<usize, f32>,
    row_of: &dyn Fn(usize) -> f32,
    size: &dyn Fn(usize, f32) -> Size,
    plots: &[(f32, Size)],
    ahead: &[(Spot, bool, f32)],
    (width, view_w, p): (f32, f32, f32),
) -> (BTreeMap<usize, f32>, BTreeSet<usize>) {
    let mut rows = BTreeMap::new();
    let mut settled = BTreeSet::new();
    let mut street = Street {
        stood: Vec::new(),
        ease: 1.0,
        width,
        p,
        size,
    };
    // What the player built, and the plots still to be built on, which are
    // kept as clear as if something stood there already.
    for (x, size) in plots {
        street.stood.push(Stood {
            x: *x,
            size: *size,
            row: key(FRONT_STREET),
            building: true,
            site: false,
            raised: false,
        });
    }
    // And what stands along the waterfront and at the water's edge already, which
    // the houses behind it look out over.
    for (spot, building, h) in ahead {
        street.stood.push(Stood {
            x: spot.x,
            size: Size {
                w: spot.w,
                h: *h,
                foot: spot.y,
            },
            row: key(WATERFRONT),
            building: *building,
            site: false,
            raised: false,
        });
    }
    let place = |index: usize| items[index].kind == CanvasItemKind::Place;
    let theirs = |index: usize| items[index].variant.is_some();
    let site = |index: usize| items[index].going_up() && !theirs(index);
    for (index, x) in slots.iter().filter(|(index, _)| theirs(**index)) {
        // (Over its own plot, if the World still lists that.)
        street
            .stood
            .retain(|other| (other.x - x).abs() > 1.0 || other.row != key(FRONT_STREET));
        street.stood.push(Stood {
            x: *x,
            size: size(*index, row_of(*index)),
            row: key(row_of(*index)),
            building: place(*index),
            site: false,
            raised: items[*index].going_up(),
        });
    }
    // Then the places the World began with, its homes, and the town's
    // works as they were built; small things after the buildings they
    // stand by, and what is still going up last, where there is room.
    let asked = slots.clone();
    let before = street.stood.len();
    // Whatever found no room, which goes before its like the next time.
    let mut first = BTreeSet::new();
    for _ in 0..4 {
        street.stood.truncate(before);
        rows.clear();
        settled.clear();
        let mut order = asked
            .keys()
            .copied()
            .filter(|index| !theirs(*index) && items[*index].shape != Some(MarkShape::Boat))
            .filter(|index| row_of(*index) < WATERFRONT)
            .collect::<Vec<_>>();
        order.sort_by_key(|index| {
            let class = match (site(*index), place(*index)) {
                (true, _) => 2,
                (_, true) => 0,
                _ => 1,
            };
            let built = items[*index].built.unwrap_or_default();
            (class, !first.contains(index), built, *index)
        });
        let mut out = Vec::new();
        for index in order {
            let (asked, own) = (asked[&index], row_of(index));
            let kind = (place(index), site(index));
            // Its own street, near where the World has it, then the other;
            // only then further off.
            let streets = if own >= 0.55 {
                [FRONT_STREET, UPPER]
            } else {
                [UPPER, FRONT_STREET]
            };
            let found = [(1.0, view_w * 0.5), (1.0, width), (0.4, width)]
                .into_iter()
                .find_map(|(ease, reach)| {
                    street.ease = ease;
                    streets
                        .iter()
                        .find_map(|to| street.nearest(index, (asked, *to), kind, reach))
                });
            let Some(stood) = found else {
                out.push(index);
                continue;
            };
            settled.insert(index);
            slots.insert(index, stood.x);
            if stood.row != key(own) {
                rows.insert(index, stood.row as f32 / 100.0);
            }
            street.stood.push(stood);
        }
        let known = first.len();
        first.extend(out);
        if first.len() == known {
            break;
        }
    }
    (rows, settled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::golden::town_on;

    /// Every building as the stage draws it, from its first day to its
    /// third year: left, top, right, foot, index.
    fn drawn(snapshot: &ProjectionSnapshot, stage: &Stage) -> Vec<(f32, f32, f32, f32, usize)> {
        stage
            .buildings
            .iter()
            .map(|spot| {
                let (w, h) = building_size(stage, snapshot, spot, art::Setting::default());
                (
                    spot.x - w / 2.0,
                    spot.y - h,
                    spot.x + w / 2.0,
                    spot.y,
                    spot.index,
                )
            })
            .collect()
    }

    /// The streets of a town, young and old: buildings keep to a few
    /// lines, never touch on one, and none is more than about a third
    /// behind the nearer ones.
    #[test]
    fn a_town_stands_in_streets_from_its_first_day_to_its_third_year() {
        for day in [1, 163, 358, 1082] {
            let snapshot = town_on(day);
            for width in [1100.0, 1440.0] {
                let stage = stage_at(&snapshot, width, 848.0, Clock::at(12));
                let all = drawn(&snapshot, &stage);
                let mut lines = all.iter().map(|b| b.3.round() as i32).collect::<Vec<_>>();
                lines.sort_unstable();
                lines.dedup();
                assert!(lines.len() <= 4, "day {day}: buildings on lines {lines:?}");
                for a in &all {
                    let mut hidden = 0.0;
                    for b in all.iter().filter(|b| b.4 != a.4) {
                        let across = (a.2.min(b.2) - a.0.max(b.0)).max(0.0);
                        if (a.3 - b.3).abs() < 1.0 {
                            assert!(
                                across <= 0.5,
                                "day {day} {width}: {} and {} touch",
                                a.4,
                                b.4
                            );
                        } else if b.3 > a.3 {
                            hidden += across * (a.3 - b.1).clamp(0.0, a.3 - a.1);
                        }
                    }
                    let share = hidden / ((a.2 - a.0) * (a.3 - a.1)).max(1.0);
                    assert!(
                        share <= HIDDEN_MOST + 0.04,
                        "day {day} {width}: {share:.2} of {} is hidden",
                        snapshot.canvas.items[a.4].label
                    );
                }
            }
        }
    }

    /// Scaffolding never has a house's foot just over it, as if the house
    /// were built on top.
    #[test]
    fn scaffolding_stands_clear_of_the_houses_behind_it() {
        let day_1 = town_on(1);
        let mut house = day_1
            .canvas
            .items
            .iter()
            .find(|item| item.kind == CanvasItemKind::Place)
            .expect("a place")
            .clone();
        house.variant = None;
        // The town's own works, and the player's.
        for variant in [None, Some(Default::default())] {
            let site = CanvasItem {
                art: Some("scaffold".into()),
                variant,
                ..house.clone()
            };
            let items = vec![house.clone(), house.clone(), site];
            assert!(items[2].going_up());
            let mut slots = BTreeMap::from([(0, 300.0), (1, 420.0), (2, 360.0)]);
            let rows = |index: usize| if index == 2 { FRONT_STREET } else { UPPER };
            let size = |_: usize, row: f32| Size {
                w: 90.0,
                h: 100.0,
                foot: if row == FRONT_STREET { 560.0 } else { 440.0 },
            };
            settle(
                &items,
                &mut slots,
                &rows,
                &size,
                &[],
                &[],
                (2000.0, 1000.0, 40.0),
            );
            for house in [0, 1] {
                assert!((slots[&house] - slots[&2]).abs() >= 90.0, "{slots:?}");
            }
        }
    }
}
