//! The window's side of a favour and of the first minute: plain logic,
//! so it can be tested without a window.
//!
//! - A favour asked turns the camera to whoever asked it while they say
//!   it, marks whom it is for, and offers its words as a quick reply on
//!   that person's card; once done, the asker's thanks show at once.
//! - The welcome waits for the town to be painted, and the camera opens
//!   on whoever says it.
//! - Enter passes a day only from the day's own card, shown and in front:
//!   never while someone's card is open, or anything else is.

use world_projection::{CommandRole, Favour, ProjectionCommand, ProjectionSnapshot, SelectionId};

/// How long the camera stays on whoever asked a favour, in seconds: long
/// enough to hear them ask it.
pub(crate) const ASK_SECONDS: f32 = 6.0;

/// How long the asker's thanks stay over their head, in seconds.
pub(crate) const THANKS_SECONDS: f32 = 6.0;

/// Something a favour did since the window last looked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum FavourBeat {
    /// Someone asked the player a favour: look at them.
    Asked { asker: SelectionId },
    /// The player did it: the asker thanks them, in these words.
    Thanked { asker: SelectionId, line: String },
}

/// What changed in the favour shown, from `before` to `now`: a new one
/// asked, or one just done. Nothing for one that was already there, or
/// one that lapsed.
pub(crate) fn favour_beat(before: Option<&Favour>, now: Option<&Favour>) -> Option<FavourBeat> {
    let now = now?;
    let same = before.is_some_and(|before| before.asker == now.asker && before.whom == now.whom);
    if now.done {
        let thanked_before = same && before.is_some_and(|before| before.done);
        return (!thanked_before).then(|| FavourBeat::Thanked {
            asker: now.asker,
            line: now.thanks.clone(),
        });
    }
    (!same || before.is_some_and(|before| before.done))
        .then_some(FavourBeat::Asked { asker: now.asker })
}

/// Whom the scene marks: whom the open favour is for.
pub(crate) fn marked(snapshot: &ProjectionSnapshot) -> Option<SelectionId> {
    snapshot
        .favour
        .as_ref()
        .filter(|favour| !favour.done)
        .map(|favour| favour.whom)
}

/// The quick reply on `who`'s card: the open favour's words, when it is
/// for them.
pub(crate) fn quick_reply(snapshot: &ProjectionSnapshot, who: SelectionId) -> Option<&str> {
    snapshot
        .favour
        .as_ref()
        .filter(|favour| !favour.done && favour.whom == who && !favour.reply.trim().is_empty())
        .map(|favour| favour.reply.as_str())
}

/// The thanks to show on `who`'s card: the asker's own words, once the
/// favour they asked is done. Only on the asker's card, so nobody else
/// seems to be thanking the player (said over the asker's head as well).
pub(crate) fn thanks_on(
    snapshot: &ProjectionSnapshot,
    who: SelectionId,
) -> Option<(SelectionId, &str)> {
    snapshot
        .favour
        .as_ref()
        .filter(|favour| favour.done && favour.asker == who && !favour.thanks.trim().is_empty())
        .map(|favour| (favour.asker, favour.thanks.as_str()))
}

/// What the asker of a favour says as they ask it: their line at the
/// World's latest moment.
pub(crate) fn ask_line(snapshot: &ProjectionSnapshot, asker: SelectionId) -> Option<String> {
    super::world_window::voices_now(snapshot)
        .into_iter()
        .find(|voice| voice.speaker == asker)
        .map(|voice| voice.line.clone())
}

/// What the window knows when Enter is pressed outside a text field.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct EnterContext {
    /// Someone's card is open.
    pub(crate) asking: bool,
    /// The drawer, the hands, a story or a design is open over the scene.
    pub(crate) covered: bool,
    /// A card is in front and shown (not waiting on a greeting).
    pub(crate) card_shown: bool,
    /// The card in front is the one that lets the day pass.
    pub(crate) card_passes_day: bool,
    /// The scene holds the keyboard: nothing else (a tip, a field) does.
    pub(crate) scene_focused: bool,
}

/// What Enter does.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum EnterDoes {
    /// Choose the answer leaned toward on the card in front.
    Choose,
    /// Go to the open card's words: the player meant to talk.
    Talk,
    Nothing,
}

/// What Enter does, outside a text field: on someone's open card, it goes
/// to their words; it chooses on the card in front only when that card is
/// shown and nothing covers it; and it lets a day pass only from the
/// day's own card with the scene holding the keyboard.
pub(crate) fn enter_does(context: EnterContext) -> EnterDoes {
    if context.asking {
        return EnterDoes::Talk;
    }
    if context.covered || !context.card_shown {
        return EnterDoes::Nothing;
    }
    if context.card_passes_day && !context.scene_focused {
        return EnterDoes::Nothing;
    }
    EnterDoes::Choose
}

/// Whether a command lets the day pass: its Pack says so, with its role.
/// Never guessed from the id.
pub(crate) fn passes_day(command: &ProjectionCommand) -> bool {
    command.role == Some(CommandRole::PassesTime)
}

/// The first day's free thing to place, as the hands pick it (its verb,
/// and the thing as `world_window::which` names it): something the
/// player's hands can place now that costs nothing, on a World's first
/// day. `None` on any later day, or with nothing free.
pub(crate) fn free_offer(snapshot: &ProjectionSnapshot) -> Option<(String, String)> {
    let length = snapshot.calendar.as_ref()?.length.max(1);
    if snapshot.world_time.div_ceil(length).max(1) != 1 {
        return None;
    }
    snapshot
        .deeds()
        .find(|(_, command, hand)| {
            command.unavailable.is_none()
                && hand.cost.is_none()
                && !super::world_window::to_someone(&hand.verb)
                && hand.verb != "Move"
                && hand.at.is_some()
        })
        .map(|(_, command, hand)| (hand.verb.clone(), super::world_window::which(command, hand)))
}

/// Who is out on a World's first screen at an hour, and what each is seen
/// doing there.
#[derive(Clone, Debug, Default)]
pub struct FirstScreen {
    /// Where the window opens, centred on this stage x.
    pub centre: f32,
    /// Each resident out on it: their name, how they are drawn, and
    /// whether they are seen doing something (working, keeping a stall,
    /// carrying, sitting where their day has them, dancing, using what an
    /// errand took them to) or are with someone (a companion, a group).
    pub residents: Vec<(String, world_projection::Stance, bool)>,
}

impl FirstScreen {
    /// How many residents on it are seen busy or with someone.
    pub fn busy(&self) -> usize {
        self.residents.iter().filter(|(_, _, busy)| *busy).count()
    }
}

/// Whose line the window opens on, and where they stand (by `x_of`):
/// whoever speaks at the World's latest moment with the most residents
/// round them at rest, the first to speak where that is a tie. On a
/// World's first day, always the first, who welcomes the player (v0.31:
/// at day 80 in the 1987 town the first to speak stood with two others
/// while seven more were busy together down the street, and the window
/// opened on the three).
pub(crate) fn opening_voice<'a>(
    snapshot: &'a ProjectionSnapshot,
    stage: &crate::diorama::Stage,
    x_of: impl Fn(SelectionId) -> Option<f32>,
) -> Option<(&'a world_projection::Voice, f32)> {
    let voices = super::world_window::voices_now(snapshot)
        .into_iter()
        .filter_map(|voice| Some((voice, x_of(voice.speaker)?)))
        .collect::<Vec<_>>();
    if first_day(snapshot) {
        return voices.into_iter().next();
    }
    let mut best: Option<((&'a world_projection::Voice, f32), usize)> = None;
    for (voice, x) in voices {
        let round = rest_screen(stage, busiest_view(stage, Some(x))).0;
        if best.as_ref().is_none_or(|(_, most)| round > *most) {
            best = Some(((voice, x), round));
        }
    }
    best.map(|(opener, _)| opener)
}

/// Whether `snapshot` is a World's first day.
pub(crate) fn first_day(snapshot: &ProjectionSnapshot) -> bool {
    snapshot
        .calendar
        .as_ref()
        .is_none_or(|calendar| snapshot.world_time <= calendar.length.max(1))
}

/// The first screen of `snapshot` in a window `view` large at `hour` (well
/// into it): where the window opens with the camera at rest (on whoever
/// speaks, and the most residents round them: [`busiest_view`], as the
/// window does) and who stands on it doing what. A function of the
/// snapshot and the hour alone: nothing is drawn.
pub fn first_screen_busy(snapshot: &ProjectionSnapshot, view: (f32, f32), hour: u8) -> FirstScreen {
    use crate::diorama::{self, Camera, Clock, Glows};
    use world_projection::Stance;
    let stage = diorama::stage_at(snapshot, view.0, view.1, Clock::at(hour));
    let x_of = |stage: &diorama::Stage, who: SelectionId| {
        let index = snapshot
            .canvas
            .items
            .iter()
            .position(|item| item.id == who)?;
        let (x, _, w, _) = stage.frame_of(index)?;
        Some(x + w / 2.0)
    };
    let speaker = opening_voice(snapshot, &stage, |who| x_of(&stage, who)).map(|(_, x)| x);
    if stage.people.is_empty() {
        return FirstScreen::default();
    }
    let centre = busiest_view(&stage, speaker);
    let daylight = crate::scene::daylight_at(u32::from(hour));
    let living = diorama::living(&stage, snapshot, 0.0, daylight, &Default::default(), None);
    let camera = Camera::rest(&stage, centre);
    let frame = diorama::frame(
        snapshot,
        &stage,
        &living,
        camera,
        0.0,
        daylight,
        &Glows::new(),
        1.0,
    );
    let half = stage.view_w / (2.0 * camera.zoom);
    let centre = camera.x;
    let groups = diorama::group_centres(&stage.people, stage.figure_h);
    let mut residents = Vec::new();
    for ((spot, life), group) in stage.people.iter().zip(&living).zip(groups) {
        if (life.x - centre).abs() > half - 8.0 || !stage.shows(spot.index, camera.zoom) {
            continue;
        }
        let item = &snapshot.canvas.items[spot.index];
        let Some(drawn) = frame
            .people
            .iter()
            .find(|person| person.index == spot.index)
        else {
            continue;
        };
        let what = stage.doing.get(&spot.index).copied().unwrap_or_default();
        let doing = |stance: Option<Stance>| {
            stance.is_some_and(|stance| {
                !matches!(
                    stance,
                    Stance::Standing | Stance::Walking | Stance::LookingAround | Stance::Stretching
                )
            })
        };
        let walking = life.pose.stride.is_some();
        let busy = (walking && life.loaded)
            || (!walking
                && (doing(life.using)
                    || doing(what.stance)
                    || doing(item.stance)
                    || what.with.is_some()
                    || group.is_some()));
        residents.push((item.label.clone(), drawn.stance, busy));
    }
    FirstScreen { centre, residents }
}

/// The art director's bar for a World's first screen at rest at `hour`
/// (v0.30 S1c round 2), in a window `view` large, measured on the window's
/// own layout and opening view ([`first_screen_busy`]):
/// - By day (nine to four), at least six residents on it busy or with
///   someone, or all that are out of doors where fewer are; at noon, when
///   the Packs hold no stretch of the town over 60%, as many as that
///   allows.
/// - Of an evening (seven to nine), at least six, or all not abed where
///   fewer are: everyone but babies, children from eight and elders from
///   nine at home.
/// - On it, no three turned to the camera in one row, one at a time
///   talking in each conversation, and at least half of those standing
///   with someone turned to them.
/// - Anywhere in the place, nobody on or in a thing
///   ([`crate::diorama::on_a_thing`]).
///
/// Returns how many are busy on it, or what falls short.
pub fn first_screen_bar(
    snapshot: &ProjectionSnapshot,
    view: (f32, f32),
    hour: u8,
) -> Result<usize, String> {
    use crate::diorama::{self, Camera, Clock};
    use world_projection::{AgeStage, CanvasItemKind};
    let screen = first_screen_busy(snapshot, view, hour);
    let stage = diorama::stage_at(snapshot, view.0, view.1, Clock::at(hour));
    let rest = Camera::rest_zoom(&stage);
    let outdoors = stage
        .people
        .iter()
        .filter(|spot| stage.shows(spot.index, rest))
        .count();
    let people = snapshot
        .canvas
        .items
        .iter()
        .filter(|item| item.kind == CanvasItemKind::Actor && !item.day.is_empty())
        .collect::<Vec<_>>();
    let awake = people
        .iter()
        .filter(|item| {
            let age = item
                .look
                .as_ref()
                .and_then(|look| look.age)
                .unwrap_or_default();
            let Some(stop) = world_projection::stop_at(&item.day, hour) else {
                return false;
            };
            let home = stop.inside && item.home == Some(stop.at);
            match age {
                AgeStage::Baby => false,
                AgeStage::Child => !home || hour < 20,
                AgeStage::Elder => !home || hour < 21,
                _ => true,
            }
        })
        .count();
    let wanted = match hour {
        12 => 6.min(outdoors).min(people.len() * 3 / 5),
        9..=16 => 6.min(outdoors),
        19..=21 => 6.min(awake),
        _ => 0,
    };
    let mut short = Vec::new();
    if screen.busy() < wanted || screen.residents.len() > outdoors {
        short.push(format!(
            "{} busy of {:?} (wanted {wanted}; {outdoors} out, {awake} not abed)",
            screen.busy(),
            screen.residents
        ));
    }
    let gathering = diorama::gathering_at_rest(snapshot, &stage, hour, screen.centre, 3.0);
    if gathering.front_in_a_row >= 3
        || gathering.most_talking > 1
        || (gathering.together >= 2 && gathering.facing * 2 < gathering.together)
    {
        short.push(format!("rows: {gathering:?}"));
    }
    let on = diorama::on_a_thing(&stage, snapshot, rest);
    if !on.is_empty() {
        short.push(format!(
            "on a thing: {:?}",
            on.iter()
                .map(|index| snapshot.canvas.items[*index].label.clone())
                .collect::<Vec<_>>()
        ));
    }
    if short.is_empty() {
        Ok(screen.busy())
    } else {
        Err(short.join("; "))
    }
}

/// What the first screen shows when the view is centred at `centre`:
/// how many residents are out on it, and how many buildings stand on it
/// (most of each building in the window). The camera stops at the ends of
/// the place, so the centre is held to them first.
pub(crate) fn first_screen(stage: &crate::diorama::Stage, centre: f32) -> (usize, usize) {
    let half = stage.view_w / 2.0;
    let centre = centre.clamp(half, (stage.width - half).max(half));
    let residents = stage
        .people
        .iter()
        .filter(|spot| (spot.x - centre).abs() <= half - 8.0)
        .count();
    let buildings = stage
        .buildings
        .iter()
        .filter(|spot| (spot.x - centre).abs() + spot.w / 2.0 <= half)
        .count();
    (residents, buildings)
}

/// How good a first screen the window centred on stage `centre` makes: one
/// that cuts no building at its edges, then the focal cluster (four
/// residents and three buildings), then someone beside a building, then
/// as much of both as it can.
pub(crate) fn view_score(
    stage: &crate::diorama::Stage,
    centre: f32,
) -> (bool, bool, bool, usize, usize, std::cmp::Reverse<usize>) {
    let (residents, buildings) = first_screen(stage, centre);
    let cut = cut_at_the_edges(stage, centre);
    (
        cut == 0,
        residents >= 4 && buildings >= 3,
        residents >= 1 && buildings >= 1,
        residents.min(6) + buildings.min(5),
        residents + buildings,
        std::cmp::Reverse(cut),
    )
}

/// How many buildings the window centred on stage `centre` cuts at its
/// left or right edge: on a first screen, none (the art director's rule).
pub(crate) fn cut_at_the_edges(stage: &crate::diorama::Stage, centre: f32) -> usize {
    let half = stage.view_w / 2.0;
    let centre = centre.clamp(half, (stage.width - half).max(half));
    let (left, right) = (centre - half, centre + half);
    stage
        .buildings
        .iter()
        .filter(|spot| {
            let (from, to) = (spot.x - spot.w / 2.0, spot.x + spot.w / 2.0);
            (from < left && to > left) || (from < right && to > right)
        })
        .count()
}

/// Where to centre a view that must show someone standing at `x` (who
/// welcomes the player, say): of the centres that keep them well inside
/// the window, the one that opens on a place, the art bible's focal
/// cluster: at least four residents and three buildings if any centre
/// shows them, then as many of both as it can, then the nearest to them;
/// and before all of that, a view that cuts no building at its edges.
pub(crate) fn best_view(stage: &crate::diorama::Stage, x: f32) -> f32 {
    let half = stage.view_w / 2.0;
    let margin = (stage.view_w * 0.12).min(half);
    let reach = half - margin;
    let score = |centre: f32| view_score(stage, centre);
    let steps = 96;
    (0..=steps)
        .map(|step| x - reach + 2.0 * reach * step as f32 / steps as f32)
        .max_by(|a, b| {
            score(*a)
                .cmp(&score(*b))
                .then((b - x).abs().total_cmp(&(a - x).abs()))
        })
        .unwrap_or(x)
}

/// What the window shows with the camera at rest centred on stage
/// `centre` (v0.30 S1c): how many residents stand well inside it, how many
/// buildings stand whole in it, and how many it cuts at its edges. The
/// camera stops at the ends of the place, so the centre is held to them.
pub(crate) fn rest_screen(stage: &crate::diorama::Stage, centre: f32) -> (usize, usize, usize) {
    let zoom = crate::diorama::Camera::rest_zoom(stage);
    let half = stage.view_w / (2.0 * zoom);
    let centre = crate::diorama::keep_on(centre, half, stage.width);
    let (left, right) = (centre - half, centre + half);
    let residents = stage
        .people
        .iter()
        .filter(|spot| stage.shows(spot.index, zoom))
        .filter(|spot| (spot.x - centre).abs() <= half - 8.0)
        .count();
    let whole = stage
        .buildings
        .iter()
        .filter(|spot| spot.x - spot.w / 2.0 >= left && spot.x + spot.w / 2.0 <= right)
        .count();
    let cut = stage
        .buildings
        .iter()
        .filter(|spot| {
            let (from, to) = (spot.x - spot.w / 2.0, spot.x + spot.w / 2.0);
            (from < left && to > left) || (from < right && to > right)
        })
        .count();
    (residents, whole, cut)
}

/// Where the window opens, with the camera at rest (v0.30 S1c): of every
/// centre along the place, one that keeps whoever speaks (standing at
/// `speaker`) well inside the window, then the one with the most residents
/// on it, then one with a building whole in it (the focal cluster's), then
/// the fewest buildings cut at its edges, then the nearest the speaker (or
/// the middle of the place).
pub(crate) fn busiest_view(stage: &crate::diorama::Stage, speaker: Option<f32>) -> f32 {
    let zoom = crate::diorama::Camera::rest_zoom(stage);
    let half = stage.view_w / (2.0 * zoom);
    let (low, high) = if half * 2.0 >= stage.width {
        (stage.width / 2.0, stage.width / 2.0)
    } else {
        (half, stage.width - half)
    };
    let near = speaker.unwrap_or(stage.width / 2.0);
    // (A tenth of the way in: their card fits, and a gathering they stand
    // at the end of is on the screen with them, v0.30 S1c round 2.)
    let margin = half * 0.1;
    let score = |centre: f32| {
        let heard = speaker.is_none_or(|x| (x - centre).abs() <= half - margin);
        let (residents, whole, cut) = rest_screen(stage, centre);
        (heard, residents, whole >= 1, std::cmp::Reverse(cut))
    };
    let steps = ((high - low) / (half / 12.0).max(1.0)).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|step| low + (high - low) * step as f32 / steps as f32)
        .max_by(|a, b| {
            score(*a)
                .cmp(&score(*b))
                .then((b - near).abs().total_cmp(&(a - near).abs()))
        })
        .unwrap_or(near)
}

/// Where the window opens centred on someone standing at stage `x` (who
/// welcomes the player, or a place's keeper): the best view around them
/// ([`best_view`]), or, where that leaves a building against the window's
/// edge, the nearest to how the place opens at noon that keeps them clear
/// ([`framed_as_at_noon`]; `noon` is asked only then). The window opens
/// on exactly this (`ProjectionView::opening_view`), and the tests of the
/// first screen measure it.
pub(crate) fn opening_view(
    stage: &crate::diorama::Stage,
    x: f32,
    noon: impl FnOnce() -> f32,
) -> f32 {
    let own = best_view(stage, x);
    if crowded_at_the_edges(stage, own) == 0 {
        return own;
    }
    framed_as_at_noon(stage, x, own, noon())
}

/// Whether the window centred on stage `centre` opens on the art bible's
/// focal cluster: at least four residents and three whole buildings.
fn focal(stage: &crate::diorama::Stage, centre: f32) -> bool {
    let (residents, buildings) = first_screen(stage, centre);
    residents >= 4 && buildings >= 3
}

/// Where to centre the opening view at this hour, given `own` (the best
/// view around whoever opens it, standing at `x` now) and `noon` (the best
/// view the same place opens on at noon): wherever the hour's own view
/// cuts a building at the window's edge or leaves one hard against it, the
/// view nearest the noon framing that keeps them well in view and every
/// building clear of the edges, or as many as can be (v0.29 round 2: at dusk and night the
/// keeper of the rust planet stood elsewhere, and the view framed on her left the
/// dome garden against the edge, cut by the window's frame). A view that
/// keeps every building clear is kept as it is, and so is the focal
/// cluster `own` opens on: a home is never pushed out of the window to
/// clear the edge, leaving two buildings where there were three (v0.29:
/// day 1 opened on two buildings, the home beside them pushed out).
pub(crate) fn framed_as_at_noon(stage: &crate::diorama::Stage, x: f32, own: f32, noon: f32) -> f32 {
    if crowded_at_the_edges(stage, own) == 0 {
        return own;
    }
    let half = stage.view_w / 2.0;
    let reach = half - (stage.view_w * 0.12).min(half);
    let steps = 96;
    let keep_focal = focal(stage, own);
    // Nothing cut (wherever that can be), then the focal cluster kept if
    // the own view had it, then the fewest buildings against the edges,
    // then the least of any building hidden past the edge (a sliver of a
    // home rather than half the bridge), then the nearest the noon
    // framing.
    let rank = |centre: f32| {
        (
            cut_at_the_edges(stage, centre),
            keep_focal && !focal(stage, centre),
            crowded_at_the_edges(stage, centre),
            (hidden_past_the_edges(stage, centre) / 8.0).round() as i32,
        )
    };
    (0..=steps)
        .map(|step| x - reach + 2.0 * reach * step as f32 / steps as f32)
        .chain([own])
        .min_by(|a, b| {
            rank(*a)
                .cmp(&rank(*b))
                .then((a - noon).abs().total_cmp(&(b - noon).abs()))
        })
        .unwrap_or(own)
}

/// How many buildings the window centred on stage `centre` cuts at its
/// edges or leaves within [`EDGE_ROOM`] of them.
pub(crate) fn crowded_at_the_edges(stage: &crate::diorama::Stage, centre: f32) -> usize {
    let half = stage.view_w / 2.0;
    let centre = centre.clamp(half, (stage.width - half).max(half));
    let (left, right) = (centre - half, centre + half);
    stage
        .buildings
        .iter()
        .filter(|spot| {
            let (from, to) = (spot.x - spot.w / 2.0, spot.x + spot.w / 2.0);
            (from < left + EDGE_ROOM && to > left) || (from < right && to > right - EDGE_ROOM)
        })
        .count()
}

/// How much of the buildings the window centred on stage `centre` cuts
/// lies past its edges, in stage pixels.
fn hidden_past_the_edges(stage: &crate::diorama::Stage, centre: f32) -> f32 {
    let half = stage.view_w / 2.0;
    let centre = centre.clamp(half, (stage.width - half).max(half));
    let (left, right) = (centre - half, centre + half);
    stage
        .buildings
        .iter()
        .map(|spot| (spot.x - spot.w / 2.0, spot.x + spot.w / 2.0))
        .filter(|(from, to)| (*from < left && *to > left) || (*from < right && *to > right))
        .map(|(from, to)| (left - from).max(0.0) + (to - right).max(0.0))
        .sum()
}

/// How close to the window's edge a building may stand on an opening
/// view, in stage pixels.
const EDGE_ROOM: f32 = 24.0;

#[cfg(test)]
mod tests {
    use super::*;

    fn id(n: u64) -> SelectionId {
        SelectionId::from_stable_key(&format!("entity-{n}")).expect("an entity key")
    }

    fn favour(asker: u64, whom: u64, done: bool) -> Favour {
        Favour {
            asker: id(asker),
            whom: id(whom),
            note: "Noah asked you to tell Evan they're sorry.".into(),
            hint: "Tell Evan what Noah said.".into(),
            done,
            reply: if done {
                String::new()
            } else {
                "Noah says sorry, and means it.".into()
            },
            thanks: if done {
                "You told Evan? Thank you. I feel lighter already.".into()
            } else {
                String::new()
            },
        }
    }

    #[test]
    fn a_favour_asked_turns_to_its_asker_once_and_its_thanks_show_once() {
        let open = favour(1, 2, false);
        let done = favour(1, 2, true);
        assert_eq!(
            favour_beat(None, Some(&open)),
            Some(FavourBeat::Asked { asker: id(1) })
        );
        assert_eq!(favour_beat(Some(&open), Some(&open)), None, "once only");
        assert_eq!(
            favour_beat(Some(&open), Some(&done)),
            Some(FavourBeat::Thanked {
                asker: id(1),
                line: done.thanks.clone()
            })
        );
        assert_eq!(favour_beat(Some(&done), Some(&done)), None, "thanked once");
        // A lapsed favour goes quietly; the next one asked is a new beat.
        assert_eq!(favour_beat(Some(&open), None), None);
        let next = favour(3, 1, false);
        assert_eq!(
            favour_beat(Some(&done), Some(&next)),
            Some(FavourBeat::Asked { asker: id(3) })
        );
        assert_eq!(
            favour_beat(Some(&open), Some(&next)),
            Some(FavourBeat::Asked { asker: id(3) })
        );
    }

    #[test]
    fn the_target_is_marked_and_offered_the_words_and_then_the_thanks() {
        let mut snapshot = ProjectionSnapshot {
            favour: Some(favour(1, 2, false)),
            ..ProjectionSnapshot::default()
        };
        assert_eq!(marked(&snapshot), Some(id(2)));
        assert_eq!(
            quick_reply(&snapshot, id(2)),
            Some("Noah says sorry, and means it.")
        );
        assert_eq!(
            quick_reply(&snapshot, id(1)),
            None,
            "only on the target's card"
        );
        assert_eq!(thanks_on(&snapshot, id(2)), None);
        snapshot.favour = Some(favour(1, 2, true));
        assert_eq!(marked(&snapshot), None, "done, nobody is marked");
        assert_eq!(quick_reply(&snapshot, id(2)), None);
        assert_eq!(
            thanks_on(&snapshot, id(1)),
            Some((id(1), "You told Evan? Thank you. I feel lighter already.")),
            "on the asker's card"
        );
        assert_eq!(thanks_on(&snapshot, id(2)), None, "never on the target's");
    }

    #[test]
    fn enter_lets_a_day_pass_only_from_the_days_own_card_in_front() {
        let day = EnterContext {
            card_shown: true,
            card_passes_day: true,
            scene_focused: true,
            ..EnterContext::default()
        };
        assert_eq!(enter_does(day), EnterDoes::Choose);
        // Someone's card open: Enter is for talking, never for the day.
        assert_eq!(
            enter_does(EnterContext {
                asking: true,
                ..day
            }),
            EnterDoes::Talk
        );
        // A tip or anything else holding the keyboard: nothing passes.
        assert_eq!(
            enter_does(EnterContext {
                scene_focused: false,
                ..day
            }),
            EnterDoes::Nothing
        );
        // The drawer or the hands open, or the card not shown yet.
        for context in [
            EnterContext {
                covered: true,
                ..day
            },
            EnterContext {
                card_shown: false,
                ..day
            },
        ] {
            assert_eq!(enter_does(context), EnterDoes::Nothing);
        }
        // A question's answer is still chosen with Enter.
        assert_eq!(
            enter_does(EnterContext {
                card_passes_day: false,
                ..day
            }),
            EnterDoes::Choose
        );
        let command = |id: &str, role| ProjectionCommand {
            id: id.into(),
            role,
            ..ProjectionCommand::default()
        };
        assert!(passes_day(&command(
            "anything",
            Some(CommandRole::PassesTime)
        )));
        // An id that once would have been guessed is just an id.
        assert!(!passes_day(&command("tiny-society.let-day-pass", None)));
        assert!(!passes_day(&command("tiny-society.build-bench", None)));
    }

    /// A harbour with someone asking a favour of the player at its latest
    /// moment, for someone else on the scene: as it opens, and once done.
    fn favoured() -> (
        ProjectionSnapshot,
        ProjectionSnapshot,
        SelectionId,
        SelectionId,
    ) {
        use world_projection::{CanvasItemKind, TimelineItem, Voice};
        let mut open = crate::diorama::tests::harbour_1082();
        open.retelling_clear();
        // Two people standing out on the place, not indoors.
        crate::scene::pin_hour(Some(12));
        let stage = crate::diorama::stage_at(&open, 1100.0, 748.0, crate::diorama::Clock::at(12));
        let people = stage
            .people
            .iter()
            .map(|spot| open.canvas.items[spot.index].clone())
            .filter(|item| item.kind == CanvasItemKind::Actor)
            .map(|item| item.id)
            .collect::<Vec<_>>();
        let (asker, whom) = (people[0], people[people.len() / 2]);
        let moment = SelectionId::from_stable_key("event-999999").expect("an event key");
        open.timeline.items.push(TimelineItem {
            id: moment,
            world_time: open.world_time,
            title: "A favour asked".into(),
            subtitle: String::new(),
            caused_by: Vec::new(),
            routine: false,
        });
        open.voices.push(Voice {
            moment,
            speaker: asker,
            line: "Would you tell Evan I'm sorry? It would mean more coming from you.".into(),
        });
        open.capabilities.talk = true;
        open.favour = Some(Favour {
            asker,
            whom,
            ..favour(1, 2, false)
        });
        let mut done = open.clone();
        done.favour = Some(Favour {
            asker,
            whom,
            ..favour(1, 2, true)
        });
        (open, done, asker, whom)
    }

    trait Clear {
        fn retelling_clear(&mut self);
    }

    impl Clear for ProjectionSnapshot {
        /// No return to tell: the window opens straight on the place.
        fn retelling_clear(&mut self) {
            self.briefing = None;
        }
    }

    /// A World that records what it is asked and answers a word said with
    /// the favour done.
    struct Recording {
        now: ProjectionSnapshot,
        done: ProjectionSnapshot,
        heard: std::rc::Rc<std::cell::RefCell<Vec<world_projection::ProjectionIntent>>>,
    }

    impl crate::ProjectionController for Recording {
        fn snapshot(&self) -> ProjectionSnapshot {
            self.now.clone()
        }

        fn handle(
            &mut self,
            intent: world_projection::ProjectionIntent,
        ) -> Result<ProjectionSnapshot, String> {
            if matches!(intent, world_projection::ProjectionIntent::Say { .. }) {
                self.now = self.done.clone();
            }
            self.heard.borrow_mut().push(intent);
            Ok(self.now.clone())
        }
    }

    /// Through GPUI's test window, the v0.27 favour flow: asked, the camera
    /// turns to the asker and whom it is for is marked; "Find" opens their
    /// card with the favour's words as a quick reply; one click says them,
    /// and the asker's thanks are on the card at once, well inside 5 s.
    #[gpui::test]
    fn a_favour_is_seen_found_done_in_a_click_and_thanked_at_once(cx: &mut gpui::TestAppContext) {
        use gpui::{Modifiers, VisualTestContext};
        let (open, done, asker, whom) = favoured();
        let reply = open.favour.as_ref().unwrap().reply.clone();
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let recording = Recording {
            now: open,
            done,
            heard: heard.clone(),
        };
        let window = cx.add_window(move |_, _| {
            let mut view = super::super::ProjectionView::controlled(recording);
            view.looking.opening = None;
            view
        });
        let view = window.root(cx).expect("the World");
        let cx = &mut VisualTestContext::from_window(window.into(), cx);
        cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(800.0)));
        cx.run_until_parked();
        view.read_with(cx, |view, _| {
            assert_eq!(
                view.looking
                    .favour_beat
                    .as_ref()
                    .map(|(beat, _)| beat.clone()),
                Some(FavourBeat::Asked { asker }),
                "the ask is noticed"
            );
            assert!(view.looking.pan.is_some(), "the camera turns to the asker");
        });
        // Whom it is for is marked where they stand, on the ground; while
        // the camera is on the asker they are far off the stage, and the
        // mark is not drawn over empty ground (Find goes to them).
        assert!(
            cx.debug_bounds("favour-mark").is_none_or(|mark| {
                let x = f32::from(mark.center().x);
                (0.0..=1100.0).contains(&x)
            }),
            "whom it is for is marked only where they stand"
        );
        let find = cx
            .debug_bounds("favour-handle")
            .expect("a way to find them");
        cx.simulate_click(find.center(), Modifiers::none());
        cx.run_until_parked();
        view.read_with(cx, |view, _| assert_eq!(view.looking.asking, Some(whom)));
        // The camera goes to them (gliding on the wall clock), and their
        // card opens beside them.
        std::thread::sleep(std::time::Duration::from_secs_f32(
            super::super::world_window::CAMERA_SECONDS + 0.2,
        ));
        for _ in 0..4 {
            view.update(cx, |_, cx| cx.notify());
            cx.executor()
                .advance_clock(std::time::Duration::from_millis(500));
            cx.run_until_parked();
        }
        let quick = cx.debug_bounds("favour-reply").expect("the quick reply");
        cx.simulate_click(quick.center(), Modifiers::none());
        cx.run_until_parked();
        // As a structured intent: the World does the favour it offered,
        // and nothing hears the words.
        let said = heard.borrow().iter().any(|intent| {
            matches!(intent, world_projection::ProjectionIntent::Say { to, words, ears }
                if *to == whom && *words == reply && *ears == world_projection::Ears::Offered)
        });
        assert!(
            said,
            "the quick reply is said to whom it is for: {:?}",
            heard.borrow()
        );
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(100));
        cx.run_until_parked();
        assert!(
            cx.debug_bounds("favour-thanks").is_none(),
            "the target's card never holds the asker's thanks"
        );
        view.read_with(cx, |view, _| {
            assert_eq!(
                view.favour_line().map(|(who, ..)| who),
                Some(asker),
                "the asker says thank you at once, over their own head"
            );
        });
        assert!(
            cx.debug_bounds("favour-mark").is_none(),
            "done, nobody is marked"
        );
        view.read_with(cx, |view, _| {
            assert!(matches!(
                view.looking.favour_beat,
                Some((FavourBeat::Thanked { asker: thanker, .. }, _)) if thanker == asker
            ));
        });
    }

    /// Through GPUI's test window: Enter lets a day pass from the day's
    /// own card in front, but never while someone's card is open, where it
    /// goes to their words instead.
    #[gpui::test]
    fn enter_never_passes_a_day_from_someones_card(cx: &mut gpui::TestAppContext) {
        use gpui::VisualTestContext;
        let (open, _, _, whom) = favoured();
        let mut open = open;
        open.favour = None;
        open.commands = vec![world_projection::ProjectionCommand {
            id: "tiny-society.let-day-pass".into(),
            title: "Let the day pass".into(),
            detail: String::new(),
            effects: Vec::new(),
            scenery: None,
            asker: None,
            moves: Vec::new(),
            question: None,
            unavailable: None,
            hand: None,
            preview: None,
            role: Some(CommandRole::PassesTime),
        }];
        let heard = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let recording = Recording {
            now: open.clone(),
            done: open,
            heard: heard.clone(),
        };
        let window = cx.add_window(move |_, _| {
            let mut view = super::super::ProjectionView::controlled(recording);
            view.looking.opening = None;
            view
        });
        let view = window.root(cx).expect("the World");
        let cx = &mut VisualTestContext::from_window(window.into(), cx);
        cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(800.0)));
        cx.run_until_parked();
        let passes =
            |heard: &std::rc::Rc<std::cell::RefCell<Vec<world_projection::ProjectionIntent>>>| {
                heard
                    .borrow()
                    .iter()
                    .filter(|intent| {
                        matches!(intent, world_projection::ProjectionIntent::InvokeCommand(id)
                        if id == "tiny-society.let-day-pass")
                    })
                    .count()
            };
        // Someone's card open: Enter is for talking to them.
        view.update(cx, |view, cx| view.ask(whom, cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(passes(&heard), 0, "no day passed from someone's card");
        // Closed, with the scene holding the keyboard: the day passes.
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        view.read_with(cx, |view, _| assert_eq!(view.looking.asking, None));
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        assert_eq!(passes(&heard), 1, "the day's own card, in front");
    }

    /// A brand-new harbour on its first day, as its Pack sends it.
    fn first_day() -> ProjectionSnapshot {
        let json = include_str!("../../tests/fixtures/harbour-day-1.json");
        let wire: world_pack_protocol::ProjectionSnapshotWire =
            serde_json::from_str(json).expect("a wire snapshot");
        ProjectionSnapshot::try_from(wire).expect("a snapshot")
    }

    /// Through GPUI's test window, the v0.27 first minute: the camera opens
    /// on whoever welcomes the player, with at least four residents on the
    /// first screen; nobody speaks before the town is painted; and within
    /// 20 s the hands are open on something free to place, with the first
    /// card (which asks for money) held back until it is placed.
    #[gpui::test]
    fn the_first_minute_opens_on_the_welcome_and_a_free_toy(cx: &mut gpui::TestAppContext) {
        use gpui::VisualTestContext;
        crate::scene::pin_hour(Some(12));
        let snapshot = first_day();
        let welcomer = super::super::world_window::voices_now(&snapshot)
            .first()
            .map(|voice| voice.speaker)
            .expect("someone says welcome");
        let free = free_offer(&snapshot).expect("something free on day 1");
        let recording = Recording {
            now: snapshot.clone(),
            done: snapshot.clone(),
            heard: Default::default(),
        };
        let window = cx.add_window(move |_, _| super::super::ProjectionView::controlled(recording));
        let view = window.root(cx).expect("the World");
        let cx = &mut VisualTestContext::from_window(window.into(), cx);
        cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(800.0)));
        cx.run_until_parked();
        let (width, height) = (1100.0, 800.0);
        let stage = crate::diorama::stage(&snapshot, width, height);
        let pan = view
            .read_with(cx, |view, _| view.looking.pan)
            .expect("the camera goes to the welcome");
        let camera = crate::diorama::Camera::rest(&stage, pan);
        let in_view = stage
            .people
            .iter()
            .filter(|spot| {
                let (x, _) = camera.at(&stage, spot.x, spot.y);
                (0.0..=width).contains(&x)
            })
            .map(|spot| snapshot.canvas.items[spot.index].id)
            .collect::<Vec<_>>();
        let name = |id: SelectionId| {
            super::super::world_window::label_of(&snapshot, id).unwrap_or_default()
        };
        assert!(
            in_view.contains(&welcomer),
            "the welcomer {} is in view: pan {pan}, on stage {:?}, in view {:?}",
            name(welcomer),
            stage
                .people
                .iter()
                .map(|spot| (name(snapshot.canvas.items[spot.index].id), spot.x))
                .collect::<Vec<_>>(),
            in_view.iter().map(|id| name(*id)).collect::<Vec<_>>()
        );
        eprintln!("first screen: {} residents", in_view.len());
        // Within 20 s: the free thing, before any card.
        // The window times the welcome by the wall clock, so each test
        // second also moves the opening a second into the past.
        for _ in 0..20 {
            cx.executor()
                .advance_clock(std::time::Duration::from_secs(1));
            view.update(cx, |view, cx| {
                if let Some(at) = view.looking.opening {
                    view.looking.opening = at.checked_sub(std::time::Duration::from_secs(1));
                }
                cx.notify();
            });
            cx.run_until_parked();
        }
        view.read_with(cx, |view, _| {
            assert!(view.looking.free_offer, "the free thing is offered");
            let hands = view.looking.hands.as_ref().expect("the hands are open");
            assert_eq!(hands.verb.as_deref(), Some(free.0.as_str()));
        });
        assert!(
            cx.debug_bounds("bottom-card").is_none(),
            "no card before the toy"
        );
        crate::scene::pin_hour(None);
    }

    /// The first day's free thing never takes the day away (v0.31 play:
    /// in each of the second Pack's places "Choose a spot for the bench"
    /// opened by itself, Enter did nothing and no card came until a plot
    /// was clicked). In the first World and in every place, once it opens it
    /// says how to place it and how to leave it, Enter leaves it for later
    /// and the day's card comes up; so does its "Later" button.
    #[gpui::test]
    fn the_free_offer_never_holds_the_first_day_back(cx: &mut gpui::TestAppContext) {
        use gpui::VisualTestContext;
        crate::scene::pin_hour(Some(12));
        let snapshot = |json: &str| {
            let wire: world_pack_protocol::ProjectionSnapshotWire =
                serde_json::from_str(json).expect("a wire snapshot");
            ProjectionSnapshot::try_from(wire).expect("a snapshot")
        };
        for (name, json) in [
            ("first", None),
            (
                "dust",
                Some(include_str!("../../tests/fixtures/first-dust.json")),
            ),
            (
                "street",
                Some(include_str!("../../tests/fixtures/first-street.json")),
            ),
            (
                "ice",
                Some(include_str!("../../tests/fixtures/first-ice.json")),
            ),
        ] {
            for by_button in [false, true] {
                let snapshot = json.map_or_else(first_day, snapshot);
                assert!(free_offer(&snapshot).is_some(), "{name}: something free");
                let recording = Recording {
                    now: snapshot.clone(),
                    done: snapshot.clone(),
                    heard: Default::default(),
                };
                let window =
                    cx.add_window(move |_, _| super::super::ProjectionView::controlled(recording));
                let view = window.root(cx).expect("the World");
                let cx = &mut VisualTestContext::from_window(window.into(), cx);
                cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(900.0)));
                cx.run_until_parked();
                // As long as the welcome takes, and a little more.
                for _ in 0..40 {
                    cx.executor()
                        .advance_clock(std::time::Duration::from_secs(1));
                    view.update(cx, |view, cx| {
                        if let Some(at) = view.looking.opening {
                            view.looking.opening =
                                at.checked_sub(std::time::Duration::from_secs(1));
                        }
                        cx.notify();
                    });
                    cx.run_until_parked();
                }
                view.read_with(cx, |view, _| {
                    assert!(view.looking.free_offer, "{name}: the free thing is offered");
                    assert!(view.looking.hands.is_some(), "{name}: the hands are open");
                });
                assert!(cx.debug_bounds("bottom-card").is_none(), "{name}");
                let later = cx.debug_bounds("hands-later").expect("a Later button");
                if by_button {
                    cx.simulate_click(later.center(), gpui::Modifiers::none());
                } else {
                    cx.simulate_keystrokes("enter");
                }
                cx.run_until_parked();
                view.read_with(cx, |view, _| {
                    assert!(view.looking.hands.is_none(), "{name}: put away");
                    assert!(!view.looking.free_offer, "{name}");
                });
                assert!(
                    cx.debug_bounds("bottom-card").is_some(),
                    "{name} ({}): the day's card comes up",
                    if by_button { "Later" } else { "Enter" }
                );
            }
        }
        crate::scene::pin_hour(None);
    }

    /// What the player puts on a plot stands on that plot, exactly where it
    /// is, and nothing built after moves it (v0.31 play: the wildflowers
    /// landed in front of the plot clicked, and the pier bought
    /// next stood up under them). The World keeps where along the ground it
    /// went as a whole percent of the place, which the plot's middle need not
    /// fall on; it stands at the plot's middle, in the plot's row.
    #[test]
    fn what_is_put_on_a_plot_stands_on_it_and_stays() {
        use crate::diorama::{ground_spot, stage, Stage};
        use world_projection::{CanvasItem, CanvasItemKind, MarkShape};
        let mut snapshot = first_day();
        let (width, height) = (1100.0, 848.0);
        let pub_x = snapshot
            .canvas
            .items
            .iter()
            .find(|item| item.label == "Anchor Pub")
            .and_then(|item| item.px)
            .expect("the pub");
        // The plot by the pub, as the scene paints it.
        let plots = crate::mark::plots_of(&snapshot).to_vec();
        let plot = (0..plots.len())
            .min_by(|a, b| {
                (plots[*a].px - pub_x)
                    .abs()
                    .total_cmp(&(plots[*b].px - pub_x).abs())
            })
            .expect("a plot");
        let before = stage(&snapshot, width, height);
        let paint = before
            .plots
            .iter()
            .find(|paint| paint.plot == plot)
            .cloned()
            .expect("the plot is painted");
        // Clicked there, as the World keeps it: a whole percent.
        let spot = f32::from(ground_spot(&before, paint.x)) / 100.0;
        let planter = CanvasItem {
            label: "Wildflower shoots".into(),
            shape: Some(MarkShape::Sprouts),
            spot: Some(spot),
            px: Some(pub_x - 1.7),
            y: 0.76,
            id: SelectionId::from_stable_key("entity-700").unwrap(),
            kind: CanvasItemKind::Object,
            at: SelectionId::from_stable_key("entity-103"),
            ..CanvasItem::default()
        };
        snapshot.canvas.items.push(planter);
        let index = snapshot.canvas.items.len() - 1;
        let at = |stage: &Stage| {
            let spot = stage
                .things
                .iter()
                .find(|spot| spot.index == index)
                .copied()
                .expect("the wildflowers stand on the scene");
            (spot.x, spot.y)
        };
        let placed = stage(&snapshot, width, height);
        let (x, y) = at(&placed);
        assert!(
            (x - paint.x).abs() < 0.5,
            "on the plot's middle: {x:.1} against {:.1}",
            paint.x
        );
        assert!(
            (y - paint.y).abs() <= placed.building_w * 0.06,
            "in the plot's row: {y:.1} against its front edge at {:.1}",
            paint.y
        );
        // The pier bought next, its scaffold, and a stall the town puts up
        // beside them: the wildflowers stay exactly where they stood.
        let built = [
            CanvasItem {
                label: "The new pier, a new section on".into(),
                shape: Some(MarkShape::Pier),
                px: Some(pub_x + 0.1),
                y: 0.86,
                id: SelectionId::from_stable_key("entity-412").unwrap(),
                kind: CanvasItemKind::Object,
                at: SelectionId::from_stable_key("entity-101"),
                ..CanvasItem::default()
            },
            CanvasItem {
                label: "The new pier".into(),
                shape: Some(MarkShape::Bridge),
                art: Some("scaffold".into()),
                px: Some(pub_x + 0.02),
                y: 0.86,
                id: SelectionId::from_stable_key("entity-910000001").unwrap(),
                kind: CanvasItemKind::Object,
                ..CanvasItem::default()
            },
            CanvasItem {
                label: "A stall".into(),
                shape: Some(MarkShape::Stall),
                px: Some(x / width + 0.01),
                y: 0.68,
                id: SelectionId::from_stable_key("entity-413").unwrap(),
                kind: CanvasItemKind::Object,
                ..CanvasItem::default()
            },
        ];
        snapshot.canvas.items.extend(built);
        let after = stage(&snapshot, width, height);
        let (x_after, y_after) = at(&after);
        assert_eq!(x_after, x, "never moved along by what is built after");
        // A fuller street brings every row a hair back (the town growing up);
        // the wildflowers stay on their plot as it does.
        let plot_after = after
            .plots
            .iter()
            .find(|paint| paint.plot == plot)
            .map(|paint| paint.y)
            .expect("the plot is still painted");
        assert!(
            ((y_after - plot_after) - (y - paint.y)).abs() < 0.01,
            "still on the plot: {y_after:.2} by its edge at {plot_after:.2}"
        );
        // And once a work is built on that plot, which then offers nothing
        // and is no longer among the plots to build on: still there.
        let taken = snapshot.canvas.plots.remove(plot);
        snapshot.canvas.built_plots.push(taken);
        let built_on = stage(&snapshot, width, height);
        let (x_built, y_built) = at(&built_on);
        assert!(
            (x_built - x).abs() < 0.5,
            "still on the plot once it is built on: {x_built:.1} against {x:.1}"
        );
        assert!(
            (y_built - y_after).abs() <= built_on.building_w * 0.06,
            "still in the plot's row: {y_built:.1} against {y_after:.1}"
        );
    }

    /// The opening bar, in the real window (1100 by 900, a stage 848 high
    /// under the bar), with the camera at rest (v0.30 S1c): day 1 opens on
    /// whoever welcomes the player, with as many residents round them as
    /// any view of them at rest has (at least three) and the focal building
    /// whole; and zoomed out from there to the overview, four residents
    /// and two whole buildings, nothing cut. The camera
    /// does its part (`busiest_view`, `opening_view`); the rest is the
    /// day-1 composition (A1). Measured where the window puts the camera.
    #[gpui::test]
    fn the_first_screen_opens_on_the_focal_cluster(cx: &mut gpui::TestAppContext) {
        use gpui::VisualTestContext;
        crate::scene::pin_hour(Some(12));
        let snapshot = first_day();
        let (width, height) = (1100.0, 900.0);
        let stage = crate::diorama::stage(&snapshot, width, height);
        let welcomer = super::super::world_window::voices_now(&snapshot)[0].speaker;
        let index = snapshot
            .canvas
            .items
            .iter()
            .position(|item| item.id == welcomer)
            .unwrap();
        let (x, _, w, _) = stage.frame_of(index).expect("the welcomer is out");
        let recording = Recording {
            now: snapshot.clone(),
            done: snapshot.clone(),
            heard: Default::default(),
        };
        let window = cx.add_window(move |_, _| super::super::ProjectionView::controlled(recording));
        let view = window.root(cx).expect("the World");
        let cx = &mut VisualTestContext::from_window(window.into(), cx);
        cx.simulate_resize(gpui::size(gpui::px(1100.0), gpui::px(900.0)));
        cx.run_until_parked();
        let centre = view
            .read_with(cx, |view, _| view.looking.pan)
            .expect("the camera opens on the welcome");
        crate::scene::pin_hour(None);
        let speaker = x + w / 2.0;
        assert_eq!(
            centre,
            busiest_view(&stage, Some(speaker)),
            "the window opens where `busiest_view` says"
        );
        // Counted as the release harness counts them: everyone well inside
        // the window at rest, and each building wholly inside it.
        let (residents, whole, _) = rest_screen(&stage, centre);
        let rest = crate::diorama::Camera::rest_zoom(&stage);
        let half = stage.view_w / (2.0 * rest);
        let shown = crate::diorama::keep_on(centre, half, stage.width);
        // The most any view at rest with the welcomer in it shows.
        let most = (0..=400)
            .map(|step| stage.width * step as f32 / 400.0)
            .filter(|c| {
                (speaker - crate::diorama::keep_on(*c, half, stage.width)).abs() <= half * 0.8
            })
            .map(|c| rest_screen(&stage, c).0)
            .max()
            .unwrap_or(0);
        let out = stage.people.len();
        eprintln!(
            "first screen at rest: {residents} of {out} residents out ({most} at most), \
             {whole} whole buildings, centre {centre:.0}"
        );
        assert_eq!(
            residents, most,
            "as many residents as any view of the welcome"
        );
        assert!(
            residents >= 3.min(out),
            "{residents} residents on the first screen of {out} out"
        );
        // Out to the overview from there: the focal cluster, four
        // residents and two whole buildings, nothing cut. (v0.28 asked for
        // three: the scene has had the bar's height too since 2.0, so the
        // same window shows a little less of the street's length, and a
        // hillside of houses stands behind it where there was bare field.)
        let overview = opening_view(&stage, centre, || best_view(&stage, centre));
        let (residents, buildings) = first_screen(&stage, overview);
        assert!(
            residents >= 4 && buildings >= 2,
            "the overview: {residents} residents and {buildings} buildings"
        );
        assert_eq!(cut_at_the_edges(&stage, overview), 0, "nothing cut");
        assert!(whole >= 1, "the focal building whole on the first screen");
        assert!(
            (speaker - shown).abs() <= half * 0.8,
            "the welcomer is on the first screen"
        );
    }

    /// Each place of the second Pack opens on the same framing at every
    /// hour, its focal pieces whole: at dusk and at night as at noon,
    /// whoever keeps it still well in view (v0.29 round 2: the rust
    /// planet's dome garden cut at the right edge at dusk and night).
    #[test]
    fn a_place_opens_on_its_noon_framing_at_every_hour() {
        use crate::diorama::{stage_at, Clock};
        for (name, json) in [
            ("dust", include_str!("../../tests/fixtures/start-dust.json")),
            (
                "street",
                include_str!("../../tests/fixtures/start-street.json"),
            ),
            ("ice", include_str!("../../tests/fixtures/start-ice.json")),
        ] {
            let wire: world_pack_protocol::ProjectionSnapshotWire =
                serde_json::from_str(json).expect("a place's snapshot");
            let snapshot = ProjectionSnapshot::try_from(wire).expect("a snapshot");
            // Whoever is out to open the place on (its keeper).
            let keeper = |stage: &crate::diorama::Stage| {
                let spot = stage.people.first().expect("someone is out");
                let (x, _, w, _) = stage.frame_of(spot.index).expect("framed");
                x + w / 2.0
            };
            let noon_stage = stage_at(&snapshot, 1100.0, 848.0, Clock::at(12));
            let noon = best_view(&noon_stage, keeper(&noon_stage));
            assert_eq!(cut_at_the_edges(&noon_stage, noon), 0, "{name} at noon");
            for hour in [19, 23] {
                let stage = stage_at(&snapshot, 1100.0, 848.0, Clock::at(hour));
                let x = keeper(&stage);
                let own = best_view(&stage, x);
                let centre = framed_as_at_noon(&stage, x, own, noon);
                assert!(
                    cut_at_the_edges(&stage, centre) <= cut_at_the_edges(&stage, own),
                    "{name} at {hour}: no more cut at the window's edge than its own view"
                );
                assert!(
                    crowded_at_the_edges(&stage, centre) <= crowded_at_the_edges(&stage, own),
                    "{name} at {hour}: no more crowded against the edges than its own view"
                );
                // The rust planet's dome garden is whole and clear of the
                // edge at every hour.
                if name == "dust" {
                    assert_eq!(
                        crowded_at_the_edges(&stage, centre),
                        0,
                        "{name} at {hour}: nothing hard against the window's edge"
                    );
                }
                let half = stage.view_w / 2.0;
                let shown = centre.clamp(half, stage.width - half);
                assert!(
                    (x - shown).abs() <= half - 8.0,
                    "{name} at {hour}: the keeper is in view"
                );
            }
        }
    }

    /// The ice place opens on its nests, its plaza and its bridge, every one
    /// whole and clear of the window's edges, with its keeper in view, on
    /// one framing at noon, at dusk and at night, at the release window's
    /// size and a larger one (v0.29 round 3: night cut the nests at the
    /// left edge and the bridge at the right; noon left the nests out).
    #[test]
    fn the_ice_place_opens_on_its_nests_and_its_bridge_at_every_hour() {
        use crate::diorama::{stage_at, Clock, Stage};
        let wire: world_pack_protocol::ProjectionSnapshotWire =
            serde_json::from_str(include_str!("../../tests/fixtures/start-ice.json"))
                .expect("a place's snapshot");
        let snapshot = ProjectionSnapshot::try_from(wire).expect("a snapshot");
        let keeper = |stage: &Stage| {
            let spot = stage.people.first().expect("someone is out");
            let (x, _, w, _) = stage.frame_of(spot.index).expect("framed");
            x + w / 2.0
        };
        // As the window opens.
        let opening = |stage: &Stage, x: f32, noon: f32| opening_view(stage, x, || noon);
        for (width, height) in [(1100.0, 848.0), (1400.0, 950.0)] {
            let noon_stage = stage_at(&snapshot, width, height, Clock::at(12));
            let noon = best_view(&noon_stage, keeper(&noon_stage));
            let at_noon = opening(&noon_stage, keeper(&noon_stage), noon);
            for hour in [12, 19, 23] {
                let stage = stage_at(&snapshot, width, height, Clock::at(hour));
                let x = keeper(&stage);
                let centre = opening(&stage, x, noon);
                let half = stage.view_w / 2.0;
                let shown = centre.clamp(half, stage.width - half);
                let (left, right) = (shown - half, shown + half);
                let at = format!("{width}x{height} at {hour}:00");
                let mut nests = 0;
                let mut bridge = false;
                for spot in &stage.buildings {
                    let item = &snapshot.canvas.items[spot.index];
                    let is_nest = item.art.as_deref() == Some("snow-nest");
                    let is_bridge = item.shape == Some(world_projection::MarkShape::Bridge);
                    if !is_nest && !is_bridge {
                        continue;
                    }
                    let (from, to) = (spot.x - spot.w / 2.0, spot.x + spot.w / 2.0);
                    assert!(
                        from >= left + EDGE_ROOM && to <= right - EDGE_ROOM,
                        "{at}: the {} ({from:.0}..{to:.0}) is whole and clear of the edges \
                         of {left:.0}..{right:.0}",
                        item.label
                    );
                    nests += usize::from(is_nest);
                    bridge |= is_bridge;
                }
                assert!(
                    nests >= 2 && bridge,
                    "{at}: the nests and the bridge are there"
                );
                assert_eq!(cut_at_the_edges(&stage, centre), 0, "{at}: nothing cut");
                assert_eq!(
                    crowded_at_the_edges(&stage, centre),
                    0,
                    "{at}: nothing against the edges"
                );
                assert!(
                    (x - shown).abs() <= half - 8.0,
                    "{at}: the keeper is in view"
                );
                assert!(
                    (centre - at_noon).abs() <= stage.view_w * 0.03,
                    "{at}: framed as at noon ({centre:.0} against {at_noon:.0})"
                );
            }
        }
    }

    /// Where whoever welcomes the player on `snapshot` stands on `stage`.
    fn welcomer_x(snapshot: &ProjectionSnapshot, stage: &crate::diorama::Stage) -> f32 {
        let who = super::super::world_window::voices_now(snapshot)[0].speaker;
        let index = snapshot
            .canvas
            .items
            .iter()
            .position(|item| item.id == who)
            .expect("the welcomer");
        let (x, _, w, _) = stage.frame_of(index).expect("out");
        x + w / 2.0
    }

    /// The place on ice opens on its nests and its bridge again (1.0 P5;
    /// the v0.30 review: its first frame at rest showed the welcomer by
    /// two empty plots), the welcomer well in view, as close as that
    /// allows and never further out than the overview.
    #[test]
    fn the_ice_place_s_first_frame_holds_its_nests_and_bridge() {
        use super::super::first_frame::{first_frame, whole_at};
        use crate::diorama::{keep_on, stage_at, Camera, Clock};
        let wire: world_pack_protocol::ProjectionSnapshotWire =
            serde_json::from_str(include_str!("../../tests/fixtures/first-ice.json"))
                .expect("a wire snapshot");
        let snapshot = ProjectionSnapshot::try_from(wire).expect("a snapshot");
        for hour in [10, 15, 19] {
            let stage = stage_at(&snapshot, 1100.0, 848.0, Clock::at(hour));
            let speaker = welcomer_x(&snapshot, &stage);
            let (zoom, centre) = first_frame(&stage, speaker).expect("pulled back");
            let rest = Camera::rest_zoom(&stage);
            assert!(
                (1.0..rest).contains(&zoom),
                "{hour}: zoom {zoom} between 1 and {rest}"
            );
            let whole = whole_at(&stage, zoom, centre);
            let count = |want: &dyn Fn(&world_projection::CanvasItem) -> bool| {
                whole
                    .iter()
                    .filter(|index| want(&snapshot.canvas.items[**index]))
                    .count()
            };
            let nests = count(&|item| item.art.as_deref() == Some("snow-nest"));
            let bridge = count(&|item| item.shape == Some(world_projection::MarkShape::Bridge));
            assert!(
                nests >= 2 && bridge == 1,
                "{hour}: {nests} nests and {bridge} bridge whole"
            );
            let half = stage.view_w / (2.0 * zoom);
            let shown = keep_on(centre, half, stage.width);
            assert!(
                (speaker - shown).abs() <= half * 0.9,
                "{hour}: the welcomer in view"
            );
        }
    }

    /// The first day by the water keeps the close camera (the review's
    /// "must protect"): its view at rest already holds its homes, so the
    /// first frame is the camera at rest.
    #[test]
    fn the_first_day_by_the_water_opens_at_rest() {
        use crate::diorama::{stage_at, Clock};
        let snapshot = first_day();
        for hour in [10, 15, 19] {
            let stage = stage_at(&snapshot, 1100.0, 848.0, Clock::at(hour));
            let speaker = welcomer_x(&snapshot, &stage);
            assert_eq!(
                super::super::first_frame::first_frame(&stage, speaker),
                None,
                "{hour}"
            );
        }
    }
}
