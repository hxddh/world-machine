//! People on a jointed rig (2.0): a figure five heads tall with hips,
//! knees, shoulders and elbows, drawn with the edge and the shaded side
//! the buildings have, so people and places are by one hand.
//!
//! A Pack still says who someone is. Its drawing of a person is the body
//! everyone shares (`world_projection::person_base`) with their own hair,
//! hat, beard, apron or satchel over it; the rig takes those own parts and
//! puts them on its joints: what is on the head goes with the head, what
//! is on the coat with the coat. The arms and legs are the rig's, placed
//! by where the hands and feet are and bent at the elbow and the knee
//! (`bend`). A drawing that is not made over that body (a penguin)
//! is not the rig's, and is drawn as its Pack drew it.
//!
//! Units: a grown person is 10 tall, `x` runs the way they face and `y` up
//! from the ground. Presentation only.

use crate::age::Age;
use crate::art::{self, Figure, Inks, Pose};
use crate::brush::{Brush, Shape, Xform};
use crate::diorama::staging::Posture;
use crate::diorama::turn::{self, Turn};
use gpui::Hsla;
use std::sync::OnceLock;
use world_projection::{DrawPart, DrawShape, Drawing, Ink, Mood, Stance};

type P = (f32, f32);

/// What someone is doing, as far as their body goes.
#[derive(Clone, Copy, Debug)]
pub struct Act {
    pub stance: Stance,
    pub mood: Mood,
    pub pose: Pose,
    pub turn: Turn,
    /// How high the seat they sit on is, for their height.
    pub seat: Option<f32>,
    pub posture: Option<Posture>,
    /// Which beat of a hammer's swing they are on.
    pub beat: Option<u8>,
    /// A baby in their arms.
    pub holding: bool,
    /// Drawn big enough for a nose and the light on the hair.
    pub detail: bool,
}

impl Act {
    pub fn new(stance: Stance, mood: Mood, pose: Pose) -> Self {
        Self {
            stance,
            mood,
            pose,
            turn: Turn::Front,
            seat: None,
            posture: None,
            beat: None,
            holding: false,
            detail: false,
        }
    }
}

/// How high the seat of their own a sitter brings is, for their height.
pub const OWN_SEAT: f32 = 0.2;
/// How much smaller a head is than the body everyone shares has it.
const HEAD: f32 = 0.66;
/// Where that body has its head, and the head's radius.
const DRAWN_HEAD: P = (0.0, 8.0);
const DRAWN_RADIUS: f32 = 1.55;
/// Where that body's coat is, from hem to shoulder.
const DRAWN_COAT: (f32, f32) = (3.0, 6.5);
/// How wide the ink line round a shape is.
const EDGE: f32 = 0.07;
/// Above this a part of a drawing is on the head.
const ON_THE_HEAD: f32 = 6.9;

/// The lengths of someone of an age, in units of a grown person's.
#[derive(Clone, Copy, Debug)]
struct Build {
    /// From the ground to the hips, and from the hips to the shoulders.
    legs: f32,
    torso: f32,
    head: f32,
    width: f32,
    stoop: f32,
}

impl Build {
    fn of(figure: &Figure) -> Self {
        let (legs, torso, head, width) = match figure.age {
            Age::Child | Age::Baby => (2.2, 1.85, 0.94, 0.72),
            Age::Teen => (4.35, 2.65, 0.95, 0.84),
            Age::Adult => (4.45, 2.85, 1.0, 1.0),
            Age::Elder => (4.2, 2.75, 1.0, 1.02),
        };
        Self {
            legs,
            torso,
            head,
            width,
            stoop: figure.age.proportions(figure.stoop).stoop,
        }
    }
}

/// The body everyone shares.
fn shared() -> &'static Drawing {
    static BASE: OnceLock<Drawing> = OnceLock::new();
    BASE.get_or_init(|| world_projection::person_base("rig"))
}

/// Someone nobody drew: the shared body with short hair.
fn plain() -> &'static Drawing {
    static PLAIN: OnceLock<Drawing> = OnceLock::new();
    PLAIN.get_or_init(|| shared().with("rig-plain", world_projection::short_hair()))
}

/// The parts of `drawing` that are someone's own, over the body everyone
/// shares; `None` for a drawing not made over that body.
fn own_parts(drawing: &Drawing) -> Option<&[DrawPart]> {
    let base = &shared().parts;
    let near = |a: P, b: P| (a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3;
    let same = drawing.parts.len() >= base.len()
        && base.iter().zip(&drawing.parts).all(|(a, b)| {
            a.ink == b.ink
                && near(middle(&a.shape), middle(&b.shape))
                && std::mem::discriminant(&a.shape) == std::mem::discriminant(&b.shape)
        });
    same.then(|| &drawing.parts[base.len()..])
}

/// Whether the rig can draw someone with this drawing.
pub fn takes(figure: &Figure, drawing: Option<&Drawing>) -> bool {
    !figure.bird
        && figure.age != Age::Baby
        && drawing.is_none_or(|drawing| own_parts(drawing).is_some())
}

/// A shape's middle, in its drawing's box.
fn middle(shape: &DrawShape) -> P {
    match shape {
        DrawShape::Rect { x, y, w, h, .. } => (x + w / 2.0, y + h / 2.0),
        DrawShape::Ellipse { x, y, .. } => (*x, *y),
        DrawShape::Polygon { points } => {
            let n = points.len().max(1) as f32;
            let sum = points
                .iter()
                .fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
            (sum.0 / n, sum.1 / n)
        }
        DrawShape::Line { from, to, .. } => ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0),
    }
}

/// Where a limb of two bones, `upper` and `lower` long, bends between
/// `from` and `to`: to the side `way` points. A limb asked to reach too far
/// is straight.
fn bend(from: P, to: P, (upper, lower): (f32, f32), way: f32) -> P {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let far = dx.hypot(dy).max(1e-3);
    let reach = far
        .min(upper + lower - 1e-3)
        .max((upper - lower).abs() + 1e-3);
    let along = (upper * upper - lower * lower + reach * reach) / (2.0 * reach);
    let out = (upper * upper - along * along).max(0.0).sqrt() * way.signum();
    let (ux, uy) = (dx / far, dy / far);
    (
        from.0 + ux * along - uy * out,
        from.1 + uy * along + ux * out,
    )
}

/// `to`, brought within `most` of `from`.
fn within(from: P, to: P, most: f32) -> P {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let far = dx.hypot(dy);
    if far <= most {
        return to;
    }
    (from.0 + dx / far * most, from.1 + dy / far * most)
}

/// A bone from `a` to `b`, round at both ends, `wa` wide at one and `wb`
/// at the other.
fn bone(a: P, b: P, wa: f32, wb: f32) -> Shape {
    let angle = (b.1 - a.1).atan2(b.0 - a.0);
    let mut points = Vec::with_capacity(14);
    let quarter = std::f32::consts::FRAC_PI_2;
    for step in 0..=6 {
        let turn = angle + quarter + std::f32::consts::PI * step as f32 / 6.0;
        points.push((a.0 + turn.cos() * wa / 2.0, -(a.1 + turn.sin() * wa / 2.0)));
    }
    for step in 0..=6 {
        let turn = angle - quarter + std::f32::consts::PI * step as f32 / 6.0;
        points.push((b.0 + turn.cos() * wb / 2.0, -(b.1 + turn.sin() * wb / 2.0)));
    }
    Shape::polygon(&points)
}

fn polygon(points: &[P]) -> Shape {
    let points = points.iter().map(|(x, y)| (*x, -*y)).collect::<Vec<_>>();
    Shape::polygon(&points)
}

/// Shapes of one colour that are one thing (an arm's two bones): an ink
/// line round the whole, and none where they meet.
fn inked(brush: &mut dyn Brush, shapes: &[Shape], colour: Hsla) {
    let edge = art::shade(
        Hsla {
            s: colour.s * 0.65,
            ..colour
        },
        -0.45,
    );
    for shape in shapes {
        brush.stroke(shape, EDGE * 2.0, edge);
    }
    for shape in shapes {
        brush.fill(shape, colour);
    }
}

/// Cloth is a shade quieter than a Pack's colour for it, as the town's
/// walls and roofs are.
fn cloth(colour: Hsla) -> Hsla {
    Hsla {
        s: colour.s * 0.74,
        l: colour.l * 0.94,
        ..colour
    }
}

const TROUSERS: [u32; 5] = [0x39404e, 0x4a4038, 0x33424a, 0x504a42, 0x3b3a45];
const SHOE: u32 = 0x2a2522;

/// Someone standing with their feet at (`x`, `y`), `height` tall at their
/// age, doing what `act` says. False, and nothing drawn, for someone the
/// rig does not draw ([`takes`]).
pub fn paint(
    window: &mut dyn Brush,
    (x, y): (f32, f32),
    height: f32,
    figure: &Figure,
    drawing: Option<&Drawing>,
    act: &Act,
) -> bool {
    if !takes(figure, drawing) || height <= 0.0 {
        return false;
    }
    let pose = act.pose;
    let mut posed = Xform::about(
        window,
        (x, y),
        1.0 / pose.squash.max(0.2).sqrt(),
        pose.squash,
        pose.lean,
    );
    let u = height / (10.0 * figure.age.height());
    let facing = if pose.facing < 0.0 { -1.0 } else { 1.0 };
    let mut units = Xform {
        inner: &mut posed,
        m: [u * facing, 0.0, 0.0, u, x, y],
    };
    let person = Person::of(figure, act, pose.bob / u);
    person.paint(&mut units, figure, drawing.unwrap_or(plain()), act);
    true
}

/// Someone's head and shoulders in a frame at (`x`, `y`), `w` by `h`, the
/// same person as in the scene: their head as big in it whatever their
/// age. False if they are not the rig's to draw.
pub fn paint_bust(
    window: &mut dyn Brush,
    (x, y, w, h): (f32, f32, f32, f32),
    figure: &Figure,
    drawing: Option<&Drawing>,
    stance: Stance,
    mood: Mood,
) -> bool {
    if !takes(figure, drawing) {
        return false;
    }
    let act = Act {
        detail: true,
        ..Act::new(stance, mood, Pose::default())
    };
    let mut person = Person::of(figure, &act, 0.0);
    // Cut off at the chest there is no room for a cane.
    person.cane = None;
    // Nor for a hand held out: their arms hang, whatever they are doing.
    for arm in &mut person.arms {
        let side = if arm.shoulder.0 < person.neck.0 {
            -1.0
        } else {
            1.0
        };
        arm.elbow = (arm.shoulder.0 + side * 0.12, arm.shoulder.1 - 1.4);
        arm.hand = (arm.shoulder.0 + side * 0.1, arm.shoulder.1 - 2.7);
        arm.over = false;
        arm.hidden = true;
    }
    let radius = DRAWN_RADIUS * HEAD * person.build.head;
    let u = h * 0.25 / radius;
    let (cx, cy) = (x + w / 2.0, y + h * 0.47);
    let mut units = Xform {
        inner: window,
        m: [
            u,
            0.0,
            0.0,
            u,
            cx - person.head.0 * u,
            cy + person.head.1 * u,
        ],
    };
    person.paint(&mut units, figure, drawing.unwrap_or(plain()), &act);
    true
}

/// An arm, from the shoulder to the hand.
#[derive(Clone, Copy, Debug)]
struct Arm {
    shoulder: P,
    elbow: P,
    hand: P,
    /// Drawn over the coat, not behind it.
    over: bool,
    /// The hand is out of sight: in a pocket, or behind the back.
    hidden: bool,
    /// On the far side of a body turned away: a shade darker.
    far: bool,
}

#[derive(Clone, Copy, Debug)]
struct Leg {
    hip: P,
    knee: P,
    ankle: P,
    /// How far the shoe points forward: 1 seen from the side.
    toe: f32,
    far: bool,
}

/// Someone's joints this frame.
struct Person {
    build: Build,
    hips: P,
    neck: P,
    head: P,
    hem: f32,
    /// How wide the body is as it is turned.
    across: f32,
    arms: [Arm; 2],
    legs: [Leg; 2],
    cane: Option<(P, P)>,
    seed: u32,
}

/// A small number of someone's own, from their colours.
fn seed_of(figure: &Figure) -> u32 {
    let [c, h, s] =
        [figure.clothes, figure.hair, figure.skin].map(|c| ((c.h + c.l * 3.0) * 997.0) as u32);
    c.wrapping_mul(31).wrapping_add(h).wrapping_mul(31) ^ s
}

impl Person {
    fn of(figure: &Figure, act: &Act, bob: f32) -> Self {
        let build = Build::of(figure);
        let seed = seed_of(figure);
        let stance = act.stance;
        let sitting = stance == Stance::Sitting;
        let walking = act.pose.stride.is_some();
        // A walk is seen from the side, whatever it is asked.
        let turn = match act.turn {
            Turn::Front if stance == Stance::Walking && walking => Turn::Profile,
            Turn::Front if sitting => Turn::ThreeQuarter,
            turn => turn,
        };
        let side_on = matches!(turn, Turn::Profile) || sitting;
        let across = build.width
            * match turn {
                Turn::Front | Turn::Back => 1.0,
                Turn::ThreeQuarter => 0.88,
                Turn::Profile => 0.7,
            }
            * if sitting { 0.9 } else { 1.0 };
        let size = figure.age.height() * 10.0;
        let seat = act.seat.unwrap_or(OWN_SEAT) * size;
        let sink = if walking && side_on { 0.12 } else { 0.0 };
        let hips = (
            0.0,
            if sitting {
                seat + 0.42 * build.width
            } else {
                build.legs - sink + bob
            },
        );
        let bent = |above: f32| build.stoop * above * (0.5 + 0.12 * above);
        let neck = (bent(build.torso), hips.1 + build.torso);
        let radius = DRAWN_RADIUS * HEAD * build.head;
        let head = (
            bent(build.torso + 1.6) + if turn == Turn::Profile { 0.1 } else { 0.0 },
            neck.1 + 0.2 + radius,
        );
        let long = match seed % 3 {
            0 => 0.5,
            1 => 0.95,
            _ => 0.7,
        };
        let hem = if sitting {
            hips.1 - 0.12
        } else {
            hips.1 - long * build.legs / 4.45
        };
        let legs = Self::legs(&build, act, hips, side_on, sitting);
        let cane = (figure.age == Age::Elder
            && crate::age::holds_a_cane(stance)
            && act.posture.is_none()
            && !act.holding)
            .then(|| {
                let swing = act
                    .pose
                    .stride
                    .map_or(0.0, |phase| (phase * std::f32::consts::TAU).sin());
                (
                    (neck.0 + 1.25, neck.1 - 2.45),
                    (neck.0 + 1.6 + swing * 0.5, 0.06),
                )
            });
        let mut person = Self {
            build,
            hips,
            neck,
            head,
            hem,
            across,
            arms: [Arm {
                shoulder: neck,
                elbow: neck,
                hand: neck,
                over: false,
                hidden: true,
                far: false,
            }; 2],
            legs,
            cane,
            seed,
        };
        person.arms = [-1.0, 1.0].map(|side| person.arm(side, act, turn, radius));
        person
    }

    fn legs(build: &Build, act: &Act, hips: P, side_on: bool, sitting: bool) -> [Leg; 2] {
        let ankle = 0.32;
        let scale = build.legs / 4.45;
        [-1.0_f32, 1.0].map(|side| {
            let far = side < 0.0;
            if sitting {
                // Thighs along the seat, shins down to the ground.
                let set = if far { 0.35 } else { 0.0 };
                let hip = (hips.0 + set * 0.5, hips.1);
                let knee = (hips.0 + (2.05 + set) * scale.max(0.62), hips.1 + 0.02);
                let ankle = (knee.0 + if far { 0.15 } else { -0.05 }, ankle);
                return Leg {
                    hip,
                    knee,
                    ankle,
                    toe: 1.0,
                    far,
                };
            }
            let spread = if side_on { 0.14 } else { 0.5 } * build.width;
            let hip = (hips.0 + side * spread, hips.1);
            let (foot, toe) = match act.pose.stride {
                Some(phase) => {
                    let (reach, raised) = art::step(phase, side);
                    let stride = if side_on { 1.3 } else { 0.55 } * scale;
                    (
                        (
                            hip.0 * 0.5 + reach * stride,
                            ankle + raised * 0.55 * scale + (-reach).max(0.0) * 0.12,
                        ),
                        1.0,
                    )
                }
                // Side on, one foot a little before the other.
                None if side_on => ((hips.0 + side * 0.3, ankle), 1.0),
                None => ((hip.0 * 1.12, ankle), 0.35),
            };
            // Walking, a bone is a little longer than the leg stands, so
            // the knee gives under them. Standing, the leg is straight
            // however they breathe, and a hop takes the feet off the
            // ground.
            let whole = build.legs - ankle;
            let bone = if act.pose.stride.is_some() {
                whole * 0.512
            } else {
                let far = (hip.0 - foot.0).hypot(hip.1 - foot.1);
                (far * 0.5005).min(whole * 0.512)
            };
            let foot = within(hip, foot, bone * 2.0);
            Leg {
                hip,
                knee: bend(hip, foot, (bone, bone), 1.0),
                ankle: foot,
                toe,
                far: far && side_on,
            }
        })
    }

    fn arm(&self, side: f32, act: &Act, turn: Turn, radius: f32) -> Arm {
        let k = self.build.torso / 2.85;
        let turned = matches!(turn, Turn::ThreeQuarter | Turn::Profile);
        let near = side > 0.0;
        // The near shoulder of a turned body is toward the viewer, over
        // the coat; the far one is behind it.
        let sideways = match turn {
            Turn::Profile => 0.12,
            Turn::ThreeQuarter => 0.82,
            _ => 1.02,
        };
        let shoulder = (
            self.neck.0 + side * sideways * self.build.width,
            self.neck.1 - 0.36 * k,
        );
        let bones = (1.42 * k, 1.36 * k);
        let from = |dx: f32, dy: f32| (shoulder.0 + dx * k, shoulder.1 + dy * k);
        // The way elbows go: out from the body, or back when side on.
        let mut way = if turned { -1.0 } else { side };
        let mut over = turned && near;
        let mut hidden = false;
        let forward = if turned { 0.75 } else { 0.0 };
        let hanging = |swing: f32| from(side * 0.3 * (1.0 - forward) + swing, -2.7);
        let hand = if act.posture == Some(Posture::Hammering) && act.pose.stride.is_none() {
            over = true;
            if near {
                let lift = match act.beat.unwrap_or(0) {
                    0 => 1.0,
                    2 => -0.5,
                    _ => 0.3,
                };
                self.hammer_hand(lift)
            } else {
                from(1.5, -1.6)
            }
        } else if let (Some(Posture::ArmsFolded), None) = (act.posture, act.pose.stride) {
            over = true;
            hidden = true;
            way = side;
            (self.neck.0 - side * 0.5 * k, self.neck.1 - 1.75 * k)
        } else if let (Some(Posture::HandsOnHips), None) = (act.posture, act.pose.stride) {
            over = turn != Turn::Back;
            way = if turn == Turn::Profile { -1.0 } else { side };
            from(side * 0.05, -2.0)
        } else if act.holding || act.stance == Stance::Carrying {
            over = true;
            (
                self.neck.0 + 0.35 + side * 0.85 * self.build.width,
                self.neck.1 - 2.15 * k,
            )
        } else {
            match act.stance {
                Stance::Sitting => {
                    over = near;
                    (self.hips.0 + 1.6 + side * 0.15, self.hips.1 + 0.55)
                }
                Stance::Working => {
                    over = true;
                    (
                        self.neck.0 + forward * 1.3 + side * 0.42,
                        self.neck.1 - 1.8 * k,
                    )
                }
                Stance::Talking if near => {
                    over = turned;
                    way = -1.0;
                    from(1.35, -0.75)
                }
                Stance::Waving if near => {
                    over = false;
                    way = 1.0;
                    from(1.45, 2.15)
                }
                Stance::LookingAround if near => {
                    // The elbow out to the side, the hand at the brow.
                    way = -1.0;
                    over = false;
                    (self.head.0 + radius * 0.95, self.head.1 + radius * 0.5)
                }
                Stance::Celebrating | Stance::Dancing => {
                    way = -side;
                    over = turned && near;
                    from(side * 1.05, 2.45)
                }
                Stance::Stretching => {
                    way = -side;
                    from(side * 1.35, 2.2)
                }
                _ => match (self.cane, act.pose.stride) {
                    (Some((handle, _)), _) if near => handle,
                    (_, Some(phase)) => {
                        // Against the leg on the same side.
                        let reach = -art::step(phase, side).0;
                        way = if turn == Turn::Front { side } else { -1.0 };
                        from(reach * 1.05 + 0.1, -2.5 + reach.abs() * 0.25)
                    }
                    // At rest: hanging, in the pockets, or behind the back.
                    _ => match self.seed / 5 % 4 {
                        1 if act.stance == Stance::Standing => {
                            hidden = true;
                            over = turned && near;
                            from(side * 0.02 + forward * 0.2, -2.2)
                        }
                        2 if act.stance == Stance::Standing && !turned => {
                            hidden = true;
                            over = turn == Turn::Back;
                            (self.neck.0 + side * 0.15, self.neck.1 - 2.35 * k)
                        }
                        _ => hanging(forward * 0.25),
                    },
                },
            }
        };
        let hand = within(shoulder, hand, (bones.0 + bones.1) * 0.995);
        let elbow = bend(shoulder, hand, bones, way);
        Arm {
            shoulder,
            elbow,
            hand,
            // From behind, what is held in front is out of sight.
            over: if turn == Turn::Back && (act.stance != Stance::Standing || act.posture.is_some())
            {
                false
            } else {
                over
            },
            hidden,
            far: turned && !near,
        }
    }

    /// The hammer in their hand on a `beat` of its swing: raised, coming
    /// down, struck, back up.
    fn paint_hammer(&self, brush: &mut dyn Brush, beat: u8) {
        let hand = self.arms[1].hand;
        let angle: f32 = match beat {
            0 => 1.9,
            2 => -0.2,
            _ => 1.0,
        };
        let (dx, dy) = (angle.cos(), angle.sin());
        let head = (hand.0 + dx * 1.9, hand.1 + dy * 1.9);
        art::line(
            brush,
            (hand.0 - dx * 0.3, -(hand.1 - dy * 0.3)),
            (head.0, -head.1),
            0.26,
            art::hex(0x8a6446),
        );
        inked(
            brush,
            &[bone(
                (head.0 + dy * 0.55, head.1 - dx * 0.55),
                (head.0 - dy * 0.4, head.1 + dx * 0.4),
                0.62,
                0.5,
            )],
            art::hex(0x5a6068),
        );
        if beat == 2 {
            // A spark of the strike.
            art::circle(
                brush,
                head.0 + dy * 0.9 + 0.2,
                -(head.1 - dx * 1.0),
                0.24,
                art::hex(0xf4e2b0),
            );
        }
    }

    /// Where the hand on a hammer is, `lift` up (1) or struck down (below 0).
    fn hammer_hand(&self, lift: f32) -> P {
        (
            self.neck.0 + 1.75 - lift.max(0.0) * 0.5,
            self.neck.1 - 1.0 + lift * 1.1,
        )
    }

    fn paint(&self, brush: &mut dyn Brush, figure: &Figure, drawing: &Drawing, act: &Act) {
        let coat = cloth(figure.clothes);
        let trousers = art::hex(TROUSERS[(self.seed / 11) as usize % TROUSERS.len()]);
        let own = own_parts(drawing).unwrap_or_default();
        let shown = Stance::drawn_as(act.stance);
        let on_head = |part: &&DrawPart| middle(&part.shape).1 * 10.0 >= ON_THE_HEAD;
        // The head, its face and all that is on it, turned.
        let turn = match act.turn {
            Turn::Front if act.stance == Stance::Walking && act.pose.stride.is_some() => {
                Turn::Profile
            }
            Turn::Front if act.stance == Stance::Sitting => Turn::ThreeQuarter,
            turn => turn,
        };
        let mut parts = shared()
            .parts
            .iter()
            .filter(on_head)
            .filter(|part| part.ink != Ink::Clothes)
            .filter(|part| {
                part.ink != Ink::Skin
                    || matches!(part.shape, DrawShape::Ellipse { rx, .. } if rx > 0.2)
            })
            .cloned()
            .collect::<Vec<_>>();
        // (Nobody young has a beard, whatever their drawing's dice said.)
        let young = matches!(figure.age, Age::Child | Age::Teen);
        parts.extend(
            own.iter()
                .filter(on_head)
                .filter(|part| !(young && a_beard(part)))
                .cloned(),
        );
        let mut head = Drawing::new("head", 0.45, parts);
        if act.detail {
            head = turn::detailed(&head);
        }
        head = turn::turned(&head, turn);
        // Hair past the shoulders hangs behind the coat, or over it from
        // behind.
        let (long, head_parts): (Vec<_>, Vec<_>) = head.parts.into_iter().partition(|part| {
            part.ink == Ink::Hair && matches!(part.shape, DrawShape::Rect { h, .. } if h >= 0.2)
        });
        let long = Drawing::new("hair", 0.45, long);
        let head = Drawing::new("head", 0.45, head_parts);
        let inks = Inks::of_person(&Figure {
            clothes: coat,
            ..*figure
        });

        if turn != Turn::Back {
            self.on_head(brush, &long, &inks, shown, act.mood);
        }
        for arm in self.arms.iter().filter(|arm| !arm.over) {
            self.paint_arm(brush, arm, coat, figure.skin);
        }
        for leg in &self.legs {
            self.paint_leg(brush, leg, trousers);
        }
        // The neck, under the head and the collar.
        let r = DRAWN_RADIUS * HEAD * self.build.head;
        brush.fill(
            &bone(
                (self.neck.0, self.neck.1 - 0.3),
                (self.head.0 - 0.05, self.head.1 - r * 0.6),
                0.72 * self.build.head,
                0.66 * self.build.head,
            ),
            art::shade(figure.skin, -0.14),
        );
        self.paint_coat(brush, coat, own, turn, act);
        let coat_parts = own
            .iter()
            .filter(|part| !on_head(part))
            // (A broad person's wider coat: the rig's own is widened.)
            .filter(|part| !broad_coat(part))
            .cloned()
            .collect::<Vec<_>>();
        if turn != Turn::Back && !coat_parts.is_empty() {
            self.on_coat(
                brush,
                &Drawing::new("coat", 0.45, coat_parts),
                &inks,
                shown,
                act.mood,
                turn,
            );
        }
        if act.posture == Some(Posture::Hammering) && act.pose.stride.is_none() {
            self.paint_hammer(brush, act.beat.unwrap_or(0));
        }
        for arm in self.arms.iter().filter(|arm| arm.over) {
            self.paint_arm(brush, arm, coat, figure.skin);
        }
        // An ink line round the head, as round the rest.
        brush.stroke(
            &Shape::ellipse(
                self.head.0,
                -self.head.1,
                r * if turn == Turn::Profile { 0.96 } else { 1.0 },
                r,
            ),
            EDGE * 1.5,
            art::shade(
                Hsla {
                    s: figure.skin.s * 0.5,
                    ..figure.skin
                },
                -0.45,
            ),
        );
        self.on_head(brush, &head, &inks, shown, act.mood);
        if turn == Turn::Back {
            self.on_head(brush, &long, &inks, shown, act.mood);
        }
        // A hand shading the eyes is before the face.
        if act.stance == Stance::LookingAround && turn != Turn::Back {
            self.paint_arm(brush, &self.arms[1], coat, figure.skin);
        }
        if let Some((handle, foot)) = self.cane {
            self.paint_cane(brush, handle, foot);
        }
        if let Some(carry) = figure.carries {
            let hand = self.arms[1].hand;
            art::paint_carry(brush, hand.0 + 0.2, -hand.1, 0.8, carry);
        }
    }

    /// What is on the head, in its drawing's units, on the rig's head.
    fn on_head(
        &self,
        brush: &mut dyn Brush,
        head: &Drawing,
        inks: &Inks,
        stance: Stance,
        mood: Mood,
    ) {
        let k = HEAD * self.build.head;
        let mut placed = Xform {
            inner: brush,
            m: [
                k,
                0.0,
                0.0,
                k,
                self.head.0 - DRAWN_HEAD.0 * k,
                -self.head.1 + DRAWN_HEAD.1 * k,
            ],
        };
        still(&mut placed, head, inks, stance, mood);
    }

    /// What is on the coat, on the rig's coat, leaning with it.
    fn on_coat(
        &self,
        brush: &mut dyn Brush,
        coat: &Drawing,
        inks: &Inks,
        stance: Stance,
        mood: Mood,
        turn: Turn,
    ) {
        let (low, high) = DRAWN_COAT;
        let sx = 0.7 * self.across;
        let sy = (self.neck.1 - self.hem) / (high - low);
        let slope = (self.neck.0 - self.hips.0) / (high - low);
        let on = match turn {
            Turn::Profile => 0.3,
            Turn::ThreeQuarter => 0.16,
            _ => 0.0,
        };
        // Up from the hem: y is down in the drawing as it is painted.
        let mut placed = Xform {
            inner: brush,
            m: [
                sx,
                0.0,
                -slope,
                sy,
                self.hips.0 + on - slope * low,
                -self.hem + low * sy,
            ],
        };
        still(&mut placed, coat, inks, stance, mood);
    }

    fn paint_coat(
        &self,
        brush: &mut dyn Brush,
        colour: Hsla,
        own: &[DrawPart],
        turn: Turn,
        act: &Act,
    ) {
        let broad = if own.iter().any(broad_coat) {
            1.14
        } else {
            1.0
        };
        let w = self.across * broad;
        let (nx, ny) = self.neck;
        let (hx, hy) = self.hips;
        let t = self.build.torso;
        let flare = if act.stance == Stance::Sitting {
            1.0
        } else {
            1.2
        };
        // Down one side, from the collar over the shoulder to the hem.
        let side = |s: f32| {
            let lean = |y: f32| hx + (nx - hx) * ((y - hy) / t).clamp(0.0, 1.0);
            let at = |out: f32, y: f32| (lean(y) + s * out * w, y);
            [
                at(0.36, ny + 0.08),
                at(0.8, ny - 0.04 * t),
                at(1.08, ny - 0.11 * t),
                at(1.17, ny - 0.2 * t),
                at(1.1, ny - 0.42 * t),
                at(1.04, ny - 0.62 * t),
                at(1.1, hy + 0.12 * t),
                at(flare - 0.03, self.hem + 0.16),
                at(flare - 0.14, self.hem),
            ]
        };
        let (left, right) = (side(-1.0), side(1.0));
        let mut outline = left.to_vec();
        outline.extend(right.iter().rev());
        inked(brush, &[polygon(&outline)], colour);
        // The side away from the light (it comes from the left of the
        // picture), whichever way they face.
        let facing = if act.pose.facing < 0.0 { -1.0 } else { 1.0 };
        let dark = if facing > 0.0 { &right } else { &left };
        let mut shade = dark.to_vec();
        shade.extend(
            dark.iter()
                .rev()
                .map(|(x, y)| (x - facing * (0.5 + 0.12 * (ny - y) / t) * w, *y)),
        );
        brush.fill(&polygon(&shade), gpui::black().opacity(0.13));
        if turn == Turn::Back {
            // A seam down the back.
            art::line(
                brush,
                (nx, -(ny - 0.3)),
                (hx, -(self.hem + 0.1)),
                0.05,
                art::shade(colour, -0.2),
            );
            return;
        }
        // Its opening, turned with it, a collar and a button or two.
        let on = match turn {
            Turn::Profile => 0.62,
            Turn::ThreeQuarter => 0.34,
            _ => 0.0,
        };
        art::line(
            brush,
            (nx + on, -(ny - 0.4)),
            (hx + on * 1.1, -(self.hem + 0.05)),
            0.06,
            art::shade(colour, -0.3),
        );
        let wide = 0.5 * w;
        brush.fill(
            &polygon(&[
                (nx + on * 0.6 - wide, ny + 0.1),
                (nx + on * 0.6 + wide, ny + 0.1),
                (nx + on, ny - 0.62),
            ]),
            art::shade(colour, 0.2),
        );
    }

    fn paint_arm(&self, brush: &mut dyn Brush, arm: &Arm, coat: Hsla, skin: Hsla) {
        let w = self.build.width.max(0.8);
        let sleeve = art::shade(coat, if arm.far { -0.24 } else { -0.09 });
        if !arm.hidden {
            let hand = bone(
                arm.hand,
                {
                    let (dx, dy) = (arm.hand.0 - arm.elbow.0, arm.hand.1 - arm.elbow.1);
                    let far = dx.hypot(dy).max(1e-3);
                    (arm.hand.0 + dx / far * 0.34, arm.hand.1 + dy / far * 0.34)
                },
                0.5 * w,
                0.46 * w,
            );
            inked(
                brush,
                &[hand],
                if arm.far {
                    art::shade(skin, -0.12)
                } else {
                    skin
                },
            );
        }
        let wrist = if arm.hidden {
            arm.hand
        } else {
            (
                arm.hand.0 + (arm.elbow.0 - arm.hand.0) * 0.12,
                arm.hand.1 + (arm.elbow.1 - arm.hand.1) * 0.12,
            )
        };
        inked(
            brush,
            &[
                bone(arm.shoulder, arm.elbow, 0.76 * w, 0.62 * w),
                bone(arm.elbow, wrist, 0.62 * w, 0.52 * w),
            ],
            sleeve,
        );
    }

    fn paint_leg(&self, brush: &mut dyn Brush, leg: &Leg, trousers: Hsla) {
        let w = self.build.width.max(0.78);
        let shoe = art::hex(SHOE);
        let (ax, ay) = leg.ankle;
        let sole = ay - 0.32;
        let (heel, toe) = (0.3 * w, (0.32 + 0.46 * leg.toe) * w);
        brush.fill(
            &polygon(&[
                (ax - heel, sole),
                (ax - heel, sole + 0.34),
                (ax - heel * 0.6, sole + 0.5),
                (ax + heel * 0.7, sole + 0.5),
                (ax + toe * 0.85, sole + 0.28),
                (ax + toe, sole + 0.12),
                (ax + toe, sole),
            ]),
            shoe,
        );
        inked(
            brush,
            &[
                bone(leg.hip, leg.knee, 0.98 * w, 0.78 * w),
                bone(leg.knee, (ax, ay + 0.1), 0.78 * w, 0.58 * w),
            ],
            if leg.far {
                art::shade(trousers, -0.25)
            } else {
                trousers
            },
        );
    }

    fn paint_cane(&self, brush: &mut dyn Brush, handle: P, foot: P) {
        let wood = art::hex(0x6b4a32);
        art::line(
            brush,
            (foot.0, -foot.1),
            (handle.0 + 0.1, -handle.1 - 0.15),
            0.17,
            wood,
        );
        let mut crook = Shape::new();
        crook.move_to(handle.0 + 0.1, -handle.1 - 0.15).curve_to(
            handle.0 - 0.4,
            -handle.1 - 0.1,
            handle.0 - 0.1,
            -handle.1 - 0.5,
        );
        brush.stroke(&crook, 0.17, wood);
    }
}

/// A baby in the arms of someone drawn on the rig, `grown` tall as a
/// grown person: the bundle at their chest, as big as they are narrow.
pub fn paint_held(
    window: &mut dyn Brush,
    (x, y): P,
    grown: f32,
    pose: Pose,
    baby: &Figure,
    holder: &Figure,
) {
    const SMALL: f32 = 0.72;
    let at = y - grown * 0.52 - pose.bob;
    let drawn_at = y - grown * 0.47;
    let mut small = Xform {
        inner: window,
        m: [
            SMALL,
            0.0,
            0.0,
            SMALL,
            x * (1.0 - SMALL),
            at - drawn_at * SMALL,
        ],
    };
    let holder = Figure {
        clothes: cloth(holder.clothes),
        ..*holder
    };
    crate::age::paint_bundle(&mut small, x, y, grown, pose.facing, 0.0, baby, &holder);
}

/// A beard or a moustache: hair in the middle of the lower face.
fn a_beard(part: &DrawPart) -> bool {
    part.ink == Ink::Hair
        && matches!(part.shape, DrawShape::Ellipse { x, y, .. } if x.abs() < 0.02 && y < 0.78)
}

/// The wider coat a broad person's drawing puts over the shared one.
fn broad_coat(part: &DrawPart) -> bool {
    part.ink == Ink::Clothes
        && part.tone == 0.0
        && match &part.shape {
            DrawShape::Polygon { points } => {
                points.len() == 4 && points.iter().any(|(x, _)| x.abs() * 4.5 > 2.0)
            }
            DrawShape::Rect { x, w, .. } => x.abs() * 4.5 > 1.6 && w * 4.5 > 3.2,
            _ => false,
        }
}

/// A drawing in its own units, still.
fn still(brush: &mut dyn Brush, drawing: &Drawing, inks: &Inks, stance: Stance, mood: Mood) {
    // (Sitting, a drawing is drawn lower: the rig has lowered it already.)
    let stance = if stance == Stance::Sitting {
        Stance::Standing
    } else {
        stance
    };
    art::paint_drawing(
        brush, 0.0, 0.0, 4.5, 10.0, drawing, inks, stance, mood, 0.0, 0.0, 1.0,
    );
}

/// Where someone sitting on a seat `seat` of their height up touches it,
/// and where the soles of their two shoes are, as shares of their height.
#[cfg(test)]
pub(crate) fn seated_at(figure: &Figure, seat: f32) -> (f32, [f32; 2]) {
    let act = Act {
        seat: Some(seat),
        ..Act::new(Stance::Sitting, Mood::Content, Pose::default())
    };
    let person = Person::of(figure, &act, 0.0);
    let size = figure.age.height() * 10.0;
    let thigh = 0.49 * person.build.width.max(0.78);
    (
        (person.hips.1 - thigh) / size,
        person.legs.map(|leg| (leg.ankle.1 - 0.32) / size),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn someone(age: Age) -> Figure {
        Figure {
            age,
            ..Figure::of("someone", None)
        }
    }

    #[test]
    fn a_limb_bends_and_keeps_its_length() {
        let far = |a: P, b: P| (a.0 - b.0).hypot(a.1 - b.1);
        for hand in [(1.0, -1.5), (0.2, -2.7), (1.6, 2.0), (-0.8, 0.4)] {
            for way in [-1.0, 1.0] {
                let elbow = bend((0.0, 0.0), hand, (1.42, 1.36), way);
                assert!((far((0.0, 0.0), elbow) - 1.42).abs() < 1e-3, "{hand:?}");
                assert!((far(elbow, hand) - 1.36).abs() < 1e-3, "{hand:?}");
            }
            let bent = [-1.0, 1.0].map(|way| bend((0.0, 0.0), hand, (1.42, 1.36), way));
            assert!(far(bent[0], bent[1]) > 0.2, "{hand:?} bends either way");
        }
    }

    /// In a walk a foot on the ground is on the ground, neither leg is
    /// stretched past its bones, and a knee gives.
    #[test]
    fn a_walk_has_knees_and_planted_feet() {
        for age in [Age::Child, Age::Teen, Age::Adult, Age::Elder] {
            let figure = someone(age);
            let mut most: f32 = 0.0;
            for step in 0..16 {
                let phase = step as f32 / 16.0;
                let pose = Pose {
                    stride: Some(phase),
                    facing: 1.0,
                    ..Pose::default()
                };
                let act = Act::new(Stance::Walking, Mood::Content, pose);
                let person = Person::of(&figure, &act, 0.0);
                let feet = person.legs.map(|leg| leg.ankle.1);
                assert!(
                    feet.iter().any(|y| (0.3..0.5).contains(y)),
                    "{age:?} at {phase}: a foot down, {feet:?}"
                );
                for leg in person.legs {
                    let far = |a: P, b: P| (a.0 - b.0).hypot(a.1 - b.1);
                    let whole = far(leg.hip, leg.knee) + far(leg.knee, leg.ankle);
                    assert!((whole - (person.build.legs - 0.32) * 1.024).abs() < 0.02);
                    most = most.max(whole - far(leg.hip, leg.ankle));
                }
            }
            assert!(most > 0.1, "{age:?}: a knee gives, {most}");
        }
    }

    /// Breathing in or out, someone standing stands on straight legs with
    /// their feet on the ground.
    #[test]
    fn breathing_does_not_bend_the_knees() {
        for bob in [-0.15, 0.0, 0.1] {
            let act = Act::new(Stance::Standing, Mood::Content, Pose::default());
            for leg in Person::of(&someone(Age::Adult), &act, bob).legs {
                assert!((leg.ankle.1 - 0.32).abs() < 0.01, "{bob}: {leg:?}");
                let middle = (leg.hip.0 + leg.ankle.0) / 2.0;
                assert!((leg.knee.0 - middle).abs() < 0.12, "{bob}: {leg:?}");
            }
        }
    }

    /// Each stance is its own picture, and a Pack's own parts are on it;
    /// a drawing not made over the shared body is left to its Pack.
    #[test]
    fn the_rig_draws_a_pack_s_people_and_leaves_its_birds() {
        let hat = world_projection::figure::ellipse(0.0, 9.5, 1.5, 0.8, Ink::Colour(0xff0000));
        let plain_one = shared().with("plain", world_projection::short_hair());
        let hatted = plain_one.with("hatted", vec![hat]);
        let figure = someone(Age::Adult);
        let picture = |drawing: &Drawing, stance: Stance| {
            let mut canvas =
                crate::painter::Canvas::new(120, 120, 1.0, (-60.0, -110.0)).expect("a canvas");
            let act = Act::new(stance, Mood::Content, Pose::default());
            assert!(paint(
                &mut canvas,
                (0.0, 0.0),
                90.0,
                &figure,
                Some(drawing),
                &act
            ));
            canvas.pixmap.data().to_vec()
        };
        assert_ne!(
            picture(&plain_one, Stance::Standing),
            picture(&hatted, Stance::Standing)
        );
        let stances = [
            Stance::Standing,
            Stance::Working,
            Stance::Talking,
            Stance::Celebrating,
            Stance::LookingAround,
            Stance::Stretching,
            Stance::Sitting,
            Stance::Waving,
        ]
        .map(|stance| picture(&plain_one, stance));
        for (at, one) in stances.iter().enumerate() {
            for other in &stances[at + 1..] {
                assert_ne!(one, other);
            }
        }
        let other = Drawing::new("penguin", 0.6, shared().parts[3..].to_vec());
        assert!(!takes(&figure, Some(&other)));
        let bird = Figure {
            bird: true,
            ..figure
        };
        assert!(!takes(&bird, None));
    }

    /// Writes people in every stance, turn and age to the picture named by
    /// `RIG_SHEET`, for looking over.
    #[test]
    #[ignore]
    fn write_the_rig_sheet() {
        let Ok(path) = std::env::var("RIG_SHEET") else {
            return;
        };
        let (cell, tall, scale) = (90.0_f32, 110.0_f32, 1.6_f32);
        let (columns, rows) = (12, 7);
        let mut canvas = crate::painter::Canvas::new(
            (cell * columns as f32 * scale) as u32,
            ((tall + 24.0) * rows as f32 * scale) as u32,
            scale,
            (0.0, 0.0),
        )
        .expect("a canvas");
        art::rect(
            &mut canvas,
            0.0,
            0.0,
            2000.0,
            2000.0,
            0.0,
            art::hex(0xcdbd9f),
        );
        let mut at = 0;
        let mut put = |figure: Figure, variant: u32, act: Act| {
            let (column, row) = (at % columns, at / columns);
            at += 1;
            let x = cell * (column as f32 + 0.5);
            let y = (tall + 24.0) * (row as f32 + 1.0) - 8.0;
            let drawing = world_projection::person("p", variant, shared());
            canvas.soft(x, y, 22.0, 4.0, 5.0, gpui::black().opacity(0.2));
            let height = tall * 0.9 * figure.age.height();
            assert!(paint(
                &mut canvas,
                (x, y),
                height,
                &figure,
                Some(&drawing),
                &act
            ));
        };
        let who = |n: u32, age: Age| Figure {
            age,
            hair: if age == Age::Elder {
                crate::age::greyed(art::hex(0x5a3b22))
            } else {
                Figure::of(&format!("who{n}"), None).hair
            },
            ..Figure::of(&format!("who{n}"), None)
        };
        let act = |stance, turn, facing| Act {
            turn,
            detail: true,
            ..Act::new(
                stance,
                Mood::Content,
                Pose {
                    facing,
                    ..Pose::default()
                },
            )
        };
        for n in 0..12 {
            let turn = [Turn::Front, Turn::ThreeQuarter, Turn::Profile, Turn::Back][n as usize % 4];
            put(who(n, Age::Adult), n * 7, act(Stance::Standing, turn, 1.0));
        }
        for turn in [Turn::Front, Turn::ThreeQuarter] {
            for (n, stance) in Stance::ALL.into_iter().enumerate() {
                put(
                    who(n as u32 + 20, Age::Adult),
                    n as u32 * 5 + 3,
                    act(stance, turn, 1.0),
                );
            }
            put(who(3, Age::Elder), 9, act(Stance::Standing, turn, 1.0));
        }
        for step in 0..12 {
            let mut walk = act(
                Stance::Walking,
                Turn::Profile,
                if step < 8 { 1.0 } else { -1.0 },
            );
            walk.pose.stride = Some(step as f32 / 8.0);
            let age = [Age::Adult, Age::Elder][step / 8];
            put(who(41, age), 1, walk);
        }
        for age in [Age::Child, Age::Teen, Age::Elder] {
            for (stance, turn) in [
                (Stance::Standing, Turn::Front),
                (Stance::Standing, Turn::ThreeQuarter),
                (Stance::Sitting, Turn::ThreeQuarter),
                (Stance::Talking, Turn::Profile),
            ] {
                put(who(50 + age as u32, age), 17, act(stance, turn, 1.0));
            }
        }
        for posture in [
            Posture::ArmsFolded,
            Posture::HandsOnHips,
            Posture::Hammering,
        ] {
            for turn in [Turn::Front, Turn::ThreeQuarter, Turn::Profile, Turn::Back] {
                let mut act = act(Stance::Standing, turn, -1.0);
                act.posture = Some(posture);
                put(who(60, Age::Adult), 26, act);
            }
        }
        canvas.pixmap.save_png(path).expect("a sheet");
    }

    /// Portraits of every age and look, to look at: `BUST_SHEET` names the
    /// picture.
    #[test]
    #[ignore = "paints a picture to look at"]
    fn write_the_bust_sheet() {
        let Ok(path) = std::env::var("BUST_SHEET") else {
            return;
        };
        let (cell, scale) = (76.0_f32, 2.0_f32);
        let mut sheet =
            crate::painter::Canvas::new(1216, 608, scale, (0.0, 0.0)).expect("a canvas");
        art::rect(&mut sheet, 0.0, 0.0, 999.0, 999.0, 0.0, art::hex(0xf4f1ea));
        for n in 0..32 {
            let age = [Age::Adult, Age::Child, Age::Elder, Age::Teen][n / 8];
            let figure = Figure {
                age,
                ..Figure::of(&format!("who{n}"), None)
            };
            let drawing = world_projection::person("p", n as u32, shared());
            let at = (cell * (n % 8) as f32, cell * (n / 8) as f32);
            let mut one =
                crate::painter::Canvas::new(136, 136, scale, (at.0, at.1)).expect("a canvas");
            art::paint_likeness(
                &mut one,
                gpui::Bounds::new(
                    gpui::point(gpui::px(at.0), gpui::px(at.1)),
                    gpui::size(gpui::px(68.0), gpui::px(68.0)),
                ),
                &figure,
                (n % 8 != 7).then_some(&drawing),
                Mood::Content,
                n % 2 == 0,
            );
            sheet.draw(
                &one.pixmap,
                at.0 + 4.0,
                at.1 + 4.0,
                tiny_skia::BlendMode::SourceOver,
            );
        }
        sheet.pixmap.save_png(path).expect("saved");
    }
}
