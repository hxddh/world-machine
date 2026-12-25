//! Golden pictures of the diorama, the strip and the postcard, drawn
//! offscreen through GPUI's own frame and compared with PNGs kept under
//! `tests/golden/`.
//!
//! GPUI's `Window::render_to_image` needs a headless renderer, and the only
//! one GPUI has is Metal's: on Linux (and in any `cargo test` without a
//! GPU) there is none. So these tests hand GPUI's test platform a small
//! reference rasteriser of their own ([`Raster`]) through
//! `HeadlessAppContext::with_platform`. It is given the very `Scene` GPUI
//! would give Metal (every quad, shadow and path the views painted, in
//! draw order, clipped to its content mask) and fills it on the CPU the
//! way GPUI's shaders do: rounded quads with borders and linear gradients,
//! blurred shadows, paths as triangles, and images (the painter's still
//! layers) sampled as GPUI samples them. Text is not drawn (the test
//! platform's text system shapes no glyphs). What the
//! pictures prove is that the scene GPUI paints is the one we meant: a
//! change in the art, the layout or the order of layers shows as a changed
//! picture. They are not Metal's pixels; on macOS a `render_to_image`
//! through `gpui_platform::current_headless_renderer()` would give those.
//!
//! Run with `WORLD_GPUI_UPDATE_GOLDEN=1` to draw the pictures afresh after
//! a change meant to alter them, and look at them before committing.

use crate::diorama::{self, Camera, Glows};
use crate::offscreen::*;
use crate::scene::Daylight;
use gpui::{
    div, prelude::*, px, size, AnyElement, App, HeadlessAppContext, NoopTextSystem,
    PlatformHeadlessRenderer,
};
use image::RgbaImage;
use std::path::PathBuf;
use std::sync::Arc;
use world_projection::{
    CanvasItem, CanvasItemKind, CanvasMark, MarkShape, ProjectionSnapshot, SelectionId,
};

/// A channel may differ by this much and still count as the same.
const CHANNEL_TOLERANCE: u8 = 6;
/// The share of pixels that may differ, for floating-point drift between
/// machines along anti-aliased edges.
const PIXEL_TOLERANCE: f64 = 0.002;

/// Compares `image` with the golden picture `name`, or keeps it as the
/// golden picture when asked to.
fn matches_golden(name: &str, image: &RgbaImage) {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.png"));
    if std::env::var_os("WORLD_GPUI_UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        image.save(&path).expect("the golden picture is written");
        return;
    }
    let golden = image::open(&path)
        .unwrap_or_else(|error| {
            panic!(
                "no golden picture at {} ({error}); draw it with WORLD_GPUI_UPDATE_GOLDEN=1",
                path.display()
            )
        })
        .to_rgba8();
    let drawn = std::env::temp_dir().join(format!("world-gpui-{name}.png"));
    assert_eq!(
        golden.dimensions(),
        image.dimensions(),
        "{name} changed size"
    );
    let differing = golden
        .pixels()
        .zip(image.pixels())
        .filter(|(want, got)| {
            want.0
                .iter()
                .zip(got.0)
                .any(|(a, b)| a.abs_diff(b) > CHANNEL_TOLERANCE)
        })
        .count();
    let share = differing as f64 / (golden.width() * golden.height()) as f64;
    if share > PIXEL_TOLERANCE {
        let _ = image.save(&drawn);
        panic!(
            "{name} differs from its golden picture in {differing} pixels ({:.2}%); \
             drawn now: {}; if the change is meant, redraw with WORLD_GPUI_UPDATE_GOLDEN=1",
            share * 100.0,
            drawn.display()
        );
    }
}

fn id(n: u64) -> SelectionId {
    SelectionId::from_stable_key(&format!("entity-{n}")).expect("an entity key")
}

fn item(n: u64, kind: CanvasItemKind, label: &str, x: f32, at: Option<u64>) -> CanvasItem {
    CanvasItem {
        id: id(n),
        kind,
        label: label.into(),
        detail: String::new(),
        x,
        y: 0.5,
        changes: Vec::new(),
        shape: None,
        at: at.map(id),
        look: None,
        drawing: None,
        stance: None,
        standing: None,
        mood: None,
        spot: None,
        px: None,
        home: None,
        day: Vec::new(),
        built: None,
        ..Default::default()
    }
}

/// A small harbour town: four places, four people, three things built.
fn town() -> ProjectionSnapshot {
    let places = ["Harbor", "Bakery", "Square", "Lighthouse"];
    let people = ["Mara Quinn", "Leo Park", "Nia Chen", "Evan Moss"];
    let mut snapshot = ProjectionSnapshot {
        title: "Harbor Town".into(),
        ..ProjectionSnapshot::default()
    };
    for (index, place) in places.iter().enumerate() {
        snapshot.canvas.items.push(item(
            100 + index as u64,
            CanvasItemKind::Place,
            place,
            index as f32 / 4.0,
            None,
        ));
    }
    for (index, person) in people.iter().enumerate() {
        snapshot.canvas.items.push(item(
            1 + index as u64,
            CanvasItemKind::Actor,
            person,
            index as f32 / 4.0,
            Some(100 + index as u64),
        ));
    }
    for shape in [MarkShape::House, MarkShape::Tree, MarkShape::Lamp] {
        snapshot.canvas.marks.push(CanvasMark {
            label: format!("{shape:?}"),
            shape,
            selection: None,
        });
    }
    snapshot.letters.push(world_projection::Letter {
        from: id(1),
        note: "The pier is mended.".into(),
        moment: id(1),
    });
    snapshot
}

/// A harbour on the water: the town with a boat at the quay, one of its
/// people at home indoors from nine at night, and the others out late.
fn harbour() -> ProjectionSnapshot {
    let mut snapshot = town();
    snapshot.scenery = Some(world_projection::Scenery {
        sky_top: 0x9cc6e6,
        sky_bottom: 0xf0ead8,
        far: 0x8fae7e,
        near: 0x4f86a8,
        sun: 0xffe2a0,
    });
    let mut boat = item(200, CanvasItemKind::Object, "Boat", 0.0, Some(100));
    boat.shape = Some(MarkShape::Boat);
    snapshot.canvas.items.push(boat);
    let mut tree = item(105, CanvasItemKind::Place, "Orchard", 0.9, None);
    tree.shape = Some(MarkShape::Tree);
    snapshot.canvas.items.push(tree);
    let home = id(101);
    let work = id(102);
    if let Some(leo) = snapshot
        .canvas
        .items
        .iter_mut()
        .find(|item| item.id == id(2))
    {
        leo.day = vec![
            world_projection::RoutineStop {
                from_hour: 7,
                at: work,
                inside: false,
                stance: None,
                with: None,
            },
            world_projection::RoutineStop {
                from_hour: 21,
                at: home,
                inside: true,
                stance: None,
                with: None,
            },
        ];
    }
    snapshot
}

/// The diorama of `snapshot`, `width` by `height`, at a pinned moment.
fn diorama_frame(
    snapshot: &ProjectionSnapshot,
    width: f32,
    height: f32,
    daylight: Daylight,
    hour: f32,
) -> diorama::Frame {
    let stage = diorama::stage_at(
        snapshot,
        width,
        height,
        diorama::Clock::at(hour.floor() as u8),
    );
    let living = diorama::living(&stage, snapshot, 0.0, daylight, &Default::default(), None);
    diorama::frame(
        snapshot,
        &stage,
        &living,
        Camera::whole(&stage),
        0.0,
        daylight,
        &Glows::new(),
        1.0,
    )
    .at_hour(hour)
}

fn painted(frame: diorama::Frame) -> AnyElement {
    gpui::canvas(
        |_, _, _| (),
        move |bounds, _, window, _| diorama::paint(&frame, bounds, window),
    )
    .size_full()
    .into_any_element()
}

#[test]
fn the_diorama_by_day_matches_its_golden_picture() {
    let frame = diorama_frame(&town(), 480.0, 300.0, Daylight::Day, 13.0);
    let image = draw(480.0, 300.0, move || painted(frame.clone()));
    let bare = image.pixels().filter(|pixel| pixel.0[3] < 255).count();
    assert!(bare == 0, "the diorama leaves {bare} pixels bare");
    matches_golden("diorama-day", &image);
}

/// How dusk is lit (1.0 P5, the v0.30 review: "dusk that is lit rather
/// than tinted"), measured on the diorama at `hour` in `daylight`: how
/// much brighter the ground before each lit building is (where its windows
/// throw their light) than the ground halfway between two buildings at
/// the same depth, and how bright the land is on the whole.
fn dusk_measure(daylight: Daylight, hour: f32) -> (f32, f32) {
    let snapshot = town();
    let (width, height) = (480.0, 300.0);
    let frame = diorama_frame(&snapshot, width, height, daylight, hour);
    let image = draw(width, height, move || painted(frame.clone()));
    let stage = diorama::stage_at(
        &snapshot,
        width,
        height,
        diorama::Clock::at(hour.floor() as u8),
    );
    let camera = Camera::whole(&stage);
    let k = image.width() as f32 / width;
    let luma = |x: f32, y: f32, w: f32, h: f32| {
        let (mut sum, mut n) = (0.0_f32, 0.0_f32);
        for py in (y * k) as u32..((y + h) * k) as u32 {
            for px in (x * k) as u32..((x + w) * k) as u32 {
                if let Some(pixel) = image.get_pixel_checked(px, py) {
                    let [r, g, b, _] = pixel.0.map(f32::from);
                    sum += 0.3 * r + 0.59 * g + 0.11 * b;
                    n += 1.0;
                }
            }
        }
        sum / n.max(1.0)
    };
    let mut spots = stage.buildings.clone();
    spots.sort_by(|a, b| a.x.total_cmp(&b.x));
    let (mut pools, mut gaps) = (0.0, 0.0);
    for pair in spots.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let (ax, ay) = camera.at(&stage, a.x, a.y);
        let (bx, _) = camera.at(&stage, b.x, b.y);
        let w = a.w * camera.zoom * 0.3;
        pools += luma(ax - w / 2.0, ay + 3.0, w, 6.0);
        gaps += luma((ax + bx) / 2.0 - w / 2.0, ay + 3.0, w, 6.0);
    }
    let land = luma(0.0, height * 0.45, width, height * 0.3);
    (pools / gaps.max(1.0), land)
}

/// Dusk is lit, not tinted: the light falls (the land a tenth or more
/// darker than at noon) and the lights do not, so the ground before a lit
/// building is brighter than the ground between buildings by 15% or more
/// (its windows throw a pool of lamplight). v0.30's dusk was one flat gold
/// laid over everything: the ground before a house was darker (0.88)
/// than between houses, for its shadow.
#[test]
fn dusk_is_lit_not_tinted() {
    let (_, noon) = dusk_measure(Daylight::Day, 13.0);
    for hour in [19.5, 20.0] {
        let (lift, land) = dusk_measure(Daylight::Dusk, hour);
        eprintln!("dusk at {hour}: pools {lift:.3} of the ground between; land {land:.0} (noon {noon:.0})");
        assert!(
            lift >= 1.15,
            "{hour}: the pools only {lift:.3} of the ground between"
        );
        assert!(
            land <= noon * 0.9,
            "{hour}: the land {land:.0} against noon's {noon:.0}"
        );
    }
}

#[test]
fn the_diorama_at_dusk_matches_its_golden_picture() {
    let frame = diorama_frame(&town(), 480.0, 300.0, Daylight::Dusk, 19.5);
    let image = draw(480.0, 300.0, move || painted(frame.clone()));
    matches_golden("diorama-dusk", &image);
}

/// The harbour at night: windows lit with their glow, someone at home
/// seen in one, and nobody else about but the night owls.
#[test]
fn the_diorama_at_night_matches_its_golden_picture() {
    let frame = diorama_frame(&harbour(), 480.0, 300.0, Daylight::Night, 23.0);
    let image = draw(480.0, 300.0, move || painted(frame.clone()));
    matches_golden("diorama-night", &image);
}

/// Each season on the harbour: blossom in spring, full summer, leaves in
/// autumn, and in winter snow on the roofs and the ground and ice at the
/// water's edge.
#[test]
fn each_season_matches_its_golden_picture() {
    use world_projection::{GroundCover, Season};
    for (name, season, cover, ice) in [
        (
            "season-spring",
            Season::Spring,
            Some(GroundCover::Blossom),
            false,
        ),
        ("season-summer", Season::Summer, None, false),
        (
            "season-autumn",
            Season::Autumn,
            Some(GroundCover::Leaves),
            false,
        ),
        (
            "season-winter",
            Season::Winter,
            Some(GroundCover::Snow),
            true,
        ),
    ] {
        let mut snapshot = harbour();
        snapshot.canvas.season = Some(season);
        snapshot.canvas.ground = cover;
        snapshot.canvas.ice = ice;
        let frame = diorama_frame(&snapshot, 480.0, 300.0, Daylight::Day, 11.0);
        let image = draw(480.0, 300.0, move || painted(frame.clone()));
        matches_golden(name, &image);
    }
}

/// A place three windows wide, panned to its far end: the camera follows
/// `px`, and the far hills move less than the ground.
#[test]
fn a_panorama_panned_along_matches_its_golden_picture() {
    let mut snapshot = harbour();
    snapshot.canvas.width = Some(3.0);
    let places = snapshot
        .canvas
        .items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.kind != CanvasItemKind::Actor)
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    for (n, index) in places.iter().enumerate() {
        snapshot.canvas.items[*index].px = Some(0.35 + n as f32 * 0.62);
    }
    let (width, height) = (480.0, 300.0);
    let stage = diorama::stage_at(&snapshot, width, height, diorama::Clock::at(13));
    assert_eq!(stage.width, width * 3.0);
    let living = diorama::living(
        &stage,
        &snapshot,
        0.0,
        Daylight::Day,
        &Default::default(),
        None,
    );
    let camera = Camera::around(&stage, 1.0, stage.width, height / 2.0);
    assert!((camera.x - (stage.width - width / 2.0)).abs() < 0.01);
    let frame = diorama::frame(
        &snapshot,
        &stage,
        &living,
        camera,
        0.0,
        Daylight::Day,
        &Glows::new(),
        1.0,
    )
    .at_hour(15.0);
    let image = draw(width, height, move || painted(frame.clone()));
    matches_golden("panorama-east", &image);
}

#[test]
fn the_strip_matches_its_golden_picture() {
    use crate::strip;
    let snapshot = town();
    let (width, height) = (720.0, strip::HEIGHT);
    let stage = strip::stage(&snapshot, width, height);
    let outings = strip::Outings::new(&stage, &snapshot);
    let frame = strip::frame(&snapshot, &stage, &outings, 0.0, Daylight::Day, false).at_hour(13.0);
    let image = draw(width, height, move || {
        div()
            .size_full()
            .relative()
            .child(painted(frame.clone()))
            .child(strip::letter_button(
                "From Mara".into(),
                false,
                width - 56.0,
                80.0,
            ))
            .child(strip::close_button(gpui::black()))
            .into_any_element()
    });
    matches_golden("strip", &image);
}

#[test]
fn the_postcard_matches_its_golden_picture() {
    let snapshot = town();
    let card = crate::postcard::postcard(&snapshot, None);
    let (width, height) = (480.0, 360.0);
    let frame = diorama_frame(&snapshot, width, height, Daylight::Day, 13.0);
    let image = draw(width, height, move || {
        div()
            .size_full()
            .relative()
            .child(painted(frame.clone()))
            .child(crate::window::postcard_paper(&card, width, height))
            .into_any_element()
    });
    matches_golden("postcard", &image);
}

/// A gentle pointer under a handle in the top right, and the zoom control
/// with its own pointer beside it, over the scene: where each sits, its
/// little arrow, and the accent edge that sets it apart from a card.
#[test]
fn the_pointers_and_the_zoom_control_match_their_golden_picture() {
    use crate::carrier::Mark;
    use crate::pointers::Pointer;
    use crate::window::{handle, pointer_hint, Caret};
    let snapshot = town();
    let (width, height) = (720.0, 420.0);
    let frame = diorama_frame(&snapshot, width, height, Daylight::Day, 13.0);
    let image = draw(width, height, move || {
        div()
            .size_full()
            .relative()
            .child(painted(frame.clone()))
            .child(
                div()
                    .absolute()
                    .top(px(56.0))
                    .right(px(16.0))
                    .child(pointer_hint(Pointer::Drawer, Caret::Up, |_, _, _| {})),
            )
            .child(
                div()
                    .absolute()
                    .left(px(16.0))
                    .top(px(160.0))
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .p_1()
                            .rounded_full()
                            .bg(gpui::white())
                            .child(handle("zoom-in", Mark::Closer, None, "Zoom in (+)", false))
                            .child(handle(
                                "zoom-out",
                                Mark::Farther,
                                None,
                                "Zoom out (−)",
                                false,
                            )),
                    )
                    .child(pointer_hint(Pointer::Zoom, Caret::Up, |_, _, _| {})),
            )
            .into_any_element()
    });
    matches_golden("pointers", &image);
}

/// The reference rasteriser itself: a red square half over a blue one,
/// a rounded corner, and a triangle, where they should be.
#[test]
fn the_reference_rasteriser_draws_quads_and_paths_in_order() {
    let image = draw(40.0, 20.0, || {
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .size(px(10.0))
                    .bg(gpui::blue()),
            )
            .child(
                div()
                    .absolute()
                    .left(px(5.0))
                    .top_0()
                    .size(px(10.0))
                    .bg(gpui::red()),
            )
            .child(
                div()
                    .absolute()
                    .left(px(20.0))
                    .top_0()
                    .size(px(20.0))
                    .rounded(px(10.0))
                    .bg(gpui::green()),
            )
            .into_any_element()
    });
    // The test platform draws at twice the size.
    assert_eq!(image.dimensions(), (80, 40));
    let at = |x, y| image.get_pixel(x, y).0;
    assert_eq!(at(4, 4), [0, 0, 255, 255], "blue where only blue is");
    assert_eq!(at(14, 4), [255, 0, 0, 255], "red laid over blue");
    assert_eq!(at(60, 20)[3], 255, "the circle's middle is filled");
    assert_eq!(at(41, 1)[3], 0, "its corner is round, and empty");
}

/// A look at someone's age.
fn aged(age: world_projection::AgeStage) -> world_projection::Look {
    world_projection::Look {
        age: Some(age),
        grey: age == world_projection::AgeStage::Elder,
        stoop: age == world_projection::AgeStage::Elder,
        ..Default::default()
    }
}

/// The harbour with people of every age: an elder with a cane, a child
/// and a teenager, a baby carried by their mother, and a baby asleep in a
/// pram by the lighthouse with nobody of theirs near.
fn generations() -> ProjectionSnapshot {
    use world_projection::AgeStage;
    let mut snapshot = harbour();
    let home = id(101);
    for (n, age) in [
        (1, AgeStage::Adult),
        (2, AgeStage::Elder),
        (3, AgeStage::Child),
        (4, AgeStage::Teen),
    ] {
        if let Some(person) = snapshot
            .canvas
            .items
            .iter_mut()
            .find(|item| item.id == id(n))
        {
            person.look = Some(aged(age));
            person.home = Some(home);
            person.day.clear();
        }
    }
    // Two of them in drawings of their own, as a Pack draws its people.
    let base = world_projection::person_base("golden-folk");
    for (n, variant) in [(1_u64, 7_u32), (4, 30)] {
        let name = format!("golden-folk-{n}");
        snapshot
            .drawings
            .push(world_projection::person(name.clone(), variant, &base));
        if let Some(person) = snapshot
            .canvas
            .items
            .iter_mut()
            .find(|item| item.id == id(n))
        {
            person.drawing = Some(name);
        }
    }
    let mut baby = item(5, CanvasItemKind::Actor, "Pip Quinn", 0.0, Some(100));
    baby.look = Some(aged(AgeStage::Baby));
    baby.home = Some(home);
    snapshot.canvas.items.push(baby);
    let mut sleeping = item(6, CanvasItemKind::Actor, "Wren Moss", 0.9, Some(103));
    sleeping.look = Some(aged(AgeStage::Baby));
    sleeping.home = Some(id(102));
    snapshot.canvas.items.push(sleeping);
    snapshot
}

#[test]
fn people_of_every_age_match_their_golden_picture() {
    let snapshot = generations();
    let frame = diorama_frame(&snapshot, 640.0, 360.0, Daylight::Day, 13.0);
    // The baby at the harbour is in their mother's arms, not on the ground;
    // the one by the lighthouse sleeps in a pram.
    let carried = frame
        .people
        .iter()
        .filter(|person| person.carrying.is_some())
        .count();
    assert_eq!(carried, 1);
    let babies_standing = frame
        .people
        .iter()
        .filter(|person| person.figure.age == crate::age::Age::Baby)
        .count();
    assert_eq!(babies_standing, 1, "one baby in a pram");
    let child = frame
        .people
        .iter()
        .find(|person| person.figure.age == crate::age::Age::Child)
        .unwrap();
    let grown = frame
        .people
        .iter()
        .find(|person| person.figure.age == crate::age::Age::Adult)
        .unwrap();
    assert!(child.height < grown.height * 0.7);
    let image = draw(640.0, 360.0, move || painted(frame.clone()));
    matches_golden("ages", &image);
}

/// A moment of `kind` in the town: its three panels at the bakery.
fn moment_of(
    kind: world_projection::MomentKind,
    title: &str,
    cast: [&[u64]; 3],
) -> world_projection::Moment {
    use world_projection::{Panel, PanelBeat};
    let panel = |beat: PanelBeat, cast: &[u64], caption: &str| Panel {
        caption: caption.into(),
        cast: cast.iter().map(|n| id(*n)).collect(),
        place: Some(id(101)),
        mood: None,
        beat,
        props: Vec::new(),
    };
    world_projection::Moment {
        id: format!("{kind:?}-12"),
        day: 12,
        kind,
        title: title.into(),
        panels: [
            panel(PanelBeat::Before, cast[0], "Before"),
            panel(PanelBeat::Moment, cast[1], "The moment"),
            panel(PanelBeat::After, cast[2], "After"),
        ],
        event: None,
    }
}

/// A wedding, a birth and a farewell, each as three panels in the town's
/// own look: the bakery behind, the people posed for each beat.
#[test]
fn a_wedding_a_birth_and_a_farewell_match_their_golden_pictures() {
    use world_projection::MomentKind;
    let snapshot = generations();
    for (name, moment) in [
        (
            "moment-wedding",
            moment_of(
                MomentKind::Wedding,
                "Mara and Leo marry",
                [&[1, 3], &[1, 3], &[1, 3, 4]],
            ),
        ),
        (
            "moment-birth",
            moment_of(
                MomentKind::Birth,
                "Pip is born",
                [&[1, 3], &[1, 5, 3], &[1, 5, 3]],
            ),
        ),
        (
            "moment-farewell",
            moment_of(
                MomentKind::Farewell,
                "Leo says goodbye",
                [&[2, 1], &[2, 1, 4], &[1, 4]],
            ),
        ),
    ] {
        let (width, height) = (900.0, 480.0);
        let layout = crate::window::strip_layout(width, height);
        let strip_snapshot = snapshot.clone();
        let image = draw(width, height, move || {
            div()
                .size_full()
                .bg(gpui::rgb(0x6f7a70))
                .relative()
                .child(div().absolute().left(px(layout.x)).top(px(layout.y)).child(
                    crate::window::moment_strip(&strip_snapshot, &moment, layout),
                ))
                .into_any_element()
        });
        matches_golden(name, &image);
    }
}

/// A moment at a place that wears the player's design is drawn with it:
/// the bakery's painted sign hangs from its bracket in every panel, as it
/// does on the scene.
#[test]
fn a_moment_at_a_designed_place_shows_the_design() {
    use world_projection::MomentKind;
    let mut snapshot = generations();
    let sign = designed()
        .canvas
        .items
        .iter()
        .find(|item| item.label == "Bakery")
        .and_then(|item| item.pattern.clone())
        .expect("the bakery's sign");
    let bakery = snapshot
        .canvas
        .items
        .iter_mut()
        .find(|item| item.id == id(101))
        .expect("the bakery");
    bakery.shape = Some(MarkShape::Shop);
    bakery.pattern = Some(sign);
    let moment = moment_of(
        MomentKind::Wedding,
        "Mara and Leo marry",
        [&[1, 3], &[1, 3], &[1, 3, 4]],
    );
    let scenes = crate::window::panel_scenes(&snapshot, &moment);
    assert!(
        scenes.iter().all(|scene| scene
            .place
            .as_ref()
            .is_some_and(|place| place.wears.is_some())),
        "every panel's place wears the design"
    );
    let (width, height) = (900.0, 480.0);
    let layout = crate::window::strip_layout(width, height);
    let image = draw(width, height, move || {
        div()
            .size_full()
            .bg(gpui::rgb(0x6f7a70))
            .relative()
            .child(
                div()
                    .absolute()
                    .left(px(layout.x))
                    .top(px(layout.y))
                    .child(crate::window::moment_strip(&snapshot, &moment, layout)),
            )
            .into_any_element()
    });
    matches_golden("moment-design", &image);
}

/// A design drawn from a rule over its squares, in palette places.
fn motif_of(colours: &[u8], rule: impl Fn(usize, usize) -> usize) -> world_projection::Pattern {
    let cells = (0..crate::mark::CELLS)
        .map(|at| {
            let index = rule(at % crate::mark::SIDE, at / crate::mark::SIDE);
            char::from_digit(index as u32, 16).unwrap()
        })
        .collect::<String>();
    world_projection::Design::new(&cells, colours)
        .expect("a design")
        .pattern()
}

/// The harbour with the player's designs: stripes and a sun on the
/// square's flag, chevrons on the boat's sail, a fish on the bakery's
/// sign, and a patchwork quilt at the lighthouse keeper's.
pub(crate) fn designed() -> ProjectionSnapshot {
    let mut snapshot = harbour();
    let flag = motif_of(&[8, 0, 2], |x, y| {
        let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
        if dx * dx + dy * dy < 12.0 {
            2
        } else {
            (y / 3) % 2
        }
    });
    let sail = motif_of(&[0, 3, 9], |x, y| {
        if y >= 13 {
            2
        } else if (x + y) % 8 < 3 {
            1
        } else {
            0
        }
    });
    let sign = motif_of(&[13, 9, 2, 0], |x, y| {
        let (dx, dy) = (x as f32 - 6.5, y as f32 - 7.5);
        if x == 0 || y == 0 || x == 15 || y == 15 {
            1
        } else if (dx / 4.2).powi(2) + (dy / 2.6).powi(2) < 1.0 {
            if x == 4 && y == 6 {
                3
            } else {
                1
            }
        } else if (10..=13).contains(&x) && (y as i32 - 7).unsigned_abs() as usize <= x - 10 {
            1
        } else if x == 14 || y == 14 || x == 1 || y == 1 {
            2
        } else {
            0
        }
    });
    let quilt = motif_of(&[11, 0, 5, 12, 7], |x, y| {
        let block = (x / 4 + y / 4 * 4) % 4;
        if (x % 4 == 1 || x % 4 == 2) && (y % 4 == 1 || y % 4 == 2) {
            1
        } else {
            [0, 2, 3, 4][block]
        }
    });
    let mut flagpole = item(
        201,
        CanvasItemKind::Object,
        "The square's flag",
        0.0,
        Some(102),
    );
    flagpole.shape = Some(MarkShape::Flag);
    flagpole.pattern = Some(flag);
    snapshot.canvas.items.push(flagpole);
    for item in &mut snapshot.canvas.items {
        match item.label.as_str() {
            "Boat" => item.pattern = Some(sail.clone()),
            "Bakery" => {
                item.shape = Some(MarkShape::Shop);
                item.pattern = Some(sign.clone());
            }
            "Lighthouse" => item.pattern = Some(quilt.clone()),
            _ => {}
        }
    }
    // Keep the lighthouse a home, where a quilt is aired.
    snapshot
}

/// The diorama of `snapshot` at `hour`, close on the item called `label`.
fn close_on(snapshot: &ProjectionSnapshot, label: &str, hour: f32) -> diorama::Frame {
    let (width, height) = (480.0, 300.0);
    let daylight = crate::scene::daylight_at(hour as u32);
    let stage = diorama::stage_at(snapshot, width, height, diorama::Clock::at(hour as u8));
    let index = snapshot
        .canvas
        .items
        .iter()
        .position(|item| item.label == label)
        .expect("the item");
    let living = diorama::living(&stage, snapshot, 0.0, daylight, &Default::default(), None);
    let mut camera = Camera::on(&stage, stage.frame_of(index).expect("on stage"));
    camera.zoom = 1.8;
    diorama::frame(
        snapshot,
        &stage,
        &living,
        Camera::around(&stage, camera.zoom, camera.x, camera.y),
        0.0,
        daylight,
        &Glows::new(),
        1.0,
    )
    .at_hour(hour)
}

#[test]
fn designs_on_a_flag_a_sail_a_sign_and_a_quilt_match_their_golden_pictures() {
    let snapshot = designed();
    for (name, label, hour) in [
        ("design-flag", "The square's flag", 13.0),
        ("design-sail", "Boat", 13.0),
        ("design-sign", "Bakery", 13.0),
        ("design-quilt", "Lighthouse", 13.0),
        ("design-quilt-night", "Lighthouse", 22.0),
    ] {
        let frame = close_on(&snapshot, label, hour);
        let worn = frame.worn().len();
        assert_eq!(worn, 4, "{name}: every design is worn");
        let image = draw(480.0, 300.0, move || painted(frame.clone()));
        matches_golden(name, &image);
    }
}

// Composition (v0.24, owner A).

/// The day-1,082 harbour at `hour`, `width` by `height`, with the camera
/// `zoom` times closer (0 for as far out as it goes) at `pan` of the way
/// along it.
pub(crate) fn harbour_1082_frame(
    (width, height): (f32, f32),
    daylight: Daylight,
    hour: f32,
    zoom: f32,
    pan: f32,
) -> diorama::Frame {
    snapshot_frame(
        &crate::diorama::tests::harbour_1082(),
        (width, height),
        daylight,
        hour,
        zoom,
        pan,
    )
}

/// A snapshot's frame, as [`harbour_1082_frame`].
fn snapshot_frame(
    snapshot: &ProjectionSnapshot,
    (width, height): (f32, f32),
    daylight: Daylight,
    hour: f32,
    zoom: f32,
    pan: f32,
) -> diorama::Frame {
    let snapshot = snapshot.clone();
    let stage = diorama::stage_at(&snapshot, width, height, diorama::Clock::at(hour as u8));
    let living = diorama::living(&stage, &snapshot, 0.0, daylight, &Default::default(), None);
    let camera = Camera::around(&stage, zoom, stage.width * pan, height / 2.0);
    diorama::frame(
        &snapshot,
        &stage,
        &living,
        camera,
        0.0,
        daylight,
        &Glows::new(),
        1.0,
    )
    .at_hour(hour)
}

/// Pictures of the composition to look at rather than check: the harbour
/// on day 1,082 at noon, dusk and night, and folded into its postcard.
/// Written to the folder `WORLD_GPUI_PICTURES` names.
#[test]
#[ignore = "pictures: WORLD_GPUI_PICTURES=dir cargo test -p world-gpui -- --ignored composition_pictures"]
fn composition_pictures() {
    let Some(dir) = std::env::var_os("WORLD_GPUI_PICTURES") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let only = std::env::var("WORLD_GPUI_ONLY").unwrap_or_default();
    // `WORLD_GPUI_SNAPSHOT` names another World's wire JSON to picture.
    let (snapshot, prefix) = match std::env::var_os("WORLD_GPUI_SNAPSHOT") {
        Some(path) => {
            let json = std::fs::read_to_string(path).expect("the snapshot");
            let wire: world_pack_protocol::ProjectionSnapshotWire =
                serde_json::from_str(&json).expect("a wire snapshot");
            (
                ProjectionSnapshot::try_from(wire).expect("a snapshot"),
                "other-",
            )
        }
        None => (crate::diorama::tests::harbour_1082(), ""),
    };
    let (width, height) = (1100.0, 848.0);
    for (name, daylight, hour, zoom, pan) in [
        ("noon", Daylight::Day, 12.0, 1.0, 0.3),
        ("noon-east", Daylight::Day, 12.0, 1.0, 0.75),
        ("dusk", Daylight::Dusk, 19.5, 1.0, 0.3),
        ("night", Daylight::Night, 23.0, 1.0, 0.3),
        ("closer", Daylight::Day, 12.0, 1.8, 0.12),
        ("wide", Daylight::Day, 12.0, 0.7, 0.3),
        ("half-folded", Daylight::Day, 12.0, 0.6, 0.3),
        ("postcard-noon", Daylight::Day, 12.0, 0.0, 0.5),
        ("postcard-dusk", Daylight::Dusk, 19.5, 0.0, 0.5),
        ("postcard-night", Daylight::Night, 23.0, 0.0, 0.5),
    ] {
        if !only.is_empty() && !only.split(',').any(|want| want == name) {
            continue;
        }
        // `WORLD_GPUI_PAN=0.5` looks along the place there instead.
        let pan = std::env::var("WORLD_GPUI_PAN")
            .ok()
            .and_then(|pan| pan.parse().ok())
            .unwrap_or(pan);
        let frame = snapshot_frame(&snapshot, (width, height), daylight, hour, zoom, pan);
        let image = draw(width, height, move || painted(frame.clone()));
        image
            .save(dir.join(format!("{prefix}{name}.png")))
            .expect("a picture");
    }
}

/// Close pictures of residents at what their day has them doing (v0.30
/// S2d), to look at rather than check: sitters on a bench, a ring at a lamp
/// after dusk, a stall's keeper, a carrier and a dancing pair, in the
/// three-year town with a day of its residents rewritten
/// (`doing_tests::staged`), or in the World `WORLD_GPUI_SNAPSHOT` names
/// (whatever its day has). Written to the folder `WORLD_GPUI_CLOSE_UPS`
/// names, cut to the window round each.
#[test]
#[ignore = "pictures: WORLD_GPUI_CLOSE_UPS=dir cargo test -p world-gpui -- --ignored close_ups"]
fn close_ups() {
    use world_projection::Stance;
    let Some(dir) = std::env::var_os("WORLD_GPUI_CLOSE_UPS") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let (snapshot, prefix) = match std::env::var_os("WORLD_GPUI_SNAPSHOT") {
        Some(path) => {
            let json = std::fs::read_to_string(path).expect("the snapshot");
            let wire: world_pack_protocol::ProjectionSnapshotWire =
                serde_json::from_str(&json).expect("a wire snapshot");
            (
                ProjectionSnapshot::try_from(wire).expect("a snapshot"),
                "world-",
            )
        }
        None => (crate::diorama::doing_tests::staged().snapshot, "staged-"),
    };
    let (width, height) = (1100.0, 848.0);
    let zoom = 2.2;
    for (name, hour, wanted) in [
        ("bench", 15.0, Stance::Sitting),
        ("lamp", 21.0, Stance::Talking),
        ("stall", 11.0, Stance::Talking),
        ("carrier", 10.0, Stance::Carrying),
        ("dancers", 15.0, Stance::Dancing),
    ] {
        let daylight = crate::scene::daylight_at(hour as u32);
        let stage = diorama::stage_at(&snapshot, width, height, diorama::Clock::at(hour as u8));
        let lives = diorama::living(&stage, &snapshot, 0.0, daylight, &Default::default(), None);
        let first = diorama::frame(
            &snapshot,
            &stage,
            &lives,
            Camera::whole(&stage),
            0.0,
            daylight,
            &Glows::new(),
            1.0,
        );
        let fixture = |index: usize| {
            stage
                .doing
                .get(&index)
                .and_then(|what| what.fixture)
                .map(|(thing, how)| (snapshot.canvas.items[thing].shape, how))
        };
        let who = first.people.iter().find(|person| {
            person.stance == wanted
                && match name {
                    "bench" => {
                        fixture(person.index).is_some_and(|(_, how)| how == diorama::Use::Seat)
                    }
                    "lamp" => {
                        fixture(person.index).is_some_and(|(_, how)| how == diorama::Use::Ring)
                    }
                    "stall" => {
                        fixture(person.index).is_some_and(|(_, how)| how == diorama::Use::Keep)
                    }
                    _ => true,
                }
        });
        let Some(who) = who else {
            // A lamp whose gatherers form no ring (no open ground near
            // it): the lamp itself, and where they stand instead.
            let lamp = (name == "lamp")
                .then(|| {
                    first.people.iter().find_map(|person| {
                        let stop = world_projection::stop_at(
                            &snapshot.canvas.items[person.index].day,
                            hour as u8,
                        )?;
                        stage.things.iter().find(|thing| {
                            snapshot.canvas.items[thing.index].id == stop.at
                                && matches!(
                                    snapshot.canvas.items[thing.index].shape,
                                    Some(MarkShape::Lamp | MarkShape::Lantern)
                                )
                        })
                    })
                })
                .flatten();
            let Some(lamp) = lamp else {
                eprintln!("{prefix}{name}: nobody at it");
                continue;
            };
            eprintln!("{prefix}{name}: no ring at the lamp at {:.0}", lamp.x);
            let (_, frame) = frame_at_clock(
                &snapshot,
                (width, height),
                diorama::Clock::at(hour as u8),
                0.0,
                zoom,
                (lamp.x, lamp.y),
            );
            let image = draw(width, height, move || painted(frame.clone()));
            image
                .save(dir.join(format!("{prefix}{name}-whole.png")))
                .expect("a picture");
            continue;
        };
        let (x, y) = stage
            .people
            .iter()
            .find(|spot| spot.index == who.index)
            .map(|spot| (spot.x, spot.y))
            .expect("on the stage");
        // A bench whole, its sitters and whoever sits beside it on a stool.
        let x = match (name, fixture(who.index)) {
            ("bench", Some(_)) => stage
                .doing
                .get(&who.index)
                .and_then(|what| what.fixture)
                .and_then(|(thing, _)| stage.things.iter().find(|spot| spot.index == thing))
                .map_or(x, |bench| bench.x),
            _ => x,
        };
        // Centred on them, a little above their feet: room below for the
        // feet and the ground they stand on.
        let (_, frame) = frame_at_clock(
            &snapshot,
            (width, height),
            diorama::Clock::at(hour as u8),
            0.0,
            zoom,
            (x, y - stage.figure_h * 0.3),
        );
        let _ = daylight;
        let at = frame
            .people
            .iter()
            .find(|person| person.index == who.index)
            .map(|person| (person.x, person.y, person.height))
            .expect("in the close frame");
        let image = draw(width, height, move || painted(frame.clone()));
        let k = image.width() as f32 / width;
        let at = (at.0 * k, at.1 * k, at.2 * k);
        let wide = if name == "bench" { 7.5 } else { 5.0 };
        let (cw, ch) = ((at.2 * wide) as u32, (at.2 * 2.6) as u32);
        let left = ((at.0 - cw as f32 / 2.0).max(0.0) as u32).min(image.width().saturating_sub(cw));
        let top = ((at.1 - at.2 * 1.6).max(0.0) as u32).min(image.height().saturating_sub(ch));
        let crop = image::imageops::crop_imm(
            &image,
            left,
            top,
            cw.min(image.width()),
            ch.min(image.height()),
        )
        .to_image();
        crop.save(dir.join(format!("{prefix}{name}.png")))
            .expect("a picture");
        image
            .save(dir.join(format!("{prefix}{name}-whole.png")))
            .expect("a picture");
    }
}

/// A frame of `snapshot` at `clock`, `seconds` in, the camera `zoom` on
/// stage `x`.
fn frame_at_clock(
    snapshot: &ProjectionSnapshot,
    (width, height): (f32, f32),
    clock: diorama::Clock,
    seconds: f32,
    zoom: f32,
    (x, y): (f32, f32),
) -> (diorama::Stage, diorama::Frame) {
    let stage = diorama::stage_at(snapshot, width, height, clock);
    let daylight = crate::scene::daylight_at(u32::from(clock.hour));
    let lives = diorama::living(
        &stage,
        snapshot,
        seconds,
        daylight,
        &Default::default(),
        None,
    );
    let frame = diorama::frame(
        snapshot,
        &stage,
        &lives,
        Camera::around(&stage, zoom, x, y),
        seconds,
        daylight,
        &Glows::new(),
        1.0,
    )
    .at_hour(f32::from(clock.hour) + clock.into_hour / 3600.0);
    (stage, frame)
}

/// Frames side by side, each cut to `(x, y, w, h)` in window points.
fn strip_of(
    frames: Vec<(diorama::Frame, (f32, f32, f32, f32))>,
    size: (f32, f32),
) -> image::RgbaImage {
    let cuts = frames
        .into_iter()
        .map(|(frame, (x, y, w, h))| {
            let image = draw(size.0, size.1, move || painted(frame.clone()));
            let k = image.width() as f32 / size.0;
            let (x, y) = ((x * k).max(0.0) as u32, (y * k).max(0.0) as u32);
            let (w, h) = ((w * k) as u32, (h * k) as u32);
            let (w, h) = (w.min(image.width() - x), h.min(image.height() - y));
            image::imageops::crop_imm(&image, x, y, w, h).to_image()
        })
        .collect::<Vec<_>>();
    let width = cuts.iter().map(|cut| cut.width() + 6).sum::<u32>();
    let height = cuts.iter().map(|cut| cut.height()).max().unwrap_or(1);
    let mut out = image::RgbaImage::from_pixel(width, height, image::Rgba([255, 255, 255, 255]));
    let mut left = 0;
    for cut in cuts {
        image::imageops::overlay(&mut out, &cut, i64::from(left), 0);
        left += cut.width() + 6;
    }
    out
}

/// Short strips at the window's own zoom, to judge motion by: a dance over
/// six moments, and an errand out and back over six. Written with
/// [`close_ups`] to `WORLD_GPUI_CLOSE_UPS`.
#[test]
#[ignore = "pictures: WORLD_GPUI_CLOSE_UPS=dir cargo test -p world-gpui -- --ignored motion_strips"]
fn motion_strips() {
    use world_projection::Stance;
    let Some(dir) = std::env::var_os("WORLD_GPUI_CLOSE_UPS") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let size = (1100.0, 848.0);
    let snapshot = crate::diorama::doing_tests::staged().snapshot;
    // The dance, a fifth of a second apart.
    let clock = diorama::Clock::at(15);
    let (stage, first) = frame_at_clock(
        &snapshot,
        size,
        clock,
        0.0,
        1.0,
        (size.0 / 2.0, size.1 / 2.0),
    );
    let dancer = first
        .people
        .iter()
        .find(|person| person.stance == Stance::Dancing)
        .map(|person| person.index)
        .expect("someone dancing");
    let x = stage
        .people
        .iter()
        .find(|spot| spot.index == dancer)
        .map(|spot| spot.x)
        .expect("on the stage");
    let frames = (0..6)
        .map(|step| {
            let (_, frame) = frame_at_clock(
                &snapshot,
                size,
                clock,
                step as f32 * 0.21,
                1.0,
                (x, size.1 / 2.0),
            );
            let person = frame
                .people
                .iter()
                .find(|person| person.index == dancer)
                .expect("drawn")
                .clone();
            let h = person.height;
            (
                frame,
                (person.x - h * 1.6, person.y - h * 1.5, h * 3.2, h * 1.75),
            )
        })
        .collect::<Vec<_>>();
    strip_of(frames, size)
        .save(dir.join("dance-strip.png"))
        .expect("a picture");
    // An errand: whoever first sets off on one to something to use.
    let at = |into_hour: f32| diorama::Clock {
        hour: 10,
        into_hour,
    };
    let mut found = None;
    let mut was_still = std::collections::HashMap::new();
    let mut door = None;
    'search: for second in (0..3400).step_by(2) {
        let stage = diorama::stage_at(&snapshot, size.0, size.1, at(second as f32));
        let lives = diorama::living(
            &stage,
            &snapshot,
            0.0,
            crate::scene::Daylight::Day,
            &Default::default(),
            None,
        );
        for (spot, life) in stage.people.iter().zip(&lives) {
            // An errand to something to use, not a call at a door.
            let to_a_thing = stage
                .doing
                .get(&spot.index)
                .and_then(|what| what.errand)
                .is_some_and(|errand| stage.things.iter().any(|thing| thing.x == errand.at));
            // Setting off: still at home a moment before.
            let walking = life.pose.stride.is_some();
            let set_off = walking && was_still.get(&spot.index) == Some(&true);
            was_still.insert(spot.index, !walking && (life.x - spot.x).abs() < 4.0);
            let grown = snapshot.canvas.items[spot.index]
                .look
                .is_some_and(|look| crate::age::Age::of(&look) != crate::age::Age::Baby);
            if life.pose.stride.is_some()
                && !stage.routes.contains_key(&spot.index)
                && set_off
                && grown
            {
                if to_a_thing {
                    found = Some((spot.index, second as f32, spot.x));
                    break 'search;
                }
                // A call at a door, if nobody goes to anything.
                door = door.or(Some((spot.index, second as f32, spot.x)));
            }
        }
    }
    let (who, start, home) = found.or(door).expect("an errand within the hour");
    // How long it is out: until they are home again.
    let mut away = (home, home);
    let mut end = start;
    for second in (start as u32..3600).step_by(2) {
        let stage = diorama::stage_at(&snapshot, size.0, size.1, at(second as f32));
        let lives = diorama::living(
            &stage,
            &snapshot,
            0.0,
            crate::scene::Daylight::Day,
            &Default::default(),
            None,
        );
        let Some(life) = stage
            .people
            .iter()
            .zip(&lives)
            .find(|(spot, _)| spot.index == who)
            .map(|(_, life)| *life)
        else {
            break;
        };
        away = (away.0.min(life.x), away.1.max(life.x));
        end = second as f32;
        if second as f32 > start + 10.0 && (life.x - home).abs() < 2.0 && life.pose.stride.is_none()
        {
            break;
        }
    }
    // The thing it goes to, whole, in the picture.
    let stage = diorama::stage_at(&snapshot, size.0, size.1, at(start));
    if let Some((x, w)) = stage
        .doing
        .get(&who)
        .and_then(|what| what.errand)
        .and_then(|errand| stage.things.iter().find(|thing| thing.x == errand.at))
        .map(|thing| (thing.x, thing.w))
    {
        away = (away.0.min(x - w), away.1.max(x + w));
    }
    let middle = (away.0 + away.1) / 2.0;
    eprintln!(
        "errand: {} ({}) from {home:.0}, {start:.0} s to {end:.0} s, over {away:?}, to {:?}",
        who,
        snapshot.canvas.items[who].label,
        stage
            .doing
            .get(&who)
            .and_then(|what| what.errand)
            .map(|errand| (
                errand.at,
                errand.stance,
                stage
                    .things
                    .iter()
                    .find(|thing| thing.x == errand.at)
                    .map(|thing| snapshot.canvas.items[thing.index].art.clone())
            ))
    );
    let frames = (0..6)
        .map(|step| {
            // At home, on the way, there (twice), on the way back, home.
            let leg = ((end - start - diorama::ERRAND_STAY - 1.5) / 2.0).max(1.0);
            let second = start
                + [
                    -2.0,
                    leg * 0.5,
                    leg + 6.0,
                    leg + diorama::ERRAND_STAY - 6.0,
                    leg * 1.5 + diorama::ERRAND_STAY,
                    end - start,
                ][step];
            let (_, frame) = frame_at_clock(
                &snapshot,
                size,
                at(second),
                0.0,
                1.0,
                (middle, size.1 / 2.0),
            );
            let person = frame
                .people
                .iter()
                .find(|person| person.index == who)
                .expect("drawn")
                .clone();
            let h = person.height;
            let (left, _) = frame_point(&frame, away.0);
            let (right, _) = frame_point(&frame, away.1);
            (
                frame,
                (
                    left - h,
                    person.y - h * 2.4,
                    right - left + h * 2.0,
                    h * 2.7,
                ),
            )
        })
        .collect::<Vec<_>>();
    strip_of(frames, size)
        .save(dir.join("errand-strip.png"))
        .expect("a picture");
}

/// Where stage `x`, where people stand, is in the frame's window.
fn frame_point(frame: &diorama::Frame, x: f32) -> (f32, f32) {
    frame.screen_of(x)
}

/// The v0.24 bar for the whole-town view: zoomed right out, the day-1,082
/// harbour is a postcard that fills the window, by day and at night. The
/// town stands from under a third of the way down to the water at the
/// foot; above it is the sky (blue by day, dark at night, never bare
/// paper), and no row of the window is left unpainted.
#[test]
fn the_whole_town_is_a_postcard_that_fills_the_window() {
    let (width, height) = (550.0, 424.0);
    for (daylight, hour) in [(Daylight::Night, 23.0), (Daylight::Day, 12.0)] {
        let frame = harbour_1082_frame((width, height), daylight, hour, 0.0, 0.5);
        let snapshot = lived_town();
        let stage = diorama::stage_at(&snapshot, width, height, diorama::Clock::at(hour as u8));
        let camera = Camera::around(&stage, 0.0, stage.width / 2.0, height / 2.0);
        assert!((camera.fold - 1.0).abs() < 1e-4, "folded right up");
        // The back row's roofs, in the last row of the postcard.
        let roofs = stage.base - stage.building_h * 0.7;
        let top = camera.at(&stage, stage.width - 1.0, roofs).1;
        let town = (height - top) / height;
        assert!(
            town >= 0.7,
            "the town fills {:.0}% of the window",
            town * 100.0
        );
        let image = draw(width, height, move || painted(frame.clone()));
        let bare = image.pixels().filter(|pixel| pixel.0[3] < 255).count();
        assert_eq!(bare, 0, "{bare} pixels nobody painted");
        let band = image.height() * 15 / 100;
        let sky = image
            .enumerate_pixels()
            .filter(|(_, y, _)| *y < band)
            .map(|(_, _, pixel)| pixel.0)
            .fold([0u64; 3], |sum, p| {
                [
                    sum[0] + p[0] as u64,
                    sum[1] + p[1] as u64,
                    sum[2] + p[2] as u64,
                ]
            });
        let n = u64::from(image.width()) * u64::from(band);
        let (r, g, b) = (sky[0] / n, sky[1] / n, sky[2] / n);
        if daylight == Daylight::Night {
            assert!(r + g + b < 3 * 110 && b > r, "a night sky: {r} {g} {b}");
        } else {
            assert!(b > r && b > 150, "a day sky: {r} {g} {b}");
        }
    }
}

/// A lived place of Pocket Universe, as its Pack sent it over the wire.
fn place(name: &str) -> ProjectionSnapshot {
    let json = match name {
        "ares" => include_str!("../tests/fixtures/place-ares.json"),
        "maple" => include_str!("../tests/fixtures/place-maple.json"),
        _ => include_str!("../tests/fixtures/place-icebridge.json"),
    };
    let wire: world_pack_protocol::ProjectionSnapshotWire =
        serde_json::from_str(json).expect("a place's snapshot");
    ProjectionSnapshot::try_from(wire).expect("a snapshot")
}

/// The three places of the second Pack, as their fixtures are named.
const PLACES: [&str; 3] = ["ares", "maple", "icebridge"];

/// The same places as they start, as a player first sees them, by the
/// ground each is painted as (in the order of [`PLACES`]).
fn place_start(ground: &str) -> ProjectionSnapshot {
    let json = match ground {
        "dust" => include_str!("../tests/fixtures/start-dust.json"),
        "street" => include_str!("../tests/fixtures/start-street.json"),
        _ => include_str!("../tests/fixtures/start-ice.json"),
    };
    let wire: world_pack_protocol::ProjectionSnapshotWire =
        serde_json::from_str(json).expect("a place's snapshot");
    ProjectionSnapshot::try_from(wire).expect("a snapshot")
}

/// The grounds of [`PLACES`], in order.
const STARTS: [&str; 3] = ["dust", "street", "ice"];

/// Each place of Pocket Universe in its own clothes, at noon: Ares's domes
/// and hab modules on regolith under a butterscotch sky, Maple Street's
/// storefronts, cars and wires, Icebridge's snow nests, ice shelf and sea
/// ice. With `WORLD_GPUI_PLACE_SHOTS=<dir>` each is also drawn large there,
/// for looking at.
#[test]
fn each_pocket_universe_place_matches_its_golden_picture() {
    let shots = std::env::var("WORLD_GPUI_PLACE_SHOTS").ok();
    for name in PLACES {
        let snapshot = place(name);
        assert!(snapshot.canvas.setting.is_some(), "{name} says what it is");
        let frame = diorama_frame(&snapshot, 480.0, 300.0, Daylight::Day, 12.5);
        let image = draw(480.0, 300.0, move || painted(frame.clone()));
        matches_golden(&format!("place-{name}"), &image);
        if let Some(dir) = &shots {
            let ground = STARTS[PLACES.iter().position(|place| *place == name).unwrap_or(0)];
            let start = place_start(ground);
            // On whoever is out, as the window opens on them.
            let keeper = |stage: &diorama::Stage| {
                let x = stage
                    .people
                    .first()
                    .map_or(stage.width / 2.0, |spot| spot.x);
                Camera::around(stage, 1.0, x, stage.height / 2.0)
            };
            for (label, hour) in [
                ("start-noon", 12.5),
                ("start-dusk", 19.5),
                ("start-night", 23.0),
            ] {
                let frame = frame_at(&start, (1100.0, 848.0), hour, Some(&keeper));
                let image = draw(1100.0, 848.0, move || painted(frame.clone()));
                image.save(format!("{dir}/{name}-{label}.png")).unwrap();
            }
            for (label, daylight, hour) in [
                ("noon", Daylight::Day, 12.5),
                ("dusk", Daylight::Dusk, 19.5),
                ("night", Daylight::Night, 23.0),
            ] {
                let snapshot = snapshot.clone();
                let stage =
                    diorama::stage_at(&snapshot, 1100.0, 700.0, diorama::Clock::at(hour as u8));
                let living =
                    diorama::living(&stage, &snapshot, 0.0, daylight, &Default::default(), None);
                let camera = Camera::around(&stage, 1.3, stage.width * 0.3, 700.0 * 0.55);
                let frame = diorama::frame(
                    &snapshot,
                    &stage,
                    &living,
                    camera,
                    0.0,
                    daylight,
                    &Glows::new(),
                    1.0,
                )
                .at_hour(hour);
                let image = draw(1100.0, 700.0, move || painted(frame.clone()));
                image.save(format!("{dir}/{name}-{label}.png")).unwrap();
            }
        }
    }
}

/// A World that stays as it is, whatever is asked of it.
struct Fixed(ProjectionSnapshot);

impl crate::ProjectionController for Fixed {
    fn snapshot(&self) -> ProjectionSnapshot {
        self.0.clone()
    }

    fn handle(
        &mut self,
        _: world_projection::ProjectionIntent,
    ) -> Result<ProjectionSnapshot, String> {
        Ok(self.0.clone())
    }
}

/// The whole World window over `snapshot`, `width` by `height`, drawn
/// through GPUI and the reference rasteriser, with its controls or, as a
/// photo is taken, without.
fn world_window(
    snapshot: &ProjectionSnapshot,
    (width, height): (f32, f32),
    controls: bool,
) -> RgbaImage {
    let mut cx =
        HeadlessAppContext::with_platform(Arc::new(NoopTextSystem::new()), Arc::new(()), || {
            Some(Box::new(Raster(Arc::default())) as Box<dyn PlatformHeadlessRenderer>)
        });
    let snapshot = snapshot.clone();
    let window = cx
        .open_window(size(px(width), px(height)), move |_, cx: &mut App| {
            cx.new(|_| {
                let mut view = crate::window::ProjectionView::controlled(Fixed(snapshot.clone()))
                    .with_strip(|_, _| {});
                view.looking.opening = None;
                view.looking.photographing = !controls;
                // With its controls, the drawer is open: what is read.
                view.looking.drawer = controls;
                view
            })
        })
        .expect("a window");
    cx.run_until_parked();
    cx.capture_screenshot(window.into()).expect("a picture")
}

/// The first Pack's town after three years of play.
pub(crate) fn lived_town() -> ProjectionSnapshot {
    crate::diorama::tests::harbour_1082()
}

/// Holds the lived-in town at `hour` as the World window shows it, on the living
/// stage with its looks baked as sharp as a window has them, to its golden
/// picture: what a player sees, where the pictures above are of the tile
/// painter the covers and the strip use.
fn living_stage_matches(name: &str, hour: u32) {
    let snapshot = lived_town();
    diorama::stage_view::set_sharp_in_place(true);
    crate::scene::pin_hour(Some(hour));
    let image = world_window(&snapshot, (1100.0, 760.0), false);
    crate::scene::pin_hour(None);
    world_theme::set_dark(false);
    diorama::stage_view::set_sharp_in_place(false);
    // Kept at half its pixels: enough to show any change to the art, and
    // a third of the file.
    let half = image::imageops::resize(
        &image,
        image.width() / 2,
        image.height() / 2,
        image::imageops::FilterType::Triangle,
    );
    matches_golden(name, &half);
}

/// The World window as a player sees it at rest, at each hour of
/// `WORLD_GPUI_ONLY` (all the day's by default), whole, into the folder
/// `WORLD_GPUI_PICTURES` names (or a temporary one, as in the nightly,
/// which sees that each hour paints): for looking at, not checking. With
/// `WORLD_GPUI_EXTENDED` set, with every house and shop built on to.
#[test]
#[ignore = "paints pictures to look at"]
fn window_pictures() {
    let folder = std::env::var("WORLD_GPUI_PICTURES").unwrap_or_else(|_| {
        let folder = std::env::temp_dir().join("world-gpui-window-pictures");
        std::fs::create_dir_all(&folder).expect("a folder");
        folder.display().to_string()
    });
    let only = std::env::var("WORLD_GPUI_ONLY").unwrap_or_default();
    diorama::stage_view::set_sharp_in_place(true);
    let mut snapshot = lived_town();
    if std::env::var_os("WORLD_GPUI_EXTENDED").is_some() {
        for item in &mut snapshot.canvas.items {
            if matches!(
                item.shape,
                Some(world_projection::MarkShape::House | world_projection::MarkShape::Shop)
            ) {
                item.altered = Some(world_projection::Altered {
                    extended: true,
                    ..Default::default()
                });
            }
        }
    }
    for (name, hour) in [("dawn", 6), ("noon", 13), ("dusk", 19), ("night", 23)] {
        if !only.is_empty() && !only.split(',').any(|wanted| wanted == name) {
            continue;
        }
        crate::scene::pin_hour(Some(hour));
        world_window(&snapshot, (1280.0, 800.0), false)
            .save(format!("{folder}/window-{name}.png"))
            .expect("saved");
    }
    crate::scene::pin_hour(None);
    world_theme::set_dark(false);
    diorama::stage_view::set_sharp_in_place(false);
}

#[test]
fn the_living_stage_by_day_matches_its_golden_picture() {
    living_stage_matches("living-stage-day", 13);
}

#[test]
fn the_living_stage_at_dusk_matches_its_golden_picture() {
    living_stage_matches("living-stage-dusk", 19);
}

#[test]
fn the_living_stage_at_night_matches_its_golden_picture() {
    living_stage_matches("living-stage-night", 23);
}

/// How bright a pixel is, as the eye has it (0 to 255).
fn luma(pixel: &image::Rgba<u8>) -> f32 {
    let [r, g, b, _] = pixel.0;
    0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32
}

/// The v0.25 bar for the night, as v0.26 keeps it: after dark nothing the
/// World window lays over its scene (the gauges and handles, the zoom
/// control, the pills) is brighter than the scene's own sky. What the
/// player reads (the drawer here; the cards and pages too) keeps the
/// window's own light instead: paper under a lamp, warm and dimmer than by
/// day, its words as dark as ever. The window is drawn with its controls
/// and without (as a photo is taken), and with its reading surfaces lit and
/// dark as the night; whatever differs between the first two is the
/// interface, and whatever differs between the last two is what is read.
/// The words are not drawn here: they are dark on the lamp-lit paper and
/// light on the night's pills.
#[test]
fn at_night_nothing_over_the_scene_is_brighter_than_its_sky() {
    crate::scene::pin_hour(Some(23));
    let snapshot = lived_town();
    let (width, height) = (1100.0, 760.0);
    let with = world_window(&snapshot, (width, height), true);
    world_theme::set_reading_light(false);
    let all_dark = world_window(&snapshot, (width, height), true);
    world_theme::set_reading_light(true);
    let without = world_window(&snapshot, (width, height), false);
    crate::scene::pin_hour(None);
    world_theme::set_dark(false);
    // The sky: the top of the scene, under the handles' row and over the
    // hills. Its brightest, but for the few brightest points in it.
    let mut sky = without
        .enumerate_pixels()
        .filter(|(_, y, _)| (80..(height as u32) * 30 / 100).contains(y))
        .map(|(_, _, pixel)| luma(pixel))
        .collect::<Vec<_>>();
    sky.sort_by(f32::total_cmp);
    let brightest = sky[sky.len() * 995 / 1000];
    let differs = |a: &image::Rgba<u8>, b: &image::Rgba<u8>| {
        a.0.iter().zip(b.0).any(|(x, y)| x.abs_diff(y) > 8)
    };
    let (mut interface, mut read) = (Vec::new(), Vec::new());
    for ((pixel, dark), bare) in with.pixels().zip(all_dark.pixels()).zip(without.pixels()) {
        if differs(pixel, dark) {
            read.push(*pixel);
        } else if differs(pixel, bare) {
            interface.push(luma(pixel));
        }
    }
    assert!(
        interface.len() > 5_000,
        "the interface is drawn: {} pixels",
        interface.len()
    );
    let glaring = interface
        .iter()
        .filter(|luma| **luma > brightest + 2.0)
        .count();
    if glaring * 100 > interface.len() {
        let _ = with.save(std::env::temp_dir().join("world-gpui-night-interface.png"));
        let _ = without.save(std::env::temp_dir().join("world-gpui-night-scene.png"));
    }
    assert!(
        glaring * 100 <= interface.len(),
        "{glaring} of {} interface pixels are brighter than the sky's brightest ({brightest:.0})",
        interface.len()
    );
    // The drawer is read on lamp-lit paper: warm, and dimmer than the
    // day's white.
    // `WORLD_GPUI_NIGHT_SHOT=<file>` keeps the window with its drawer, for
    // looking at.
    if let Ok(path) = std::env::var("WORLD_GPUI_NIGHT_SHOT") {
        let _ = with.save(path);
    }
    if read.len() <= 20_000 {
        let _ = with.save(std::env::temp_dir().join("world-gpui-night-lit.png"));
        let _ = all_dark.save(std::env::temp_dir().join("world-gpui-night-dark.png"));
    }
    assert!(
        read.len() > 20_000,
        "the drawer keeps its light: {}",
        read.len()
    );
    let mut lumas = read.iter().map(luma).collect::<Vec<_>>();
    lumas.sort_by(f32::total_cmp);
    let paper = read
        .iter()
        .find(|pixel| luma(pixel) >= lumas[lumas.len() / 2])
        .expect("paper");
    let [r, g, b, _] = paper.0;
    assert!(r > g && g > b, "warm paper: {r} {g} {b}");
    assert!(
        (200.0..250.0).contains(&lumas[lumas.len() / 2]),
        "paper under a lamp, not the day's white: {}",
        lumas[lumas.len() / 2]
    );
}

/// The three value bands of a picture of the whole place (the art bible's
/// §4): the sky's, the land's and the near ground's or water's lightness,
/// each its median, and the land's lightest (but for its brightest
/// 0.5%). Rows by the stage's own lines: the horizon at 40%, the water's
/// edge at 80%; and the sky's light (its lightest tenth, down by the
/// horizon).
fn value_bands(image: &RgbaImage) -> (f32, f32, f32, f32, f32) {
    let h = image.height();
    let band = |from: f32, to: f32| {
        let mut values = image
            .enumerate_pixels()
            .filter(|(_, y, _)| (*y as f32) >= h as f32 * from && (*y as f32) < h as f32 * to)
            .map(|(_, _, pixel)| luma(pixel))
            .collect::<Vec<_>>();
        values.sort_by(f32::total_cmp);
        values
    };
    let (sky, land, water) = (band(0.0, 0.36), band(0.44, 0.76), band(0.86, 1.0));
    let median = |values: &[f32]| values[values.len() / 2];
    (
        median(&sky),
        median(&land),
        median(&water),
        land[land.len() * 995 / 1000],
        sky[sky.len() * 9 / 10],
    )
}

/// By day each place reads in three value bands: the sky lightest, the
/// land in the middle, the water (or near ground) darkest; and nothing on
/// the land is lighter than the sky (the art bible's §4).
#[test]
fn every_place_reads_in_three_value_bands_by_day() {
    let places = [
        ("harbour", crate::diorama::tests::harbour_1082()),
        ("ares", place("ares")),
        ("maple", place("maple")),
        ("icebridge", place("icebridge")),
    ];
    let mut wrong = Vec::new();
    for (name, snapshot) in places {
        let frame = diorama_frame(&snapshot, 480.0, 300.0, Daylight::Day, 13.0);
        let image = draw(480.0, 300.0, move || painted(frame.clone()));
        let (sky, land, water, lightest, sky_light) = value_bands(&image);
        if !(sky > land + 8.0 && land > water + 8.0) {
            wrong.push(format!(
                "{name}: sky {sky:.0}, land {land:.0}, water {water:.0}"
            ));
        }
        // (In a town on its hill the walls stand before roofs, not the
        // sky, and are as light as limewash is: 2.0.)
        if name != TOWN && lightest > sky_light + 2.0 {
            wrong.push(format!(
                "{name}: the land's lightest ({lightest:.0}) is lighter than the sky ({sky_light:.0})"
            ));
        }
        if !wrong.is_empty() {
            let _ = image.save(std::env::temp_dir().join(format!("world-gpui-bands-{name}.png")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// The ground as one wash (v0.27, owner A1).

/// The v0.27 bar for the ground: where the rows of a folded postcard meet,
/// the nearer row's field runs on from the row behind with no seam. For
/// the three-year harbour and each Pocket Universe place, zoomed right
/// out, each line where a nearer row's ground begins is no harsher a step
/// than the ground a little above and below it.
#[test]
fn the_ground_has_no_seam_where_the_postcard_rows_meet() {
    let (width, height) = (550.0, 424.0);
    let snapshots = [
        ("harbour", crate::diorama::tests::harbour_1082()),
        ("ares", place("ares")),
        ("maple", place("maple")),
        ("icebridge", place("icebridge")),
    ];
    for (name, snapshot) in snapshots {
        let stage = diorama::stage_at(&snapshot, width, height, diorama::Clock::at(12));
        let camera = Camera::around(&stage, 0.0, stage.width / 2.0, height / 2.0);
        let fold = diorama::Fold::of_stage(&stage);
        if fold.rows < 2 {
            continue;
        }
        let frame = snapshot_frame(&snapshot, (width, height), Daylight::Day, 12.0, 0.0, 0.5);
        let image = draw(width, height, move || painted(frame.clone()));
        // The step in light between two rows of pixels, at its median
        // across the window: a seam is a step all the way along.
        let step = |y: u32| {
            let mut steps = (0..image.width())
                .map(|x| (luma(image.get_pixel(x, y + 1)) - luma(image.get_pixel(x, y))).abs())
                .collect::<Vec<_>>();
            steps.sort_by(f32::total_cmp);
            steps[steps.len() / 2]
        };
        let field = stage.horizon + (stage.base - stage.horizon) * 0.3;
        for row in 0..fold.rows - 1 {
            let seen = camera.row(&fold, stage.view_w, stage.height, row);
            // (In the picture's own pixels: it is drawn at the display's
            // scale, not the window's.)
            let scale = image.height() as f32 / height;
            let y = (seen.at(&stage, 0.0, field).1 * scale).round() as i64;
            let at = |dy: i64| (y + dy).clamp(1, image.height() as i64 - 2) as u32;
            let seam = (-6..=6).map(|dy| step(at(dy))).fold(0.0, f32::max);
            let around = [-16, -12, 12, 16]
                .map(|dy| step(at(dy)))
                .into_iter()
                .fold(0.0, f32::max);
            assert!(
                seam <= around + 2.5,
                "{name}: a seam where row {row} meets the row behind (y {y}): \
                 a step of {seam:.1} against {around:.1} around it"
            );
        }
    }
}

/// The first Pack's lived town, as it was sent over the wire: on day 1,
/// 163, 358 or 1082 (the fixtures under `tests/fixtures/`).
pub(crate) fn town_on(day: u32) -> ProjectionSnapshot {
    let day = if [1, 163, 358].contains(&day) {
        day
    } else {
        1082
    };
    let path = format!(
        "{}/tests/fixtures/{TOWN}-day-{day}.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let json = std::fs::read_to_string(&path).expect("a lived town's fixture");
    let wire: world_pack_protocol::ProjectionSnapshotWire =
        serde_json::from_str(&json).expect("a town's snapshot");
    ProjectionSnapshot::try_from(wire).expect("a snapshot")
}

/// What the first Pack's fixtures are named for.
const TOWN: &str = "harbour";

/// What the tower on the point is drawn as.
const BEACON: &str = "lighthouse";

/// The frame of `snapshot` seen from `camera` (or the whole first window),
/// at `hour` with its part of the day's light.
fn frame_at(
    snapshot: &ProjectionSnapshot,
    (width, height): (f32, f32),
    hour: f32,
    camera: Option<&dyn Fn(&diorama::Stage) -> Camera>,
) -> diorama::Frame {
    let daylight = crate::scene::daylight_at(hour as u32);
    let stage = diorama::stage_at(snapshot, width, height, diorama::Clock::at(hour as u8));
    let living = diorama::living(&stage, snapshot, 0.0, daylight, &Default::default(), None);
    let camera = camera.map_or_else(|| Camera::whole(&stage), |at| at(&stage));
    diorama::frame(
        snapshot,
        &stage,
        &living,
        camera,
        0.0,
        daylight,
        &Glows::new(),
        1.0,
    )
    .at_hour(hour)
}

/// Where the tower on the point stands along a town's stage, in stage
/// pixels.
fn beacon_x(snapshot: &ProjectionSnapshot, size: (f32, f32)) -> f32 {
    let frame = frame_at(snapshot, size, 13.0, None);
    frame
        .buildings_along()
        .into_iter()
        .find(|(index, ..)| {
            snapshot.canvas.items[*index]
                .art
                .as_deref()
                .is_some_and(|art| art.contains(BEACON))
        })
        .map_or(size.0 * 0.86, |(_, x, _)| x)
}

/// Where a picture darkens another of the same size, 0 to 255 of luma.
fn darkening(with: &RgbaImage, without: &RgbaImage) -> Vec<f32> {
    let luma =
        |p: &image::Rgba<u8>| 0.3 * p.0[0] as f32 + 0.59 * p.0[1] as f32 + 0.11 * p.0[2] as f32;
    without
        .pixels()
        .zip(with.pixels())
        .map(|(a, b)| (luma(a) - luma(b)).max(0.0))
        .collect()
}

/// The longest straight hard edge in a darkening map: a run of pixels
/// along a row (or down a column) where the dark steps by more than
/// `step` from one pixel to the next, in square pixels of length.
fn longest_hard_edge(dark: &[f32], width: usize, height: usize, step: f32) -> usize {
    let at = |x: usize, y: usize| dark[y * width + x];
    let mut longest = 0;
    // Edges along rows: a step down a column, the same for a run of x.
    for y in 0..height.saturating_sub(1) {
        let mut run = 0;
        for x in 0..width {
            if (at(x, y + 1) - at(x, y)).abs() > step {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
    }
    for x in 0..width.saturating_sub(1) {
        let mut run = 0;
        for y in 0..height {
            if (at(x + 1, y) - at(x, y)).abs() > step {
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
    }
    longest
}

/// Each pixel's luma, 0 to 255.
fn luma_of(image: &RgbaImage) -> Vec<f32> {
    image
        .pixels()
        .map(|p| 0.3 * p.0[0] as f32 + 0.59 * p.0[1] as f32 + 0.11 * p.0[2] as f32)
        .collect()
}

/// The longest straight hard edge in `map` (as [`longest_hard_edge`]) that
/// lies on open ground: nowhere within 3 pixels of where `bare` (the
/// picture with nothing standing on the ground) and `built` (with all of
/// it) differ, nor of a crisp edge of `built`'s own (a lamp post), so what
/// stands there, its own cut-paper edges and whatever it hides, is left
/// out. Its length, and where it ends.
fn longest_edge_on_open_ground(
    map: &[f32],
    (bare, built): (&[f32], &[f32]),
    (width, height): (usize, usize),
    step: f32,
) -> (usize, (usize, usize)) {
    let at = |v: &[f32], x: usize, y: usize| v[y * width + x];
    let mut busy = vec![false; width * height];
    for y in 0..height {
        for x in 0..width {
            let here = at(built, x, y);
            let crisp = (x + 1 < width && (at(built, x + 1, y) - here).abs() >= 5.0)
                || (y + 1 < height && (at(built, x, y + 1) - here).abs() >= 5.0);
            if crisp || (at(bare, x, y) - here).abs() >= 3.0 {
                for yy in y.saturating_sub(3)..(y + 4).min(height) {
                    for xx in x.saturating_sub(3)..(x + 4).min(width) {
                        busy[yy * width + xx] = true;
                    }
                }
            }
        }
    }
    let open = |x: usize, y: usize| !busy[y * width + x];
    let mut longest = (0, (0, 0));
    for y in 0..height.saturating_sub(1) {
        let mut run = 0;
        for x in 0..width {
            let hard =
                (at(map, x, y + 1) - at(map, x, y)).abs() > step && open(x, y) && open(x, y + 1);
            run = if hard { run + 1 } else { 0 };
            if run > longest.0 {
                longest = (run, (x, y));
            }
        }
    }
    for x in 0..width.saturating_sub(1) {
        let mut run = 0;
        for y in 0..height {
            let hard =
                (at(map, x + 1, y) - at(map, x, y)).abs() > step && open(x, y) && open(x + 1, y);
            run = if hard { run + 1 } else { 0 };
            if run > longest.0 {
                longest = (run, (x, y));
            }
        }
    }
    longest
}

/// The v0.29 bar for shadows: no straight dark edge longer than 8 px under
/// a structure. Each frame is drawn with the buildings' shadows and
/// without, so what they lay is known exactly; an edge detector then looks
/// for a hard step in it (a soft ellipse falls off over many pixels; v0.28's
/// shadow cut square where the building's picture ended stepped at once).
/// Over the lived town on day 1 and in year three, at noon, in the low sun
/// of late afternoon, and at dusk, and zoomed on the tower on the point.
/// Since 2.0 a building in the town casts a shadow in its own outline: it
/// has a shape, and still no edge as hard as this, for it thins away from
/// the wall.
#[test]
fn no_shadow_has_a_straight_hard_edge() {
    // The detector itself: a hard-edged box is found, a soft ellipse not.
    let (w, h) = (120, 80);
    let boxed = (0..w * h)
        .map(|at| {
            let (x, y) = (at % w, at / w);
            if (30..90).contains(&x) && (20..50).contains(&y) {
                60.0
            } else {
                0.0
            }
        })
        .collect::<Vec<_>>();
    assert!(
        longest_hard_edge(&boxed, w, h, 20.0) > 8,
        "a box's edge is found"
    );
    let (width, height) = (1100.0_f32, 848.0_f32);
    let at = beacon_x(&town_on(1082), (width, height));
    let point = move |stage: &diorama::Stage| Camera::around(stage, 1.6, at, height * 0.62);
    for (day, camera) in [
        (1, None),
        (1082, None),
        (1082, Some(&point as &dyn Fn(&diorama::Stage) -> Camera)),
    ] {
        let snapshot = town_on(day);
        for hour in [13.0, 16.5, 19.0] {
            let frame = frame_at(&snapshot, (width, height), hour, camera);
            let with = {
                let frame = frame.clone();
                draw(width, height, move || painted(frame.clone()))
            };
            diorama::leave_out_shadows(true);
            let without = {
                let frame = frame.clone();
                draw(width, height, move || painted(frame.clone()))
            };
            diorama::leave_out_shadows(false);
            let bare = {
                let frame = frame.bare();
                draw(width, height, move || painted(frame.clone()))
            };
            let dark = darkening(&with, &without);
            let most = dark.iter().copied().fold(0.0_f32, f32::max);
            // In the picture's own pixels (it is drawn at the display's
            // scale; v0.29 round 2: it was read as if one window pixel
            // were one of its own, so it looked at a scramble of the top
            // quarter), the bar in the window's; and only on open ground,
            // where a shadow meets the building that casts it, the
            // building's own cut edge is meant to be crisp.
            let (w, h) = with.dimensions();
            let scale = w as f32 / width;
            let (run, end) = longest_edge_on_open_ground(
                &dark,
                (&luma_of(&bare), &luma_of(&without)),
                (w as usize, h as usize),
                20.0,
            );
            let edge = run as f32 / scale;
            eprintln!("day {day} at {hour}: longest hard shadow edge {edge} px, ending at {end:?}");
            assert!(
                most > 5.0,
                "day {day} at {hour}: the shadows lay something ({most})"
            );
            assert!(
                edge <= 8.0,
                "day {day} at {hour}: a straight hard shadow edge {edge} px long"
            );
        }
    }
}

/// The same bar for the light lit windows and a glowing subject throw,
/// over each place of the second Pack as it starts and lived in, at dusk
/// and at night, whole and zoomed: no straight hard edge in what the glow
/// lays (v0.29 round 2: a lit box behind the rust planet's ring of habitat
/// modules, its pool of light cut square where the ring's picture ended). Each frame is drawn
/// with the glow and without, so what it lays is known exactly.
#[test]
fn no_night_glow_has_a_straight_hard_edge() {
    const GLOW_STEP: f32 = 4.0;
    let (width, height) = (1100.0_f32, 700.0_f32);
    let focal =
        |stage: &diorama::Stage| Camera::around(stage, 1.3, stage.width * 0.3, 700.0 * 0.55);
    for (name, snapshot) in PLACES
        .into_iter()
        .zip(STARTS)
        .flat_map(|(name, ground)| [(name, place_start(ground)), (name, place(name))])
    {
        for camera in [None, Some(&focal as &dyn Fn(&diorama::Stage) -> Camera)] {
            for hour in [19.5, 23.0] {
                // Every place lit as the moment's subject is (the ring
                // glowed as the first card's subject).
                let glows = snapshot
                    .canvas
                    .items
                    .iter()
                    .filter(|item| item.kind == world_projection::CanvasItemKind::Place)
                    .map(|item| (item.id, gpui::hsla(0.1, 0.8, 0.6, 1.0)))
                    .collect::<Glows>();
                let frame = {
                    let daylight = crate::scene::daylight_at(hour as u32);
                    let stage =
                        diorama::stage_at(&snapshot, width, height, diorama::Clock::at(hour as u8));
                    let living = diorama::living(
                        &stage,
                        &snapshot,
                        0.0,
                        daylight,
                        &Default::default(),
                        None,
                    );
                    let camera = camera.map_or_else(|| Camera::whole(&stage), |at| at(&stage));
                    diorama::frame(
                        &snapshot, &stage, &living, camera, 0.0, daylight, &glows, 1.0,
                    )
                    .at_hour(hour)
                };
                let with = {
                    let frame = frame.clone();
                    draw(width, height, move || painted(frame.clone()))
                };
                diorama::leave_out_glow(true);
                let without = {
                    let frame = frame.clone();
                    draw(width, height, move || painted(frame.clone()))
                };
                diorama::leave_out_glow(false);
                let bare = {
                    let frame = frame.bare();
                    draw(width, height, move || painted(frame.clone()))
                };
                if let Ok(dir) = std::env::var("WORLD_GPUI_GLOW_SHOTS") {
                    let at = format!(
                        "{dir}/{name}-{}-{hour}-{}",
                        snapshot.canvas.items.len(),
                        camera.is_some()
                    );
                    with.save(format!("{at}.png")).unwrap();
                    without.save(format!("{at}-without.png")).unwrap();
                }
                // What the glow lays, lighter or darker (a pale glass's
                // glow over rust ground greys it).
                let light = darkening(&without, &with)
                    .into_iter()
                    .zip(darkening(&with, &without))
                    .map(|(lighter, darker)| lighter + darker)
                    .collect::<Vec<_>>();
                let most = light.iter().copied().fold(0.0_f32, f32::max);
                // In the picture's own pixels (drawn at the display's
                // scale), the bar in the window's.
                let (w, h) = with.dimensions();
                let scale = w as f32 / width;
                // Only on open ground: a building's own cut-paper edge, lit,
                // is meant to be crisp.
                let (bare, built) = (luma_of(&bare), luma_of(&without));
                let (run, end) = longest_edge_on_open_ground(
                    &light,
                    (&bare, &built),
                    (w as usize, h as usize),
                    GLOW_STEP,
                );
                let edge = run as f32 / scale;
                eprintln!(
                    "{name} at {hour}: the glow lays {most:.0}, its longest hard edge {edge} px, \
                     ending at {end:?}"
                );
                assert!(
                    edge <= 8.0,
                    "{name} at {hour}: a straight hard edge {edge} px long in the windows' glow"
                );
            }
        }
    }
}

/// The hue (degrees) and saturation (0 to 1) of a colour.
fn hue_of([r, g, b]: [f32; 3]) -> (f32, f32) {
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let chroma = most - least;
    if chroma <= 1e-6 {
        return (0.0, 0.0);
    }
    let hue = if most == r {
        60.0 * ((g - b) / chroma).rem_euclid(6.0)
    } else if most == g {
        60.0 * ((b - r) / chroma + 2.0)
    } else {
        60.0 * ((r - g) / chroma + 4.0)
    };
    (hue, chroma / most)
}

/// The mean colour of rows `from` to `to` (shares of the height) of a
/// picture, 0 to 1 each channel.
fn mean_colour(image: &RgbaImage, from: f32, to: f32) -> [f32; 3] {
    let (w, h) = image.dimensions();
    let (y0, y1) = ((h as f32 * from) as u32, (h as f32 * to) as u32);
    let mut sum = [0.0_f64; 3];
    let mut count = 0.0_f64;
    for y in y0..y1 {
        for x in 0..w {
            let p = image.get_pixel(x, y).0;
            for c in 0..3 {
                sum[c] += p[c] as f64 / 255.0;
            }
            count += 1.0;
        }
    }
    sum.map(|s| (s / count.max(1.0)) as f32)
}

/// The 2.0 bar for dusk over the town: violet high up and warm below,
/// never grey-olive fog. On day 1, in its first year and in year three,
/// clear and under cloud, the top of the sky is blue to violet, the land
/// below it is rose to gold and coloured enough to read as dusk; and every
/// lamp on the spine is lit (held in `diorama::tests`).
#[test]
fn dusk_is_violet_over_rose() {
    let (width, height) = (550.0_f32, 424.0_f32);
    for day in [1, 163, 1082] {
        for weather in [
            world_projection::Weather::Clear,
            world_projection::Weather::Cloudy,
        ] {
            for hour in [18.5, 19.0, 19.5] {
                let mut snapshot = town_on(day);
                snapshot.weather = weather;
                let frame = frame_at(&snapshot, (width, height), hour, None);
                let image = draw(width, height, move || painted(frame.clone()));
                let (hue, saturation) = hue_of(mean_colour(&image, 0.45, 0.72));
                let (sky_hue, sky_saturation) = hue_of(mean_colour(&image, 0.0, 0.12));
                eprintln!(
                    "day {day} {weather:?} at {hour}: hue {hue:.0} saturation {saturation:.2}; \
                     sky {sky_hue:.0} {sky_saturation:.2}"
                );
                assert!(
                    (DUSK_LAND.0..=360.0).contains(&hue) || hue <= DUSK_LAND.1,
                    "day {day}, {weather:?}, at {hour}: the land at dusk is hue {hue:.0}"
                );
                assert!(
                    saturation >= DUSK_SATURATION,
                    "day {day}, {weather:?}, at {hour}: the land at dusk is grey, {saturation:.2}"
                );
                assert!(
                    (DUSK_SKY.0..=DUSK_SKY.1).contains(&sky_hue) && sky_saturation >= 0.12,
                    "day {day}, {weather:?}, at {hour}: the top of the dusk sky is hue \
                     {sky_hue:.0} saturation {sky_saturation:.2}, not violet"
                );
            }
        }
    }
}

/// The hues (degrees) the land takes at dusk, from rose round to gold, and
/// the top of the sky, from blue to violet; and how coloured the land is at
/// least (v0.28's grey-olive dusk had the right hue and read as fog).
const DUSK_LAND: (f32, f32) = (340.0, 45.0);
const DUSK_SKY: (f32, f32) = (215.0, 330.0);
const DUSK_SATURATION: f32 = 0.24;

/// The v0.29 bars for people, on the lived town's first screen, by day
/// and at dusk, on day 1, in its first year and in year three: never more
/// than four standing in one row, and no two overlapping by more than a
/// fifth; and at dusk the spine is not empty (two groups out by the water).
#[test]
fn people_stand_in_groups_never_rows_or_blobs() {
    let (width, height) = (1100.0_f32, 848.0_f32);
    let mut failures = Vec::new();
    for day in [1, 163, 358, 1082] {
        let snapshot = town_on(day);
        for hour in [10.0, 13.0, 16.0, 19.0] {
            let frame = frame_at(&snapshot, (width, height), hour, None);
            let people = frame
                .people
                .iter()
                .filter(|person| person.x > 0.0 && person.x < width)
                .map(|person| (person.x, person.y, person.height))
                .collect::<Vec<_>>();
            let (row, overlap) = diorama::rows_and_overlap(&people);
            if row > 4 {
                failures.push(format!(
                    "day {day} at {hour}: {row} people stand in one row"
                ));
            }
            if overlap > 0.2 {
                failures.push(format!(
                    "day {day} at {hour}: two people overlap by {:.0}%",
                    overlap * 100.0
                ));
            }
            let least = if day == 1 { 3 } else { 4 };
            if hour == 19.0 && people.len() < least {
                failures.push(format!(
                    "day {day} at dusk: only {} people out on the first screen",
                    people.len()
                ));
            }
            if !failures.is_empty() && std::env::var_os("WORLD_GPUI_PEOPLE").is_some() {
                eprintln!("day {day} at {hour}: {people:?}");
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

/// For looking, not a bar: with `WORLD_GPUI_LOOK_DIR=<dir>`, the town
/// on day 1, in its first year and in year three at noon, in the low sun
/// and at dusk, whole and zoomed on the tower on the point, drawn large.
#[test]
#[ignore = "pictures to look at: WORLD_GPUI_LOOK_DIR=<dir> cargo test -p world-gpui -- --ignored look_at"]
fn look_at_the_town() {
    let Some(dir) = std::env::var_os("WORLD_GPUI_LOOK_DIR") else {
        return;
    };
    let dir = PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (width, height) = (1100.0_f32, 848.0_f32);
    for day in [1, 163, 1082] {
        let snapshot = town_on(day);
        let at = beacon_x(&snapshot, (width, height));
        let point = move |stage: &diorama::Stage| Camera::around(stage, 1.6, at, height * 0.62);
        for hour in [13.0, 16.5, 19.0, 19.5] {
            for (name, camera) in [
                ("whole", None),
                ("point", Some(&point as &dyn Fn(&diorama::Stage) -> Camera)),
            ] {
                let frame = frame_at(&snapshot, (width, height), hour, camera);
                let image = draw(width, height, move || painted(frame.clone()));
                image
                    .save(dir.join(format!("town-{day}-{hour}-{name}.png")))
                    .unwrap();
            }
        }
    }
}

/// The World window over the first Pack's town on day 1 and day 1,082 at noon, dusk
/// and night, saved under `WORLD_GPUI_WINDOW_SHOTS` (a directory) to look
/// at: `cargo test -p world-gpui world_window_shots -- --ignored`.
#[test]
#[ignore]
fn world_window_shots() {
    let Some(dir) = std::env::var_os("WORLD_GPUI_WINDOW_SHOTS") else {
        return;
    };
    let dir = PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    for (name, snapshot) in [("day1", town_on(1)), ("day1082", town_on(1082))] {
        for hour in [12, 19, 23] {
            crate::scene::pin_hour(Some(hour));
            let started = std::time::Instant::now();
            let image = world_window(&snapshot, (1100.0, 848.0), false);
            eprintln!(
                "{name} at {hour}: {:.0} ms",
                started.elapsed().as_secs_f64() * 1000.0
            );
            let _ = image.save(dir.join(format!("{name}-h{hour}.png")));
        }
    }
    crate::scene::pin_hour(None);
}

/// Pictures for the art director of the World window at rest, zoomed
/// right out and panned along (v0.30 S1c): each snapshot named in
/// `WORLD_GPUI_S1C_SNAPSHOTS` (`name=path.json,…`) at 10, 15, 19 and 21
/// o'clock, the overview (zoom 1) at 15, and six frames of a pan from the
/// opening view at 15 as a strip, saved under `WORLD_GPUI_S1C_SHOTS`.
#[test]
#[ignore = "pictures: WORLD_GPUI_S1C_SHOTS=dir WORLD_GPUI_S1C_SNAPSHOTS=name=path,... cargo test -p world-gpui -- --ignored s1c_shots"]
fn s1c_shots() {
    let (Some(dir), Ok(list)) = (
        std::env::var_os("WORLD_GPUI_S1C_SHOTS"),
        std::env::var("WORLD_GPUI_S1C_SNAPSHOTS"),
    ) else {
        return;
    };
    let dir = PathBuf::from(dir);
    let _ = std::fs::create_dir_all(&dir);
    let size_of = (1100.0_f32, 848.0_f32);
    // Baked as a window bakes, at its display's scale, not as a test
    // paints in place.
    diorama::stage_view::set_sharp_in_place(true);
    for entry in list.split(',').filter(|entry| !entry.is_empty()) {
        let (name, path) = entry.split_once('=').expect("name=path");
        let json = std::fs::read_to_string(path).expect("a snapshot");
        let wire: world_pack_protocol::ProjectionSnapshotWire =
            serde_json::from_str(&json).expect("a snapshot");
        let snapshot = ProjectionSnapshot::try_from(wire).expect("a snapshot");
        let shoot = |hour: u32, zoom: Option<f32>, pans: usize| -> Vec<RgbaImage> {
            crate::scene::pin_hour(Some(hour));
            let mut cx = HeadlessAppContext::with_platform(
                Arc::new(NoopTextSystem::new()),
                Arc::new(()),
                || Some(Box::new(Raster(Arc::default())) as Box<dyn PlatformHeadlessRenderer>),
            );
            let snapshot = snapshot.clone();
            let window = cx
                .open_window(
                    size(px(size_of.0), px(size_of.1)),
                    move |_, cx: &mut App| {
                        cx.new(|_| {
                            let mut view =
                                crate::window::ProjectionView::controlled(Fixed(snapshot.clone()))
                                    .with_strip(|_, _| {});
                            view.looking.opening = None;
                            view.looking.photographing = true;
                            if let Some(zoom) = zoom {
                                view.looking.zoom = zoom;
                            }
                            view
                        })
                    },
                )
                .expect("a window");
            let settle = |cx: &mut HeadlessAppContext| {
                cx.run_until_parked();
                for _ in 0..4 {
                    std::thread::sleep(std::time::Duration::from_millis(700));
                    cx.update(|app| {
                        let _ = window.update(app, |_, _, cx| cx.notify());
                    });
                    cx.run_until_parked();
                }
            };
            settle(&mut cx);
            let mut shots = vec![cx.capture_screenshot(window.into()).expect("a picture")];
            for _ in 1..pans {
                cx.update(|app| {
                    let _ = window.update(app, |view, _, cx| {
                        let camera = view.looking.camera_now.expect("a camera");
                        let step = size_of.0 / camera.zoom * 0.3;
                        view.looking.pan = Some(view.looking.pan.unwrap_or(camera.x) + step);
                        cx.notify();
                    });
                });
                settle(&mut cx);
                shots.push(cx.capture_screenshot(window.into()).expect("a picture"));
            }
            shots
        };
        for hour in [10, 15, 19, 21] {
            let image = shoot(hour, None, 1).remove(0);
            let _ = image.save(dir.join(format!("{name}-rest-h{hour}.png")));
        }
        let overview = shoot(15, Some(1.0), 1).remove(0);
        let _ = overview.save(dir.join(format!("{name}-overview-h15.png")));
        let frames = shoot(15, None, 6);
        let (w, h) = (frames[0].width() / 2, frames[0].height() / 2);
        let mut strip = RgbaImage::from_pixel(w * 3 + 12, h * 2 + 6, image::Rgba([255; 4]));
        for (n, frame) in frames.iter().enumerate() {
            let small = image::imageops::resize(frame, w, h, image::imageops::FilterType::Triangle);
            let (x, y) = ((n as u32 % 3) * (w + 6), (n as u32 / 3) * (h + 6));
            image::imageops::overlay(&mut strip, &small, i64::from(x), i64::from(y));
        }
        let _ = strip.save(dir.join(format!("{name}-pan-strip-h15.png")));
        eprintln!("{name}: shot");
    }
    crate::scene::pin_hour(None);
}
