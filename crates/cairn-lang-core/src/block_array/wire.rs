//! How redstone dust joins the blocks around it, read as the game's `RedStoneWireBlock` does
//! (`spec/blockstate` "Connections").

use super::joins::{Face, JoinKind, Joins};

/// How a redstone dust's side joins the block toward it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Wire {
    /// It joins nothing there.
    None,
    /// It runs into the block there, or down past it to dust a row lower.
    Side,
    /// It climbs the face of the block there to dust on top of it.
    Up,
}

impl Wire {
    /// The side a dust's state writes as `value`.
    #[must_use]
    pub fn from_value(value: &str) -> Option<Self> {
        Some(match value {
            "none" => Self::None,
            "side" => Self::Side,
            "up" => Self::Up,
            _ => return None,
        })
    }

    /// The value a dust's state writes for this side.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Side => "side",
            Self::Up => "up",
        }
    }
}

/// How dust joins the block toward `side`, with a block in the way of a diagonal taken to cut it;
/// `near` gives what stands a step `(dx, dy, dz)` from the dust, `None` where nothing does.
pub fn wire_toward(near: impl Fn((i32, i32, i32)) -> Option<Joins>, side: Face) -> Wire {
    let (dx, dy, dz) = side.step();
    let holds_dust = |step| near(step).is_some_and(|joins| joins.kind == Some(JoinKind::Dust));
    let beside = near((dx, dy, dz));
    let open_above = near(Face::Up.step()).is_none();
    let sturdy = beside.unwrap_or_default().sturdy;
    if open_above && sturdy.contains(Face::Up) && holds_dust((dx, dy + 1, dz)) {
        return if sturdy.contains(side.opposite()) {
            Wire::Up
        } else {
            Wire::Side
        };
    }
    let joins_it = beside.is_some_and(|beside| {
        beside.kind == Some(JoinKind::Dust) || beside.dust.contains(side.opposite())
    });
    if joins_it || (beside.is_none() && holds_dust((dx, dy - 1, dz))) {
        Wire::Side
    } else {
        Wire::None
    }
}

/// A dust's sides per [`Face::SIDES`], `wires`, with both sides of one axis joined where it joins
/// neither side of the other, so a lone dust is a cross and one joined once runs straight through.
#[must_use]
pub fn spread_wires(mut wires: [Wire; 4]) -> [Wire; 4] {
    let [north, east, south, west] = wires.map(|wire| wire != Wire::None);
    let (across, along) = (!north && !south, !east && !west);
    for (i, wire) in wires.iter_mut().enumerate() {
        let east_west = i % 2 == 1;
        if *wire == Wire::None && (if east_west { across } else { along }) {
            *wire = Wire::Side;
        }
    }
    wires
}
