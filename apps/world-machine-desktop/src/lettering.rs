//! Words as shapes, for the pictures the app makes: the window's own text
//! is drawn by the window.

use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};
use std::borrow::Cow;
use world_paint::{Colour, Path, Pen, Seg};

/// What may not begin a line, and what may not end one.
const CLOSES: &str = "，。、？！：；…”’」』）!?,.:;)ーっゃゅょッャュョァィゥェォぁぃぅぇぉ";
const OPENS: &str = "“‘「『（(";

pub struct Lettering(Cow<'static, [u8]>);

impl Lettering {
    /// The letters of a typeface's file.
    pub fn of(file: impl Into<Cow<'static, [u8]>>) -> Result<Self, String> {
        let file = file.into();
        FontRef::new(&file).map_err(|error| error.to_string())?;
        Ok(Self(file))
    }

    fn face(&self) -> FontRef<'_> {
        FontRef::new(&self.0).expect("it was read before")
    }

    /// How far across `words` go, `size` high.
    pub fn width(&self, words: &str, size: f32) -> f32 {
        let face = self.face();
        let (map, size) = (face.charmap(), Size::new(size));
        let wide = face.glyph_metrics(size, LocationRef::default());
        words
            .chars()
            .filter_map(|letter| wide.advance_width(map.map(letter)?))
            .sum()
    }

    /// `words` in lines no longer than `most`.
    pub fn lines(&self, words: &str, size: f32, most: f32) -> Vec<String> {
        let mut lines = vec![String::new()];
        for part in parts(words) {
            let line = lines.last_mut().expect("there is a line");
            let longer = format!("{line}{part}");
            if line.is_empty() || self.width(longer.trim_end(), size) <= most {
                *line = longer;
            } else {
                lines.push(part);
            }
        }
        for line in &mut lines {
            line.truncate(line.trim_end().len());
        }
        lines
    }

    /// Writes one line, standing on `y`, from `x`.
    pub fn write(&self, pen: &mut Pen, words: &str, size: f32, (x, y): (f32, f32), ink: Colour) {
        let face = self.face();
        let (map, glyphs) = (face.charmap(), face.outline_glyphs());
        let wide = face.glyph_metrics(Size::new(size), LocationRef::default());
        let mut at = x;
        for letter in words.chars() {
            let Some(glyph) = map.map(letter) else {
                continue;
            };
            if let Some(outline) = glyphs.get(glyph) {
                let mut trace = Trace {
                    path: Path::default(),
                    at: (at, y),
                    last: (at, y),
                };
                let how = DrawSettings::unhinted(Size::new(size), LocationRef::default());
                if outline.draw(how, &mut trace).is_ok() && !trace.path.0.is_empty() {
                    pen.fill(trace.path, ink);
                }
            }
            at += wide.advance_width(glyph).unwrap_or_default();
        }
    }
}

/// The least that stays together: a word and the space after it, or one
/// letter of a script written without spaces and the marks that belong to it.
fn parts(words: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut last = ' ';
    for letter in words.chars() {
        let joined = letter == ' '
            || CLOSES.contains(letter)
            || OPENS.contains(last)
            || (last == '’' && letter.is_ascii_alphabetic())
            || (last.is_ascii() && last != ' ' && letter.is_ascii());
        match parts.last_mut() {
            Some(part) if joined => part.push(letter),
            _ => parts.push(letter.into()),
        }
        last = letter;
    }
    parts
}

struct Trace {
    path: Path,
    at: (f32, f32),
    last: (f32, f32),
}

impl Trace {
    /// A typeface measures up from the line; a picture measures down.
    fn here(&self, x: f32, y: f32) -> (f32, f32) {
        (self.at.0 + x, self.at.1 - y)
    }
}

impl OutlinePen for Trace {
    fn move_to(&mut self, x: f32, y: f32) {
        self.last = self.here(x, y);
        self.path.0.push(Seg::Move(self.last));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.last = self.here(x, y);
        self.path.0.push(Seg::Line(self.last));
    }

    fn quad_to(&mut self, bend_x: f32, bend_y: f32, x: f32, y: f32) {
        let (from, bend, to) = (self.last, self.here(bend_x, bend_y), self.here(x, y));
        let near = |end: (f32, f32)| {
            let part = |a: f32, b: f32| a + (b - a) * 2.0 / 3.0;
            (part(end.0, bend.0), part(end.1, bend.1))
        };
        self.path.0.push(Seg::Curve(near(from), near(to), to));
        self.last = to;
    }

    fn curve_to(&mut self, ax: f32, ay: f32, bx: f32, by: f32, x: f32, y: f32) {
        let to = self.here(x, y);
        let (a, b) = (self.here(ax, ay), self.here(bx, by));
        self.path.0.push(Seg::Curve(a, b, to));
        self.last = to;
    }

    fn close(&mut self) {
        self.path.0.push(Seg::Close);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_paint::hex;

    #[test]
    fn words_stay_whole_and_marks_do_not_begin_a_line() {
        let file = include_bytes!("../fonts/WorldTextSC-400.ttf");
        let letters = Lettering::of(file.as_slice()).unwrap();
        let lines = letters.lines("他们说这首歌从来没听完过。", 20.0, 100.0);
        assert!(lines.len() > 2, "{lines:?}");
        assert_eq!(lines.concat(), "他们说这首歌从来没听完过。");
        assert!(lines.iter().all(|line| !line.starts_with('。')));
        let lines = letters.lines("Nobody started it, and then nobody left.", 20.0, 130.0);
        assert!(lines.len() > 2 && lines.iter().all(|line| letters.width(line, 20.0) <= 130.0));
        assert_eq!(lines.join(" "), "Nobody started it, and then nobody left.");
        let contracted = letters.lines("You’re not leaving the harbour.", 20.0, 85.0);
        assert!(
            contracted.iter().any(|line| line.contains("You’re")),
            "contraction must not split at curly apostrophe: {contracted:?}"
        );
        let mut pen = Pen::new();
        letters.write(&mut pen, "a 潮", 20.0, (5.0, 30.0), hex(0));
        assert_eq!(pen.ops.len(), 2, "a space has no shape");
    }
}
