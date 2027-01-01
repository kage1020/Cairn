//! `spec/redstone` "Place-and-route": the blocks that give power in a built struct, the members
//! that lay them, and the cells their power reaches.

use std::collections::HashMap;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockArray, BlockState, Dims, ResolvedMember, TargetRegistry};
use cairn_lang_core::error::Span;
use cairn_lang_core::intent::SENSOR_HOSTS;

use crate::spread::{self, Cell, Giver, Spread, beside, state_at, toward};

/// The sensor member that holds a cell.
#[derive(Debug, Clone, Copy)]
pub(crate) struct SensorCell<'a> {
    pub(crate) keyword: &'a str,
    pub(crate) span: &'a Span,
}

/// How a block's power reaches a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Reach {
    /// The block gives it power.
    Beside,
    /// A block beside it that the block powers through gives it power.
    ThroughBlock,
}

/// What gives power in a built struct: each sensor member's cells by its keyword, any other cell
/// by its block, `registry` saying what the blocks around a dust are to the rules joining it.
pub(crate) struct Givers<'a> {
    array: &'a BlockArray,
    edition: Edition,
    registry: Option<&'a dyn TargetRegistry>,
    resolved: &'a [ResolvedMember],
    sensors: HashMap<Cell, SensorCell<'a>>,
}

impl<'a> Givers<'a> {
    /// What gives power in `array`, which `resolved` lowered to.
    pub(crate) fn of(
        array: &'a BlockArray,
        resolved: &'a [ResolvedMember],
        edition: Edition,
        registry: Option<&'a dyn TargetRegistry>,
    ) -> Self {
        let sensors = resolved
            .iter()
            .filter(|member| SENSOR_HOSTS.contains(&member.role.as_str()))
            .flat_map(|member| {
                let sensor = SensorCell {
                    keyword: member.role.as_str(),
                    span: &member.span,
                };
                component_blocks(member).map(move |(_, cell)| (cell, sensor))
            })
            .collect();
        Self {
            array,
            edition,
            registry,
            resolved,
            sensors,
        }
    }

    /// The extents of the struct.
    pub(crate) fn dims(&self) -> Dims {
        self.array.dims
    }

    /// The sensor member that holds `cell`, if one does.
    pub(crate) fn sensor(&self, cell: Cell) -> Option<SensorCell<'a>> {
        self.sensors.get(&cell).copied()
    }

    /// Where the block at `cell` sends power, or `None` when it gives none.
    pub(crate) fn spread(&self, cell: Cell) -> Option<Spread> {
        let state = state_at(self.array, cell)?;
        if let Some(sensor) = self.sensor(cell) {
            return spread::of_sensor(sensor.keyword, state);
        }
        Some(match spread::of_block(self.edition, state)? {
            Giver::Settled(spread) => spread,
            Giver::Dust { dot } => {
                spread::of_dust(self.array, cell, self.edition, dot, self.registry)
            }
        })
    }

    /// The line of the member that lays the block at `cell`: the sensor that holds the cell, else
    /// the last member to lay that block there.
    pub(crate) fn laid_by(&self, cell: Cell) -> Option<&'a Span> {
        match self.sensor(cell) {
            Some(sensor) => Some(sensor.span),
            None => laid_by(self.resolved, state_at(self.array, cell)?, cell),
        }
    }

    /// How the power of the block at `source` reaches a cell that `enters(from, to)` says takes
    /// power from the cell beside it, a block passing power on where `passes` says so; `None` when
    /// it reaches none.
    pub(crate) fn reach(
        &self,
        source: Cell,
        enters: impl Fn(Cell, Cell) -> bool,
        passes: impl Fn(Cell) -> bool,
    ) -> Option<Reach> {
        let dims = self.array.dims;
        let spread = self.spread(source)?;
        if toward(source, spread.gives, dims).any(|cell| enters(source, cell)) {
            return Some(Reach::Beside);
        }
        toward(source, spread.through, dims)
            .filter(|&block| passes(block))
            .any(|block| {
                beside(block, dims)
                    .into_iter()
                    .any(|cell| enters(block, cell))
            })
            .then_some(Reach::ThroughBlock)
    }

    /// Each cell a block whose power reaches one of `cells` may stand in: those within two steps.
    pub(crate) fn near(&self, cells: &[Cell]) -> Vec<Cell> {
        let dims = self.array.dims;
        let mut near: Vec<Cell> = cells
            .iter()
            .flat_map(|&cell| beside(cell, dims))
            .flat_map(|next| beside(next, dims).into_iter().chain([next]))
            .collect();
        near.sort_unstable();
        near.dedup();
        near
    }
}

/// Each block `member` holds in the box its line declares, with its cell: a component's own
/// cells, without the frame a theme lays round a door (`spec/materials-themes` "Selector
/// bindings").
pub(crate) fn component_blocks(
    member: &ResolvedMember,
) -> impl Iterator<Item = (&BlockState, Cell)> + '_ {
    let declared = member.geometry.declared_bbox;
    let (low, high) = (declared.min(), declared.max());
    member.resolved_state.iter().flat_map(move |block| {
        block
            .cells()
            .filter(move |&(x, y, z)| {
                (low.0..=high.0).contains(&x)
                    && (low.1..=high.1).contains(&y)
                    && (low.2..=high.2).contains(&z)
            })
            .map(move |cell| (&block.state, cell))
    })
}

/// The line of the last member of `resolved` that lays `block` at `cell`.
pub(crate) fn laid_by<'a>(
    resolved: &'a [ResolvedMember],
    block: &BlockState,
    cell: Cell,
) -> Option<&'a Span> {
    resolved
        .iter()
        .rev()
        .find(|member| {
            member
                .resolved_state
                .iter()
                .any(|laid| laid.state == *block && laid.cells().any(|at| at == cell))
        })
        .map(|member| &member.span)
}
