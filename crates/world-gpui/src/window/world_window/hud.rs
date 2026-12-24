//! What floats over the scene: the gentle pointers, the almanac tag and
//! the handles over the sky, the player's hands, the card, and a
//! chapter's ending.

use super::*;
use crate::carrier::{Carrier, Mark, BINDING};
use crate::typeface::Typeset;
use gpui::rems;

impl ProjectionView {
    /// Whether the player's hands have anything to do here.
    pub(super) fn has_deeds(&self) -> bool {
        self.controller.is_some()
            && self.retelling.is_none()
            && !is_beginning(&self.snapshot)
            && !self.asleep()
            && self.snapshot.deeds().next().is_some()
    }

    /// The gentle pointer to show now, and how long it has shown: it keeps
    /// to the app's record (each once, none at what has been used), waits
    /// while anything else is going on, and never covers a line being said.
    pub(super) fn point(
        &mut self,
        width: f32,
        height: f32,
        spoken: Option<Area>,
    ) -> Option<(Pointer, f32)> {
        let record = pointers::record()?;
        let quiet = self.controller.is_some()
            && self.retelling.is_none()
            && !is_beginning(&self.snapshot)
            && self.looking.hands.is_none()
            && self.looking.asking.is_none()
            && !self.looking.drawer
            && !self.looking.photographing
            && chapter_just_ended(&self.snapshot, self.looking.chapter_read).is_none()
            && self
                .looking
                .gift_at
                .is_none_or(|at| since(Some(at)) > GIFT_SECONDS)
            && self
                .looking
                .opening
                .is_none_or(|at| since(Some(at)) > question_waits(&self.snapshot) + LINE_SECONDS);
        let clear = |pointer: Pointer| {
            spoken.is_none_or(|spoken| !hint_area(pointer, width, height).overlaps(&spoken))
        };
        if let Some((pointer, at)) = self.looking.pointer {
            let age = since(Some(at));
            if !record.used.contains(&pointer) && age < pointers::LASTS && quiet {
                return clear(pointer).then_some((pointer, age));
            }
            self.looking.pointer = None;
            self.looking.pointer_gone = Some(Instant::now());
        }
        let mut offered = BTreeSet::new();
        if self.has_deeds() {
            offered.insert(Pointer::Hands);
        }
        if card_order(&self.snapshot).len() > 1 && self.card_command().is_some() {
            offered.insert(Pointer::Cards);
        }
        offered.insert(Pointer::Drawer);
        if height >= ZOOM_HINT_ROOM {
            offered.insert(Pointer::Zoom);
        }
        if !self.snapshot.letters.is_empty() {
            offered.insert(Pointer::Letters);
        }
        if self.strip.is_some() {
            offered.insert(Pointer::Strip);
        }
        offered.retain(|pointer| clear(*pointer));
        let now = pointers::Now {
            open_for: since(self.looking.started),
            since_last: self.looking.pointer_gone.map(|at| since(Some(at))),
            quiet,
            offered,
        };
        let pointer = pointers::next(&record, &now)?;
        pointers::shown(pointer);
        self.looking.pointer = Some((pointer, Instant::now()));
        Some((pointer, 0.0))
    }

    /// A pointer as it shows, `age` seconds in: rising in on a spring and
    /// fading at the end, or simply there with Reduce Motion on.
    pub(super) fn pointer_hint(
        &self,
        pointer: Pointer,
        age: f32,
        caret: Caret,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let still = cx.reduce_motion();
        let fade = if still {
            1.0
        } else {
            ((pointers::LASTS - age) / 0.6).clamp(0.0, 1.0)
        };
        let hint = pointer_hint(
            pointer,
            caret,
            cx.listener(|this, _, _, cx| {
                cx.stop_propagation();
                this.looking.pointer = None;
                this.looking.pointer_gone = Some(Instant::now());
                cx.notify();
            }),
        )
        .opacity(fade);
        ui::spring_in(hint, format!("pointer-{}", pointer.key()), still).into_any_element()
    }

    /// The World's almanac tag, at the top left: what it is called, the
    /// day and the part of it, whatever its window has to say of the days
    /// to come, and how its states stand.
    fn render_tag(&self) -> Div {
        let previewing = self.card_command();
        let beginning = is_beginning(&self.snapshot);
        let mut lines = div().flex().flex_col().gap(px(3.0));
        for gauge in self.snapshot.gauges.iter().filter(|_| !beginning) {
            let by = previewing.and_then(|command| {
                command
                    .moves
                    .iter()
                    .find(|step| step.gauge == gauge.id)
                    .map(|step| step.by)
            });
            lines = lines.child(tag_line(gauge, by));
        }
        let when = (self.snapshot.world_time > 0).then(|| {
            // Named for the part of the day the sky shows.
            let dark = matches!(scene::daylight_now(), scene::Daylight::Night);
            let now = crate::i18n::now_label(
                &self.snapshot,
                dark,
                self.looking.sitting.goodnight || self.looking.sitting.asleep.is_some(),
            );
            match self
                .snapshot
                .calendar
                .as_ref()
                .and_then(|calendar| calendar.season.clone())
            {
                Some(season) => format!("{season} · {now}"),
                None => now,
            }
        });
        let name = self.plate.name.clone();
        let name = name.unwrap_or_else(|| self.snapshot.title.clone());
        div()
            .debug_selector(|| "almanac-tag".into())
            .max_w(rems(15.0))
            .min_w(rems(11.0))
            .px_4()
            .py_3()
            .rounded(px(4.0))
            .bg(scene_paper().opacity(0.95))
            .shadow_md()
            .flex()
            .flex_col()
            .child(
                div()
                    .text_lg()
                    .titled()
                    .line_height(gpui::relative(1.2))
                    .text_color(color(tokens::TEXT))
                    .child(crate::wrap::text(name)),
            )
            .children(when.map(|when| {
                div()
                    .text_sm()
                    .text_color(color(tokens::TEXT_SECONDARY))
                    .child(when)
            }))
            .children(self.plate.line.clone().map(|line| {
                div()
                    .text_xs()
                    .text_color(color(tokens::TEXT_SECONDARY))
                    .child(crate::wrap::text(line))
            }))
            .when(!self.snapshot.gauges.is_empty() && !beginning, |tag| {
                tag.child(
                    div()
                        .mt_2()
                        .pt_2()
                        .border_t_1()
                        .border_color(color(tokens::BORDER_STRONG).opacity(0.6))
                        .child(lines),
                )
            })
    }

    /// The slip under More: the pictures to keep of the World, looking
    /// closer, and what the window itself can do.
    fn render_more(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut slip = div()
            .id("more-slip")
            .debug_selector(|| "more-slip".into())
            .role(Role::Menu)
            .aria_label(ui::t("More"))
            .occlude()
            .w(rems(15.0))
            .p_2()
            .rounded(px(6.0))
            .bg(color(tokens::SURFACE))
            .shadow_lg()
            .flex()
            .flex_col();
        let away = |this: &mut Self| this.looking.more = false;
        let playing = !is_beginning(&self.snapshot) && self.retelling.is_none();
        if playing && self.controller.is_some() && !self.sitting_covers() {
            slip = slip
                .child(
                    more_row("photo-handle", Mark::Photo, "Photo", Some("P")).on_click(
                        cx.listener(move |this, _, window, cx| {
                            away(this);
                            this.take_photo(window, cx)
                        }),
                    ),
                )
                .child(
                    more_row("postcard-handle", Mark::Postcard, "Postcard", Some("C")).on_click(
                        cx.listener(move |this, _, window, cx| {
                            away(this);
                            this.take_postcard(window, cx)
                        }),
                    ),
                );
            if let Some(show) = self.strip.clone() {
                slip = slip.child(
                    more_row("strip-handle", Mark::Strip, "Show as a strip", Some("⌥⌘S"))
                        .aria_keyshortcuts("Alt+Meta+S")
                        .on_click(cx.listener(move |this, _, window, cx| {
                            away(this);
                            pointers::used(Pointer::Strip);
                            show(window, cx);
                            cx.notify();
                        })),
                );
            }
            slip = slip
                .child(rule())
                // Looking closer leaves the slip open, to look closer yet.
                .child(
                    more_row("zoom-in", Mark::Closer, "Closer", Some("+")).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.zoom_by(ZOOM_STEP, None, window, cx)
                        }),
                    ),
                )
                .child(
                    more_row("zoom-out", Mark::Farther, "Farther", Some("−")).on_click(
                        cx.listener(|this, _, window, cx| {
                            this.zoom_by(1.0 / ZOOM_STEP, None, window, cx)
                        }),
                    ),
                );
        }
        if let Some(open) = self.plate.share.clone() {
            slip = slip.when(playing, |slip| slip.child(rule())).child(
                more_row("share-handle", Mark::Share, "Share…", None).on_click(cx.listener(
                    move |this, _, window, cx| {
                        away(this);
                        open(window, cx);
                        cx.notify();
                    },
                )),
            );
        }
        if let Some(open) = self.plate.menu.clone() {
            slip = slip.child(more_row("world-menu", Mark::Menu, "Menu…", None).on_click(
                cx.listener(move |this, _, window, cx| {
                    away(this);
                    open(window, cx);
                    cx.notify();
                }),
            ));
        }
        slip
    }

    /// Whether More has anything under it.
    fn has_more(&self) -> bool {
        self.plate.menu.is_some()
            || self.controller.is_some()
                && self.retelling.is_none()
                && !is_beginning(&self.snapshot)
    }

    /// More, with its slip hanging from it when it is open: there
    /// whatever else is on screen, as the window's own menu is under it.
    pub(super) fn render_more_handle(
        &self,
        hint: Option<gpui::AnyElement>,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        if !self.has_more() {
            return None;
        }
        let open = self.looking.more;
        let under = if open {
            Some(self.render_more(cx).into_any_element())
        } else {
            hint
        };
        Some(
            div()
                .relative()
                .child(
                    handle("more-handle", Mark::More, None, "More", open)
                        .aria_expanded(open)
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.toggle_more(cx)
                        })),
                )
                .children(
                    under.map(|under| div().absolute().top(rems(2.6)).right_0().child(under)),
                ),
        )
    }

    /// Over the sky: the almanac tag at the left, and at the right the
    /// player's hands, the notebook and whatever else there is.
    pub(super) fn render_hud(
        &self,
        pointing: Option<(Pointer, f32)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut right = div().flex().items_start().gap_2();
        // A pointer at one of these handles hangs just under it.
        let hint = |pointers: &[Pointer], cx: &mut Context<Self>| {
            pointing
                .filter(|(pointer, _)| pointers.contains(pointer))
                .map(|(pointer, age)| self.pointer_hint(pointer, age, Caret::Up, cx))
        };
        let hint_under = |handle: Stateful<Div>, hint: Option<gpui::AnyElement>| {
            div()
                .relative()
                .child(handle)
                .children(hint.map(|hint| div().absolute().top(rems(2.6)).right_0().child(hint)))
        };
        let has_deeds = self.has_deeds();
        // One thing more at most beside the three: something just made, to
        // take back, or else whoever a favour is for, found in one click
        // (their card opens, with its words to say, and the camera goes to
        // them).
        let undo = self.undo_command().filter(|_| has_deeds);
        if let Some((_, title)) = &undo {
            right = right.child(
                handle("undo-handle", Mark::Undo, None, "Undo", false)
                    .aria_label(ui::t(format!("{title} (⌘Z)")))
                    .child(ui::t(title.clone()))
                    .on_click(cx.listener(|this, _, _, cx| this.undo(cx))),
            );
        }
        if let Some(favour) = self
            .snapshot
            .favour
            .as_ref()
            .filter(|favour| !favour.done && undo.is_none())
            .filter(|_| self.controller.is_some() && self.retelling.is_none() && !self.asleep())
        {
            let whom = favour.whom;
            let name = label_of(&self.snapshot, whom)
                .map(|name| first_name(&name))
                .unwrap_or_default();
            right = right.child(
                // Its tip is what the favour is, for whoever wonders what
                // "Find Sofia" asks of them.
                handle_told("favour-handle", Mark::Find, favour.note.clone())
                    .child(crate::i18n::find_whom(&name))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.ask(whom, cx)
                    })),
            );
        }
        // The player's own hands: build, plant, give, invite.
        if has_deeds {
            let open = self.looking.hands.is_some();
            let hands = handle(
                "hands-handle",
                Mark::Make,
                Some("Make"),
                "Make something (H)",
                open,
            )
            .aria_keyshortcuts("h")
            .aria_expanded(open)
            .on_click(cx.listener(|this, _, _, cx| this.toggle_hands(cx)));
            right = right.child(hint_under(hands, hint(&[Pointer::Hands], cx)));
        }
        let notebook = handle(
            "drawer-handle",
            Mark::Notebook,
            Some("Notebook"),
            "The notebook: story, letters, keepsakes and the book (⌘I)",
            false,
        )
        .aria_keyshortcuts("Meta+I")
        .aria_expanded(self.looking.drawer)
        .on_click(cx.listener(|this, _, _, cx| this.toggle_drawer(cx)));
        right = right.child(hint_under(
            notebook,
            hint(&[Pointer::Drawer, Pointer::Letters], cx),
        ));
        let more = hint(&[Pointer::Zoom, Pointer::Strip], cx);
        right = right.children(self.render_more_handle(more, cx));
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .p_4()
            .flex()
            .items_start()
            .justify_between()
            .gap_4()
            .child(self.render_tag().flex_shrink_0())
            // At large text in a narrow window the handles wrap at the
            // right, never over the tag.
            .child(right.flex_1().min_w(px(0.0)).flex_wrap().justify_end())
    }

    /// The corner of a window whose scene something else covers (the
    /// morning's letter, a farewell): More alone.
    pub(super) fn render_corner(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.render_more_handle(None, cx)
            .map(|more| div().absolute().top_0().right_0().p_4().child(more))
    }

    /// What the player's hands can make or do with `verb`, each thing
    /// once: its name (a second of the same told apart by a number), what
    /// it costs, and why it cannot be done now if it cannot.
    pub(crate) fn hand_things(&self, verb: &str) -> Vec<HandThing> {
        let mut things = Vec::<HandThing>::new();
        for (_, command, hand) in self
            .snapshot
            .deeds()
            .filter(|(_, _, hand)| hand.verb == verb)
        {
            let key = which(command, hand);
            if things.iter().any(|thing| thing.key == key) {
                continue;
            }
            let possible = self.snapshot.deeds().any(|(_, other_command, other)| {
                other.verb == verb
                    && which(other_command, other) == key
                    && other_command.unavailable.is_none()
            });
            // Two benches the player made are two tiles: the second one is
            // told apart by a number.
            let same_name = self
                .snapshot
                .deeds()
                .filter(|(_, _, other)| other.verb == verb && other.thing == hand.thing)
                .map(|(_, other_command, other)| which(other_command, other))
                .fold(Vec::<String>::new(), |mut keys, other| {
                    if !keys.contains(&other) {
                        keys.push(other);
                    }
                    keys
                });
            let label = match same_name.iter().position(|other| *other == key) {
                Some(index) if index > 0 => format!("{} {}", hand.thing, index + 1),
                _ => hand.thing.clone(),
            };
            things.push(HandThing {
                key,
                label,
                cost: hand.cost.clone(),
                reason: (!possible).then(|| command.unavailable.clone()).flatten(),
                possible,
                shape: hand_shape(&command.id, verb),
                command: command.id.clone(),
            });
        }
        things
    }

    /// The hand verbs there is anything to do with, in their order.
    pub(crate) fn hand_verbs(&self) -> Vec<&'static str> {
        VERBS
            .into_iter()
            .filter(|verb| self.snapshot.deeds().any(|(_, _, hand)| hand.verb == *verb))
            .collect()
    }

    /// The town's purse, as the World counts it, for weighing a cost: its
    /// gauge named "money", read as a number.
    pub(crate) fn purse(&self) -> Option<String> {
        self.snapshot
            .gauges
            .iter()
            .find(|gauge| gauge.id == "money")
            .map(|gauge| format!("{} · {}", gauge.label, gauge.reading))
    }

    /// The player's hands, open: the same drawn card a plot opens, with
    /// the verbs as tabs, and for the one picked what can be made, each
    /// as it would stand with what it costs; then where it goes or who it
    /// is for.
    pub(super) fn render_hands(&self, cx: &mut Context<Self>) -> Option<Div> {
        let hands = self.looking.hands.clone()?;
        let mut tabs = ui::region("hands-verbs", Role::TabList, "What to do")
            .flex()
            .flex_wrap()
            .gap_1();
        for verb in self.hand_verbs() {
            let chosen = hands.verb.as_deref() == Some(verb);
            tabs = tabs.child(verb_tab(verb, chosen).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.looking.hands = Some(Hands {
                        verb: Some(verb.to_string()),
                        thing: to_someone(verb).then(|| "*".to_string()),
                    });
                    cx.notify();
                },
            )));
        }
        let mut body = div().flex().flex_col().gap_2();
        let mut wide = false;
        match (hands.verb.as_deref(), hands.thing.as_deref()) {
            (Some(verb), Some(thing)) => {
                let named = self
                    .snapshot
                    .deeds()
                    .find(|(_, command, hand)| hand.verb == verb && which(command, hand) == thing)
                    .map(|(_, _, hand)| hand.thing.clone())
                    .unwrap_or_else(|| thing.to_string());
                let hint = match (verb, thing) {
                    ("Give", "*") => ui::t("Choose who to give a present to.").to_string(),
                    (_, "*") => ui::t("Choose who to invite out.").to_string(),
                    ("Move", _) => crate::i18n::choose_where(&named, true),
                    _ => crate::i18n::choose_where(&named, false),
                };
                if self.looking.free_offer {
                    body = body.child(ui::caption("On the house, to welcome you."));
                }
                body = body.child(div().text_sm().text_color(color(tokens::TEXT)).child(hint));
                // The first day's free thing opened by itself: it says how
                // to place it, and how to leave it for later, so the day's
                // card is never out of reach (v0.31's soft lock).
                if self.looking.free_offer {
                    body = body
                        .child(ui::caption(
                            "Click where you would like it in the scene. Or press Enter to do it later.",
                        ))
                        .child(
                            div().flex().justify_end().child(
                                ui::button("hands-later", "Later", ui::ButtonKind::Secondary)
                                    .debug_selector(|| "hands-later".into())
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.put_free_offer_away(cx);
                                    })),
                            ),
                        );
                }
                if self
                    .hand_targets()
                    .is_some_and(|targets| targets.is_empty())
                {
                    if let Some(reason) = self
                        .snapshot
                        .deeds()
                        .find(|(_, command, hand)| {
                            hand.verb == verb && (thing == "*" || which(command, hand) == thing)
                        })
                        .and_then(|(_, command, _)| command.unavailable.clone())
                    {
                        body = body.child(
                            div()
                                .text_xs()
                                .text_color(color(tokens::WARNING))
                                .child(reason),
                        );
                    }
                }
                if !to_someone(verb) {
                    let verb = verb.to_string();
                    body = body.child(
                        div()
                            .id("hands-back")
                            .role(Role::Button)
                            .aria_label(ui::t("Something else"))
                            .text_sm()
                            .text_color(color(tokens::ACCENT_TEXT))
                            .cursor_pointer()
                            .child(ui::t("Something else"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.looking.hands = Some(Hands {
                                    verb: Some(verb.clone()),
                                    thing: None,
                                });
                                cx.notify();
                            })),
                    );
                }
            }
            (Some(verb), None) => {
                wide = true;
                let mut grid = div()
                    .id("hands-things")
                    .role(Role::List)
                    .aria_label(ui::t("Make something"))
                    .max_h(px(430.0))
                    .overflow_y_scroll()
                    .flex()
                    .flex_wrap()
                    .gap_2();
                for thing in self.hand_things(verb) {
                    let (verb, key) = (verb.to_string(), thing.key.clone());
                    let tile = super::marking::offer_tile(
                        SharedString::from(format!("hands-thing-{}", thing.command)),
                        &thing.label,
                        thing
                            .reason
                            .clone()
                            .or(thing.cost.clone())
                            .unwrap_or_default(),
                        thing.possible,
                        false,
                        thing.shape,
                        None,
                    );
                    grid = grid.child(if thing.possible {
                        tile.on_click(cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.looking.hands = Some(Hands {
                                verb: Some(verb.clone()),
                                thing: Some(key.clone()),
                            });
                            cx.notify();
                        }))
                    } else {
                        tile
                    });
                }
                body = body.child(grid);
                if verb == "Build" && !mark::plots_of(&self.snapshot).is_empty() {
                    body = body.child(ui::caption(
                        "Bigger things are built on a plot: choose one in the scene.",
                    ));
                }
            }
            _ => {}
        }
        let columns = if wide { 3.0 } else { 2.0 };
        let width =
            columns * super::marking::OFFER_W + (columns - 1.0) * 8.0 + 32.0 + 6.0 + BINDING;
        Some(
            div()
                .absolute()
                .top(px(64.0))
                .right(px(16.0))
                .w(px(width))
                .child(
                    div()
                        .id("hands")
                        .role(Role::Group)
                        .aria_label(ui::t("Make something"))
                        // Nothing behind the panel hears a click on it:
                        // choosing the bench must not also put it down on
                        // whatever stood under the tile (the 1.0 play test's
                        // bench built at once, half off screen).
                        .occlude()
                        .p_4()
                        .pl(px(16.0 + BINDING))
                        .notebook()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .shadow_lg()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .child(ui::row_title("Make something"))
                                .children(self.purse().map(ui::caption)),
                        )
                        .child(tabs)
                        .child(body),
                ),
        )
    }

    /// Your turn: one card, whoever asks it large, one line, and the ways
    /// to leaf through the others and choose.
    pub(super) fn render_card(&self, cx: &mut Context<Self>) -> Option<Div> {
        let command = self.card_command()?;
        let count = card_order(&self.snapshot).len();
        let index = self.looking.card.min(count - 1);
        let answers = self.card_answers();
        let question = command.question.clone();
        let people = asker_ids(&self.snapshot, command.asker);
        let names = asker_faces(&self.snapshot, command.asker)
            .iter()
            .map(|name| first_name(name))
            .collect::<Vec<_>>();
        let face = if people.is_empty() {
            div()
                .flex_shrink_0()
                .size(px(44.0))
                .rounded_full()
                .bg(color(tokens::ACCENT_SOFT))
                .p(px(11.0))
                .child(clock_glyph().size_full())
        } else {
            let mut stack = div()
                .relative()
                .flex_shrink_0()
                .h(px(44.0))
                .w(px(44.0 + 26.0 * (people.len().min(2) - 1) as f32));
            for (position, person) in people.iter().take(2).enumerate().rev() {
                stack = stack.child(
                    div()
                        .absolute()
                        .top_0()
                        .left(px(position as f32 * 26.0))
                        .rounded(px(12.0))
                        .border_2()
                        .border_color(color(tokens::SURFACE))
                        .child(portrait(
                            likeness_of(&self.snapshot, *person),
                            40.0,
                            position == 0,
                        )),
                );
            }
            stack
        };
        let mut text = div().flex_1().min_w(px(0.0)).flex().flex_col().gap(px(2.0));
        // Who asks, with the card's way round (the dots, More) beside it:
        // one line for both keeps the card low over the quay.
        let names_line = names.join(" & ");
        // The morning's main question says so, over what it asks (v0.30 S4).
        let weighty = super::sitting::is_days_question(&self.snapshot, command);
        if weighty {
            text = text.child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color(tokens::ACCENT_TEXT))
                    .child(ui::t("Today's choice")),
            );
        }
        // A question's card says what is asked; a lone choice says itself.
        text = text.child(
            div()
                .text_lg()
                .titled()
                .line_height(gpui::relative(1.3))
                .child(crate::wrap::text(match &question {
                    Some(question) => question.prompt.clone(),
                    // The button says what the day's own card does.
                    None if arrival::passes_day(command) => "Whenever you're ready".into(),
                    None => command.title.clone(),
                })),
        );
        if self.looking.card_back {
            if !command.detail.is_empty() {
                text = text.child(ui::detail(command.detail.clone()));
            }
            let mut chips = div().pt_1().flex().flex_wrap().gap_1();
            for step in &command.moves {
                if let Some(gauge) = self
                    .snapshot
                    .gauges
                    .iter()
                    .find(|gauge| gauge.id == step.gauge)
                {
                    chips = chips.child(move_chip(&gauge.label, step.by));
                }
            }
            for effect in &command.effects {
                if command.moves.is_empty()
                    || !matches!(effect.change, EffectChange::Up | EffectChange::Down)
                {
                    chips = chips.child(effect_chip(effect));
                }
            }
            text = text.child(chips);
        }
        let mut dots = div().flex().items_center().gap(px(6.0));
        if count > 1 {
            dots = dots.child(arrow_button(
                "card-previous",
                "‹",
                "Previous card (↑)",
                cx.listener(|this, _, _, cx| this.cycle_card(-1, cx)),
            ));
            for step in 0..count {
                dots = dots.child(
                    div()
                        .size(px(if step == index { 8.0 } else { 6.0 }))
                        .rounded_full()
                        .bg(color(if step == index {
                            tokens::ACCENT
                        } else {
                            tokens::BORDER_STRONG
                        })),
                );
            }
            dots = dots.child(arrow_button(
                "card-next",
                "›",
                "Next card (↓)",
                cx.listener(|this, _, _, cx| this.cycle_card(1, cx)),
            ));
        }
        let id = command.id.clone();
        // The day passing says what it does; "Choose" said nothing.
        let choose_label: SharedString = if arrival::passes_day(command) {
            command.title.clone().into()
        } else {
            "Choose".into()
        };
        let actions = div()
            .flex()
            .items_center()
            .gap_3()
            .child(
                div()
                    .id("card-more")
                    .role(Role::Button)
                    .aria_label(ui::t(if self.looking.card_back {
                        "Less"
                    } else {
                        "More"
                    }))
                    .aria_expanded(self.looking.card_back)
                    .aria_keyshortcuts("Space")
                    .tooltip(ui::tip(if self.looking.card_back {
                        "Turn the card back (Space)"
                    } else {
                        "Turn the card over: what this would change (Space)"
                    }))
                    .tooltip_show_delay(ui::TIP_DELAY)
                    .text_sm()
                    .text_color(color(tokens::TEXT_SECONDARY))
                    .cursor_pointer()
                    .hover(|style| style.text_color(color(tokens::ACCENT_TEXT)))
                    .child(ui::t(if self.looking.card_back {
                        "Less"
                    } else {
                        "More"
                    }))
                    .on_click(cx.listener(|this, _, _, cx| this.turn_card(cx))),
            )
            .when(
                question.is_none() && command.unavailable.is_none(),
                |actions| {
                    actions.child(
                        ui::button("card-choose", choose_label, ButtonKind::Primary).on_click(
                            cx.listener(move |this, _, _, cx| this.invoke_command(id.clone(), cx)),
                        ),
                    )
                },
            );
        // Every answer to the question, on the card itself: pointing at one
        // leans toward it and the gauges show what it would move; clicking
        // it answers.
        let leaned = self.looking.answer.min(answers.len().saturating_sub(1));
        let mut replies = ui::region("answers", Role::Group, "Answers")
            .flex()
            .flex_col()
            .gap(px(4.0));
        if question.is_some() {
            for (position, answer) in answers.iter().enumerate() {
                let Some(reply) = self.snapshot.commands.get(*answer) else {
                    continue;
                };
                let id = reply.id.clone();
                let chosen = position == leaned;
                let row = answer_button(
                    position,
                    answers.len(),
                    reply.title.clone(),
                    chosen,
                    reply.unavailable.as_deref(),
                )
                .on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
                    if *hovered {
                        this.lean_to(position, cx);
                    }
                }));
                replies = replies.child(if reply.unavailable.is_some() {
                    row
                } else {
                    row.on_click(
                        cx.listener(move |this, _, _, cx| this.invoke_command(id.clone(), cx)),
                    )
                });
            }
        }

        let prompt = match &question {
            Some(question) => question.prompt.clone(),
            None => command.title.clone(),
        };
        // Nothing else to turn to and nobody asking: one line holds it all.
        let alone = count == 1 && question.is_none() && names.is_empty();
        let (top, beside) = if alone {
            (None, Some(actions))
        } else {
            (Some(actions), None)
        };
        let card = div()
            .id("turn-card")
            .role(Role::Group)
            .aria_label(if names.is_empty() {
                prompt.to_string()
            } else {
                format!("{}: {prompt}", names.join(" & "))
            })
            .px_6()
            .py_5()
            .letter()
            // The day's question comes sealed.
            .when(weighty, |card| card.sealed())
            .flex()
            .flex_col()
            .gap_2()
            .when(!alone, |card| {
                card.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap_3()
                        .child(div().min_w(px(0.0)).child(ui::caption(names_line)))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(dots)
                                .children(top),
                        ),
                )
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(face)
                    .child(text)
                    .children(beside),
            )
            .when(question.is_some(), |card| card.child(replies));
        Some(div().child(ui::spring_in(
            card,
            format!("card-{}-{index}", self.revision()),
            cx.reduce_motion(),
        )))
    }

    /// A chapter's ending, as a card of its own: its title, how it went,
    /// and the way on into the next.
    pub(super) fn render_chapter_end(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.controller.as_ref()?;
        let chapter = chapter_just_ended(&self.snapshot, self.looking.chapter_read)?;
        let number = chapter.number;
        let card = div()
            .p_6()
            .letter()
            .flex()
            .flex_col()
            .items_center()
            .gap_3()
            .child(ui::caption(crate::i18n::fill(
                "Chapter {number} ends",
                &[("number", &number.to_string())],
            )))
            .child(div().text_2xl().titled().child(chapter.title.clone()))
            .child(
                div()
                    .text_center()
                    .text_color(color(tokens::TEXT_SECONDARY))
                    .child(chapter.summary.clone()),
            )
            .child(
                div().pt_2().child(
                    ui::button(
                        "chapter-next",
                        format!("Begin chapter {}", number + 1),
                        ButtonKind::Primary,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.looking.chapter_read = Some(number);
                        cx.notify();
                    })),
                ),
            );
        Some(div().child(ui::arrive(card, format!("chapter-{number}"), 0)))
    }
}
