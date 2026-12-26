/// Red, green, blue and how solid, each from 0 to 1, as a screen has them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Colour {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

/// `0xrrggbb`.
pub const fn hex(rgb: u32) -> Colour {
    Colour {
        r: ((rgb >> 16) & 255) as f32 / 255.0,
        g: ((rgb >> 8) & 255) as f32 / 255.0,
        b: (rgb & 255) as f32 / 255.0,
        a: 1.0,
    }
}

/// From `a` toward `b`.
pub fn mix(a: Colour, b: Colour, t: f32) -> Colour {
    let at = |a: f32, b: f32| a + (b - a) * t;
    Colour {
        r: at(a.r, b.r),
        g: at(a.g, b.g),
        b: at(a.b, b.b),
        a: at(a.a, b.a),
    }
}

impl Colour {
    pub fn fade(self, by: f32) -> Self {
        Self {
            a: self.a * by,
            ..self
        }
    }

    pub fn mix(self, other: Colour, t: f32) -> Self {
        mix(self, other, t)
    }
}

/// What a shape is filled with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paint {
    Flat(Colour),
    /// From one colour to another across the shape's box, along `way`.
    Run {
        from: Colour,
        to: Colour,
        way: (f32, f32),
    },
}

impl Paint {
    pub fn down(from: Colour, to: Colour) -> Self {
        Self::Run {
            from,
            to,
            way: (0.0, 1.0),
        }
    }

    pub fn across(from: Colour, to: Colour) -> Self {
        Self::Run {
            from,
            to,
            way: (1.0, 0.0),
        }
    }
}

impl From<Colour> for Paint {
    fn from(colour: Colour) -> Self {
        Self::Flat(colour)
    }
}
