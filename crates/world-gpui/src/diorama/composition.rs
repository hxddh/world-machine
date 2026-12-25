//! The composition pass (moved out of `scene`): what stands where in each
//! of a Pack's rows so nothing stands on anything else, and what waits for
//! a closer look.

use super::*;
use std::collections::BTreeMap;
use world_projection::{CanvasItem, CanvasItemKind};

/// How far apart, on screen, two neighbours in a row must stand for both
/// to show: closer, the lesser waits for the camera to come nearer.
pub(super) const ELBOW_ROOM: f32 = 6.0;
/// The least a thing is drawn across, on screen: smaller, it is left for
/// a closer look.
pub(super) const LEAST_SEEN: f32 = 12.0;

/// The composition pass: sees that nothing stands on anything else, and
/// what cannot stand clear waits for a closer look. In each of the Pack's
/// rows (`rows`, by item) what matters most is placed first (what the
/// player built on a plot, then places, then the works of the town, then
/// the rest), each as wide as it can be up to its own width, never into
/// what is already there. A thing that does not fit steps aside to the
/// nearest room in its row; a thing in front of nothing nearer stands
/// clear of every nearer building too, since things are drawn over the
/// buildings. What fits only barely shows from the zoom where the gap
/// reads ([`ELBOW_ROOM`]), and what is too small to see shows once it is
/// big enough ([`LEAST_SEEN`]). Returns the least zoom for each item held
/// back. What the plan of a town on a hill has `settled` stands where that
/// put it, and the rest finds room round it; and nothing tall on the front
/// stands in front of one of the `doors` (where, and half how wide) if
/// there is room to one side.
pub(super) fn compose(
    items: &[CanvasItem],
    buildings: &mut [Spot],
    things: &mut [Spot],
    rows: &BTreeMap<usize, i32>,
    (width, front): (f32, f32),
    (building_h, figure_h): (f32, f32),
    (settled, doors): (&BTreeSet<usize>, &[(f32, f32)]),
) -> BTreeMap<usize, f32> {
    let gap = figure_h * 0.12;
    let rank = |index: usize| {
        let item = &items[index];
        match (item.variant.is_some(), item.kind == CanvasItemKind::Place) {
            (true, _) => 0,
            (false, true) => 1,
            _ if item.built.is_some() => 2,
            _ => 3,
        }
    };
    let tall = |spot: &Spot, place: bool| {
        if place {
            building_h
                * spot.scale
                * match items[spot.index].shape.unwrap_or_default() {
                    MarkShape::Bridge => 0.7,
                    MarkShape::Tower => 1.2,
                    MarkShape::Dome | MarkShape::Tree => 0.8,
                    _ => 1.0,
                }
        } else {
            spot.w * 1.1
        }
    };
    // Everything placed so far: row, x, width, the top and foot of its box,
    // and whether it is a building.
    struct Placed {
        row: i32,
        x: f32,
        w: f32,
        top: f32,
        foot: f32,
        building: bool,
    }
    let mut placed: Vec<Placed> = Vec::new();
    let mut shown_from = BTreeMap::<usize, f32>::new();
    // What came forward to the front, and so stands in its row now.
    let mut forward_rows = BTreeMap::<usize, i32>::new();
    // The room left at `x` in `row` for something `foot` deep and as tall
    // as `top` reaches: as wide as it may be, and whether a nearer
    // building stands in its way.
    let room = |placed: &[Placed], row: i32, x: f32, w: f32, top: f32, foot: f32, thing: bool| {
        let mut widest = f32::MAX;
        for other in placed {
            if other.row == row {
                widest = widest.min(2.0 * ((x - other.x).abs() - other.w / 2.0 - gap));
            } else if thing
                && other.building
                && other.foot > foot + 1.0
                && (x - other.x).abs() < (w + other.w) / 2.0
                && other.top < foot
                && top < other.foot
            {
                return -1.0;
            }
        }
        widest
    };
    // Whether a building standing in the box `(x, w, top, foot)` would
    // leave any building (itself, or one behind it) more than half hidden
    // behind nearer ones.
    let veils = |placed: &[Placed], (x, w, top, foot): (f32, f32, f32, f32)| {
        let hidden = |x: f32, w: f32, top: f32, foot: f32, extra: Option<(f32, f32, f32, f32)>| {
            let area = (w * (foot - top)).max(1.0);
            let cover = |ox: f32, ow: f32, otop: f32, ofoot: f32| {
                if ofoot <= foot + 1.0 {
                    return 0.0;
                }
                let across =
                    ((x + w / 2.0).min(ox + ow / 2.0) - (x - w / 2.0).max(ox - ow / 2.0)).max(0.0);
                let down = (foot.min(ofoot) - top.max(otop)).max(0.0);
                across * down
            };
            let mut covered = placed
                .iter()
                .filter(|other| other.building)
                .map(|other| cover(other.x, other.w, other.top, other.foot))
                .sum::<f32>();
            if let Some((ox, ow, otop, ofoot)) = extra {
                covered += cover(ox, ow, otop, ofoot);
            }
            covered > area * 0.5
        };
        hidden(x, w, top, foot, None)
            || placed
                .iter()
                .filter(|other| other.building && other.foot < foot - 1.0)
                .any(|other| {
                    hidden(
                        other.x,
                        other.w,
                        other.top,
                        other.foot,
                        Some((x, w, top, foot)),
                    )
                })
    };
    // A work of the town's may step aside for another building; what the
    // player built, a place the World began with and a home stand where
    // they are.
    let movable = |building: bool, index: usize| {
        building && items[index].variant.is_none() && items[index].built.is_some()
    };
    // A work going up stands in scaffolding on a site of its own: never
    // over anything already standing, in any row (the art bible's §7;
    // v0.29 round 2's scaffolding over the net store and over a stall).
    // It is sited last, where there is room, and stands as a building for
    // whatever comes after.
    let going_up =
        |building: bool, index: usize| !building && rank(index) != 0 && items[index].going_up();
    let site_clear = |placed: &[Placed], x: f32, w: f32, top: f32, foot: f32| {
        !placed.iter().any(|other| {
            (x - other.x).abs() < (w + other.w) / 2.0 + gap && top < other.foot && other.top < foot
        })
    };
    // What the player built and the places first, where they stand; then
    // the town's works and everything else, each where there is room.
    let mut order = buildings
        .iter()
        .map(|spot| (true, spot.index))
        .chain(things.iter().map(|spot| (false, spot.index)))
        .collect::<Vec<_>>();
    order.sort_by_key(|(building, index)| {
        let key = match (*building, movable(*building, *index), rank(*index)) {
            (_, _, 0) => 0,
            // The town's plan found it its place: it stands there.
            _ if settled.contains(index) => 1,
            (true, false, _) => 1,
            // What the player put where they chose stands there first.
            (false, ..) if items[*index].spot.is_some() => 1,
            (true, true, _) => 2,
            _ if going_up(*building, *index) => 9,
            (false, _, rank) => 2 + rank,
        };
        (key, *index)
    });
    for (building, index) in order {
        let list: &[Spot] = if building { buildings } else { things };
        let Some(position) = list.iter().position(|spot| spot.index == index) else {
            continue;
        };
        let spot = if building {
            buildings[position]
        } else {
            things[position]
        };
        let row = rows.get(&index).copied().unwrap_or_default();
        let nominal = spot.w;
        let h = tall(&spot, building);
        if settled.contains(&index) {
            placed.push(Placed {
                row,
                x: spot.x,
                w: nominal,
                top: spot.y - h,
                foot: spot.y,
                building: building || going_up(building, index),
            });
            continue;
        }
        let fixed = (building && !movable(building, index))
            || rank(index) == 0
            || (!building && items[index].spot.is_some());
        // A building that may step aside never stands in front of a thing
        // already placed behind it (what the player built on a plot).
        let hides_a_thing = |x: f32| {
            placed.iter().any(|other| {
                !other.building
                    && other.foot < spot.y - 1.0
                    && (x - other.x).abs() < (nominal + other.w) / 2.0
                    && other.top < spot.y
                    && spot.y - h < other.foot
            })
        };
        let site = going_up(building, index);
        let room_at = |x: f32| {
            if building
                && !fixed
                && (veils(&placed, (x, nominal, spot.y - h, spot.y)) || hides_a_thing(x))
            {
                return -1.0;
            }
            if site && !site_clear(&placed, x, nominal, spot.y - h, spot.y) {
                return -1.0;
            }
            room(&placed, row, x, nominal, spot.y - h, spot.y, !building)
                .min(2.0 * x.min(width - x))
        };
        let shuts = |x: f32| {
            !building
                && nominal > figure_h * 0.8
                && doors
                    .iter()
                    .any(|(door, half)| (door - x).abs() < half + nominal * 0.4)
        };
        let mut x = spot.x;
        let mut w = nominal.min(room_at(x));
        let aside = (1..=30)
            .flat_map(|step| [step as f32, -step as f32])
            .map(|step| spot.x + step * figure_h * 0.15)
            .find(|x| !shuts(*x) && room_at(*x) >= nominal * 0.9)
            .filter(|_| shuts(x) && !fixed);
        if let Some(aside) = aside {
            x = aside;
            w = nominal.min(room_at(x));
        } else if w < nominal * 0.75 && !fixed {
            // Step aside to the nearest room in the row: a thing as far as
            // about four people wide, so it keeps to its own ground.
            let nudge = nominal * 0.1;
            let steps = if building {
                16
            } else {
                ((figure_h * 4.0 / nudge.max(1.0)) as i32).clamp(16, 60)
            };
            if let Some(better) = (1..=steps)
                .flat_map(|step| [step, -step])
                .map(|step| spot.x + step as f32 * nudge)
                .find(|x| room_at(*x) >= nominal * 0.9)
            {
                x = better;
                w = nominal.min(room_at(x));
            }
        }
        if w < nominal * 0.6 {
            if building {
                // A building never goes: with no room anywhere near, it
                // stands where it was put, as narrow as it must.
                x = spot.x;
                w = room(&placed, row, x, nominal, spot.y - h, spot.y, false)
                    .min(nominal)
                    .max(nominal * 0.5);
            } else if site && ((WATER_KEY..1000).contains(&row) || row < QUAY_ROW - 6) {
                // A site with no room anywhere near in its row waits off
                // the scene rather than go up over something standing.
                shown_from.insert(index, f32::INFINITY);
                continue;
            } else if fixed || (WATER_KEY..1000).contains(&row) || row < QUAY_ROW - 6 {
                // What the player built, a place, what stands on the
                // water line and what stands back in the town stay in
                // their row, as narrow as they must: a pier never comes
                // ashore and a duck pond never comes down to the front.
                w = w.max(nominal * 0.5);
            } else {
                // No room in its row: it comes forward onto the front, full
                // size, to the nearest room there.
                let full = nominal / spot.scale.max(0.1);
                let quay_room = |x: f32| {
                    let (top, foot) = (front - full * 1.1, front);
                    if site && !site_clear(&placed, x, full, top, foot) {
                        return -1.0;
                    }
                    room(&placed, QUAY_ROW, x, full, top, foot, true).min(2.0 * x.min(width - x))
                };
                let nudge = full * 0.1;
                let Some(forward) = (0..=120)
                    .flat_map(|step| [step, -step])
                    .map(|step| spot.x + step as f32 * nudge)
                    .find(|x| quay_room(*x) >= full * 0.9)
                else {
                    shown_from.insert(index, f32::INFINITY);
                    continue;
                };
                let list: &mut [Spot] = things;
                list[position] = Spot {
                    x: forward,
                    y: front,
                    w: full.min(quay_room(forward)),
                    scale: 1.0,
                    ..spot
                };
                let moved = list[position];
                placed.push(Placed {
                    row: QUAY_ROW,
                    x: moved.x,
                    w: moved.w,
                    top: front - moved.w * 1.1,
                    foot: front,
                    building: site,
                });
                forward_rows.insert(index, QUAY_ROW);
                continue;
            }
        }
        let list: &mut [Spot] = if building { buildings } else { things };
        list[position].x = x;
        list[position].w = w;
        placed.push(Placed {
            row,
            x,
            w,
            top: spot.y - tall(&list[position], building),
            foot: spot.y,
            building: building || site,
        });
    }
    // What stands only just clear of a neighbour in its row shows from the
    // zoom where the gap between them reads; the lesser of the two waits.
    let mut by_row = BTreeMap::<i32, Vec<(f32, f32, usize)>>::new();
    for spot in buildings.iter().chain(things.iter()) {
        if shown_from.contains_key(&spot.index) {
            continue;
        }
        by_row
            .entry(
                forward_rows
                    .get(&spot.index)
                    .or(rows.get(&spot.index))
                    .copied()
                    .unwrap_or_default(),
            )
            .or_default()
            .push((spot.x, spot.w, spot.index));
    }
    for members in by_row.values_mut() {
        members.sort_by(|a, b| a.0.total_cmp(&b.0));
        for pair in members.windows(2) {
            let ((x0, w0, i0), (x1, w1, i1)) = (pair[0], pair[1]);
            let between = (x1 - x0) - (w0 + w1) / 2.0;
            let lesser = if (rank(i0), i0) > (rank(i1), i1) {
                i0
            } else {
                i1
            };
            if rank(lesser) == 0 || items[lesser].kind == CanvasItemKind::Place {
                continue;
            }
            let least = ELBOW_ROOM / between.max(0.01);
            if least > 0.3 {
                let entry = shown_from.entry(lesser).or_insert(0.0);
                *entry = entry.max(least);
            }
        }
    }
    for spot in things.iter() {
        if rank(spot.index) == 0 {
            continue;
        }
        let least = LEAST_SEEN / spot.w.max(0.01);
        if least > 0.3 {
            let entry = shown_from.entry(spot.index).or_insert(0.0);
            *entry = entry.max(least);
        }
    }
    shown_from
}
