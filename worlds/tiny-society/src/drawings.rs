//! The harbour's own drawings: its lighthouse, bakery, school and pub, and
//! each of its people, dressed in what marks them out.

use crate::{BAKERY, EMMA, EVAN, HARBOR, JONAS, LEO, MARA, MIA, NOAH, PUB, SCHOOL, SOFIA};
use days::festive::{festival_things, Festive};
use std::sync::OnceLock;
use world_core::{EntityId, Value, World};
use world_projection::figure::{ellipse, line, polygon, rect};
use world_projection::{person_base, short_hair, DrawPart, Drawing, Ink, Rung, Stance};

const PERSON: &str = "harbour-folk";

/// Every drawing the harbour ships.
pub(crate) fn drawings() -> &'static [Drawing] {
    static DRAWINGS: OnceLock<Vec<Drawing>> = OnceLock::new();
    DRAWINGS.get_or_init(|| {
        let base = person_base(PERSON);
        // Each place stands its own height beside a resident (the art
        // bible's ladder): the lighthouse on the point 6 P, the pub 3.3.
        let mut drawings = vec![
            lighthouse().standing(Rung::Tall(6.0)),
            bakery().standing(Rung::Tall(3.0)),
            school().standing(Rung::Tall(3.3)),
            pub_().standing(Rung::Tall(3.3)),
            base.with(PERSON, short_hair()),
        ];
        drawings.extend(festival_things(
            "harbour",
            Festive {
                main: 0xc0463a,
                second: 0xf4f1ea,
                pole: 0x6b4a32,
                cloth: 0x2f4a6d,
            },
        ));
        for (id, parts) in [
            ("jonas", jonas()),
            ("mara", mara()),
            ("leo", leo()),
            ("emma", emma()),
            ("mia", mia()),
            ("noah", noah()),
            ("evan", evan()),
            ("sofia", sofia()),
        ] {
            drawings.push(base.with(id, parts));
        }
        drawings.extend(crate::kin::drawings());
        drawings
    })
}

/// Which drawing the harbour draws someone or somewhere with.
pub(crate) fn drawing_of(id: EntityId, person: bool) -> Option<String> {
    Some(
        match id {
            HARBOR => "lighthouse",
            BAKERY => "bakery",
            SCHOOL => "school",
            PUB => "pub",
            JONAS => "jonas",
            MARA => "mara",
            LEO => "leo",
            EMMA => "emma",
            MIA => "mia",
            NOAH => "noah",
            EVAN => "evan",
            SOFIA => "sofia",
            _ if person => return Some(folk(id)),
            _ => return None,
        }
        .into(),
    )
}

/// The name of the drawing someone without a drawing of their own is
/// drawn with.
fn folk(id: EntityId) -> String {
    format!("{PERSON}-{}", id.0)
}

/// Which of the generated looks someone gets, by the order they joined:
/// nobody shares a silhouette until more people have lived here than there
/// are looks.
pub(crate) fn variant_of(world: &World, id: EntityId) -> u32 {
    // A child of the harbour, not yet in its everyday life, comes after
    // everyone who is.
    let state = world.state();
    let rank = lives::joined_rank(state, id)
        .or_else(|| {
            let children = lives::children(state, &crate::life::cast());
            let at = children.iter().position(|child| *child == id)?;
            let joined = state
                .entities()
                .filter(|entity| !lives::traits(state, entity.id).is_empty())
                .count();
            Some(joined + at)
        })
        .unwrap_or(id.0 as usize) as u32;
    // Spread through the looks, so neighbours in joining differ a lot.
    (rank.wrapping_mul(7)) % world_projection::SILHOUETTES
}

/// Every drawing the harbour draws now: its own, and a look of their own
/// for everyone living here without one.
pub(crate) fn drawings_for(world: &World) -> Vec<Drawing> {
    let mut all = drawings().to_vec();
    let base = person_base(PERSON);
    let children = lives::children(world.state(), &crate::life::cast());
    for id in crate::story::people(world).into_iter().chain(children) {
        if let Some(name) = drawing_of(id, true).filter(|name| name.starts_with(PERSON)) {
            all.push(world_projection::person(name, variant_of(world, id), &base));
        }
    }
    all
}

/// Which drawing what goes up for a festival is drawn with.
pub(crate) fn fixture_drawing(shape: &str) -> Option<String> {
    matches!(shape, "flag" | "bunting" | "lantern" | "stall" | "tent")
        .then(|| format!("harbour-{shape}"))
}

/// What someone is doing, as far as their drawing goes: celebrating where a
/// festival is held today, working at their work.
pub(crate) fn stance_of(world: &World, id: EntityId, work: Option<EntityId>) -> Option<Stance> {
    let state = world.state();
    let here = lives::at(state, id).or(work)?;
    let now = world.world_time();
    let celebrating = world
        .events()
        .iter()
        .rev()
        .take_while(|event| event.world_time == now)
        .any(|event| {
            event.kind == "festival_held"
                && event.targets.first() == Some(&here)
                && !matches!(event.payload.get("turnout"), Some(Value::Text(turnout)) if turnout == "thin")
        });
    // What they did today shows too: a catch landed is carried up from
    // the boat, and a day spent dancing is still being danced.
    let did_today = |kinds: &[&str], activity: Option<&str>| {
        world
            .events()
            .iter()
            .rev()
            .take_while(|event| event.world_time == now)
            .any(|event| {
                event.actor == Some(id)
                    && kinds.contains(&event.kind.as_str())
                    && activity.is_none_or(|activity| {
                        matches!(event.payload.get("activity"), Some(Value::Text(done)) if done == activity)
                    })
            })
    };
    if celebrating {
        Some(Stance::Celebrating)
    } else if did_today(&["catch_landed", "fish_sold"], None) {
        Some(Stance::Carrying)
    } else if did_today(&["lived"], Some("dance")) {
        Some(Stance::Dancing)
    } else if Some(here) == work {
        Some(Stance::Working)
    } else {
        None
    }
}

// ---- People -------------------------------------------------------------

fn dark(colour: u32) -> Ink {
    Ink::Colour(colour)
}

/// A yellow sou'wester and a beard.
fn jonas() -> Vec<DrawPart> {
    vec![
        ellipse(0.0, 7.0, 1.2, 0.85, Ink::Hair),
        ellipse(0.0, 9.15, 2.35, 0.42, dark(0xe8b33c)),
        ellipse(0.0, 9.55, 1.45, 0.8, dark(0xe8b33c)),
        rect(-1.45, 9.1, 2.9, 0.18, dark(0xc99a2c)),
    ]
}

/// A baker's hat and a white apron.
fn mara() -> Vec<DrawPart> {
    let mut parts = short_hair();
    parts.extend([
        rect(-1.15, 9.2, 2.3, 1.1, dark(0xf7f4ee)).round(0.1),
        ellipse(0.0, 10.4, 1.5, 0.6, dark(0xf7f4ee)),
        rect(-1.2, 3.1, 2.4, 2.9, dark(0xf7f4ee)).round(0.08),
        line((-1.0, 6.0), (1.0, 6.0), 0.2, dark(0xe8e2d6)),
    ]);
    parts
}

/// Hair at the sides only, a moustache and a waistcoat over a white shirt.
fn leo() -> Vec<DrawPart> {
    vec![
        ellipse(-1.45, 8.3, 0.35, 0.6, Ink::Hair),
        ellipse(1.45, 8.3, 0.35, 0.6, Ink::Hair),
        ellipse(0.0, 7.62, 0.72, 0.2, Ink::Hair),
        polygon(&[(-0.55, 6.6), (0.55, 6.6), (0.0, 4.6)], dark(0xf2efe8)),
        rect(-1.5, 3.05, 0.9, 3.4, Ink::Clothes).tone(-0.35),
        rect(0.6, 3.05, 0.9, 3.4, Ink::Clothes).tone(-0.35),
        ellipse(0.0, 5.2, 0.12, 0.12, dark(0xd8b25a)),
        ellipse(0.0, 4.4, 0.12, 0.12, dark(0xd8b25a)),
    ]
}

/// Hair in a bun, and glasses.
fn emma() -> Vec<DrawPart> {
    let mut parts = short_hair();
    parts.push(ellipse(0.0, 10.0, 0.75, 0.62, Ink::Hair));
    for side in [-1.0_f32, 1.0] {
        parts.push(ellipse(side * 0.58, 8.1, 0.42, 0.36, dark(0x2a2522)));
        parts.push(ellipse(side * 0.58, 8.1, 0.3, 0.25, Ink::Skin).tone(0.25));
        parts.push(ellipse(side * 0.58, 8.1, 0.15, 0.15, dark(0x2a2522)));
    }
    parts.push(line((-0.2, 8.15), (0.2, 8.15), 0.1, dark(0x2a2522)));
    parts
}

/// Pigtails and a satchel strap.
fn mia() -> Vec<DrawPart> {
    let mut parts = short_hair();
    for side in [-1.0_f32, 1.0] {
        parts.push(ellipse(side * 1.95, 8.4, 0.5, 0.85, Ink::Hair));
        parts.push(ellipse(side * 1.6, 9.0, 0.22, 0.22, dark(0xe06f8b)));
    }
    parts.push(line((-1.2, 6.2), (1.2, 3.8), 0.3, dark(0x8a5a33)));
    parts
}

/// A flat cap and a white beard.
fn noah() -> Vec<DrawPart> {
    vec![
        ellipse(0.0, 7.0, 1.35, 1.0, dark(0xe6e2dc)),
        ellipse(0.0, 7.45, 0.75, 0.22, dark(0xe6e2dc)),
        polygon(
            &[
                (-1.65, 9.0),
                (1.6, 9.0),
                (2.4, 8.75),
                (1.7, 9.9),
                (-1.4, 9.95),
            ],
            dark(0x6b5a48),
        ),
        rect(-1.65, 8.85, 3.3, 0.25, dark(0x5a4a3a)),
    ]
}

/// A work cap and blue overalls over his clothes.
fn evan() -> Vec<DrawPart> {
    let mut parts = short_hair();
    parts.extend([
        ellipse(0.0, 9.35, 1.6, 0.65, dark(0x8a3b2a)),
        rect(0.3, 9.0, 1.9, 0.3, dark(0x7a3222)).round(0.06),
        rect(-1.0, 3.1, 2.0, 2.7, dark(0x3a5a8a)).round(0.06),
        line((-0.8, 5.7), (-1.1, 6.4), 0.3, dark(0x3a5a8a)),
        line((0.8, 5.7), (1.1, 6.4), 0.3, dark(0x3a5a8a)),
    ]);
    parts
}

/// A red headscarf, knotted behind.
fn sofia() -> Vec<DrawPart> {
    vec![
        ellipse(0.0, 8.85, 1.78, 1.05, dark(0xc8553d)),
        polygon(&[(-1.5, 8.2), (-2.3, 7.3), (-1.2, 7.6)], dark(0xb5452f)),
        rect(-1.55, 7.7, 0.45, 1.0, Ink::Hair).round(0.08),
    ]
}

// ---- Places -------------------------------------------------------------

/// Half the lighthouse's width at a height on its tapering tower.
fn tower_half(y: f32) -> f32 {
    0.3 - (y - 0.08) * (0.1 / 0.64)
}

const CREAM: Ink = Ink::Colour(0xf6f1e6);
const IRON: Ink = Ink::Colour(0x3b3f4a);
const STONE: Ink = Ink::Colour(0xb9b0a0);
const BRASS: Ink = Ink::Colour(0xd8b25a);

/// A sash window, its lower left corner at (`x`, `y`): a frame, glass with
/// the sky caught across it, bars, and a sill.
fn sash(x: f32, y: f32, w: f32, h: f32, frame: Ink) -> Vec<DrawPart> {
    let edge = 0.012;
    vec![
        DrawPart::rect(x - edge, y - edge, w + edge * 2.0, h + edge * 2.0, frame),
        DrawPart::rect(x, y, w, h, Ink::Glass),
        DrawPart::rect(x, y + h * 0.88, w, h * 0.12, Ink::Glass).tone(-0.25),
        DrawPart::line((x + w * 0.5, y), (x + w * 0.5, y + h), 0.01, frame),
        DrawPart::line((x, y + h * 0.55), (x + w, y + h * 0.55), 0.01, frame),
        DrawPart::rect(x - 0.022, y - 0.028, w + 0.044, 0.02, frame).tone(0.1),
    ]
}

/// A hipped roof from its eave (`low`, `half` wide each side) to its ridge
/// (`high`, `ridge` wide each side), in courses, its gutter dark and its
/// ridge light.
fn slates(half: f32, ridge: f32, low: f32, high: f32, tone: f32) -> Vec<DrawPart> {
    let mut parts = vec![DrawPart::polygon(
        &[(-half, low), (half, low), (ridge, high), (-ridge, high)],
        Ink::Roof,
    )
    .tone(tone)];
    let rows = 6;
    let at = |row: f32| {
        let t = row / rows as f32;
        (half + (ridge - half) * t, low + (high - low) * t)
    };
    for row in 1..rows {
        let (reach, y) = at(row as f32);
        parts.push(
            DrawPart::line((-reach + 0.006, y), (reach - 0.006, y), 0.006, Ink::Roof)
                .tone(tone - 0.14),
        );
    }
    // The odd slate laid later, or weathered more.
    for (row, along, lighter) in [
        (0, -0.6, true),
        (0, 0.35, false),
        (1, -0.2, false),
        (1, 0.7, true),
        (2, 0.1, true),
        (2, -0.75, false),
        (3, 0.5, false),
        (3, -0.4, true),
        (4, 0.2, true),
    ] {
        let (reach, y) = at(row as f32 + 1.0);
        let tall = (high - low) / rows as f32;
        parts.push(
            DrawPart::rect(
                along * (reach - 0.06) - 0.025,
                y - tall * 0.92,
                0.055,
                tall * 0.8,
                Ink::Roof,
            )
            .tone(tone + if lighter { 0.09 } else { -0.07 }),
        );
    }
    parts.push(DrawPart::rect(-half, low - 0.012, half * 2.0, 0.018, Ink::Roof).tone(tone - 0.28));
    parts.push(
        DrawPart::rect(-ridge, high - 0.012, ridge * 2.0, 0.018, Ink::Roof).tone(tone + 0.12),
    );
    parts
}

/// A chimney from `low` to `high`, its cap and two pots.
fn chimney(x: f32, low: f32, high: f32) -> Vec<DrawPart> {
    let brick = Ink::Colour(0x9c6650);
    vec![
        DrawPart::rect(x, low, 0.085, high - low, brick),
        DrawPart::line((x, high - 0.07), (x + 0.085, high - 0.07), 0.006, brick).tone(-0.15),
        DrawPart::rect(x - 0.01, high - 0.02, 0.105, 0.025, brick).tone(-0.2),
        DrawPart::rect(x + 0.012, high, 0.022, 0.035, Ink::Colour(0xc0785a)),
        DrawPart::rect(x + 0.05, high, 0.022, 0.035, Ink::Colour(0xc0785a)),
    ]
}

/// A panelled door from `x`, `w` wide and `h` tall, glazed above.
fn front_door(x: f32, w: f32, h: f32, ink: Ink) -> Vec<DrawPart> {
    let panel = w * 0.3;
    vec![
        DrawPart::rect(x - 0.02, 0.0, w + 0.04, h + 0.02, ink).tone(0.18),
        DrawPart::rect(x, 0.0, w, h, ink),
        DrawPart::rect(x + w * 0.14, h * 0.08, panel, h * 0.34, ink).tone(-0.16),
        DrawPart::rect(x + w * 0.56, h * 0.08, panel, h * 0.34, ink).tone(-0.16),
        DrawPart::rect(x + w * 0.14, h * 0.54, w * 0.72, h * 0.34, Ink::Glass),
        DrawPart::line((x + w * 0.5, h * 0.54), (x + w * 0.5, h * 0.88), 0.008, ink),
        DrawPart::ellipse(x + w * 0.88, h * 0.47, 0.011, 0.011, BRASS),
        DrawPart::rect(x - 0.035, 0.0, w + 0.07, 0.018, STONE),
    ]
}

/// Dressed stones up both corners of a wall `half` wide each side, from
/// the ground to `top`.
fn corners(half: f32, top: f32, tone: f32) -> Vec<DrawPart> {
    let rows = 7;
    let tall = (top - 0.05) / rows as f32;
    (0..rows)
        .flat_map(|row| {
            let reach = if row % 2 == 0 { 0.06 } else { 0.04 };
            let y = 0.05 + row as f32 * tall;
            [-half, half - reach].map(|x| {
                DrawPart::rect(x, y + tall * 0.08, reach, tall * 0.84, Ink::Wall).tone(tone)
            })
        })
        .collect()
}

fn lighthouse() -> Drawing {
    let red = Ink::Colour(0xc0463a);
    let band = |low: f32, high: f32| {
        DrawPart::polygon(
            &[
                (-tower_half(low), low),
                (tower_half(low), low),
                (tower_half(high), high),
                (-tower_half(high), high),
            ],
            red,
        )
    };
    let mut parts = vec![
        DrawPart::polygon(
            &[(-0.5, 0.0), (0.5, 0.0), (0.4, 0.09), (-0.44, 0.1)],
            Ink::Colour(0x6b6f76),
        ),
        DrawPart::polygon(
            &[
                (-tower_half(0.08), 0.08),
                (tower_half(0.08), 0.08),
                (tower_half(0.72), 0.72),
                (-tower_half(0.72), 0.72),
            ],
            Ink::Colour(0xf4f1ea),
        ),
        band(0.22, 0.32),
        band(0.46, 0.56),
    ];
    // Courses of stone showing faintly through the paint.
    for row in 0..15 {
        let y = 0.12 + row as f32 * 0.04;
        let half = tower_half(y) - 0.01;
        let painted = (0.22..0.32).contains(&y) || (0.46..0.56).contains(&y);
        let ink = if painted { red } else { Ink::Colour(0xf4f1ea) };
        parts.push(DrawPart::line((-half, y), (half, y), 0.005, ink).tone(-0.09));
    }
    // The two edges of each band, a lick darker.
    for y in [0.22, 0.32, 0.46, 0.56] {
        let half = tower_half(y);
        parts.push(DrawPart::line((-half, y), (half, y), 0.012, red).tone(-0.2));
    }
    // The door, in a stone surround up two steps, with a hood over it.
    parts.extend([
        DrawPart::rect(-0.12, 0.08, 0.24, 0.135, STONE).round(0.07),
        DrawPart::rect(-0.08, 0.08, 0.16, 0.115, Ink::Trim).round(0.06),
        DrawPart::line((0.0, 0.08), (0.0, 0.19), 0.008, Ink::Trim).tone(-0.25),
        DrawPart::ellipse(0.045, 0.13, 0.012, 0.005, BRASS),
        DrawPart::rect(-0.15, 0.072, 0.3, 0.012, STONE).tone(-0.1),
        DrawPart::rect(-0.13, 0.084, 0.26, 0.008, STONE).tone(0.08),
    ]);
    // Small deep windows climbing the stair.
    for (x, y) in [(-0.045, 0.36), (-0.04, 0.6)] {
        parts.extend([
            DrawPart::rect(x - 0.025, y - 0.008, 0.14, 0.072, CREAM).tone(-0.12),
            DrawPart::rect(x, y, 0.09, 0.056, Ink::Glass),
            DrawPart::line((x + 0.045, y), (x + 0.045, y + 0.056), 0.01, CREAM),
            DrawPart::rect(x - 0.035, y - 0.014, 0.16, 0.009, STONE),
        ]);
    }
    // The gallery on its brackets, and its railing.
    for x in [-0.17, -0.06, 0.06, 0.17] {
        parts.push(DrawPart::polygon(
            &[(x - 0.02, 0.722), (x + 0.02, 0.722), (x * 0.86, 0.69)],
            IRON,
        ));
    }
    parts.extend([
        DrawPart::rect(-0.3, 0.72, 0.6, 0.02, IRON),
        DrawPart::rect(-0.28, 0.74, 0.56, 0.01, IRON).tone(0.2),
        DrawPart::rect(-0.16, 0.75, 0.32, 0.125, Ink::Glass).tone(0.2),
        DrawPart::ellipse(0.0, 0.8, 0.05, 0.026, Ink::Colour(0xf6d98a)),
    ]);
    for x in [-0.16, -0.08, 0.0, 0.08, 0.16] {
        parts.push(DrawPart::line((x, 0.75), (x, 0.875), 0.014, IRON));
    }
    parts.push(DrawPart::line((-0.16, 0.815), (0.16, 0.815), 0.01, IRON));
    for step in 0..11 {
        let x = -0.28 + step as f32 * 0.056;
        parts.push(DrawPart::line((x, 0.74), (x, 0.785), 0.009, IRON));
    }
    // The cap: ribbed copper gone red with paint, a ball and a vane.
    parts.extend([
        DrawPart::line((-0.285, 0.787), (0.285, 0.787), 0.013, IRON),
        DrawPart::polygon(
            &[
                (-0.21, 0.875),
                (0.21, 0.875),
                (0.1, 0.94),
                (0.0, 0.975),
                (-0.1, 0.94),
            ],
            Ink::Colour(0xb5523b),
        ),
        DrawPart::polygon(
            &[(-0.12, 0.88), (-0.03, 0.88), (0.0, 0.97), (-0.07, 0.94)],
            Ink::Colour(0xb5523b),
        )
        .tone(0.12),
        DrawPart::line((0.09, 0.878), (0.02, 0.965), 0.008, Ink::Colour(0xb5523b)).tone(-0.15),
        DrawPart::rect(-0.23, 0.868, 0.46, 0.014, IRON),
        DrawPart::line((0.0, 0.97), (0.0, 1.0), 0.014, IRON),
        DrawPart::ellipse(0.0, 0.982, 0.028, 0.011, BRASS),
    ]);
    Drawing::new("lighthouse", 0.42, parts)
}

fn bakery() -> Drawing {
    let mut parts = chimney(0.19, 0.7, 0.93);
    parts.push(DrawPart::rect(-0.42, 0.0, 0.84, 0.62, Ink::Wall));
    parts.extend(corners(0.42, 0.42, -0.08));
    parts.push(DrawPart::rect(-0.42, 0.0, 0.84, 0.045, STONE));
    parts.extend(slates(0.48, 0.36, 0.6, 0.86, 0.0));
    // The board over the door: a loaf, and ears of wheat either side.
    parts.extend([
        DrawPart::rect(-0.23, 0.645, 0.46, 0.105, Ink::Colour(0x4c3425)).round(0.02),
        DrawPart::rect(-0.215, 0.657, 0.43, 0.08, Ink::Colour(0x6b4a33)).round(0.015),
        DrawPart::ellipse(0.0, 0.692, 0.075, 0.026, Ink::Colour(0xe8b060)),
        DrawPart::line((-0.035, 0.7), (-0.015, 0.682), 0.007, Ink::Colour(0xb87c38)),
        DrawPart::line((0.0, 0.704), (0.02, 0.684), 0.007, Ink::Colour(0xb87c38)),
        DrawPart::line((0.035, 0.702), (0.05, 0.688), 0.007, Ink::Colour(0xb87c38)),
    ]);
    for side in [-1.0_f32, 1.0] {
        parts.push(DrawPart::line(
            (side * 0.12, 0.675),
            (side * 0.18, 0.72),
            0.006,
            BRASS,
        ));
        for grain in 0..3 {
            let t = grain as f32 * 0.3;
            parts.push(DrawPart::ellipse(
                side * (0.14 + 0.05 * t),
                0.695 + 0.04 * t,
                0.012,
                0.009,
                BRASS,
            ));
        }
    }
    // The window: a panelled riser, bread on the sill and loaves on a rack.
    parts.extend([
        DrawPart::rect(-0.38, 0.045, 0.46, 0.37, Ink::Trim),
        DrawPart::rect(-0.36, 0.055, 0.13, 0.05, Ink::Trim).tone(-0.15),
        DrawPart::rect(-0.215, 0.055, 0.13, 0.05, Ink::Trim).tone(-0.15),
        DrawPart::rect(-0.07, 0.055, 0.13, 0.05, Ink::Trim).tone(-0.15),
        DrawPart::rect(-0.36, 0.13, 0.42, 0.25, Ink::Glass),
        DrawPart::rect(-0.4, 0.112, 0.5, 0.02, Ink::Trim).tone(0.18),
        DrawPart::line((-0.36, 0.25), (0.06, 0.25), 0.01, Ink::Trim),
    ]);
    for (step, colour) in [0xd9a05b, 0xc98a45, 0xe2b070, 0xc98a45, 0xd9a05b]
        .into_iter()
        .enumerate()
    {
        let x = -0.315 + step as f32 * 0.082;
        parts.push(DrawPart::ellipse(
            x,
            0.15,
            0.036,
            0.024,
            Ink::Colour(colour),
        ));
        parts
            .push(DrawPart::ellipse(x - 0.008, 0.158, 0.018, 0.007, Ink::Colour(colour)).tone(0.2));
    }
    for step in 0..6 {
        let x = -0.335 + step as f32 * 0.068;
        parts.push(DrawPart::rect(x, 0.256, 0.026, 0.075, Ink::Colour(0xcf9550)).round(0.012));
    }
    parts.push(DrawPart::line(
        (-0.15, 0.13),
        (-0.15, 0.38),
        0.012,
        Ink::Trim,
    ));
    parts.extend(front_door(0.14, 0.18, 0.37, Ink::Trim));
    // A striped awning, its hem scalloped.
    for stripe in 0..11 {
        let (x, wide) = (-0.44 + stripe as f32 * 0.08, 0.08);
        let ink = if stripe % 2 == 0 { Ink::Roof } else { CREAM };
        let lean = |x: f32| x * 1.08;
        parts.push(DrawPart::polygon(
            &[
                (x, 0.53),
                (x + wide, 0.53),
                (lean(x + wide), 0.43),
                (lean(x), 0.43),
            ],
            ink,
        ));
        parts.push(DrawPart::ellipse(lean(x + wide / 2.0), 0.43, 0.043, 0.022, ink).tone(-0.05));
    }
    parts.push(DrawPart::rect(-0.45, 0.525, 0.9, 0.014, Ink::Roof).tone(-0.2));
    Drawing::new("bakery", 1.15, parts)
}

fn school() -> Drawing {
    let mut parts = vec![
        DrawPart::line((0.44, 0.5), (0.44, 0.96), 0.012, Ink::Colour(0x5a5a5a)),
        DrawPart::polygon(
            &[(0.44, 0.96), (0.58, 0.915), (0.44, 0.87)],
            Ink::Colour(0xc8553d),
        ),
        // The bell in its open turret.
        DrawPart::rect(-0.08, 0.7, 0.16, 0.14, Ink::Wall),
        DrawPart::rect(-0.05, 0.725, 0.1, 0.105, Ink::Colour(0x4a4038)).round(0.03),
        DrawPart::ellipse(0.0, 0.775, 0.03, 0.03, Ink::Colour(0xd8a93a)),
        DrawPart::rect(-0.036, 0.752, 0.072, 0.012, Ink::Colour(0xd8a93a)).tone(-0.15),
        DrawPart::polygon(&[(-0.11, 0.835), (0.11, 0.835), (0.0, 0.945)], Ink::Roof),
        DrawPart::line((-0.07, 0.87), (0.07, 0.87), 0.006, Ink::Roof).tone(-0.14),
        DrawPart::line((-0.036, 0.905), (0.036, 0.905), 0.006, Ink::Roof).tone(-0.14),
        DrawPart::line((0.0, 0.94), (0.0, 0.99), 0.01, IRON),
        DrawPart::rect(-0.45, 0.0, 0.9, 0.55, Ink::Wall).tone(-0.05),
    ];
    parts.extend(corners(0.45, 0.52, 0.12));
    parts.push(DrawPart::rect(-0.45, 0.0, 0.9, 0.05, STONE));
    parts.extend(slates(0.5, 0.4, 0.53, 0.72, 0.0));
    // The clock, in a gable of its own.
    parts.extend([
        DrawPart::polygon(&[(-0.13, 0.53), (0.13, 0.53), (0.0, 0.715)], Ink::Roof).tone(-0.12),
        DrawPart::polygon(&[(-0.1, 0.53), (0.1, 0.53), (0.0, 0.68)], Ink::Wall).tone(0.08),
        DrawPart::ellipse(0.0, 0.59, 0.045, 0.037, Ink::Trim),
        DrawPart::ellipse(0.0, 0.59, 0.037, 0.031, CREAM),
        DrawPart::line((0.0, 0.59), (0.0, 0.612), 0.008, Ink::Colour(0x2a2522)),
        DrawPart::line((0.0, 0.59), (0.02, 0.59), 0.008, Ink::Colour(0x2a2522)),
    ]);
    for x in [-0.37, -0.22, 0.12, 0.27] {
        parts.extend(sash(x, 0.17, 0.1, 0.24, CREAM));
    }
    // Children's paper shapes stuck inside two of the panes.
    parts.extend([
        DrawPart::ellipse(-0.345, 0.2, 0.014, 0.011, Ink::Colour(0xe0a03c)),
        DrawPart::ellipse(0.345, 0.21, 0.014, 0.011, Ink::Colour(0xc8553d)),
        DrawPart::ellipse(-0.17, 0.2, 0.012, 0.01, Ink::Colour(0x6d9a5a)),
    ]);
    // A porch: two posts, a pediment, double doors up a step.
    parts.extend([
        DrawPart::rect(-0.085, 0.0, 0.17, 0.33, Ink::Trim),
        DrawPart::rect(-0.07, 0.03, 0.06, 0.12, Ink::Trim).tone(-0.16),
        DrawPart::rect(0.01, 0.03, 0.06, 0.12, Ink::Trim).tone(-0.16),
        DrawPart::rect(-0.07, 0.18, 0.06, 0.11, Ink::Glass),
        DrawPart::rect(0.01, 0.18, 0.06, 0.11, Ink::Glass),
        DrawPart::line((0.0, 0.0), (0.0, 0.33), 0.008, Ink::Trim).tone(-0.3),
        DrawPart::rect(-0.115, 0.0, 0.03, 0.34, CREAM),
        DrawPart::rect(0.085, 0.0, 0.03, 0.34, CREAM),
        DrawPart::polygon(&[(-0.14, 0.335), (0.14, 0.335), (0.0, 0.42)], CREAM),
        DrawPart::polygon(&[(-0.08, 0.35), (0.08, 0.35), (0.0, 0.398)], Ink::Roof),
        DrawPart::rect(-0.14, 0.0, 0.28, 0.02, STONE).tone(0.08),
    ]);
    Drawing::new("school", 1.2, parts)
}

fn pub_() -> Drawing {
    let timber = Ink::Colour(0x4a3526);
    let mut parts = chimney(-0.3, 0.72, 0.94);
    parts.push(DrawPart::rect(-0.42, 0.0, 0.84, 0.6, Ink::Wall).tone(0.2));
    // The lower storey is brick to the sill, under a jettied upper one.
    let brick = Ink::Colour(0xa8715a);
    parts.push(DrawPart::rect(-0.42, 0.0, 0.84, 0.1, brick));
    for row in 0..3 {
        let y = 0.03 + row as f32 * 0.03;
        parts.push(DrawPart::line((-0.42, y), (0.42, y), 0.005, brick).tone(0.14));
    }
    parts.extend(slates(0.49, 0.31, 0.585, 0.88, -0.25));
    // Timber framing: posts, a rail, and a brace in every bay.
    for x in [-0.41, -0.14, 0.14, 0.41] {
        parts.push(DrawPart::line((x, 0.33), (x, 0.585), 0.024, timber));
    }
    parts.extend([
        DrawPart::line((-0.41, 0.575), (0.41, 0.575), 0.02, timber),
        DrawPart::line((-0.14, 0.34), (0.0, 0.57), 0.018, timber),
        DrawPart::line((0.14, 0.34), (0.0, 0.57), 0.018, timber),
        DrawPart::line((-0.4, 0.37), (-0.36, 0.345), 0.016, timber),
        DrawPart::line((0.4, 0.37), (0.36, 0.345), 0.016, timber),
        DrawPart::rect(-0.44, 0.315, 0.88, 0.032, timber),
        DrawPart::rect(-0.44, 0.34, 0.88, 0.008, timber).tone(0.16),
    ]);
    for x in [-0.36, -0.22, -0.02, 0.2, 0.36] {
        parts.push(DrawPart::polygon(
            &[(x - 0.014, 0.316), (x + 0.014, 0.316), (x, 0.29)],
            timber,
        ));
    }
    for x in [-0.34, 0.21] {
        parts.extend(sash(x, 0.4, 0.13, 0.13, timber));
    }
    // A window box under each of them.
    for x in [-0.36, 0.19] {
        parts.push(DrawPart::rect(x, 0.352, 0.17, 0.026, Ink::Trim));
        for (step, colour) in [0x6d9a5a, 0xd77a6a, 0x7fae68, 0xe8b7c0, 0x6d9a5a]
            .into_iter()
            .enumerate()
        {
            parts.push(DrawPart::ellipse(
                x + 0.017 + step as f32 * 0.034,
                0.384,
                0.019,
                0.014,
                Ink::Colour(colour),
            ));
        }
    }
    // The bow window of the snug, in small panes.
    parts.extend([
        DrawPart::rect(-0.385, 0.085, 0.35, 0.215, timber),
        DrawPart::rect(-0.365, 0.105, 0.31, 0.178, Ink::Glass),
        DrawPart::rect(-0.4, 0.075, 0.38, 0.02, timber).tone(0.16),
    ]);
    for pane in 1..5 {
        let x = -0.365 + pane as f32 * 0.062;
        parts.push(DrawPart::line((x, 0.105), (x, 0.283), 0.009, timber));
    }
    for y in [0.165, 0.225] {
        parts.push(DrawPart::line((-0.365, y), (-0.055, y), 0.009, timber));
    }
    parts.extend(front_door(0.06, 0.17, 0.27, Ink::Colour(0x2f5a48)));
    // A lantern by the door, a barrel and a bench against the wall.
    parts.extend([
        DrawPart::line((0.27, 0.25), (0.27, 0.272), 0.01, IRON),
        DrawPart::rect(0.252, 0.195, 0.036, 0.055, Ink::Glass).tone(0.3),
        DrawPart::rect(0.246, 0.247, 0.048, 0.01, IRON),
        DrawPart::rect(0.3, 0.0, 0.085, 0.12, Ink::Colour(0x8a5e3c)).round(0.02),
        DrawPart::line((0.3, 0.035), (0.385, 0.035), 0.009, IRON),
        DrawPart::line((0.3, 0.088), (0.385, 0.088), 0.009, IRON),
    ]);
    // The Anchor's sign.
    parts.extend([
        DrawPart::line((0.42, 0.5), (0.58, 0.5), 0.015, timber),
        DrawPart::line((0.42, 0.45), (0.47, 0.5), 0.01, timber),
        DrawPart::line((0.47, 0.5), (0.47, 0.46), 0.008, IRON),
        DrawPart::line((0.55, 0.5), (0.55, 0.46), 0.008, IRON),
        DrawPart::rect(0.44, 0.31, 0.14, 0.155, BRASS).round(0.012),
        DrawPart::rect(0.45, 0.32, 0.12, 0.135, Ink::Colour(0x2e4a7a)).round(0.01),
        DrawPart::line((0.51, 0.34), (0.51, 0.425), 0.012, CREAM),
        DrawPart::line((0.488, 0.405), (0.532, 0.405), 0.01, CREAM),
        DrawPart::line((0.48, 0.365), (0.51, 0.34), 0.01, CREAM),
        DrawPart::line((0.54, 0.365), (0.51, 0.34), 0.01, CREAM),
        DrawPart::ellipse(0.51, 0.433, 0.011, 0.01, CREAM),
    ]);
    Drawing::new("pub", 1.05, parts)
}

/// What the app draws each of the harbour's own works as, from its
/// library of drawings: every work its own drawing, so no shape stands in
/// for another.
pub(crate) fn art_of_work(work: &str) -> Option<&'static str> {
    Some(match work {
        "pier" => "new-pier",
        "lamp" => "point-lamp",
        "bandstand" => "bandstand",
        "sea_wall" => "sea-wall",
        "school_garden" => "school-garden",
        "harbour_clock" => "harbour-clock",
        "boathouse" => "boathouse",
        "fountain" => "square-fountain",
        "fishers_statue" => "fishers-statue",
        "new_well" => "roofed-well",
        "postbox" => "pillar-box",
        "birdhouses" => "birdhouses",
        "signposts" => "fingerpost",
        "quay_planters" => "quay-planters",
        "school_swings" => "swing-set",
        "lighthouse_paint" => "lighthouse",
        "lifeboat_station" => "lifeboat-station",
        "village_hall" => "village-hall",
        "bathing_huts" => "bathing-huts",
        "orchard" => "orchard",
        "smokehouse" => "smokehouse",
        "footbridge" => "footbridge",
        "telescope" => "telescope",
        "cliff_path" => "cliff-path",
        "fish_market" => "fish-market",
        "bread_oven" => "bread-oven",
        "chapel_bell" => "bell-tower",
        "puppet_theatre" => "puppet-theatre",
        "glasshouse" => "glasshouse",
        "rowing_club" => "rowing-club",
        "duck_pond" => "duck-pond",
        "cottages" => "row-cottages",
        "beacon" => "hill-beacon",
        "ferry_shelter" => "ferry-shelter",
        "picnic_tables" => "picnic-tables",
        "sundial" => "sundial",
        "dovecote" => "dovecote",
        "seal_hide" => "seal-hide",
        "herb_garden" => "herb-garden",
        "maypole" => "maypole",
        "tide_gauge" => "tide-board",
        "reading_room" => "reading-room",
        "boat_yard" => "boat-yard",
        "mural" => "harbour-mural",
        "lookout_tower" => "lookout-tower",
        "sea_pool" => "sea-pool",
        "net_loft" => "net-loft",
        "school_library" => "book-nook",
        "tea_rooms" => "tea-rooms",
        "bread_cart" => "bread-cart",
        "pub_terrace" => "pub-terrace",
        "workshop" => "workshop",
        "gull_gate" => "bin-gate",
        "paddling_pool" => "paddling-pool",
        "lantern_walk" => "lantern-walk",
        "bandstand_roof" => "roofed-bandstand",
        "herring_shed" => "herring-shed",
        "wind_break" => "windbreak",
        "chapel_windows" => "chapel",
        "jetty_ladder" => "jetty-ladder",
        "own_driftwood_bench" => "driftwood-bench",
        "own_rope_swing" => "oak-rope-swing",
        "own_painted_stones" => "painted-stones",
        "own_notice_board" => "notice-board",
        "own_herb_bed" => "herb-bed",
        "own_cairn" => "cairn",
        "own_window_boxes" => "window-box-stand",
        "own_bait_shed" => "bait-shed",
        "own_sandpit" => "sandpit",
        "own_bird_table" => "bird-table",
        "own_stepping_stones" => "stepping-stones",
        "own_book_box" => "book-box",
        "own_flag_line" => "flag-line",
        "own_net_rack" => "net-rack",
        "own_wildflowers" => "wildflowers",
        "own_fire_pit" => "fire-pit",
        "own_hen_house" => "hen-house",
        "own_lookout" => "lookout-seat",
        "own_jar_lanterns" => "jar-lanterns",
        "own_shell_path" => "shell-path",
        "own_boat_planter" => "boat-planter",
        "own_skittle_alley" => "skittle-alley",
        "own_weathervane" => "weathervane",
        "own_story_chair" => "story-chair",
        "own_bee_hives" => "beehives",
        "own_kite_hill" => "kites",
        "own_tide_pools" => "pool-name-boards",
        "own_quay_mosaic" => "pebble-mosaic",
        "own_music_shed" => "music-shed",
        "own_apple_press" => "apple-press",
        _ => return None,
    })
}

/// What the app draws something the player built on a plot or made by
/// hand as, by what it is in the `hands` kit.
pub(crate) fn art_of(thing: &str) -> Option<&'static str> {
    Some(match thing {
        // Plots on the quay.
        "boathouse" => "boathouse",
        "sail_loft" => "sail-loft",
        "crab_shack" => "crab-shack",
        "net_store" => "net-store",
        "radio_hut" => "radio-hut",
        "slipway" => "slipway",
        "fishers_shelter" => "fishers-shelter",
        "harbour_lamp" => "harbour-lamp",
        "boat_rack" => "boat-rack",
        "ice_house" => "ice-house",
        "mooring_bench" => "mooring-bench",
        // On the square.
        "bandstand" => "bandstand",
        "clock_tower" => "clock-tower",
        "bookshop" => "bookshop",
        "cheese_shop" => "cheese-shop",
        "surgery" => "surgery",
        "pottery" => "pottery",
        "gallery" => "gallery",
        "quilting_room" => "quilting-room",
        "flower_stall" => "flower-stall",
        "market_cross" => "market-cross",
        // Up the hill.
        "bee_garden" => "bee-garden",
        "sheepfold" => "sheepfold",
        "allotments" => "allotments",
        "weaving_shed" => "weaving-shed",
        "study_hut" => "study-hut",
        "story_stone" => "story-stone",
        "joinery" => "joinery",
        "windmill" => "windmill",
        "summer_house" => "summer-house",
        "rose_arbour" => "rose-arbour",
        "frog_pond" => "frog-pond",
        "hilltop_swing" => "hilltop-swing",
        // Made by hand.
        "bench" => "park-bench",
        "lamp" => "lamp-post",
        "stall" => "market-stall",
        "lanterns" => "paper-lanterns",
        "vegetables" => "vegetable-patch",
        "apple_tree" => "apple-tree",
        "well" => "wellhead",
        "swing" => "garden-swing",
        "fountain" => "wall-fountain",
        "signpost" => "signpost",
        "birdhouse" => "birdhouse",
        "statue" => "fisherman-statue",
        "postbox" => "lamp-box",
        "rowboat" => "rowing-boat",
        "picnic" => "picnic-table",
        "flowerboxes" => "flower-boxes",
        "sunflowers" => "sunflowers",
        "wildflowers" => "wildflower-patch",
        "herbs" => "herb-pots",
        // A flag, a sign and a line of washing wear a design, and keep
        // the shape it is painted on.
        _ => return None,
    })
}

/// Says what everything the player built or made is drawn as: its art
/// once it stands finished in its own shape (a sapling is still a
/// sapling).
pub(crate) fn dress_art(world: &World, items: &mut [world_projection::CanvasItem]) {
    let state = world.state();
    // What is still going up keeps the scaffold its plot says it has.
    for item in items.iter_mut().filter(|item| item.art.is_none()) {
        let world_projection::SelectionId::Entity(id) = item.id else {
            continue;
        };
        let Some(entity) = state.entity(id) else {
            continue;
        };
        let (Some(Value::Text(thing)), shape) =
            (entity.component("hands.thing"), entity.component("shape"))
        else {
            continue;
        };
        if matches!(shape, Some(Value::Text(shape)) if shape == "sprouts") {
            continue;
        }
        if let Some(art) = art_of(thing) {
            item.art = Some(art.into());
            // Its own drawing, not a festival's stall or lantern.
            item.drawing = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inks(drawing: &Drawing, ink: Ink) -> u32 {
        let person = drawing.aspect < 0.6;
        match ink {
            Ink::Colour(colour) => colour,
            Ink::Wall => {
                if person {
                    0x3c9a8f
                } else {
                    0xefe3cf
                }
            }
            Ink::Roof => 0xb5523b,
            Ink::Trim => 0x6b4a33,
            Ink::Glass => 0x5f7385,
            Ink::Clothes => 0x3c9a8f,
            Ink::Hair => 0x5a3b22,
            Ink::Skin => 0xf0c7a2,
            Ink::Shade => 0x000000,
        }
    }

    #[test]
    fn every_drawing_the_harbour_ships_can_be_drawn() {
        let drawings = drawings();
        assert!(drawings.len() >= 13);
        for drawing in drawings {
            assert!(drawing.is_drawable(), "{}", drawing.id);
        }
        for id in [
            HARBOR, BAKERY, SCHOOL, PUB, JONAS, MARA, LEO, EMMA, MIA, NOAH, EVAN, SOFIA,
        ] {
            let name = drawing_of(id, true).unwrap();
            assert!(drawings.iter().any(|drawing| drawing.id == name), "{name}");
        }
    }

    /// Writes the harbour's drawings as pictures into the directory in
    /// `WORLD_MACHINE_SHEET`.
    #[test]
    #[ignore]
    fn write_sheets() {
        let dir = std::path::PathBuf::from(std::env::var("WORLD_MACHINE_SHEET").unwrap());
        let (places, people): (Vec<_>, Vec<_>) = drawings()
            .iter()
            .cloned()
            .partition(|drawing| drawing.aspect > 0.6 || drawing.id == "lighthouse");
        std::fs::write(
            dir.join("harbour-places.svg"),
            world_projection::contact_sheet(&places, 260.0, &inks),
        )
        .unwrap();
        for chunk in people.chunks(3) {
            let name = format!("harbour-{}.svg", chunk[0].id);
            std::fs::write(
                dir.join(name),
                world_projection::contact_sheet(chunk, 200.0, &inks),
            )
            .unwrap();
        }
    }
}
