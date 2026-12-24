//! The seasons, and what lies on the ground in them.

/// The season a World's calendar is in.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    /// The season as the index `Scenery::in_season` takes.
    pub fn index(self) -> u64 {
        match self {
            Self::Spring => 0,
            Self::Summer => 1,
            Self::Autumn => 2,
            Self::Winter => 3,
        }
    }

    pub fn from_index(index: u64) -> Self {
        match index % 4 {
            0 => Self::Spring,
            1 => Self::Summer,
            2 => Self::Autumn,
            _ => Self::Winter,
        }
    }
}

/// What covers the ground in a season.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GroundCover {
    Blossom,
    Leaves,
    Snow,
    Frost,
    /// Red dust drifted over everything, as in a Mars dust season.
    Dust,
}
