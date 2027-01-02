//! The anchors a door's `at=` takes (`spec/syntax` "Selectors").

/// An anchor that names the column of a wall a door stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DoorAnchor {
    Center,
    /// The first column between the wall's corners, seen from outside.
    Left,
    /// The last column between them.
    Right,
}

impl DoorAnchor {
    /// The anchor `word` names, if any.
    pub(crate) fn from_word(word: &str) -> Option<Self> {
        match word {
            "center" => Some(Self::Center),
            "left" => Some(Self::Left),
            "right" => Some(Self::Right),
            _ => None,
        }
    }

    /// The column it names on a wall `length` long, counted from the wall's left end, or `None`
    /// where the wall has no column between its corners for an end anchor.
    pub(crate) fn column(self, length: u32) -> Option<u32> {
        match self {
            Self::Center => Some(length / 2),
            _ if length < 3 => None,
            Self::Left => Some(1),
            Self::Right => Some(length - 2),
        }
    }
}
