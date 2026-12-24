//! The three things words come on, in place of cards: a letter (what the
//! World asks and tells), speech (what somebody says) and the notebook
//! (the player's own: what they make, keep and look up). Each is paper of
//! its own cut, so what a thing is shows before a word of it is read.

use gpui::{canvas, prelude::*, px, Div, Hsla, Pixels, Styled};
use world_theme::tokens;

use crate::art;
use crate::ui::color;
use crate::window::world_window::scene_paper;

// Every ink here is mixed as the element is built, never as it is painted:
// a reading surface keeps its own light only while it is being built
// (`world_theme::reading`), so an ink asked for later would be the night's.

fn ink(token: tokens::Token, opacity: f32) -> Hsla {
    Hsla::from(color(token)).opacity(opacity)
}

/// What is drawn on a carrier's paper, under its words, filling it.
fn on_paper(paint: impl Fn(&mut gpui::Window, f32, f32, f32, f32) + 'static) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            paint(
                window,
                f32::from(bounds.origin.x),
                f32::from(bounds.origin.y),
                f32::from(bounds.size.width),
                f32::from(bounds.size.height),
            );
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// How far a letter's ruled edge keeps from the paper's.
const RULE_IN: f32 = 6.0;
/// How wide the notebook's binding is.
pub const BINDING: f32 = 14.0;

/// Making an element one of the three. Asked before its other children, as
/// what is drawn on the paper goes under them.
pub trait Carrier: Styled + ParentElement + Sized {
    /// A letter: square-cut paper with a ruled edge.
    fn letter(self) -> Self {
        let rule = ink(tokens::BORDER_STRONG, 0.75);
        let fine = ink(tokens::BORDER_STRONG, 0.35);
        self.rounded(px(4.0))
            .bg(scene_paper())
            .shadow_lg()
            .child(on_paper(move |window, x, y, w, h| {
                for (inset, thick, ink) in [(RULE_IN, 1.0, rule), (RULE_IN + 3.0, 1.0, fine)] {
                    let (l, t) = (x + inset, y + inset);
                    let (wide, tall) = (w - inset * 2.0, h - inset * 2.0);
                    if wide <= 0.0 || tall <= 0.0 {
                        return;
                    }
                    art::rect(window, l, t, wide, thick, 0.0, ink);
                    art::rect(window, l, t + tall - thick, wide, thick, 0.0, ink);
                    art::rect(window, l, t, thick, tall, 0.0, ink);
                    art::rect(window, l + wide - thick, t, thick, tall, 0.0, ink);
                }
            }))
    }

    /// A letter that matters today: its wax seal, on its top edge.
    fn sealed(self) -> Self {
        let wax = Hsla::from(color(tokens::DANGER));
        self.child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let x = f32::from(bounds.origin.x) + f32::from(bounds.size.width) / 2.0;
                    let y = f32::from(bounds.origin.y) + f32::from(bounds.size.height) / 2.0;
                    // Pressed by hand, so not quite round.
                    for (dx, dy, r) in [(0.0, 0.0, 10.0), (-3.0, 2.5, 8.5), (3.5, 1.5, 8.0)] {
                        art::circle(window, x + dx, y + dy, r, wax);
                    }
                    art::circle(window, x, y, 6.5, gpui::black().opacity(0.16));
                    art::circle(window, x + 0.5, y + 0.7, 5.6, wax);
                    art::circle(window, x - 3.5, y - 4.0, 1.5, gpui::white().opacity(0.35));
                },
            )
            .absolute()
            .top(px(-11.0))
            .right(px(28.0))
            .size(px(24.0)),
        )
    }

    /// Somebody speaking: soft paper, set in the story face.
    fn speech(self) -> Self {
        use crate::typeface::Typeset;
        self.rounded(px(16.0))
            .bg(color(tokens::SURFACE))
            .shadow_md()
            .in_story()
    }

    /// A page of the notebook: bound down its left side, with stitches.
    /// Its words keep [`BINDING`] clear of that side themselves.
    fn notebook(self) -> Self {
        let (cloth, spine) = (ink(tokens::ACCENT, 0.9), ink(tokens::ACCENT, 1.0));
        let thread = ink(tokens::ON_ACCENT, 0.7);
        let edge = ink(tokens::BORDER_STRONG, 0.6);
        self.rounded(px(6.0))
            .bg(scene_paper())
            .shadow_lg()
            .child(on_paper(move |window, x, y, w, h| {
                art::rect(window, x, y, BINDING, h, 6.0, cloth);
                art::rect(window, x + BINDING / 2.0, y, BINDING / 2.0, h, 0.0, spine);
                let mut at = y + 14.0;
                while at < y + h - 16.0 {
                    art::rect(window, x + BINDING - 4.5, at, 1.5, 9.0, 0.7, thread);
                    at += 16.0;
                }
                // The page's own edge, and the shade in its gutter.
                art::rect(
                    window,
                    x + BINDING,
                    y,
                    5.0,
                    h,
                    0.0,
                    gpui::black().opacity(0.05),
                );
                art::rect(window, x + w - 1.0, y + 4.0, 1.0, h - 8.0, 0.0, edge);
            }))
    }
}

impl<E: Styled + ParentElement + Sized> Carrier for E {}

/// A drawn mark in the interface's one hand: a round-ended stroke in the
/// ink of the words beside it, on a square of `size`.
pub fn icon(mark: Mark, size: impl Into<Pixels>, token: tokens::Token) -> Div {
    let size = size.into();
    let ink = Hsla::from(color(token));
    gpui::div().flex_shrink_0().size(size).child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let s = f32::from(bounds.size.width) / 16.0;
                let (ox, oy) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
                let line = |window: &mut gpui::Window, points: &[(f32, f32)]| {
                    let points: Vec<_> = points
                        .iter()
                        .map(|(x, y)| (ox + x * s, oy + y * s))
                        .collect();
                    for pair in points.windows(2) {
                        art::line(window, pair[0], pair[1], 1.5 * s, ink);
                    }
                    for (x, y) in points {
                        art::circle(window, x, y, 0.75 * s, ink);
                    }
                };
                for stroke in mark.strokes() {
                    line(window, stroke);
                }
            },
        )
        .size_full(),
    )
}

/// The interface's marks, each a few strokes on a square of sixteen.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mark {
    /// Making: a trowel.
    Make,
    /// The notebook.
    Notebook,
    /// What else there is.
    More,
    Close,
    /// Taking back.
    Undo,
    Photo,
    Postcard,
    Strip,
    Closer,
    Farther,
    Share,
    Menu,
    /// Somebody to find.
    Find,
}

type Stroke = &'static [(f32, f32)];

impl Mark {
    pub const ALL: [Mark; 13] = [
        Mark::Make,
        Mark::Notebook,
        Mark::More,
        Mark::Close,
        Mark::Undo,
        Mark::Photo,
        Mark::Postcard,
        Mark::Strip,
        Mark::Closer,
        Mark::Farther,
        Mark::Share,
        Mark::Menu,
        Mark::Find,
    ];

    fn strokes(self) -> &'static [Stroke] {
        match self {
            // A blade, its neck and the handle.
            Mark::Make => &[
                &[(2.0, 14.0), (3.4, 8.6), (7.4, 12.6), (2.0, 14.0)],
                &[(5.6, 10.4), (8.6, 7.4)],
                &[(8.2, 6.2), (9.8, 7.8)],
                &[(10.0, 6.0), (13.4, 2.6)],
                &[(10.8, 6.8), (14.0, 3.6), (13.4, 2.6)],
            ],
            Mark::Notebook => &[
                &[
                    (3.0, 2.5),
                    (12.0, 2.5),
                    (13.0, 3.5),
                    (13.0, 13.5),
                    (3.0, 13.5),
                    (3.0, 2.5),
                ],
                &[(5.6, 2.5), (5.6, 13.5)],
                &[(8.0, 6.0), (10.8, 6.0)],
                &[(8.0, 8.8), (10.8, 8.8)],
            ],
            Mark::More => &[
                &[(3.4, 8.0), (3.6, 8.0)],
                &[(7.9, 8.0), (8.1, 8.0)],
                &[(12.4, 8.0), (12.6, 8.0)],
            ],
            Mark::Close => &[&[(4.0, 4.0), (12.0, 12.0)], &[(12.0, 4.0), (4.0, 12.0)]],
            Mark::Undo => &[
                &[(6.0, 3.0), (3.0, 6.0), (6.0, 9.0)],
                &[
                    (3.0, 6.0),
                    (9.6, 6.0),
                    (12.0, 7.0),
                    (13.0, 9.4),
                    (12.0, 11.8),
                    (9.6, 12.8),
                    (6.0, 12.8),
                ],
            ],
            Mark::Photo => &[
                &[
                    (2.0, 5.0),
                    (5.0, 5.0),
                    (6.2, 3.2),
                    (9.8, 3.2),
                    (11.0, 5.0),
                    (14.0, 5.0),
                    (14.0, 13.0),
                    (2.0, 13.0),
                    (2.0, 5.0),
                ],
                &[(8.0, 6.6), (10.2, 8.8), (8.0, 11.0), (5.8, 8.8), (8.0, 6.6)],
            ],
            Mark::Postcard => &[
                &[
                    (2.0, 3.6),
                    (14.0, 3.6),
                    (14.0, 12.4),
                    (2.0, 12.4),
                    (2.0, 3.6),
                ],
                &[(8.0, 5.6), (8.0, 10.6)],
                &[
                    (10.6, 6.0),
                    (12.0, 6.0),
                    (12.0, 7.4),
                    (10.6, 7.4),
                    (10.6, 6.0),
                ],
                &[(4.0, 6.4), (6.0, 6.4)],
                &[(4.0, 8.8), (6.0, 8.8)],
            ],
            Mark::Strip => &[
                &[
                    (2.0, 3.0),
                    (14.0, 3.0),
                    (14.0, 13.0),
                    (2.0, 13.0),
                    (2.0, 3.0),
                ],
                &[(2.0, 9.6), (14.0, 9.6)],
                &[(5.0, 11.4), (11.0, 11.4)],
            ],
            Mark::Closer => &[&[(8.0, 3.4), (8.0, 12.6)], &[(3.4, 8.0), (12.6, 8.0)]],
            Mark::Farther => &[&[(3.4, 8.0), (12.6, 8.0)]],
            Mark::Share => &[
                &[
                    (2.0, 7.4),
                    (14.0, 2.4),
                    (10.6, 13.6),
                    (7.4, 9.0),
                    (2.0, 7.4),
                ],
                &[(7.4, 9.0), (14.0, 2.4)],
            ],
            Mark::Menu => &[
                &[(3.0, 4.4), (13.0, 4.4)],
                &[(3.0, 8.0), (13.0, 8.0)],
                &[(3.0, 11.6), (13.0, 11.6)],
            ],
            Mark::Find => &[
                &[
                    (8.0, 14.0),
                    (4.0, 8.4),
                    (3.8, 5.8),
                    (5.4, 3.0),
                    (8.0, 2.2),
                    (10.6, 3.0),
                    (12.2, 5.8),
                    (12.0, 8.4),
                    (8.0, 14.0),
                ],
                &[(7.9, 6.4), (8.1, 6.4)],
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_mark_stays_on_its_square() {
        for mark in Mark::ALL {
            assert!(!mark.strokes().is_empty());
            for (x, y) in mark.strokes().iter().flat_map(|stroke| stroke.iter()) {
                assert!(
                    (2.0..=14.0).contains(x) && (2.0..=14.0).contains(y),
                    "{mark:?} {x},{y}"
                );
            }
        }
    }
}
