//! Lowering a body of connecting blocks holds no more memory per cell, beyond what it returns, than
//! a body of stone. One test in its own binary, because the allocation counter is process-wide.

use cairn_lang_core::block_array::{BlockArrayIr, lower_to_block_array};
use cairn_lang_core::{Edition, lower, parse, resolve};
use cairn_lang_formats::registry::builtin_pack;
use peak_alloc::PeakAlloc;

// A local `GlobalAlloc` would need `unsafe`, which the workspace forbids here.
#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

/// The side of the body's square footprint, which a taller body keeps.
const SIDE: u32 = 16;

/// A body of `block` `height + 1` rows tall: walls `height` rows tall, and every cell from the
/// second row to row `height` filled.
fn body(block: &str, height: u32) -> String {
    let top = SIDE - 1;
    format!(
        "theme t:\n  slot p -> @{block}\n\nstruct s size={SIDE}x{SIDE}\n  walls mat_slot=p \
         height={height}\n  fill from=0,1,0 to={top},{height},{top} mat_slot=p\n"
    )
}

/// The most bytes lowering `source` for `edition` at the latest version the pack maps holds live
/// at once beyond what it returns, and what it returns.
fn working_peak(source: &str, edition: Edition) -> (usize, BlockArrayIr) {
    let module = parse(source).expect("the body parses");
    let intent = lower(&module);
    let resolution = resolve(&intent, Some(edition));
    let pack = builtin_pack(edition);
    let registry = pack.view(Some(&pack.data_versions().latest));
    ALLOCATOR.reset_peak_usage();
    let before = ALLOCATOR.current_usage();
    let ir = lower_to_block_array(&intent, &resolution, Some(&registry));
    let returned = ALLOCATOR.current_usage() - before;
    let peak = ALLOCATOR.peak_usage() - before;
    assert_eq!(ir.diagnostics, []);
    assert_eq!(ir.structures.len(), 1);
    (peak - returned, ir)
}

/// Whether the lowering derived a connection state for any block of `ir`.
fn derived_any(ir: &BlockArrayIr) -> bool {
    ir.structures
        .values()
        .any(|array| array.derived.iter().any(|keys| !keys.is_empty()))
}

/// Headroom between two bodies' growth, under a byte per cell the taller body adds.
const SLACK: usize = 16 * 1024;

#[test]
fn lowering_connecting_blocks_holds_no_more_memory_per_cell_than_stone() {
    let (short, tall) = (8, 128);
    let grown = (SIDE * SIDE * (tall - short)) as usize;
    for edition in [Edition::Java, Edition::Bedrock] {
        // Each body's growth, and whether both lowerings derived a connection state.
        let growth = |block: &str| {
            let (short_peak, short_ir) = working_peak(&body(block, short), edition);
            let (tall_peak, tall_ir) = working_peak(&body(block, tall), edition);
            let derived = derived_any(&short_ir) && derived_any(&tall_ir);
            (tall_peak.saturating_sub(short_peak), derived)
        };
        // Control: the grid itself grows, or the harness cannot see a per-cell allocation.
        let (stone, stone_derived) = growth("stone");
        assert!(
            !stone_derived,
            "{edition:?} stone derives no connection state"
        );
        assert!(
            stone > grown,
            "{edition:?} stone: the working peak grew {stone} bytes for {grown} more cells, so the \
             harness cannot see a per-cell allocation",
        );
        for block in [
            "glass_pane",
            "oak_fence",
            "cobblestone_wall",
            "oak_fence_gate",
            // Facing north, chests pair along x and split their member's runs at every cell;
            // facing east they pair along z, leaving as few runs as stone.
            "chest[facing=east]",
            "redstone_wire",
        ] {
            let (connecting, derived) = growth(block);
            assert!(
                derived,
                "{edition:?} {block}: the lowering derived no connection state"
            );
            assert!(
                connecting <= stone + SLACK,
                "{edition:?} {block}: the working peak grew {connecting} bytes for {grown} more \
                 cells, against {stone} for stone",
            );
        }
    }
}
