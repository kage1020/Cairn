//! A walkway's detour holds memory in proportion to the cells its search explores, at a few dozen
//! bytes a cell. Its own binary, because the allocation counter is process-wide.

use std::collections::BTreeSet;
use std::sync::Mutex;

use cairn_lang_core::block_array::{BlockArrayIr, lower_to_block_array};
use cairn_lang_core::{lower, parse, resolve};
use peak_alloc::PeakAlloc;

#[global_allocator]
static ALLOCATOR: PeakAlloc = PeakAlloc;

/// Held by each test throughout, so no other test allocates while one measures.
static MEASURING: Mutex<()> = Mutex::new(());

/// Three huts on an L whose elbow stands in the way of the strip joining its two ends, `gap`
/// cells apart along each arm, then `more` site rows.
fn elbow(gap: u32, more: &str) -> String {
    format!(
        "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @cobblestone\n\n\
         def hut size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n  \
         door id=d side=front at=center\n\n\
         site s:\n  place id=a use=hut theme=t at=origin\n  \
         place id=b use=hut theme=t east_of=a gap={gap}\n  \
         place id=c use=hut theme=t north_of=b gap={gap}\n  \
         connect a.d to c.d path=@stone\n{more}"
    )
}

/// The most bytes lowering `source` holds live at once beyond what it returns.
///
/// # Panics
///
/// When the lowering raises a finding, or lays anything but one strip that turns more than once,
/// which an L never does, so the router laid it.
fn working_peak(source: &str) -> usize {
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
    assert!(
        strip_runs(&ir) > 2,
        "the strip is an L, so the router never ran"
    );
    peak - returned
}

/// The straight runs of the one strip `ir` lays, along `x` and along `z`.
fn strip_runs(ir: &BlockArrayIr) -> usize {
    let keys: Vec<&str> = ir.walkways.keys().map(AsRef::as_ref).collect();
    let [key] = keys[..] else {
        panic!("the site lays one walkway, not {keys:?}");
    };
    let array = &ir.structures[key];
    let laid: Vec<(u32, u32)> = array
        .voxels
        .iter()
        .enumerate()
        .filter(|(_, slot)| array.palette.entries[usize::from(slot.0)].id == "minecraft:stone")
        .filter_map(|(index, _)| array.dims.position(index))
        .map(|(x, _, z)| (x, z))
        .collect();
    // A strip that only ever moves one way along each axis lays each run on its own row or column.
    let rows = |line: fn(&(u32, u32)) -> u32| {
        let mut seen = BTreeSet::new();
        let mut runs = BTreeSet::new();
        for cell in &laid {
            if !seen.insert(line(cell)) {
                runs.insert(line(cell));
            }
        }
        runs.len()
    };
    rows(|&(_, z)| z) + rows(|&(x, _)| x)
}

/// The most the router may hold per cell of its search rectangle, under 200 MB at its cap.
const BYTES_PER_CELL: usize = 48;

#[test]
fn a_detour_that_explores_its_whole_rectangle_holds_a_few_dozen_bytes_a_cell() {
    let _measuring = MEASURING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let (short, long) = (100, 400);
    let short_peak = working_peak(&elbow(short, ""));
    let long_peak = working_peak(&elbow(long, ""));
    // The box round the three huts and both ports, one cell wider on each side.
    let rect = |gap: u32| (gap as usize + 12) * (gap as usize + 13);
    let grown = rect(long) - rect(short);
    assert!(
        long_peak <= short_peak + BYTES_PER_CELL * grown,
        "the peak grew from {short_peak} to {long_peak} bytes for {grown} more cells of the \
         search rectangle",
    );
}

/// The most a detour round one small hut may hold beyond the same detour on a narrow plane.
const SHORT_DETOUR_BYTES: usize = 1 << 20;

#[test]
fn a_short_detour_holds_what_it_explores_however_wide_its_plane() {
    let _measuring = MEASURING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let narrow = working_peak(&elbow(4, ""));
    // Two far huts widen the walk plane to about 1,500 by 1,500 cells, under the router's cap.
    let wide = working_peak(&elbow(
        4,
        "  place id=e use=hut theme=t east_of=a gap=1500\n  \
         place id=n use=hut theme=t north_of=a gap=1500\n",
    ));
    assert!(
        wide <= narrow + SHORT_DETOUR_BYTES,
        "the peak grew from {narrow} to {wide} bytes for a plane that only grew wider",
    );
}
