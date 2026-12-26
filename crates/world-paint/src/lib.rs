//! A picture as a list of strokes. Drawing code asks a [`Pen`] for shapes
//! and gets back [`Op`]s in the picture's own coordinates; a window paints
//! them with its GPU, and [`raster`] paints the same list on the CPU, for
//! the layers that stand still, for photographs, and for tests that have
//! no window.

#![forbid(unsafe_code)]

mod colour;
mod path;
pub mod raster;

pub use colour::{hex, mix, Colour, Paint};
pub use path::{Path, Seg};

/// One thing drawn. Coordinates are the picture's, after every turn and
/// scale the pen was under.
#[derive(Clone, Debug)]
pub enum Op {
    Fill {
        path: Path,
        paint: Paint,
    },
    Stroke {
        path: Path,
        width: f32,
        colour: Colour,
    },
    /// Light: `colour` at the middle, nothing at the rim.
    Glow {
        x: f32,
        y: f32,
        r: f32,
        colour: Colour,
    },
    /// Words, centred on `x` with their baseline at `y`. The rasteriser
    /// has no type and leaves them out.
    Text {
        x: f32,
        y: f32,
        size: f32,
        bold: bool,
        colour: Colour,
        text: String,
    },
}

pub type P = (f32, f32);

/// Draws in a frame of its own that can be moved, turned and scaled.
#[derive(Clone, Debug)]
pub struct Pen {
    m: [f32; 6],
    held: Vec<([f32; 6], f32)>,
    alpha: f32,
    wash: Option<(Colour, f32)>,
    pub ops: Vec<Op>,
}

impl Default for Pen {
    fn default() -> Self {
        Self::new()
    }
}

impl Pen {
    pub fn new() -> Self {
        Self {
            m: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
            held: Vec::new(),
            alpha: 1.0,
            wash: None,
            ops: Vec::new(),
        }
    }

    /// Draws `inside` in a frame moved to `at`; the frame ends with it.
    pub fn at(&mut self, at: P, inside: impl FnOnce(&mut Self)) {
        self.held.push((self.m, self.alpha));
        self.shift(at.0, at.1);
        inside(self);
        (self.m, self.alpha) = self.held.pop().expect("held above");
    }

    pub fn shift(&mut self, x: f32, y: f32) {
        let [a, b, c, d, e, f] = self.m;
        self.m = [a, b, c, d, a * x + c * y + e, b * x + d * y + f];
    }

    pub fn turn(&mut self, angle: f32) {
        let (s, k) = angle.sin_cos();
        let [a, b, c, d, e, f] = self.m;
        self.m = [
            a * k + c * s,
            b * k + d * s,
            c * k - a * s,
            d * k - b * s,
            e,
            f,
        ];
    }

    pub fn scale(&mut self, x: f32, y: f32) {
        let [a, b, c, d, e, f] = self.m;
        self.m = [a * x, b * x, c * y, d * y, e, f];
    }

    /// Fades what is drawn until the frame ends.
    pub fn fade(&mut self, alpha: f32) {
        self.alpha *= alpha.clamp(0.0, 1.0);
    }

    /// Puts every colour drawn from here on in this much of a coloured
    /// light: what a figure stands in at night.
    pub fn wash(&mut self, wash: Option<(Colour, f32)>) {
        self.wash = wash;
    }

    /// Where a point of this frame is in the picture.
    pub fn map(&self, (x, y): P) -> P {
        let [a, b, c, d, e, f] = self.m;
        (a * x + c * y + e, b * x + d * y + f)
    }

    fn tone(&self, colour: Colour) -> Colour {
        let washed = match self.wash {
            Some((over, much)) => {
                let under = Colour {
                    r: colour.r * over.r,
                    g: colour.g * over.g,
                    b: colour.b * over.b,
                    a: colour.a,
                };
                mix(colour, under, much)
            }
            None => colour,
        };
        washed.fade(self.alpha)
    }

    pub fn fill(&mut self, path: Path, paint: impl Into<Paint>) {
        let paint = match paint.into() {
            Paint::Flat(colour) => Paint::Flat(self.tone(colour)),
            Paint::Run { from, to, way } => {
                let [a, b, c, d, ..] = self.m;
                let (x, y) = (a * way.0 + c * way.1, b * way.0 + d * way.1);
                let long = x.hypot(y).max(1e-6);
                Paint::Run {
                    from: self.tone(from),
                    to: self.tone(to),
                    way: (x / long, y / long),
                }
            }
        };
        let path = path.mapped(|p| self.map(p));
        self.ops.push(Op::Fill { path, paint });
    }

    pub fn stroke(&mut self, path: Path, width: f32, colour: Colour) {
        let [a, b, c, d, ..] = self.m;
        let by = (a * d - b * c).abs().sqrt();
        self.ops.push(Op::Stroke {
            path: path.mapped(|p| self.map(p)),
            width: width * by,
            colour: self.tone(colour),
        });
    }

    pub fn poly(&mut self, points: &[P], paint: impl Into<Paint>) {
        self.fill(Path::polygon(points), paint);
    }

    pub fn oval(&mut self, x: f32, y: f32, rx: f32, ry: f32, paint: impl Into<Paint>) {
        self.fill(Path::oval(x, y, rx, ry, 0.0), paint);
    }

    pub fn oval_at(&mut self, (x, y): P, rx: f32, ry: f32, turn: f32, paint: impl Into<Paint>) {
        self.fill(Path::oval(x, y, rx, ry, turn), paint);
    }

    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, paint: impl Into<Paint>) {
        self.poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], paint);
    }

    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, paint: impl Into<Paint>) {
        self.fill(Path::rounded(x, y, w, h, r), paint);
    }

    /// Straight lines through `points`, round at the ends and corners.
    pub fn line(&mut self, points: &[P], width: f32, colour: Colour) {
        self.stroke(Path::open(points), width, colour);
    }

    /// A curve from one point to another, pulled toward `by`.
    pub fn bend(&mut self, from: P, by: P, to: P, width: f32, colour: Colour) {
        self.stroke(Path::from(from).quad(by, to), width, colour);
    }

    pub fn ring(&mut self, x: f32, y: f32, rx: f32, ry: f32, width: f32, colour: Colour) {
        self.stroke(Path::oval(x, y, rx, ry, 0.0), width, colour);
    }

    pub fn glow(&mut self, x: f32, y: f32, r: f32, colour: Colour) {
        let (x, y) = self.map((x, y));
        let [a, b, c, d, ..] = self.m;
        let by = (a * d - b * c).abs().sqrt();
        self.ops.push(Op::Glow {
            x,
            y,
            r: r * by,
            colour: colour.fade(self.alpha),
        });
    }

    pub fn text(&mut self, (x, y): P, size: f32, bold: bool, colour: Colour, text: &str) {
        let (x, y) = self.map((x, y));
        self.ops.push(Op::Text {
            x,
            y,
            size,
            bold,
            colour: colour.fade(self.alpha),
            text: text.to_owned(),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_moves_turns_and_ends() {
        let mut pen = Pen::new();
        pen.at((10.0, 20.0), |pen| {
            pen.turn(std::f32::consts::FRAC_PI_2);
            pen.scale(2.0, 2.0);
            let (x, y) = pen.map((3.0, 0.0));
            assert!((x - 10.0).abs() < 1e-3 && (y - 26.0).abs() < 1e-3);
        });
        assert_eq!(pen.map((3.0, 4.0)), (3.0, 4.0));
    }

    #[test]
    fn a_picture_is_the_same_every_time_it_is_drawn() {
        let mut pen = Pen::new();
        pen.rect(
            0.0,
            0.0,
            40.0,
            40.0,
            Paint::down(hex(0xffffff), hex(0x000000)),
        );
        pen.oval(20.0, 20.0, 10.0, 6.0, hex(0xc14b3b));
        pen.glow(20.0, 20.0, 18.0, hex(0xffc464));
        let draw = || raster::draw(&pen.ops, 40, 40, 1.0, (0.0, 0.0));
        assert_eq!(draw().data(), draw().data());
        // Light at the top, dark at the foot.
        let shown = draw();
        assert!(shown.pixel(1, 1).unwrap().red() > 230);
        assert!(shown.pixel(1, 38).unwrap().red() < 30);
    }
}
