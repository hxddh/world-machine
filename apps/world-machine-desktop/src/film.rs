//! A scene as a moving picture, to send to someone: a GIF, which plays by
//! itself wherever it lands, with what the page says under it.

use crate::lettering::Lettering;
use crate::text;
use gif::{DisposalMethod, Encoder, Frame, Repeat};
use harbour::play::{perform, Frame as Moment, Photo, Stage, Timeline};
use harbour::{scenes, season, Page, Tongue};
use harbour_art::{figures, ground, mouth, Season};
use std::borrow::Cow;
use std::collections::HashMap;
use world_paint::raster::{draw, draw_on, Pixmap};
use world_paint::{hex, Pen};

/// Hundredths of a second to a picture.
const EACH: u16 = 8;
/// Seconds the last picture stays before it begins again.
const STAYS: u16 = 2;
/// How much more of the harbour it shows than the page's photograph.
const WIDER: f32 = 1.25;
/// The colour that means "as it was".
const SAME: u8 = 255;

const PAPER: u32 = 0xfbf5e6;
const INK: u32 = 0x33292d;
const FAINT: u32 = 0x75686a;

pub struct Film {
    page: Page,
    tongue: Tongue,
    letters: Lettering,
    told: Timeline,
    photo: Photo,
    /// The place by day and by night, and the words under it.
    places: [Pixmap; 2],
    words: Pixmap,
    /// Each picture in turn, once there is a palette to paint it with.
    colours: Option<Colours>,
    out: Option<Encoder<Vec<u8>>>,
    last: Vec<[u8; 3]>,
    next: usize,
    count: usize,
}

struct Colours {
    net: color_quant::NeuQuant,
    known: HashMap<[u8; 3], u8>,
}

impl Film {
    /// Begins one of `page`, `width` dots across, with its words in the
    /// letters of `typeface`.
    pub fn new(
        page: &Page,
        tongue: Tongue,
        typeface: impl Into<Cow<'static, [u8]>>,
        width: u32,
    ) -> Result<Self, String> {
        let letters = Lettering::of(typeface)?;
        let marks: Vec<_> = page.marks.iter().map(String::as_str).collect();
        let start = Stage::morning(&page.stood, &marks);
        let scene = &scenes()[page.scene];
        let told = perform(scene, page.spot, page.thing, start, &page.stood)?;
        let mut photo = told.photo;
        photo.width *= WIDER;
        let height = width * 5 / 6;
        let words = under(&letters, page, tongue, width);
        let season = Season::of(season(page.day));
        let places = [false, true].map(|night| ground(season, night, &photo, width, height));
        let count = (told.length * 100.0 / f32::from(EACH)).ceil() as usize;
        Ok(Self {
            page: page.clone(),
            tongue,
            letters,
            told,
            photo,
            places,
            words,
            colours: None,
            out: None,
            last: Vec::new(),
            next: 0,
            count: count.max(1),
        })
    }

    /// How much of it is made, of one.
    pub fn done(&self) -> f32 {
        self.next as f32 / self.count as f32
    }

    /// Makes the next picture; whether there are more to make.
    pub fn step(&mut self) -> Result<bool, String> {
        if self.out.is_none() {
            self.begin()?;
        }
        if self.next < self.count {
            let dots = self.paint(self.next as f32 * f32::from(EACH) / 100.0);
            self.keep(dots)?;
            self.next += 1;
        }
        Ok(self.next < self.count)
    }

    /// The finished file.
    pub fn finish(mut self) -> Result<Vec<u8>, String> {
        while self.step()? {}
        let out = self.out.ok_or("nothing was made")?;
        out.into_inner().map_err(|error| error.to_string())
    }

    fn high(&self) -> u32 {
        self.places[0].height() + self.words.height()
    }

    /// The palette is made from a few moments of the scene, its day and its
    /// night among them, and the same for every picture.
    fn begin(&mut self) -> Result<(), String> {
        let mut some = Vec::new();
        for part in [0.0, 0.3, 0.6, 1.0] {
            let dots = self.paint(self.told.length * part);
            some.extend(dots.into_iter().flat_map(|[r, g, b]| [r, g, b, 255]));
        }
        let net = color_quant::NeuQuant::new(10, usize::from(SAME), &some);
        let mut palette = net.color_map_rgb();
        palette.resize(256 * 3, 0);
        let (width, high) = (self.words.width() as u16, self.high() as u16);
        let begun = Encoder::new(Vec::new(), width, high, &palette);
        let mut out = begun.map_err(|error| error.to_string())?;
        out.set_repeat(Repeat::Infinite)
            .map_err(|error| error.to_string())?;
        let known = HashMap::new();
        self.colours = Some(Colours { net, known });
        self.out = Some(out);
        Ok(())
    }

    fn paint(&self, at: f32) -> Vec<[u8; 3]> {
        let moment = self.told.at(at);
        let night = moment.stage.night.clamp(0.0, 1.0);
        let mut sheet = self.places[usize::from(night > 0.5)].clone();
        if night > 0.004 && night < 0.996 {
            let much = (night * 256.0) as u32;
            let (day, dark) = (self.places[0].data(), self.places[1].data());
            for (dot, (a, b)) in sheet.data_mut().iter_mut().zip(day.iter().zip(dark)) {
                *dot = ((u32::from(*a) * (256 - much) + u32::from(*b) * much) >> 8) as u8;
            }
        }
        let season = Season::of(season(self.page.day));
        figures(&mut sheet, season, &moment, &self.photo, 1.0 + at);
        self.speak(&mut sheet, &moment);
        let (dots, words) = (sheet.data().as_chunks::<4>(), self.words.data().as_chunks());
        dots.0
            .iter()
            .chain(words.0)
            .map(|[r, g, b, _]| [*r, *g, *b])
            .collect()
    }

    /// What people are saying, over their heads.
    fn speak(&self, sheet: &mut Pixmap, moment: &Moment<'_>) {
        let (wide, high) = (sheet.width() as f32, sheet.height() as f32);
        let k = wide / self.photo.width;
        let left = self.photo.x - self.photo.width / 2.0;
        let top = self.photo.y - high / k / 2.0;
        let size = wide / 27.0;
        for line in &moment.lines {
            let (who, words) = &line.what;
            let (x, y) = mouth(*who, moment.stage.get(*who));
            let (x, y) = ((x - left) * k, (y - top) * k);
            let lines = self.letters.lines(words.of(self.tongue), size, wide * 0.62);
            let across = lines
                .iter()
                .map(|line| self.letters.width(line, size))
                .fold(0.0, f32::max);
            let (w, h) = (
                across + size * 1.2,
                size * (lines.len() as f32 * 1.35 + 0.6),
            );
            let edge = size * 0.3;
            let from = (x - w / 2.0).min(wide - w - edge).max(edge);
            let over = (y - size * 0.7 - h).max(edge);
            let foot = over + h;
            let mut pen = Pen::new();
            pen.card(from, over, w, h, size * 0.6, hex(PAPER));
            let tail = size * 0.4;
            let tail_x = x.clamp(
                from + size * 0.8,
                (from + w - size * 0.8).max(from + size * 0.8),
            );
            pen.poly(
                &[
                    (tail_x - tail, foot - 1.0),
                    (tail_x + tail, foot - 1.0),
                    (tail_x, foot + tail),
                ],
                hex(PAPER),
            );
            for (index, line) in lines.iter().enumerate() {
                let at = (
                    from + size * 0.6,
                    over + size * (1.25 + 1.35 * index as f32),
                );
                self.letters.write(&mut pen, line, size, at, hex(INK));
            }
            draw_on(sheet, &pen.ops, 1.0, (0.0, 0.0));
        }
    }

    /// Adds a picture: only the part of it that changed, and of that only
    /// the dots that did.
    fn keep(&mut self, dots: Vec<[u8; 3]>) -> Result<(), String> {
        let wide = self.words.width() as usize;
        let first = self.last.is_empty();
        let changed = |at: usize| first || dots[at] != self.last[at];
        let (mut left, mut right, mut top, mut foot) = (wide, 0, usize::MAX, 0);
        for at in (0..dots.len()).filter(|at| changed(*at)) {
            let (x, y) = (at % wide, at / wide);
            (left, right) = (left.min(x), right.max(x));
            (top, foot) = (top.min(y), foot.max(y));
        }
        if top == usize::MAX {
            // Nothing moved: one dot, as it was, to pass the time.
            (left, right, top, foot) = (0, 0, 0, 0);
        }
        let colours = self.colours.as_mut().ok_or("no palette")?;
        let mut painted = Vec::with_capacity((right - left + 1) * (foot - top + 1));
        for y in top..=foot {
            let line = y * wide + left..=y * wide + right;
            painted.extend(line.map(|at| match changed(at) {
                true => colours.nearest(dots[at]),
                false => SAME,
            }));
        }
        let ends = self.next + 1 == self.count;
        let picture = Frame {
            delay: if ends { STAYS * 100 } else { EACH },
            dispose: DisposalMethod::Keep,
            transparent: Some(SAME),
            left: left as u16,
            top: top as u16,
            width: (right - left + 1) as u16,
            height: (foot - top + 1) as u16,
            buffer: painted.into(),
            ..Frame::default()
        };
        self.last = dots;
        let out = self.out.as_mut().ok_or("not begun")?;
        out.write_frame(&picture).map_err(|error| error.to_string())
    }
}

/// The page's title and its words, as they are in the album, and where the
/// game is.
fn under(letters: &Lettering, page: &Page, tongue: Tongue, width: u32) -> Pixmap {
    let scene = &scenes()[page.scene];
    let wide = width as f32;
    let (large, small, edge) = (wide / 21.0, wide / 28.0, wide / 30.0);
    let mut pen = Pen::new();
    let mut y = edge * 0.5;
    let title = scene.title.of(tongue);
    for line in letters.lines(title, large, wide - edge * 2.0) {
        y += large * 1.15;
        letters.write(&mut pen, &line, large, (edge, y), hex(INK));
    }
    y += small * 0.45;
    for line in letters.lines(scene.caption.of(tongue), small, wide - edge * 2.0) {
        y += small * 1.4;
        letters.write(&mut pen, &line, small, (edge, y), hex(FAINT));
    }
    // Where whoever is sent it can find the game.
    let (tiny, address) = (wide / 34.0, text::PAGE.trim_end_matches('/'));
    y += tiny * 1.7;
    let x = wide - edge - letters.width(address, tiny);
    letters.write(&mut pen, address, tiny, (x, y), hex(FAINT));
    let high = (y + edge * 0.7).ceil() as u32;
    let mut paper = Pen::new();
    paper.rect(0.0, 0.0, wide, high as f32, hex(PAPER));
    paper.ops.append(&mut pen.ops);
    draw(&paper.ops, width, high, 1.0, (0.0, 0.0))
}

impl Colours {
    fn nearest(&mut self, dot: [u8; 3]) -> u8 {
        let net = &self.net;
        *self
            .known
            .entry(dot)
            .or_insert_with(|| net.index_of(&[dot[0], dot[1], dot[2], 255]) as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harbour::Harbour;

    #[test]
    fn a_scene_becomes_a_moving_picture_that_is_small_enough_to_send() {
        let mut harbour = Harbour::new(3);
        while harbour.pages().is_empty() {
            let offer = harbour.offer().into_iter();
            let mut all = offer.flat_map(|thing| (0..7).map(move |spot| (thing, spot)));
            let shows = |(thing, spot): &(usize, usize)| {
                let made = harbour.would(*thing, *spot);
                made.scene.is_some()
            };
            let (thing, spot) = all.find(shows).unwrap_or((harbour.offer()[0], 0));
            harbour.put(thing, spot).unwrap();
            harbour.next_day().unwrap();
        }
        let typeface = include_bytes!("../fonts/WorldText-400.ttf");
        let page = &harbour.pages()[0];
        let film = Film::new(page, Tongue::English, typeface.as_slice(), 240).unwrap();
        let (high, count) = (film.high(), film.count);
        let file = film.finish().unwrap();
        assert!(file.len() < 1_000_000, "{}", file.len());
        let mut asked = gif::DecodeOptions::new();
        asked.set_color_output(gif::ColorOutput::RGBA);
        let mut read = asked.read_info(file.as_slice()).unwrap();
        assert_eq!((read.width(), u32::from(read.height())), (240, high));
        let mut pictures = 0;
        while let Some(frame) = read.read_next_frame().unwrap() {
            // The first is whole; the rest only change it.
            let whole = frame.buffer.chunks(4).all(|dot| dot[3] == 255);
            assert!(whole || pictures > 0);
            pictures += 1;
        }
        assert!(pictures == count && count > 10, "{pictures} of {count}");
    }
}
