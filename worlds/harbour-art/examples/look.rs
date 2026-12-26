//! Paints the harbour, every thing, and every scene's photograph as PNGs:
//! `cargo run -p harbour-art --example look -- FOLDER`.

use harbour::cast::{HIGH, SPOTS, THINGS, WIDE};
use harbour::play::{perform, Photo, Stage, Timeline};
use harbour::scenes;
use harbour_art::{photograph, silhouette, thing, Season, Still};
use world_paint::raster::draw_on;
use world_paint::{hex, raster::Pixmap, Pen};

fn main() {
    let folder = std::env::args().nth(1).expect("a folder to paint into");
    let save = |name: &str, sheet: &Pixmap| sheet.save_png(format!("{folder}/{name}.png")).unwrap();
    for (name, season, night) in [
        ("spring", Season::Spring, 0.0),
        ("summer", Season::Summer, 0.0),
        ("autumn", Season::Autumn, 0.0),
        ("winter", Season::Winter, 0.0),
        ("night", Season::Summer, 1.0),
    ] {
        let placed = [(0, 1), (18, 3), (20, 4), (14, 0), (4, 6), (23, 5), (21, 2)];
        let mut stage = Stage::morning(&placed, &[]);
        stage.night = night;
        let still = Timeline::still(stage);
        let all = Photo {
            at: 0.0,
            x: WIDE / 2.0,
            y: HIGH / 2.0,
            width: WIDE,
        };
        save(name, &photograph(season, &still.at(0.0), &all, 1500, 940));
    }
    let mut sheet = Pixmap::new(6 * 220, 6 * 200).unwrap();
    sheet.data_mut().fill(0xe8);
    for index in 0..THINGS.len() {
        let mut pen = Pen::new();
        thing(&mut pen, index, Still::default());
        let (x, y) = (
            (index % 6) as f32 * 220.0 + 110.0,
            (index / 6) as f32 * 200.0 + 180.0,
        );
        draw_on(&mut sheet, &pen.ops, 1.0, (-x, -y));
    }
    save("things", &sheet);
    save("shape", &silhouette(&[0, 18], hex(0xb9a894), 300, 200));
    let (w, h) = (300, 200);
    for part in 0..scenes().len().div_ceil(30) {
        let mut sheet = Pixmap::new(6 * w, 5 * h).unwrap();
        for index in 0..30 {
            let which = part * 30 + index;
            let Some(scene) = scenes().get(which) else {
                break;
            };
            let spot = scene.spot.unwrap_or(which % SPOTS.len());
            let placed: Vec<_> = scene.things.iter().map(|thing| (*thing, spot)).collect();
            let last = placed[placed.len() - 1].0;
            let play = perform(scene, spot, last, Stage::morning(&placed, &[]), &placed).unwrap();
            let photo = photograph(
                Season::of(which as i64 % 3),
                &play.at(play.photo.at),
                &play.photo,
                w,
                h,
            );
            paste(
                &mut sheet,
                &photo,
                index as u32 % 6 * w,
                index as u32 / 6 * h,
            );
        }
        save(&format!("scenes{part}"), &sheet);
    }
}

fn paste(sheet: &mut Pixmap, photo: &Pixmap, x: u32, y: u32) {
    let (wide, row) = (sheet.width() as usize * 4, photo.width() as usize * 4);
    for (index, line) in photo.data().chunks_exact(row).enumerate() {
        let at = (y as usize + index) * wide + x as usize * 4;
        sheet.data_mut()[at..at + row].copy_from_slice(line);
    }
}
