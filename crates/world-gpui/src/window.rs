use crate::typeface::Typeset;
use crate::ui::{self, color, ButtonKind};
use crate::ProjectionController;
use gpui::{
    div, prelude::*, px, relative, Context, Div, FontWeight, IntoElement, Render, SharedString,
    Styled, Window,
};
use world_projection::{
    BriefingItem, BriefingItemKind, CanvasItemKind, CollectionItem, CommandEffect, Ears,
    EffectChange, InspectorProjection, ProjectionCommand, ProjectionIntent, ProjectionSnapshot,
    SelectionId, TimelineItem, Tone, WhyNode,
};
use world_theme::tokens;

use crate::scene;

mod arrival;
mod drawer;
mod farewell;
mod first_frame;
mod glide;
mod keeping;
mod marking;
#[cfg(test)]
mod scene_film_tests;
mod sitting;
mod stories;
#[cfg(test)]
mod walk;
pub(crate) mod world_window;
pub use arrival::{first_screen_bar, first_screen_busy, FirstScreen};
pub use farewell::{Farewell, FarewellAction};
pub use sitting::Allowance;
#[cfg(test)]
pub(crate) use stories::{moment_strip, panel_scenes, strip_layout};
#[cfg(test)]
pub(crate) use world_window::{handle, pointer_hint, postcard_paper, Caret};
pub use world_window::{speech_pages, words_at_rest, RESTING_WORD_LIMIT};

const ENTITY_HISTORY_LIMIT: usize = 6;
const RELATION_HISTORY_LIMIT: usize = 6;
const ENTITY_RELATION_LIMIT: usize = 6;
const RELATION_ENDPOINT_LIMIT: usize = 6;
const EVENT_ENTITY_EFFECT_LIMIT: usize = 6;
const EVENT_RELATION_EFFECT_LIMIT: usize = 6;
/// How much of the history the drawer lists. Older moments stay reachable
/// through Why and each person's own history.
const HISTORY_LIMIT: usize = 40;

/// How tall a place to begin is drawn side by side, and stacked.
const BEGINNING_TALL: f32 = 360.0;
const BEGINNING_SHORT: f32 = 170.0;

pub struct ProjectionView {
    snapshot: ProjectionSnapshot,
    selected: Option<SelectionId>,
    controller: Option<Box<dyn ProjectionController>>,
    status: Option<String>,
    status_is_error: bool,
    show_header: bool,
    /// Moments whose everyday round the reader has unfolded in History.
    routine_open: std::collections::BTreeSet<u64>,
    /// How the World stood before the last turn, so whoever the turn moved
    /// can be seen walking to where they are now.
    before_turn: Option<ProjectionSnapshot>,
    /// On a return, which of the things that happened is being told, one at
    /// a time, before the page hands over to the player's turn.
    retelling: Option<usize>,
    /// What the player is looking at: presentation only.
    pub(crate) looking: world_window::Looking,
    /// Counts every time the World changed under this view (a turn, a
    /// branch, something said), so work that finishes later can tell
    /// whether the World it started in is still the one on screen.
    revision: u64,
    /// What the host does to show this World as a strip along the edge of
    /// the screen, if it can.
    strip: Option<Ask>,
    /// What the window it is in puts on its almanac tag and under More.
    plate: Plate,
    /// The stories open or just come: presentation only.
    reading: stories::Reading,
}

/// What the window a World is in says of it and can do for it, now that
/// the World's window has no bar of its own to say it in.
#[derive(Clone, Default)]
pub struct Plate {
    /// What the World is called, in the player's language: its own title
    /// when the window has none.
    pub name: Option<String>,
    /// When the next day comes, and the like.
    pub line: Option<String>,
    /// Opens the ways to share the World.
    pub share: Option<Ask>,
    /// Opens the app's own menu.
    pub menu: Option<Ask>,
}

/// Something the window does when the player asks for it.
pub type Ask = std::rc::Rc<dyn Fn(&mut Window, &mut gpui::App)>;

impl ProjectionView {
    pub fn new(snapshot: ProjectionSnapshot) -> Self {
        let selected = default_selection(&snapshot);
        let retelling = starts_retelling(&snapshot);
        let mut view = Self {
            snapshot,
            selected,
            controller: None,
            status: None,
            status_is_error: false,
            show_header: true,
            routine_open: Default::default(),
            before_turn: None,
            retelling,
            looking: Default::default(),
            revision: 0,
            strip: None,
            plate: Default::default(),
            reading: Default::default(),
        };
        view.looking.answer = view.first_available_answer();
        view
    }

    pub fn controlled<C>(controller: C) -> Self
    where
        C: ProjectionController + 'static,
    {
        let snapshot = controller.snapshot();
        let mut view = Self::new(snapshot);
        view.controller = Some(Box::new(controller));
        view
    }

    /// Leaves the title bar to the window that embeds this view, so a World
    /// is not named twice, one bar above the other.
    /// What the view is showing now.
    pub fn snapshot(&self) -> &ProjectionSnapshot {
        &self.snapshot
    }

    /// Offers a handle that shows this World as a strip, doing `show`.
    pub fn with_strip(mut self, show: impl Fn(&mut Window, &mut gpui::App) + 'static) -> Self {
        self.strip = Some(std::rc::Rc::new(show));
        self
    }

    /// What the window says and can do (see [`Plate`]). The window sets it
    /// as it draws, before this view does.
    pub fn set_plate(&mut self, plate: Plate) {
        self.plate = plate;
    }

    pub fn without_header(mut self) -> Self {
        self.show_header = false;
        self
    }

    /// When the app's language has changed since the World was last put
    /// into words, asks the World again, so everything on screen is in the
    /// new language at once rather than when the World is next opened.
    pub(crate) fn show_in_language_now(&mut self) {
        let now = world_i18n::language();
        let before = self.looking.shown_in.replace(now);
        if before.is_none_or(|before| before == now) {
            return;
        }
        if let Some(controller) = &self.controller {
            self.snapshot = controller.snapshot();
        }
        self.before_turn = None;
        self.reading.page = None;
        self.reading.back.clear();
        // A beat's scene was asked for in the old language: asked again,
        // its words in the new one (the World's revision is the same).
        self.looking.scene = None;
        self.looking.scene_world = None;
        self.looking.film_dock = None;
        self.beat_scene();
    }

    fn select(&mut self, selection: SelectionId, cx: &mut Context<Self>) {
        self.selected = Some(selection);
        self.status = None;
        self.status_is_error = false;
        cx.notify();
    }

    fn invoke_command(&mut self, command_id: String, cx: &mut Context<Self>) {
        // A World asleep is asked to do nothing (1.0 P2): its night stays
        // open to look at, and only its next sitting moves it.
        if self.controller.is_none() || self.asleep() {
            return;
        }
        // A day passes only as the sitting allows (v0.30 S4): once it has
        // passed every day it may, the Goodnight card comes up instead.
        let passes_day = self
            .snapshot
            .commands
            .iter()
            .any(|command| command.id == command_id && arrival::passes_day(command));
        if passes_day && !self.day_may_pass() {
            cx.notify();
            return;
        }
        let Some(controller) = self.controller.as_mut() else {
            return;
        };

        match controller.handle(ProjectionIntent::InvokeCommand(command_id)) {
            Ok(snapshot) => {
                // Only a day the World lived spends the sitting: a host that
                // held the day back (the demo's last) leaves it as it was.
                if passes_day && snapshot.world_time != self.snapshot.world_time {
                    self.day_passed();
                }
                let previous = self.selected;
                self.before_turn = Some(std::mem::replace(&mut self.snapshot, snapshot));
                self.revision += 1;
                self.retelling = None;
                self.turn_landed();
                self.selected = selection_for_snapshot(previous, &self.snapshot);
                self.status = None;
                self.status_is_error = false;
            }
            Err(error) => {
                self.status = Some(crate::i18n::fill(
                    "Couldn't continue: {error}",
                    &[("error", &world_i18n::tr_owned(&error.to_string()))],
                ));
                self.status_is_error = true;
            }
        }
        cx.notify();
    }

    /// Changes whenever the World moves on, so what is new animates in and
    /// what is not stays put.
    fn revision(&self) -> String {
        format!(
            "{}-{}",
            self.snapshot.world_time,
            self.snapshot.timeline.items.len()
        )
    }

    // ---- Reading column -------------------------------------------------

    fn render_status(&self) -> Option<Div> {
        let status = self.status.as_ref()?;
        let tone = if self.status_is_error {
            tokens::DANGER
        } else {
            tokens::ACCENT_TEXT
        };
        Some(
            div()
                .w_full()
                .px_3()
                .py_2()
                .rounded_md()
                .border_1()
                .border_color(color(tokens::BORDER))
                .bg(color(tokens::SURFACE))
                .text_sm()
                .text_color(color(tone))
                .child(crate::wrap::text(status.clone())),
        )
    }

    /// The beat being told on a return, if one is.
    fn current_beat(&self) -> Option<&BriefingItem> {
        let index = self.retelling?;
        self.snapshot.briefing.as_ref()?.beats().get(index).copied()
    }

    /// The scene the return film's beat plays, if the World stages one:
    /// asked of the World once a beat, as the beat begins, and kept.
    fn beat_scene(&mut self) -> Option<std::rc::Rc<world_projection::SceneScript>> {
        let index = self.retelling?;
        let key = (self.revision, index);
        if self.looking.scene.as_ref().map(|(at, _)| *at) != Some(key) {
            let event = match self.current_beat().and_then(|beat| beat.selection) {
                Some(SelectionId::Event(event)) => Some(event),
                _ => None,
            };
            let script = event
                .and_then(|event| {
                    self.controller
                        .as_mut()?
                        .story(world_projection::StoryRequest::Scene(event))
                })
                .and_then(|page| match page {
                    world_projection::StoryPage::Scene(script) if script.seconds > 0.0 => {
                        Some(std::rc::Rc::new(script))
                    }
                    _ => None,
                });
            // The World as it draws, made once for the whole beat.
            self.looking.scene_world = script.as_ref().and_then(|script| {
                match crate::diorama::staging::scene_snapshot(script, &self.snapshot) {
                    std::borrow::Cow::Owned(world) => Some(std::rc::Rc::new(world)),
                    std::borrow::Cow::Borrowed(_) => None,
                }
            });
            self.looking.scene = Some((key, script));
        }
        self.played_scene()
    }

    /// The World as the scene being played draws it, when that is not the
    /// World as it stands: its cast as they looked, and whoever of them
    /// has since gone.
    fn scene_world(&self) -> Option<std::rc::Rc<ProjectionSnapshot>> {
        self.played_scene().and(self.looking.scene_world.clone())
    }

    /// How far into the beat being told: since its clock started (held at
    /// its start until the camera is there and the place painted).
    fn beat_clock(&self) -> f32 {
        #[cfg(test)]
        if let Some(clock) = self.looking.beat_clock {
            return clock;
        }
        self.looking
            .beat_at
            .map_or(0.0, |at| at.elapsed().as_secs_f32())
    }

    /// How long the beat being told lasts: its scene's length, or a beat's
    /// while for a beat with no scene.
    fn beat_seconds(&mut self) -> f32 {
        self.beat_scene()
            .map_or(world_window::BEAT_SECONDS, |script| script.seconds)
    }

    /// The scene the beat being told plays, once asked for.
    fn played_scene(&self) -> Option<std::rc::Rc<world_projection::SceneScript>> {
        let index = self.retelling?;
        self.looking
            .scene
            .as_ref()
            .filter(|(at, _)| *at == (self.revision, index))
            .and_then(|(_, script)| script.clone())
    }

    /// The return film's next beat, however it is asked for (the Next
    /// button, a key, or the beat's own time running out): its clock starts
    /// again, so every beat is told for its full time.
    fn step_retelling(&mut self, cx: &mut Context<Self>) {
        self.looking.beat_at = Some(std::time::Instant::now());
        let count = self
            .snapshot
            .briefing
            .as_ref()
            .map(|briefing| briefing.beats().len())
            .unwrap_or(0);
        self.retelling = self
            .retelling
            .map(|index| index + 1)
            .filter(|index| *index < count);
        // Its scene asked for now, not on a frame.
        self.beat_scene();
        cx.notify();
    }

    fn end_retelling(&mut self, cx: &mut Context<Self>) {
        self.retelling = None;
        cx.notify();
    }

    /// One thing that happened while the player was away, told big: whose
    /// it was, what happened, and how far through the telling this is. The
    /// scene above lights up whoever it is about.
    fn render_retelling(&self, cx: &mut Context<Self>) -> Option<Div> {
        let index = self.retelling?;
        let beats = self.snapshot.briefing.as_ref()?.beats();
        let beat = *beats.get(index)?;
        let count = beats.len();
        let last = index + 1 == count;
        let faces = beat
            .selection
            .and_then(|selection| scene::event_actor(&self.snapshot, selection))
            .into_iter()
            .collect::<Vec<_>>();
        let mut dots = div().flex().items_center().gap(px(6.0));
        for step in 0..count {
            dots = dots.child(
                div()
                    .size(px(if step == index { 8.0 } else { 6.0 }))
                    .rounded_full()
                    .bg(color(if step <= index {
                        tokens::ACCENT
                    } else {
                        tokens::BORDER_STRONG
                    })),
            );
        }
        let mut body = div()
            .flex_1()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .gap_2()
            .child(
                div()
                    .text_xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(crate::wrap::text(beat.title.clone())),
            );
        if !beat.detail.is_empty() {
            body = body.child(ui::body(beat.detail.clone()));
        }
        let mut telling = div().flex().items_start().gap_4();
        if let Some(name) = faces.first() {
            // The face of what the camera is on (see `beat_subject`).
            let face = match beat_subject(&self.snapshot, beat).first() {
                Some(item) => world_window::portrait(
                    world_window::likeness_of(&self.snapshot, item.id),
                    52.0,
                    false,
                ),
                None => ui::avatar(&world_i18n::tr_owned(name), 52.0),
            };
            telling = telling.child(if beat.tone == Tone::Neutral {
                face
            } else {
                face.border_2()
                    .border_color(color(scene::tone_token(beat.tone)))
            });
        }
        telling = telling.child(body);
        let card = div()
            .p_6()
            .rounded_md()
            .border_1()
            .border_color(color(scene::tone_token(beat.tone)))
            .bg(color(tokens::SURFACE))
            .shadow_md()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(ui::section_label(crate::i18n::fill(
                        "While you were away · {beat} of {count}",
                        &[
                            ("beat", &(index + 1).to_string()),
                            ("count", &count.to_string()),
                        ],
                    )))
                    .child(
                        div()
                            .id("retelling-skip")
                            .text_sm()
                            .text_color(color(tokens::TEXT_SECONDARY))
                            .cursor_pointer()
                            .hover(|style| style.text_color(color(tokens::ACCENT_TEXT)))
                            .child(ui::t("Skip to your turn"))
                            .on_click(cx.listener(|this, _, _, cx| this.end_retelling(cx))),
                    ),
            )
            .child(ui::slide_in(
                telling,
                format!("retelling-{}-{index}", self.revision()),
            ))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_3()
                    .child(dots)
                    .child(
                        ui::button(
                            "retelling-next",
                            if last { "Your turn →" } else { "Next →" },
                            ButtonKind::Primary,
                        )
                        .debug_selector(|| "retelling-next".into())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if last {
                                this.end_retelling(cx)
                            } else {
                                this.step_retelling(cx)
                            }
                        })),
                    ),
            );
        Some(card)
    }

    /// What happened, told in order as a short story rather than a grid of
    /// equal boxes.
    fn render_story(&self, cx: &mut Context<Self>) -> Option<Div> {
        let briefing = self.snapshot.briefing.as_ref()?;
        let beats = briefing.beats();
        if beats.is_empty() {
            return None;
        }
        let count = beats.len();
        let mut story = div().flex().flex_col();
        for (index, item) in beats.into_iter().enumerate() {
            story = story.child(ui::arrive(
                self.story_beat(item, index + 1 == count, cx),
                format!("beat-{}-{index}", self.revision()),
                index,
            ));
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(ui::section_label(if count == 1 {
                    "What happened".to_string()
                } else {
                    format!("What happened · {count}")
                }))
                .child(story),
        )
    }

    fn story_beat(&self, item: &BriefingItem, last: bool, cx: &mut Context<Self>) -> Div {
        // Whoever it happened to, when the World says: a face is read
        // before a sentence.
        let actor = item
            .selection
            .and_then(|selection| scene::event_actor(&self.snapshot, selection));
        let face = match actor {
            Some(name) => ui::avatar(&world_i18n::tr_owned(&name), 26.0),
            None => div()
                .size(px(26.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(8.0))
                        .rounded_full()
                        .bg(color(scene::tone_token(item.tone))),
                ),
        };
        // Trouble and good news wear their colour on the face, the way a
        // RimWorld letter wears it on its edge.
        let face = if item.tone == Tone::Neutral {
            face
        } else {
            face.rounded_full()
                .border_2()
                .border_color(color(scene::tone_token(item.tone)))
        };
        let marker = div()
            .flex()
            .flex_col()
            .items_center()
            .w(px(26.0))
            .flex_shrink_0()
            .child(face)
            .child(if last {
                div()
            } else {
                div()
                    .flex_1()
                    .w(px(1.0))
                    .mt_1()
                    .bg(color(tokens::BORDER_STRONG))
            });

        let mut text = div()
            .flex_1()
            .min_w(px(0.0))
            .pb(px(if last { 0.0 } else { 18.0 }))
            .flex()
            .flex_col()
            .gap_1()
            .pt(px(2.0))
            .child(ui::row_title(item.title.clone()));
        if !item.detail.is_empty() {
            text = text.child(
                ui::detail(item.detail.clone())
                    .line_clamp(3)
                    .text_ellipsis(),
            );
        }
        if let Some(selection) = item.selection {
            let id = SharedString::from(format!("story-{}", selection.stable_key()));
            text = text.child(
                div()
                    .id(id)
                    .mt_1()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(color(tokens::TEXT_TERTIARY))
                    .cursor_pointer()
                    .hover(|style| style.text_color(color(tokens::ACCENT_TEXT)))
                    .child(ui::t("Why?"))
                    .on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx))),
            );
        }

        div().flex().gap_3().child(marker).child(text)
    }

    /// Where a World begins: before anything is on stage, when every choice
    /// comes with a picture of the World it starts, the choices are the
    /// pictures. A new game screen, not a form.
    fn render_beginning(&self, two_columns: bool, cx: &mut Context<Self>) -> Option<Div> {
        if !is_beginning(&self.snapshot) || self.controller.is_none() {
            return None;
        }
        let mut cards = div().w_full().flex().gap_4();
        cards = if two_columns { cards } else { cards.flex_col() };
        for (index, command) in self.snapshot.commands.iter().enumerate() {
            let Some(scenery) = command.scenery else {
                continue;
            };
            let command_id = command.id.clone();
            let card = div()
                .id(SharedString::from(format!("begin-{}", command.id)))
                .flex_1()
                .min_w(px(0.0))
                .rounded_md()
                .overflow_hidden()
                .border_1()
                .border_color(color(tokens::BORDER))
                .bg(color(tokens::SURFACE))
                .cursor_pointer()
                .hover(|style| style.border_color(color(tokens::ACCENT)).shadow_md())
                .active(|style| style.bg(color(tokens::ROW_SELECTED)))
                .flex()
                .flex_col()
                .child(
                    div()
                        .w_full()
                        // Side by side the places are the whole first
                        // screen, so their pictures take the room; stacked
                        // on a narrow window they stay short enough to scroll.
                        .h(px(if two_columns {
                            BEGINNING_TALL
                        } else {
                            BEGINNING_SHORT
                        }))
                        .child(match &command.preview {
                            // The place as it will first stand, people and
                            // all, drawn the way its window draws it.
                            Some(preview) => crate::diorama::cover(
                                Some(scenery),
                                &preview
                                    .canvas
                                    .marks
                                    .iter()
                                    .map(|mark| mark.shape)
                                    .collect::<Vec<_>>(),
                                preview.canvas.items.clone(),
                                preview.drawings.clone(),
                            )
                            .size_full()
                            .into_any_element(),
                            None => ui::scenery_cover(&scenery, &command.id)
                                .size_full()
                                .into_any_element(),
                        }),
                )
                .child(
                    div()
                        .p_4()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(ui::heading(command.title.clone()))
                        .child(ui::detail(command.detail.clone()))
                        .child(
                            div()
                                .pt_1()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(color(tokens::ACCENT_TEXT))
                                .child(ui::t("Begin here →")),
                        ),
                )
                .on_click(
                    cx.listener(move |this, _, _, cx| this.invoke_command(command_id.clone(), cx)),
                );
            cards = cards.child(ui::arrive(card, format!("begin-{index}"), index));
        }
        Some(cards)
    }

    /// How things stand: the standing facts a return does not need to lead
    /// with, set after the story and the decision.
    fn render_standing(&self, cx: &mut Context<Self>) -> Option<Div> {
        let briefing = self.snapshot.briefing.as_ref()?;
        let status = briefing
            .items
            .iter()
            .filter(|item| item.kind == BriefingItemKind::Status)
            .collect::<Vec<_>>();
        if status.is_empty() {
            return None;
        }
        let mut grid = div().flex().flex_wrap().gap_3();
        for item in status {
            grid = grid.child(self.standing_card(item, cx));
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_3()
                .child(ui::section_label("Where things stand"))
                .child(grid),
        )
    }

    fn standing_card(&self, item: &BriefingItem, cx: &mut Context<Self>) -> impl IntoElement {
        let id = item
            .selection
            .map(|selection| format!("standing-{}", selection.stable_key()))
            .unwrap_or_else(|| format!("standing-static-{}", item.title));
        let mut card = div()
            .id(SharedString::from(id))
            .min_w(px(240.0))
            .flex_1()
            .p_3()
            .rounded_md()
            .bg(color(tokens::SURFACE))
            .border_1()
            .border_color(color(tokens::BORDER))
            .when(item.tone != Tone::Neutral, |card| {
                card.border_l_4()
                    .border_color(color(scene::tone_token(item.tone)))
            })
            .flex()
            .flex_col()
            .gap_1()
            .child(ui::row_title(item.title.clone()));
        if !item.detail.is_empty() {
            card = card.child(ui::detail(item.detail.clone()));
        }
        if let Some(selection) = item.selection {
            card = card
                .cursor_pointer()
                .hover(|style| style.border_color(color(tokens::BORDER_STRONG)))
                .on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)));
        }
        card
    }

    // ---- Sidebar ----------------------------------------------------------

    fn render_cast(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !has_collection_panel(&self.snapshot) {
            return None;
        }
        let mut list = div().flex().flex_col().gap(px(2.0));
        for item in &self.snapshot.collection.items {
            list = list.child(self.cast_row(item, cx));
        }
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .child(div().px_3().child(ui::section_label(collection_title(
                    &self.snapshot.collection.title,
                ))))
                .child(list),
        )
    }

    fn cast_row(&self, item: &CollectionItem, cx: &mut Context<Self>) -> impl IntoElement {
        let selection = item.id;
        let selected = self.selected == Some(selection);
        let is_actor = self
            .snapshot
            .canvas
            .items
            .iter()
            .any(|canvas| canvas.id == selection && canvas.kind == CanvasItemKind::Actor);
        let mut face = ui::avatar(&item.title, 30.0);
        if !is_actor {
            face = face.rounded_md();
        }
        let mut text = div()
            .min_w(px(0.0))
            .flex()
            .flex_col()
            .child(ui::row_title(item.title.clone()).truncate());
        if !item.subtitle.is_empty() {
            text = text.child(ui::caption(capitalize(&item.subtitle)));
        }
        ui::list_row(
            SharedString::from(format!("collection-{}", selection.stable_key())),
            selected,
        )
        .flex_row()
        .items_center()
        .gap_3()
        .child(face)
        .child(text)
        .on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)))
    }

    /// Everything that happened, newest first, grouped by the moment it
    /// happened in rather than stamped on every line. Each moment tells
    /// its story; its everyday round folds into one line that opens.
    fn render_history(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !has_timeline_panel(&self.snapshot) {
            return None;
        }
        let (shown, hidden) = history_window(&self.snapshot.timeline.items, HISTORY_LIMIT);
        // Wrapped lines need a width to wrap in, all the way down.
        let mut history = div().w_full().flex().flex_col().gap_1();
        for section in history_sections(history_groups(shown.into_iter())) {
            let key = section.newest;
            let mut rows = div().w_full().flex().flex_col().gap(px(2.0));
            for item in &section.story {
                rows = rows.child(self.history_row(item, cx));
            }
            if !section.routine.is_empty() {
                if self.routine_open.contains(&key) {
                    for item in &section.routine {
                        rows = rows.child(self.history_row(item, cx));
                    }
                } else {
                    rows = rows.child(self.routine_row(key, &section.routine, cx));
                }
            }
            history = history
                .child(
                    div()
                        .px_3()
                        .pt_2()
                        .child(ui::caption(section.label(&self.snapshot))),
                )
                .child(rows);
        }
        if hidden > 0 {
            history = history.child(div().px_3().pt_2().child(ui::caption(crate::i18n::fill(
                "{hidden} earlier moments",
                &[("hidden", &hidden.to_string())],
            ))));
        }
        Some(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().px_3().child(ui::section_label("History")))
                .child(history),
        )
    }

    /// One thing that happened: the face of whoever it happened to and
    /// what happened, in the World's own words. The full account is one
    /// click away.
    fn history_row(&self, item: &TimelineItem, cx: &mut Context<Self>) -> impl IntoElement {
        let selection = item.id;
        let selected = self.selected == Some(selection);
        let actor = scene::event_actor(&self.snapshot, selection);
        let face = match &actor {
            Some(name) => ui::avatar(&world_i18n::tr_owned(name), 20.0),
            None => div()
                .size(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .size(px(6.0))
                        .rounded_full()
                        .bg(color(tokens::TEXT_TERTIARY)),
                ),
        };
        // The line is what happened; the summary under it only when it
        // says something the line did not.
        let summary = history_summary(&item.subtitle, actor.as_deref());
        let mut text = div()
            .min_w(px(0.0))
            .flex_1()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(
                ui::body(item.title.clone())
                    .w_full()
                    .line_clamp(2)
                    .text_ellipsis(),
            );
        if !summary.is_empty() && !item.title.contains(summary.as_str()) {
            text = text.child(ui::caption(summary).truncate());
        }
        ui::list_row(
            SharedString::from(format!("timeline-{}", selection.stable_key())),
            selected,
        )
        .py(px(6.0))
        .flex_row()
        .items_start()
        .gap_2()
        .child(face)
        .child(text)
        .on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)))
    }

    /// A moment's everyday round, folded: the faces of those it involved
    /// and how much of it there was. Clicking unfolds it.
    fn routine_row(
        &self,
        world_time: u64,
        items: &[&TimelineItem],
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let mut faces = div().flex().flex_row();
        let mut seen = Vec::new();
        for item in items {
            if let Some(name) = scene::event_actor(&self.snapshot, item.id) {
                if !seen.contains(&name) && seen.len() < 4 {
                    faces = faces.child(
                        div()
                            .when(!seen.is_empty(), |face| face.ml(px(-6.0)))
                            .child(ui::avatar(&name, 16.0)),
                    );
                    seen.push(name);
                }
            }
        }
        ui::list_row(SharedString::from(format!("routine-{world_time}")), false)
            .py(px(4.0))
            .flex_row()
            .items_center()
            .gap_2()
            .child(faces)
            .child(ui::caption(everyday_label(items.len())))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.routine_open.insert(world_time);
                cx.notify();
            }))
    }

    // ---- Look closer ------------------------------------------------------

    fn render_inspector(&self, cx: &mut Context<Self>) -> Option<Div> {
        let selection = self.selected?;
        let inspector = self.snapshot.inspector(selection)?;
        let mut panel = inspector_panel(inspector);
        // Someone's, somewhere's or something's life, as the World tells it.
        let told = matches!(selection, SelectionId::Entity(_))
            && self.controller.is_some()
            && self
                .snapshot
                .canvas
                .items
                .iter()
                .any(|item| item.id == selection);
        if told {
            let words = if self
                .snapshot
                .canvas
                .items
                .iter()
                .any(|item| item.id == selection && item.kind == CanvasItemKind::Actor)
            {
                "Their story"
            } else {
                "Its story"
            };
            panel =
                panel.child(div().child(
                    ui::button("inspector-story", words, ButtonKind::Secondary).on_click(
                        cx.listener(move |this, _, _, cx| this.open_legend(selection, cx)),
                    ),
                ));
        }

        if let SelectionId::Entity(entity) = selection {
            let relations = self.snapshot.relations_for_entity(entity);
            if !relations.is_empty() {
                let mut items = div().flex().flex_col().gap(px(2.0));
                for relation in relations.iter().take(ENTITY_RELATION_LIMIT) {
                    items = items.child(self.linked_row(
                        "entity-current-relation",
                        SelectionId::Relation(*relation),
                        "Relationship",
                        cx,
                    ));
                }
                panel = panel.child(linked_section(
                    "Connected to",
                    items,
                    relations.len().saturating_sub(ENTITY_RELATION_LIMIT),
                ));
            }

            let history = self.snapshot.entity_history(entity);
            if !history.is_empty() {
                let mut items = div().flex().flex_col().gap(px(2.0));
                for item in history.iter().take(ENTITY_HISTORY_LIMIT) {
                    items = items.child(self.moment_row("entity-history", item, cx));
                }
                panel = panel.child(linked_section(
                    "What changed it",
                    items,
                    history.len().saturating_sub(ENTITY_HISTORY_LIMIT),
                ));
            }
        }

        if let SelectionId::Relation(relation) = selection {
            let endpoints = self.snapshot.entities_for_relation(relation);
            if !endpoints.is_empty() {
                let mut items = div().flex().flex_col().gap(px(2.0));
                for entity in endpoints.iter().take(RELATION_ENDPOINT_LIMIT) {
                    items = items.child(self.linked_row(
                        "relation-current-endpoint",
                        SelectionId::Entity(*entity),
                        "",
                        cx,
                    ));
                }
                panel = panel.child(linked_section(
                    "Between",
                    items,
                    endpoints.len().saturating_sub(RELATION_ENDPOINT_LIMIT),
                ));
            }

            let history = self.snapshot.relation_history(relation);
            if !history.is_empty() {
                let mut items = div().flex().flex_col().gap(px(2.0));
                for item in history.iter().take(RELATION_HISTORY_LIMIT) {
                    items = items.child(self.moment_row("relation-history", item, cx));
                }
                panel = panel.child(linked_section(
                    "How it changed",
                    items,
                    history.len().saturating_sub(RELATION_HISTORY_LIMIT),
                ));
            }
        }

        if let SelectionId::Event(event) = selection {
            let changed_entities = self.snapshot.directly_changed_entities(event);
            let changed_relations = self.snapshot.directly_changed_relations(event);
            if !changed_entities.is_empty() || !changed_relations.is_empty() {
                let mut items = div().flex().flex_col().gap(px(2.0));
                for entity in changed_entities.iter().take(EVENT_ENTITY_EFFECT_LIMIT) {
                    items = items.child(self.linked_row(
                        "event-entity-effect",
                        SelectionId::Entity(*entity),
                        "",
                        cx,
                    ));
                }
                for relation in changed_relations.iter().take(EVENT_RELATION_EFFECT_LIMIT) {
                    items = items.child(self.linked_row(
                        "event-relation-effect",
                        SelectionId::Relation(*relation),
                        "Relationship",
                        cx,
                    ));
                }
                let hidden = changed_entities
                    .len()
                    .saturating_sub(EVENT_ENTITY_EFFECT_LIMIT)
                    + changed_relations
                        .len()
                        .saturating_sub(EVENT_RELATION_EFFECT_LIMIT);
                panel = panel.child(linked_section("What this changed", items, hidden));
            }
        }

        Some(panel)
    }

    /// A person, place, or relationship named inside another one's details.
    fn linked_row(
        &self,
        prefix: &str,
        selection: SelectionId,
        fallback: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (title, subtitle) = self
            .snapshot
            .inspector(selection)
            .map(|inspector| (inspector.title.clone(), inspector.subtitle.clone()))
            .unwrap_or_else(|| (fallback.to_string(), String::new()));
        let mut row = ui::list_row(
            SharedString::from(format!("{prefix}-{}", selection.stable_key())),
            false,
        )
        .child(ui::row_title(title));
        if !subtitle.is_empty() {
            row = row.child(ui::caption(subtitle));
        }
        row.on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)))
    }

    /// A moment in someone's history.
    fn moment_row(
        &self,
        prefix: &str,
        item: &TimelineItem,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selection = item.id;
        let mut row = ui::list_row(
            SharedString::from(format!("{prefix}-{}", selection.stable_key())),
            false,
        )
        .child(
            div()
                .flex()
                .justify_between()
                .gap_3()
                .child(ui::row_title(item.title.clone()))
                .child(ui::caption(crate::i18n::moment_label(
                    &self.snapshot,
                    item.world_time,
                ))),
        );
        if !item.subtitle.is_empty() {
            row = row.child(
                ui::detail(item.subtitle.clone())
                    .line_clamp(2)
                    .text_ellipsis(),
            );
        }
        row.on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)))
    }

    fn render_influence(&self, cx: &mut Context<Self>) -> Option<Div> {
        let SelectionId::Event(event) = self.selected? else {
            return None;
        };
        let raw_influence = self.snapshot.influence(event);
        if raw_influence.is_empty() {
            return None;
        }
        let semantic_influence = self.snapshot.semantic_influence(event);
        let semantic_path = self.snapshot.semantic_path_details(event);

        let visible = semantic_influence.len();
        let max_depth = semantic_influence
            .iter()
            .map(|(depth, _)| *depth)
            .max()
            .unwrap_or_default();
        let mut other_nodes = div().flex().flex_col().gap(px(2.0));
        let mut other_count = 0_usize;
        for (depth, item) in &semantic_influence {
            if semantic_path
                .iter()
                .any(|(_, path_item, _)| path_item.id == item.id)
            {
                continue;
            }
            other_count += 1;
            if other_count <= 6 {
                other_nodes = other_nodes.child(self.influence_node(*depth, item, cx));
            }
        }

        let summary = if visible == 0 {
            "Nothing anyone would notice has come of it yet.".to_string()
        } else {
            format!(
                "{visible} {} so far, up to {max_depth} {} removed.",
                if visible == 1 {
                    "thing followed from it"
                } else {
                    "things followed from it"
                },
                if max_depth == 1 { "step" } else { "steps" },
            )
        };

        let mut panel = ui::card().flex().flex_col().gap_3().child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(ui::heading("What it led to"))
                .child(ui::detail(summary)),
        );

        if !semantic_path.is_empty() {
            let path_len = semantic_path.len();
            let mut path_nodes = div().flex().flex_col().gap(px(2.0));
            let shown: Vec<usize> = if path_len <= 6 {
                (0..path_len).collect()
            } else {
                (0..2).chain(path_len - 3..path_len).collect()
            };
            for (position, index) in shown.iter().enumerate() {
                if path_len > 6 && position == 2 {
                    path_nodes = path_nodes.child(div().px_3().py_1().child(ui::caption(
                        crate::i18n::fill(
                            "{steps} steps in between",
                            &[("steps", &(path_len - 5).to_string())],
                        ),
                    )));
                }
                let (_, item, effect) = &semantic_path[*index];
                path_nodes = path_nodes.child(self.semantic_path_node(item, effect, cx));
            }
            panel = panel.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(ui::section_label("How it unfolded"))
                    .child(path_nodes),
            );
        }

        if other_count > 0 {
            let mut others = div()
                .flex()
                .flex_col()
                .gap_1()
                .child(ui::section_label("Also because of it"))
                .child(other_nodes);
            if other_count > 6 {
                others = others.child(div().px_3().child(ui::caption(crate::i18n::fill(
                    "{hidden} more",
                    &[("hidden", &(other_count - 6).to_string())],
                ))));
            }
            panel = panel.child(others);
        }
        Some(panel)
    }

    fn render_why(&self, cx: &mut Context<Self>) -> Option<Div> {
        let SelectionId::Event(event) = self.selected? else {
            return None;
        };
        // An older event carries no chain of causes in the snapshot, but
        // can still be branched from.
        let why = self.snapshot.why(event);
        if why.is_none()
            && !self
                .snapshot
                .timeline
                .items
                .iter()
                .any(|item| item.id == SelectionId::Event(event))
        {
            return None;
        }

        let mut nodes = div().flex().flex_col().gap(px(2.0));
        for node in why.iter().flat_map(|why| why.nodes.iter().take(10)) {
            nodes = nodes.child(self.why_node(node, cx));
        }

        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .child(ui::heading("Why it happened"));

        Some(
            ui::card()
                .flex()
                .flex_col()
                .gap_3()
                .child(header)
                .child(nodes),
        )
    }

    fn semantic_path_node(
        &self,
        item: &TimelineItem,
        effect: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selection = item.id;
        let mut row = ui::list_row(
            SharedString::from(format!("semantic-path-{}", selection.stable_key())),
            false,
        )
        .child(
            div()
                .flex()
                .justify_between()
                .gap_3()
                .child(ui::row_title(item.title.clone()))
                .child(ui::caption(crate::i18n::moment_label(
                    &self.snapshot,
                    item.world_time,
                ))),
        );
        let effect = world_projection::effect_headline(effect);
        if !effect.is_empty() {
            row = row.child(ui::detail(effect.to_string()).line_clamp(2).text_ellipsis());
        }
        row.on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)))
    }

    fn influence_node(
        &self,
        depth: usize,
        item: &TimelineItem,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selection = item.id;
        let distance = if depth == 1 {
            "Directly".to_string()
        } else {
            format!("{depth} steps on")
        };
        let mut row = ui::list_row(
            SharedString::from(format!("influence-{}", selection.stable_key())),
            false,
        )
        .child(
            div()
                .flex()
                .justify_between()
                .gap_3()
                .child(ui::row_title(item.title.clone()))
                .child(ui::caption(distance)),
        );
        if !item.subtitle.is_empty() {
            row = row.child(
                ui::detail(item.subtitle.clone())
                    .line_clamp(2)
                    .text_ellipsis(),
            );
        }
        row.on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)))
    }

    fn why_node(&self, node: &WhyNode, cx: &mut Context<Self>) -> impl IntoElement {
        let selection = SelectionId::Event(node.event);
        let selected = node.depth == 0;
        let mut row = ui::list_row(
            SharedString::from(format!("why-event-{}", node.event)),
            selected,
        )
        .pl(px(12.0 + 16.0 * node.depth.min(4) as f32))
        .child(
            div()
                .flex()
                .gap_2()
                .child(if node.depth == 0 {
                    div()
                } else {
                    ui::caption("because")
                })
                .child(ui::row_title(node.title.clone())),
        );
        if !node.subtitle.is_empty() {
            row = row.child(
                ui::detail(node.subtitle.clone())
                    .line_clamp(2)
                    .text_ellipsis(),
            );
        }
        row.on_click(cx.listener(move |this, _, _, cx| this.select(selection, cx)))
    }

    fn render_closer_look(&self, cx: &mut Context<Self>) -> Option<Div> {
        if !has_exploration(&self.snapshot, self.selected) {
            return None;
        }
        let parts = [
            self.render_inspector(cx),
            self.render_why(cx),
            self.render_influence(cx),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>();
        if parts.is_empty() {
            return None;
        }
        let mut section = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(ui::section_label("Look closer"));
        for part in parts {
            section = section.child(part);
        }
        Some(section)
    }
}

impl Render for ProjectionView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // This view's own held hour (asleep, a farewell) holds its scene
        // alone, while it draws: any other World window keeps the clock.
        let hour = self.held_hour();
        scene::with_view_hour(hour, || {
            self.looking.drawn_at_hour = Some(scene::hour_now());
            self.draw(window, cx)
        })
    }
}

impl ProjectionView {
    /// The hour this view holds its scene at, over the clock, if any: the
    /// farewell's, or the night while the World sleeps.
    pub fn held_hour(&self) -> Option<u32> {
        if let Some(farewell) = &self.looking.farewell {
            return Some(farewell.hour);
        }
        // Not yet while the evening darkens towards it after Goodnight:
        // the day's own sky shows under the dusk until then.
        self.looking
            .sitting
            .asleep
            .as_ref()
            .is_some_and(|asleep| asleep.night_held())
            .then_some(sitting::ASLEEP_HOUR)
    }

    fn draw(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // After dark the World's cards and buttons are the night's own,
        // dark as the dark appearance, so nothing over the scene is
        // brighter than its sky.
        world_theme::set_dark_or_night(
            matches!(
                window.appearance(),
                gpui::WindowAppearance::Dark | gpui::WindowAppearance::VibrantDark
            ),
            scene::daylight_now() == scene::Daylight::Night,
        );
        // Text as large as the player asked for, everywhere in the window.
        window.set_rem_size(px(crate::rem_size()));
        self.show_in_language_now();
        let world = self.render_world(window, cx);
        let mut root = div()
            .size_full()
            .in_text()
            .bg(color(tokens::WINDOW))
            .text_color(color(tokens::TEXT))
            .flex()
            .flex_col();
        if self.show_header {
            root = root.child(
                div()
                    .h(px(52.0))
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .px_5()
                    .border_b_1()
                    .border_color(color(tokens::BORDER))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::SEMIBOLD)
                            .truncate()
                            .child(crate::wrap::text(self.snapshot.title.clone())),
                    ),
            );
        }
        root.child(div().flex_1().min_h(px(0.0)).w_full().child(world))
    }
}

/// A timeline line without the actor's name in front of it: the face beside
/// it already says who.
fn history_summary(subtitle: &str, actor: Option<&str>) -> String {
    let Some(actor) = actor else {
        return subtitle.to_string();
    };
    if subtitle == actor {
        return String::new();
    }
    subtitle
        .strip_prefix(actor)
        .and_then(|rest| rest.strip_prefix(" · "))
        .unwrap_or(subtitle)
        .to_string()
}

/// One consequence of a choice, as a small coloured chip: "↑ Trust",
/// "Sea Finch → repaired".
/// A return is told as a sequence when the Pack says it is one and there
/// is something to tell.
fn starts_retelling(snapshot: &ProjectionSnapshot) -> Option<usize> {
    let briefing = snapshot.briefing.as_ref()?;
    (briefing.returned && !briefing.beats().is_empty()).then_some(0)
}

/// What a return beat is about, as the things on the scene it shows: the
/// person it happened to (the event's "Who"), else what it happened to
/// ("With"), the people and things before the places they stand in (never
/// the whole place for a catch that left it). Found by the World's own
/// names for them, which every language shares (see [`items_named`]), so
/// the camera, the glow and the face are on the same thing whatever
/// language the window is in.
fn beat_subject<'a>(
    snapshot: &'a ProjectionSnapshot,
    beat: &BriefingItem,
) -> Vec<&'a world_projection::CanvasItem> {
    let Some(selection) = beat.selection else {
        return Vec::new();
    };
    if !matches!(selection, SelectionId::Event(_)) {
        return snapshot
            .canvas
            .items
            .iter()
            .filter(|item| item.id == selection)
            .collect();
    }
    let Some(inspector) = snapshot.inspector(selection) else {
        return Vec::new();
    };
    let named = |labels: [&str; 2]| {
        let mut items = Vec::new();
        for row in inspector
            .sections
            .iter()
            .flat_map(|section| section.rows.iter())
            .filter(|row| labels.contains(&row.label.as_str()))
        {
            for name in row.value.split(", ") {
                for item in items_named(snapshot, name) {
                    if !items
                        .iter()
                        .any(|known: &&world_projection::CanvasItem| known.id == item.id)
                    {
                        items.push(item);
                    }
                }
            }
        }
        items
    };
    let who = named([world_projection::EVENT_WHO_ROW, "Actor"]);
    if !who.is_empty() {
        return who;
    }
    let with = named([world_projection::EVENT_WITH_ROW, "Targets"]);
    let not_places = with
        .iter()
        .copied()
        .filter(|item| item.kind != CanvasItemKind::Place)
        .collect::<Vec<_>>();
    if not_places.is_empty() {
        with
    } else {
        not_places
    }
}

/// Who and what a return beat is about (see [`beat_subject`]), or the
/// person, place or relationship it points at.
fn beat_targets(
    snapshot: &ProjectionSnapshot,
    beat: &BriefingItem,
) -> std::collections::BTreeSet<SelectionId> {
    match beat.selection {
        Some(selection) if !matches!(selection, SelectionId::Event(_)) => {
            return std::iter::once(selection).collect();
        }
        _ => {}
    }
    beat_subject(snapshot, beat)
        .into_iter()
        .map(|item| item.id)
        .collect()
}

/// The things on the scene called `name` as the World names them (an
/// event's "Who" row, untranslated), found in every language: by the
/// label as it is shown (translated, so `name` is put in the reader's
/// script first), the label as the World wrote it, or the thing's own
/// inspector, which keeps its untranslated name.
fn items_named<'a>(
    snapshot: &'a ProjectionSnapshot,
    name: &'a str,
) -> impl Iterator<Item = &'a world_projection::CanvasItem> + 'a {
    let shown = world_i18n::tr_owned(name);
    snapshot.canvas.items.iter().filter(move |item| {
        item.label == name
            || item.label == shown
            || snapshot
                .inspector(item.id)
                .is_some_and(|inspector| inspector.title == name)
    })
}

/// The people a choice concerns, by name: the asker, or both ends of the
/// relationship it is about.
fn asker_faces(snapshot: &ProjectionSnapshot, asker: Option<SelectionId>) -> Vec<String> {
    let Some(asker) = asker else {
        return Vec::new();
    };
    let name_of = |id: SelectionId| {
        snapshot
            .canvas
            .items
            .iter()
            .find(|item| item.id == id)
            .map(|item| item.label.clone())
    };
    if let Some(link) = snapshot
        .canvas
        .links
        .iter()
        .find(|link| link.selection == Some(asker))
    {
        return [link.from, link.to]
            .into_iter()
            .filter_map(name_of)
            .collect();
    }
    name_of(asker)
        .or_else(|| {
            snapshot
                .inspector(asker)
                .map(|inspector| inspector.title.clone())
        })
        .into_iter()
        .collect()
}

/// A small clock face, for letting time pass.
fn clock_glyph() -> gpui::Canvas<()> {
    gpui::canvas(
        |_, _, _| (),
        move |bounds: gpui::Bounds<gpui::Pixels>, _, window, _| {
            use gpui::{point, px, PathBuilder};
            let ink: gpui::Hsla = color(tokens::ACCENT_TEXT).into();
            let o = bounds.origin;
            let side = f32::from(bounds.size.width.min(bounds.size.height));
            let centre = point(o.x + px(side / 2.0), o.y + px(side / 2.0));
            let mut ring = PathBuilder::stroke(px(2.0));
            let radius = side / 2.0 - 1.0;
            let steps = 24;
            for step in 0..=steps {
                let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
                let at = point(
                    centre.x + px(radius * angle.cos()),
                    centre.y + px(radius * angle.sin()),
                );
                if step == 0 {
                    ring.move_to(at);
                } else {
                    ring.line_to(at);
                }
            }
            if let Ok(path) = ring.build() {
                window.paint_path(path, ink);
            }
            let mut hands = PathBuilder::stroke(px(2.0));
            hands.move_to(point(centre.x, centre.y - px(radius * 0.6)));
            hands.line_to(centre);
            hands.line_to(point(centre.x + px(radius * 0.45), centre.y));
            if let Ok(path) = hands.build() {
                window.paint_path(path, ink);
            }
        },
    )
}

/// How a choice moves one gauge: "Trust ▲▲".
fn move_chip(label: &str, by: i32) -> Div {
    div()
        .px_2()
        .py(px(1.0))
        .rounded_full()
        .bg(color(tokens::ACCENT_SOFT))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(tokens::ACCENT_TEXT))
        .child(format!("{label} {}", scene::movement_arrows(by)))
}

fn effect_chip(effect: &CommandEffect) -> Div {
    let (text, ground) = match effect.tone {
        Tone::Neutral => (tokens::TEXT_SECONDARY, tokens::ROW_HOVER),
        Tone::Good => (tokens::SUCCESS, tokens::SUCCESS_SOFT),
        Tone::Warning => (tokens::WARNING, tokens::WARNING_SOFT),
        Tone::Bad => (tokens::DANGER, tokens::DANGER_SOFT),
    };
    let label = match &effect.change {
        EffectChange::Up => format!("↑ {}", effect.label),
        EffectChange::Down => format!("↓ {}", effect.label),
        EffectChange::To(value) => format!("{} → {value}", effect.label),
    };
    div()
        .px_2()
        .py(px(1.0))
        .rounded_full()
        .bg(color(ground))
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(color(text))
        .child(label)
}

/// A moment in a World, named the way a person would say it.
fn collection_title(title: &str) -> String {
    // "World Contents" is what the projection layer calls a list of everything
    // in a World; to someone reading it, those are the people and places.
    if title.is_empty() || title == "World Contents" {
        "People and places".into()
    } else {
        title.to_string()
    }
}

pub(crate) fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

struct HistoryGroup<'a> {
    world_time: u64,
    items: Vec<&'a TimelineItem>,
}

/// A World with nothing on stage yet whose every choice shows the World it
/// would start.
pub fn is_beginning(snapshot: &ProjectionSnapshot) -> bool {
    snapshot.canvas.items.is_empty()
        && !snapshot.commands.is_empty()
        && snapshot
            .commands
            .iter()
            .all(|command| command.scenery.is_some())
}

/// The newest part of History: items up to the `limit`th thing that
/// happened to someone, with the everyday round in between riding along
/// free, since it folds away. Also how many stories were left out.
fn history_window(items: &[TimelineItem], limit: usize) -> (Vec<&TimelineItem>, usize) {
    let mut stories = 0;
    let mut shown = Vec::new();
    for item in items {
        if !item.routine {
            if stories == limit {
                break;
            }
            stories += 1;
        }
        shown.push(item);
    }
    let hidden = items[shown.len()..]
        .iter()
        .filter(|item| !item.routine)
        .count();
    (shown, hidden)
}

/// A stretch of History under one heading: a moment where something
/// happened, or several quiet moments in a row folded into one.
struct HistorySection<'a> {
    newest: u64,
    oldest: u64,
    story: Vec<&'a TimelineItem>,
    routine: Vec<&'a TimelineItem>,
}

impl HistorySection<'_> {
    fn label(&self, snapshot: &ProjectionSnapshot) -> String {
        crate::i18n::span_label(snapshot, self.oldest, self.newest)
    }
}

/// Moments where nothing happened to anyone run together, so a long quiet
/// stretch reads as one line rather than a column of identical ones.
fn history_sections<'a>(groups: Vec<HistoryGroup<'a>>) -> Vec<HistorySection<'a>> {
    let mut sections: Vec<HistorySection<'a>> = Vec::new();
    for group in groups {
        let (routine, story): (Vec<_>, Vec<_>) =
            group.items.into_iter().partition(|item| item.routine);
        match sections.last_mut() {
            Some(quiet) if story.is_empty() && quiet.story.is_empty() => {
                quiet.oldest = group.world_time;
                quiet.routine.extend(routine);
            }
            _ => sections.push(HistorySection {
                newest: group.world_time,
                oldest: group.world_time,
                story,
                routine,
            }),
        }
    }
    sections
}

fn everyday_label(count: usize) -> String {
    match count {
        1 => "Everyday life".to_string(),
        count => format!("Everyday life · {count} things"),
    }
}

/// Consecutive timeline items that share a moment, in the order given.
fn history_groups<'a>(items: impl Iterator<Item = &'a TimelineItem>) -> Vec<HistoryGroup<'a>> {
    let mut groups: Vec<HistoryGroup<'a>> = Vec::new();
    for item in items {
        match groups.last_mut() {
            Some(group) if group.world_time == item.world_time => group.items.push(item),
            _ => groups.push(HistoryGroup {
                world_time: item.world_time,
                items: vec![item],
            }),
        }
    }
    groups
}

fn linked_section(title: &str, items: Div, hidden: usize) -> Div {
    let mut section = div()
        .flex()
        .flex_col()
        .gap_1()
        .child(ui::section_label(title.to_string()))
        .child(items.mx(px(-12.0)));
    if hidden > 0 {
        section = section.child(ui::caption(crate::i18n::fill(
            "{hidden} more",
            &[("hidden", &hidden.to_string())],
        )));
    }
    section
}

fn has_exploration(snapshot: &ProjectionSnapshot, selected: Option<SelectionId>) -> bool {
    !snapshot.canvas.items.is_empty()
        || selected
            .and_then(|selection| snapshot.inspector(selection))
            .is_some()
        || matches!(selected, Some(SelectionId::Event(event)) if snapshot.why(event).is_some())
}

fn has_collection_panel(snapshot: &ProjectionSnapshot) -> bool {
    !snapshot.collection.items.is_empty()
}

fn has_timeline_panel(snapshot: &ProjectionSnapshot) -> bool {
    !snapshot.timeline.items.is_empty()
}

fn default_selection(snapshot: &ProjectionSnapshot) -> Option<SelectionId> {
    snapshot
        .collection
        .items
        .first()
        .map(|item| item.id)
        .or_else(|| snapshot.timeline.items.first().map(|item| item.id))
}

fn selection_for_snapshot(
    previous: Option<SelectionId>,
    snapshot: &ProjectionSnapshot,
) -> Option<SelectionId> {
    previous
        .filter(|selection| snapshot.inspector(*selection).is_some())
        .or_else(|| default_selection(snapshot))
}

fn inspector_panel(inspector: &InspectorProjection) -> Div {
    let mut header = div()
        .flex()
        .flex_col()
        .gap_1()
        .child(ui::heading(inspector.title.clone()));
    if !inspector.subtitle.is_empty() {
        header = header.child(ui::caption(capitalize(&inspector.subtitle)));
    }
    let mut body = div().flex().flex_col().gap_4().child(header);

    for section in inspector.display_sections() {
        let mut rows = div().flex().flex_col();
        let mut shown = 0;
        for row in &section.rows {
            shown += 1;
            rows = rows.child(
                div()
                    .flex()
                    .justify_between()
                    .gap_4()
                    .py(px(6.0))
                    .border_b_1()
                    .border_color(color(tokens::BORDER))
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .text_color(color(tokens::TEXT_SECONDARY))
                            .child(row.label.clone()),
                    )
                    .child(
                        div()
                            .min_w(px(0.0))
                            .text_sm()
                            .line_height(relative(1.45))
                            .text_color(color(tokens::TEXT))
                            .child(row.value.clone()),
                    ),
            );
        }
        if shown == 0 {
            continue;
        }
        body = body.child(
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(ui::section_label(section.title.clone()))
                .child(rows),
        );
    }

    ui::card().flex().flex_col().gap_4().child(body)
}

#[cfg(test)]
mod focus_hierarchy_tests {
    use super::{
        default_selection, has_collection_panel, has_exploration, has_timeline_panel,
        history_groups, history_sections, history_window, selection_for_snapshot, starts_retelling,
    };
    use world_projection::{
        CollectionItem, InspectorProjection, ProjectionSnapshot, SelectionId, TimelineItem,
    };

    fn entity_selection() -> SelectionId {
        SelectionId::Entity(Default::default())
    }

    #[test]
    fn a_portrait_is_the_person_as_the_scene_draws_them() {
        use world_projection::{CanvasItem, CanvasItemKind, Drawing, Mood};
        let person =
            world_projection::person_base("jonas").with("jonas", world_projection::short_hair());
        let item = CanvasItem {
            id: entity_selection(),
            kind: CanvasItemKind::Actor,
            label: "Jonas".into(),
            detail: String::new(),
            x: 0.0,
            y: 0.0,
            changes: Vec::new(),
            shape: None,
            at: None,
            look: None,
            drawing: Some(person.id.clone()),
            stance: None,
            standing: None,
            mood: Some(Mood::Cross),
            spot: None,
            px: None,
            home: None,
            day: Vec::new(),
            built: None,
            ..Default::default()
        };
        let mut snapshot = ProjectionSnapshot {
            drawings: vec![
                person.clone(),
                Drawing::new("someone else", 0.4, Vec::new()),
            ],
            ..ProjectionSnapshot::default()
        };
        snapshot.canvas.items.push(item.clone());
        let likeness = super::world_window::likeness_of(&snapshot, item.id);
        assert_eq!(likeness.drawing.as_ref(), snapshot.drawing_of(&item));
        assert_eq!(likeness.mood, Mood::Cross);
    }

    #[test]
    fn only_a_return_with_something_to_tell_is_told_as_a_sequence() {
        use world_projection::{BriefingItem, BriefingItemKind, BriefingProjection, Tone};
        let briefing = |returned: bool, kind: BriefingItemKind| ProjectionSnapshot {
            briefing: Some(BriefingProjection {
                eyebrow: String::new(),
                title: String::new(),
                items: vec![BriefingItem {
                    selection: None,
                    title: "Jonas asked Leo for help".into(),
                    detail: String::new(),
                    kind,
                    tone: Tone::Neutral,
                }],
                returned,
            }),
            ..ProjectionSnapshot::default()
        };
        assert_eq!(
            starts_retelling(&briefing(true, BriefingItemKind::Beat)),
            Some(0)
        );
        assert_eq!(
            starts_retelling(&briefing(false, BriefingItemKind::Beat)),
            None
        );
        assert_eq!(
            starts_retelling(&briefing(true, BriefingItemKind::Status)),
            None,
            "a quiet stretch has nothing to tell"
        );
    }

    #[test]
    fn quiet_moments_run_together_and_a_story_starts_a_new_heading() {
        let item = |world_time: u64, routine: bool| TimelineItem {
            id: entity_selection(),
            world_time,
            title: String::new(),
            subtitle: String::new(),
            caused_by: Vec::new(),
            routine,
        };
        // Newest first: quiet at 30 and 20, a story at 10, quiet at 5 and 0.
        let items = [
            item(30, true),
            item(20, true),
            item(10, false),
            item(10, true),
            item(5, true),
            item(0, true),
        ];
        let sections = history_sections(history_groups(items.iter()));
        let shape = sections
            .iter()
            .map(|section| {
                (
                    section.label(&ProjectionSnapshot::default()),
                    section.story.len(),
                    section.routine.len(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            shape,
            [
                ("Time 20–30".to_string(), 0, 2),
                ("Time 10".to_string(), 1, 1),
                ("Time 0–5".to_string(), 0, 2),
            ]
        );
    }

    #[test]
    fn history_counts_stories_and_lets_the_everyday_round_ride_along() {
        let item = |routine: bool| TimelineItem {
            id: entity_selection(),
            world_time: 1,
            title: String::new(),
            subtitle: String::new(),
            caused_by: Vec::new(),
            routine,
        };
        // Newest first: a story, three routine things, two stories, routine.
        let items = [false, true, true, true, false, false, true].map(item);
        let (shown, hidden) = history_window(&items, 2);
        // Up to the second story, with the routine between them included.
        assert_eq!(shown.len(), 5);
        assert_eq!(hidden, 1);
        let (shown, hidden) = history_window(&items, 10);
        assert_eq!((shown.len(), hidden), (items.len(), 0));
    }

    fn event_selection() -> SelectionId {
        SelectionId::Event(Default::default())
    }

    fn inspector(selection: SelectionId) -> InspectorProjection {
        InspectorProjection {
            selection,
            title: "Selection".into(),
            subtitle: String::new(),
            sections: Vec::new(),
        }
    }

    fn snapshot_with_entity_and_event() -> ProjectionSnapshot {
        let entity = entity_selection();
        let event = event_selection();
        let mut snapshot = ProjectionSnapshot::default();
        snapshot.collection.items.push(CollectionItem {
            id: entity,
            title: "World".into(),
            subtitle: String::new(),
        });
        snapshot.timeline.items.push(TimelineItem {
            id: event,
            world_time: 1,
            title: "Changed".into(),
            subtitle: String::new(),
            caused_by: Vec::new(),
            routine: false,
        });
        snapshot.inspectors.insert(entity, inspector(entity));
        snapshot.inspectors.insert(event, inspector(event));
        snapshot
    }

    #[test]
    fn empty_world_keeps_focus_without_empty_exploration_chrome() {
        let snapshot = ProjectionSnapshot::default();
        assert!(!has_collection_panel(&snapshot));
        assert!(!has_timeline_panel(&snapshot));
        assert!(!has_exploration(&snapshot, None));
    }

    #[test]
    fn semantic_content_restores_navigation_and_exploration() {
        let snapshot = snapshot_with_entity_and_event();
        assert!(has_collection_panel(&snapshot));
        assert!(has_timeline_panel(&snapshot));
        assert!(has_exploration(&snapshot, Some(entity_selection())));
    }

    #[test]
    fn default_selection_prefers_semantic_collection_over_latest_event() {
        let snapshot = snapshot_with_entity_and_event();
        assert_eq!(default_selection(&snapshot), Some(entity_selection()));
    }

    #[test]
    fn valid_entity_selection_persists_across_snapshots() {
        let snapshot = snapshot_with_entity_and_event();
        assert_eq!(
            selection_for_snapshot(Some(entity_selection()), &snapshot),
            Some(entity_selection())
        );
    }

    #[test]
    fn explicitly_selected_event_persists_while_it_still_exists() {
        let snapshot = snapshot_with_entity_and_event();
        assert_eq!(
            selection_for_snapshot(Some(event_selection()), &snapshot),
            Some(event_selection())
        );
    }

    #[test]
    fn invalid_previous_selection_falls_back_to_semantic_default() {
        let entity = entity_selection();
        let mut snapshot = ProjectionSnapshot::default();
        snapshot.collection.items.push(CollectionItem {
            id: entity,
            title: "World".into(),
            subtitle: String::new(),
        });
        snapshot.inspectors.insert(entity, inspector(entity));
        assert_eq!(
            selection_for_snapshot(Some(event_selection()), &snapshot),
            Some(entity)
        );
    }

    #[test]
    fn timeline_event_is_used_when_collection_is_empty() {
        let event = event_selection();
        let mut snapshot = ProjectionSnapshot::default();
        snapshot.timeline.items.push(TimelineItem {
            id: event,
            world_time: 1,
            title: "Changed".into(),
            subtitle: String::new(),
            caused_by: Vec::new(),
            routine: false,
        });
        snapshot.inspectors.insert(event, inspector(event));
        assert_eq!(default_selection(&snapshot), Some(event));
    }
}
