//! Which looks a window's living stage wants, in what order it bakes them,
//! and which it keeps (moved out of `stage_view`, which may not grow): each
//! look a want asks for, the look standing in for one not ready, and always
//! one look of the whole place.

use super::living_stage::Light;
use super::stage_view::{
    choose, level_for, Held, Variant, Want, SPANNED_FROM, SPAN_LEAD, SPAN_REACH,
};
use super::Camera;

/// Which of `held` a window keeps: each look a want asks for (ready or on
/// its way to the display), and while one the frame shows is not ready,
/// the look standing in for it: for the camera's own (the first), and for
/// any other of a level baked whole. (v0.30 S1c: a close level's light
/// fading in stands in with whatever stands in for the first, rather than
/// keeping a close look of its own; a look baked ahead stands in for
/// nothing. Four close looks at once were more pixels than the budget.)
///
/// And always one ready look of the whole place, if one is held (1.0 P5:
/// the soak's unpainted frames). When the World changed (a day passed),
/// its old whole look answered nothing and was let go while the new one
/// waited behind the camera's own close look; a zoom out then found no
/// look covering what the camera saw, and showed nothing for 100-450 ms.
/// The whole look kept is the nearest the first want: its light, its
/// World, then the softest level (the least pixels).
///
/// Everything else is let go.
pub fn keep(held: &[Held], wants: &[Want]) -> Vec<bool> {
    let mut keep = vec![false; held.len()];
    for (nth, want) in wants.iter().enumerate() {
        if let Some(at) = held.iter().position(|held| held.answers(want)) {
            keep[at] = true;
            if held[at].ready {
                continue;
            }
        }
        if !want.shown || (nth > 0 && want.level >= SPANNED_FROM) {
            continue;
        }
        if let Some(at) = choose(held, want) {
            keep[at] = true;
        }
    }
    let of_all = |held: &Held| held.span.is_none() && held.variant == Variant::Main;
    let whole = |held: &Held| held.ready && of_all(held);
    let kept_whole = held
        .iter()
        .zip(&keep)
        .any(|(held, kept)| *kept && whole(held));
    if let (false, Some(first)) = (kept_whole, wants.first()) {
        if let Some((at, _)) = held
            .iter()
            .enumerate()
            // (One on its way to the display when none is there yet.)
            .filter(|(_, held)| of_all(held))
            .min_by_key(|(_, held)| {
                (
                    !held.ready,
                    held.light != first.light,
                    held.key != first.key,
                    held.level,
                )
            })
        {
            keep[at] = true;
        }
    }
    keep
}

/// The next look to bake, if none is baking: the first wanted that is
/// not held. With nothing at all to show yet for the first want, its
/// level baked whole comes first, being quicker to bake than a close one.
/// And before anything is baked ahead, all of the place soft, if no look
/// held is of all of it: wherever the camera is sent next, something of
/// the place is there to show.
pub fn next_bake(held: &[Held], baking: bool, wants: &[Want]) -> Option<Want> {
    if baking {
        return None;
    }
    if let Some(first) = wants.first() {
        let whole = Want { level: 0, ..*first };
        if first.level > 0
            && choose(held, first).is_none()
            && !held.iter().any(|held| held.answers(&whole))
        {
            return Some(whole);
        }
    }
    let next = wants
        .iter()
        .find(|want| !held.iter().any(|held| held.answers(want)))
        .copied()?;
    let of_all = |held: &Held| held.span.is_none() && held.variant == Variant::Main;
    if !next.shown && next.level > 0 && !held.iter().any(of_all) {
        return Some(Want {
            level: 0,
            shown: false,
            ..*wants.first()?
        });
    }
    Some(next)
}

/// The order to bake `wants` in while the camera is on its way to `there`
/// (a level and a stretch of the stage): that first, so it is sharp when
/// the camera lands, or soon after. A close look of somewhere it is only
/// passing is never begun: it would be behind the camera before it was
/// ready, and hold up the one that matters.
pub fn bake_order(held: &[Held], wants: &[Want], there: (usize, (f32, f32))) -> Vec<Want> {
    let lands = |want: &Want| (want.level, want.view) == there;
    let passing = |want: &Want| {
        want.shown && want.level >= SPANNED_FROM && !lands(want) && choose(held, want).is_some()
    };
    let (mut first, rest): (Vec<_>, Vec<_>) = wants.iter().copied().partition(lands);
    first.extend(rest.into_iter().filter(|want| !passing(want)));
    first
}

/// The stretch of the stage a camera shows, for a stage `width` long seen
/// through a window `view_w` wide: all of it while it folds into a
/// postcard.
pub fn seen_by(camera: Camera, width: f32, view_w: f32) -> (f32, f32) {
    if camera.fold > 0.0 {
        return (0.0, width);
    }
    let half = view_w / (2.0 * camera.zoom.max(0.01));
    ((camera.x - half).max(0.0), (camera.x + half).min(width))
}

/// The looks a frame wants, first first: the camera's level in the hour's
/// light, the light it is fading into, a folded postcard's nearer land,
/// where the camera is heading, where it is known to go next (while the
/// morning is read, what "Begin the day" will show), the overview's level,
/// all of the place (hardly softer than the camera at rest, to stand in
/// while a close one is baked again around a camera that has moved on, and
/// ready to zoom out to), and the next light shortly before the hour
/// reaches it.
pub fn wants(
    key: u64,
    (width, view_w): (f32, f32),
    camera: Camera,
    (heading, next): (Option<Camera>, Option<Camera>),
    hour: f32,
) -> Vec<Want> {
    let level = level_for(camera.zoom);
    let view = seen_by(camera, width, view_w);
    let (a, b, t) = Light::blend(hour);
    let main = |light: Light, level: usize, view: (f32, f32)| Want {
        key,
        level,
        light,
        variant: Variant::Main,
        view,
        shown: true,
    };
    let ahead = |want: Want| Want {
        shown: false,
        ..want
    };
    let mut out = vec![main(a, level, view)];
    let fading = t > 0.002 && b != a;
    if fading {
        out.push(main(b, level, view));
    }
    if camera.fold > 0.0 {
        out.push(Want {
            variant: Variant::FoldLand,
            ..main(a, level, view)
        });
        if fading {
            out.push(Want {
                variant: Variant::FoldLand,
                ..main(b, level, view)
            });
        }
    }
    for to in heading.into_iter().chain(next) {
        let there = ahead(main(a, level_for(to.zoom), seen_by(to, width, view_w)));
        if !out
            .iter()
            .any(|want| want.level == there.level && want.view == there.view)
        {
            out.push(there);
        }
    }
    if level >= SPANNED_FROM {
        out.push(ahead(main(a, 1, (0.0, width))));
    }
    // The lights of a while ahead, the one the hour fades into first: baked
    // before the fade begins, so it is ready on its first frame rather
    // than baked and handed over while the fade runs.
    // (Not while a fade runs at a level baked around the camera: three
    // lights of it at once are more pixels than the budget, v0.30 S1c.)
    let (soon_a, soon_b, soon_t) = Light::blend(hour + LIGHT_AHEAD);
    for soon in [soon_a, soon_b] {
        let fades = soon == soon_a || soon_t > 0.002;
        if fades
            && !(fading && level >= SPANNED_FROM)
            && soon != a
            && !(fading && soon == b)
            && !out
                .iter()
                .any(|want| want.light == soon && want.level == level)
        {
            out.push(ahead(main(soon, level, view)));
        }
    }
    out
}

/// How far ahead of the hour (in hours) the next light is baked: long
/// enough for a look to bake and reach the display before its fade.
pub const LIGHT_AHEAD: f32 = 0.75;

/// Where a level is baked: for a level baked around the camera, what the
/// camera sees and [`SPAN_REACH`] of it more either side, moved
/// [`SPAN_LEAD`] of it toward `lead` (the way the camera pans: -1, 0 or
/// 1); else all of the stage. (v0.30 S1c: at most three of what it sees,
/// where it was 1.6 windows whatever the zoom.)
pub fn span_for(want: &Want, width: f32, view_w: f32, lead: f32) -> Option<(f32, f32)> {
    if want.level < SPANNED_FROM {
        return None;
    }
    let seen = (want.view.1 - want.view.0).max(view_w * 0.2);
    let middle = (want.view.0 + want.view.1) / 2.0 + lead.clamp(-1.0, 1.0) * seen * SPAN_LEAD;
    let reach = seen * (0.5 + SPAN_REACH);
    let span = ((middle - reach).max(0.0), (middle + reach).min(width));
    (span.0 > 0.0 || span.1 < width).then_some(span)
}
