//! A walkway's detour holds memory in proportion to the router's search rectangle, at a few dozen
//! bytes a cell. One test in its own binary, because the allocation counter is process-wide.

use cairn_lang_core::block_array::{Footprint, lower_to_block_array};
use cairn_lang_core::{lower, parse, resolve};
use peak_alloc::PeakAlloc;

// A local `GlobalAlloc` would need `unsafe`, which the workspace forbids here.
#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

/// Three huts on an L whose elbow stands in the way of the strip joining its two ends, `gap`
/// cells apart along each arm.
fn elbow(gap: u32) -> String {
    format!(
        "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @cobblestone\n\n\
         def hut size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n  \
         door id=d side=front at=center\n\n\
         site s:\n  place id=a use=hut theme=t at=origin\n  \
         place id=b use=hut theme=t east_of=a gap={gap}\n  \
         place id=c use=hut theme=t north_of=b gap={gap}\n  \
         connect a.d to c.d path=@stone\n"
    )
}

/// The most bytes lowering `source` holds live at once beyond what it returns, and the footprint
/// of the one walkway it lays.
fn working_peak(source: &str) -> (usize, Footprint) {
    let module = parse(source).expect("the site parses");
    let intent = lower(&module);
    let resolution = resolve(&intent, None);
    ALLOCATOR.reset_peak_usage();
    let before = ALLOCATOR.current_usage();
    let ir = lower_to_block_array(&intent, &resolution, None);
    let returned = ALLOCATOR.current_usage() - before;
    let peak = ALLOCATOR.peak_usage() - before;
    let codes: Vec<_> = ir.diagnostics.iter().map(|d| d.code).collect();
    assert_eq!(codes, [], "the detour is laid without a finding");
    let footprints: Vec<Footprint> = ir.walkways.values().map(|w| w.footprint).collect();
    let [footprint] = footprints[..] else {
        panic!("the site lays one walkway, not {footprints:?}");
    };
    (peak - returned, footprint)
}

/// The most the router may hold per cell of its search rectangle, under 200 MB at its cap.
const BYTES_PER_CELL: usize = 48;

#[test]
fn a_detour_holds_a_few_dozen_bytes_a_cell_of_its_search_rectangle() {
    let (short, long) = (100, 400);
    let (short_peak, short_walkway) = working_peak(&elbow(short));
    let (long_peak, long_walkway) = working_peak(&elbow(long));
    // The strip rounds the elbow, so its box is the rectangle less the router's margin.
    let rect = |Footprint { x, z }: Footprint| (x as usize + 2) * (z as usize + 2);
    let grown = rect(long_walkway) - rect(short_walkway);
    assert!(
        long_peak <= short_peak + BYTES_PER_CELL * grown,
        "the peak grew from {short_peak} to {long_peak} bytes for {grown} more cells of the \
         search rectangle",
    );
}
