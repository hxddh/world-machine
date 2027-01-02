use crate::P;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(P),
    Line(P),
    /// To the last point, pulled toward the first two.
    Curve(P, P, P),
    Close,
}

/// An outline.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path(pub Vec<Seg>);

/// How far a cubic's handles reach to draw a quarter of a circle.
const ROUND: f32 = 0.552_285;

impl Path {
    pub fn from(at: P) -> Self {
        Self(vec![Seg::Move(at)])
    }

    pub fn to(mut self, at: P) -> Self {
        self.0.push(Seg::Line(at));
        self
    }

    pub fn curve(mut self, a: P, b: P, to: P) -> Self {
        self.0.push(Seg::Curve(a, b, to));
        self
    }

    pub fn quad(self, by: P, to: P) -> Self {
        let (x, y) = self.end();
        let near = |a: f32, b: f32| a + (b - a) * 2.0 / 3.0;
        self.curve(
            (near(x, by.0), near(y, by.1)),
            (near(to.0, by.0), near(to.1, by.1)),
            to,
        )
    }

    pub fn close(mut self) -> Self {
        self.0.push(Seg::Close);
        self
    }

    fn end(&self) -> P {
        self.0
            .iter()
            .rev()
            .find_map(|seg| match *seg {
                Seg::Move(p) | Seg::Line(p) | Seg::Curve(_, _, p) => Some(p),
                Seg::Close => None,
            })
            .unwrap_or_default()
    }

    pub fn open(points: &[P]) -> Self {
        let mut path = Self::default();
        for (index, point) in points.iter().enumerate() {
            path.0.push(if index == 0 {
                Seg::Move(*point)
            } else {
                Seg::Line(*point)
            });
        }
        path
    }

    pub fn polygon(points: &[P]) -> Self {
        Self::open(points).close()
    }

    pub fn oval(x: f32, y: f32, rx: f32, ry: f32, turn: f32) -> Self {
        let (s, c) = turn.sin_cos();
        let (rx, ry) = (rx.max(0.01), ry.max(0.01));
        let at = |u: f32, v: f32| {
            let (u, v) = (u * rx, v * ry);
            (x + u * c - v * s, y + u * s + v * c)
        };
        Self::from(at(1.0, 0.0))
            .curve(at(1.0, ROUND), at(ROUND, 1.0), at(0.0, 1.0))
            .curve(at(-ROUND, 1.0), at(-1.0, ROUND), at(-1.0, 0.0))
            .curve(at(-1.0, -ROUND), at(-ROUND, -1.0), at(0.0, -1.0))
            .curve(at(ROUND, -1.0), at(1.0, -ROUND), at(1.0, 0.0))
            .close()
    }

    pub fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Self {
        let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
        let k = r * (1.0 - ROUND);
        let (right, foot) = (x + w, y + h);
        Self::from((x + r, y))
            .to((right - r, y))
            .curve((right - k, y), (right, y + k), (right, y + r))
            .to((right, foot - r))
            .curve((right, foot - k), (right - k, foot), (right - r, foot))
            .to((x + r, foot))
            .curve((x + k, foot), (x, foot - k), (x, foot - r))
            .to((x, y + r))
            .curve((x, y + k), (x + k, y), (x + r, y))
            .close()
    }

    pub fn mapped(&self, map: impl Fn(P) -> P) -> Self {
        Self(
            self.0
                .iter()
                .map(|seg| match *seg {
                    Seg::Move(p) => Seg::Move(map(p)),
                    Seg::Line(p) => Seg::Line(map(p)),
                    Seg::Curve(a, b, p) => Seg::Curve(map(a), map(b), map(p)),
                    Seg::Close => Seg::Close,
                })
                .collect(),
        )
    }

    /// What of it is above `y`: the rest is pressed flat against that line.
    pub fn above(&self, y: f32) -> Self {
        let mut out = Self::default();
        let mut start = (0.0, 0.0);
        let mut last = (0.0, 0.0);
        let press = |(px, py): P| (px, f32::min(py, y));
        for seg in &self.0 {
            match *seg {
                Seg::Move(p) => {
                    out.0.push(Seg::Move(press(p)));
                    start = p;
                    last = p;
                }
                Seg::Line(p) => {
                    for step in 1..=8 {
                        let u = step as f32 / 8.0;
                        let at = (last.0 + (p.0 - last.0) * u, last.1 + (p.1 - last.1) * u);
                        out.0.push(Seg::Line(press(at)));
                    }
                    last = p;
                }
                Seg::Curve(a, b, p) => {
                    for step in 1..=16 {
                        let u = step as f32 / 16.0;
                        let v = 1.0 - u;
                        let [k0, k1, k2, k3] =
                            [v * v * v, 3.0 * v * v * u, 3.0 * v * u * u, u * u * u];
                        let at = (
                            k0 * last.0 + k1 * a.0 + k2 * b.0 + k3 * p.0,
                            k0 * last.1 + k1 * a.1 + k2 * b.1 + k3 * p.1,
                        );
                        out.0.push(Seg::Line(press(at)));
                    }
                    last = p;
                }
                Seg::Close => {
                    if last != start {
                        for step in 1..=8 {
                            let u = step as f32 / 8.0;
                            let at = (
                                last.0 + (start.0 - last.0) * u,
                                last.1 + (start.1 - last.1) * u,
                            );
                            out.0.push(Seg::Line(press(at)));
                        }
                    }
                    last = start;
                    out.0.push(Seg::Close);
                }
            }
        }
        out
    }

    /// The box around every point and handle: left, top, right, foot.
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        let mut found = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        let mut take = |(x, y): P| {
            found = (
                found.0.min(x),
                found.1.min(y),
                found.2.max(x),
                found.3.max(y),
            );
        };
        for seg in &self.0 {
            match *seg {
                Seg::Move(p) | Seg::Line(p) => take(p),
                Seg::Curve(a, b, p) => {
                    take(a);
                    take(b);
                    take(p);
                }
                Seg::Close => {}
            }
        }
        found
    }
}
