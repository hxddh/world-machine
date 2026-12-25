//! Nobody hides anybody: people at rest kept apart from each other, from
//! thin posts on the shore, and from where errands end. Presentation only.

use super::people::*;
use super::*;

/// Tall, thin things standing in the water in front of the shore (a tide
/// board, a lamp on the point), and how far either side of each nobody
/// stands: right behind one, they would be sliced by it.
pub(super) fn posts(stage: &Stage, items: &[CanvasItem]) -> Vec<(f32, f32)> {
    posts_at(&stage.things, items, stage.front, stage.figure_h)
}

/// [`posts`] among `things`, the water's edge at `front`.
pub(super) fn posts_at(
    things: &[Spot],
    items: &[CanvasItem],
    front: f32,
    figure_h: f32,
) -> Vec<(f32, f32)> {
    things
        .iter()
        .filter(|spot| spot.y >= front - 1.0)
        .filter_map(|spot| {
            let shape = items[spot.index].shape.unwrap_or(MarkShape::Parcel);
            let tall = matches!(
                shape,
                MarkShape::Signpost | MarkShape::Lamp | MarkShape::Lantern | MarkShape::Flag
            );
            tall.then_some((spot.x, spot.w * 0.3 + figure_h * 0.25))
        })
        .collect()
}

/// Where someone who would stand at `x` stands: a step to the side of any
/// post ([`posts`]) they would stand right behind.
pub(super) fn beside_posts(posts: &[(f32, f32)], x: f32) -> f32 {
    posts.iter().fold(x, |x, (post, reach)| {
        if (x - post).abs() < *reach {
            post + reach * if x < *post { -1.0 } else { 1.0 }
        } else {
            x
        }
    })
}

/// Nobody stands right behind a thin post on the shore ([`posts`]): they
/// step to whichever side of it has the nearest open ground, a shoulder's
/// room from everyone. (Drawn, they would be moved to its side anyway,
/// whoever stood there already.)
pub(super) fn off_posts(stage: &mut Stage, snapshot: &ProjectionSnapshot, fronted: &[(f32, f32)]) {
    let ground = Ground::of(stage, snapshot);
    let posts = posts(stage, &snapshot.canvas.items);
    let fig = stage.figure_h;
    for at in 0..stage.people.len() {
        let spot = stage.people[at];
        let rooted = stage.doing.get(&spot.index).is_some_and(|what| {
            what.fixture.is_some() || what.ring.is_some() || what.stance == Some(Stance::Dancing)
        });
        if rooted || beside_posts(&posts, spot.x) == spot.x {
            continue;
        }
        // How many stand in one row about here, with them at `x`.
        let row = |x: f32| {
            let near = stage
                .people
                .iter()
                .filter(|other| (other.x - x).abs() < fig * 8.0 && other.index != spot.index)
                .map(|other| (other.x, other.y, fig * other.scale))
                .chain([(x, spot.y, fig * spot.scale)])
                .collect::<Vec<_>>();
            rows_and_overlap(&near).0
        };
        let room = fig * 0.25;
        let found = (1..=40)
            .flat_map(|step| [step, -step])
            .map(|step| spot.x + step as f32 * fig * 0.1)
            .find(|x| {
                beside_posts(&posts, *x) == *x
                    && ground.open(*x, spot.y, fig * spot.scale, usize::MAX)
                    && fronted
                        .iter()
                        .all(|(l, r)| x + room <= *l || x - room >= *r)
                    && stage
                        .people
                        .iter()
                        .all(|other| other.index == spot.index || (other.x - x).abs() >= fig * 0.62)
                    && row(*x) <= 3
            });
        match found {
            Some(x) => stage.people[at].x = x,
            // As what has no room does: they wait for the closest look.
            None => {
                stage.shown_from.insert(spot.index, ZOOM_MOST);
            }
        }
    }
}

/// The last look over a crowd: whoever still stands less than a shoulder's
/// room from somebody on their own line steps along it to the
/// nearest place that has it. Those at what they use, in a ring or dancing
/// keep their ground.
pub(super) fn elbow_room(
    stage: &mut Stage,
    snapshot: &ProjectionSnapshot,
    blocked: &[(f32, f32)],
    fronted: &[(f32, f32)],
) {
    let ground = Ground::of(stage, snapshot);
    let posts = posts(stage, &snapshot.canvas.items);
    let fig = stage.figure_h;
    let line = stage.feet + fig * 0.25;
    let near = |a: &Spot, b: &Spot, x: f32, room: f32| {
        a.index != b.index && (a.y > line) == (b.y > line) && (a.x - x).abs() < room
    };
    for at in 0..stage.people.len() {
        let spot = stage.people[at];
        let rooted = stage.doing.get(&spot.index).is_some_and(|what| {
            what.fixture.is_some()
                || what.ring.is_some()
                || what.with.is_some()
                || what.stance == Some(Stance::Dancing)
        });
        let crowded = |x: f32, room: f32| stage.people.iter().any(|it| near(it, &spot, x, room));
        let body = fig * 0.25;
        let off = |x: f32, (l, r): &(f32, f32)| x + body <= *l || x - body >= *r;
        // (Nor half into what stands in front.)
        let clear = |x: f32| spot.y > line || blocked.iter().all(|range| off(x, range));
        if rooted || (!crowded(spot.x, fig * 0.6) && clear(spot.x)) {
            continue;
        }
        let found = (1..=60)
            .flat_map(|step| [step, -step])
            .map(|step| spot.x + step as f32 * fig * 0.1)
            .find(|x| {
                !crowded(*x, fig * 0.62)
                    && beside_posts(&posts, *x) == *x
                    && ground.open(*x, spot.y, fig * spot.scale, usize::MAX)
                    && clear(*x)
                    && fronted.iter().all(|range| off(*x, range))
            });
        if let Some(x) = found {
            stage.people[at].x = x;
        }
    }
}

/// Nobody's errand ends right behind or before someone standing where it
/// takes them, nor where another's ends: they stop short of it, a stride at
/// a time, or stay where they are when there is no room. Asked once
/// everyone stands where they will.
pub(super) fn errands_clear(stage: &mut Stage, snapshot: &ProjectionSnapshot) {
    let fig = stage.figure_h;
    let footprints = footprints(stage, snapshot);
    let mut ends = Vec::<(f32, f32)>::new();
    for spot in &stage.people {
        let Some(what) = stage.doing.get_mut(&spot.index) else {
            continue;
        };
        let Some(errand) = what.errand.as_mut() else {
            continue;
        };
        // Where they really get to, short of any building in their way.
        let to = kept_out(&footprints, spot.x, errand.to, spot.y, fig * 0.2);
        let way = to - spot.x;
        let free = |x: f32| {
            let near = |(ox, oy): (f32, f32)| {
                (ox - x).abs() < fig * 0.5 && (oy - spot.y).abs() < fig * 0.6
            };
            stage
                .people
                .iter()
                .all(|other| other.index == spot.index || !near((other.x, other.y)))
                && ends.iter().all(|end| !near(*end))
        };
        let end = (0..12)
            .map(|step| to - way.signum() * step as f32 * fig * 0.25)
            // Still far enough to be seen to go.
            .take_while(|x| (x - spot.x) * way.signum() > fig)
            .find(|x| free(*x));
        match end {
            Some(x) => {
                errand.to = x;
                ends.push((x, spot.y));
            }
            None => what.errand = None,
        }
    }
}

/// Nobody stands right behind someone else, hidden by them (v0.30 S1c: at
/// rest two at one spot, a step apart in depth, read as one body): whoever
/// stands further back of two closer than half a body across and a little
/// over half a person in depth steps aside to the nearest spot clear of
/// everyone at their depth, of what stands on the line (`blocked`, behind
/// its line) and of the doors of what stands in front (`fronted`). Those
/// `fixed` (at what they use: a bench, a ring, a stall) stay, and count
/// first.
pub(super) fn unstack(
    people: &mut [Spot],
    (figure_h, feet, width, reach): (f32, f32, f32, i32),
    blocked: &[(f32, f32)],
    fronted: &[(f32, f32)],
    fixed: &dyn Fn(usize) -> bool,
) {
    // Hidden: closer across than half a body. Where they step to: a
    // shoulder's room from everyone if there is any, else half a body.
    let (across, roomy, deep) = (figure_h * 0.45, figure_h * 0.6, figure_h * 0.6);
    let room = figure_h * 0.25;
    let mut order = (0..people.len()).collect::<Vec<_>>();
    // The fixed first, then the nearest: they keep their spots.
    order.sort_by(|a, b| {
        fixed(people[*b].index)
            .cmp(&fixed(people[*a].index))
            .then(people[*b].y.total_cmp(&people[*a].y))
            .then(people[*a].index.cmp(&people[*b].index))
    });
    let mut placed: Vec<usize> = Vec::new();
    for at in order {
        let spot = people[at];
        let hidden = |x: f32| {
            placed.iter().any(|other| {
                let other = &people[*other];
                (other.x - x).abs() < across && (other.y - spot.y).abs() < deep
            })
        };
        if !fixed(spot.index) && hidden(spot.x) {
            // Where they step to, they hide nobody either.
            let clear = |x: f32, apart: f32| {
                people.iter().enumerate().all(|(other, them)| {
                    other == at || (them.x - x).abs() >= apart || (them.y - spot.y).abs() >= deep
                })
            };
            let open = |x: f32, apart: f32| {
                let off = |(l, r): &(f32, f32)| x + room <= *l || x - room >= *r;
                x > room
                    && x < width - room
                    && clear(x, apart)
                    && (spot.y > feet + figure_h * 0.3 || blocked.iter().all(off))
                    && fronted.iter().all(off)
            };
            let step_to = |apart: f32| {
                (1..=reach)
                    .flat_map(|step| [step, -step])
                    .map(|step| spot.x + step as f32 * figure_h * 0.1)
                    .find(|x| open(*x, apart))
            };
            if let Some(x) = step_to(roomy).or_else(|| step_to(across)) {
                people[at].x = x;
            } else {
                // No room along: a step nearer, in front of what stands on
                // the feet, where nobody is hidden either.
                let y = feet + figure_h * 0.45;
                let free = |x: f32| {
                    let off = |(l, r): &(f32, f32)| x + room <= *l || x - room >= *r;
                    x > room
                        && x < width - room
                        && fronted.iter().all(off)
                        && people.iter().enumerate().all(|(other, them)| {
                            other == at
                                || (them.x - x).abs() >= across
                                || (them.y - y).abs() >= deep
                        })
                };
                if let Some(x) = (0..=reach)
                    .flat_map(|step| [step, -step])
                    .map(|step| spot.x + step as f32 * figure_h * 0.1)
                    .find(|x| free(*x))
                {
                    let moved = &mut people[at];
                    moved.x = x;
                    moved.y = y;
                    moved.scale = 1.0 + (y - feet) / figure_h * 0.35;
                }
            }
        }
        placed.push(at);
    }
}
