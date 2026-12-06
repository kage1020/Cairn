use cairn_lang_core::Edition;
use cairn_lang_core::block_array::Face;
use strum::IntoEnumIterator;

use super::*;
use crate::edition_netlist_ir::EditionCell;
use crate::fixtures::{self, EXAMPLES, example};
use crate::geometry::Rotation;
use crate::legalize::{Built, built};
use crate::part::RepeaterDelay;
use crate::placement_ir::TileKind;
use crate::tile::cell_template;

fn v(x: i32, y: i32, z: i32) -> Voxel {
    Voxel::new(x, y, z)
}

/// A floor of blocks at `y = 0` under `x` and `z` from 0 to 9, and `parts` on it.
fn world(parts: &[(Voxel, Part)], seeds: &[(Voxel, bool)]) -> Sim {
    let mut all: Vec<(Voxel, Part)> = parts.to_vec();
    for x in 0..10 {
        for z in 0..10 {
            all.push((v(x, 0, z), Part::Block));
        }
    }
    let mut sim = Sim::new(all, seeds.iter().copied(), Order::Forward);
    assert!(sim.settle(32));
    sim
}

fn dust_row(from: i32, to: i32, z: i32) -> Vec<(Voxel, Part)> {
    (from..=to).map(|x| (v(x, 1, z), Part::Dust)).collect()
}

/// Dust loses one level a block, and a source over it drives it at its own level.
#[test]
fn dust_loses_a_level_each_block_from_its_source() {
    let mut sim = world(&dust_row(0, 9, 5), &[]);
    sim.set_input(v(0, 2, 5), 15);
    let levels: Vec<u8> = (0..10).map(|x| sim.power(v(x, 1, 5))).collect();
    assert_eq!(levels, [15, 14, 13, 12, 11, 10, 9, 8, 7, 6]);
}

/// Dust climbing onto a block links unless a block over the lower dust cuts it.
#[test]
fn a_block_over_the_lower_dust_cuts_a_climb() {
    let climb = [
        (v(1, 1, 5), Part::Dust),
        (v(2, 1, 5), Part::Block),
        (v(2, 2, 5), Part::Dust),
    ];
    let mut sim = world(&climb, &[]);
    sim.set_input(v(1, 2, 5), 15);
    assert_eq!(sim.power(v(2, 2, 5)), 14);

    let mut cut = climb.to_vec();
    cut.push((v(0, 1, 5), Part::Dust));
    cut.push((v(1, 2, 5), Part::Block));
    let mut sim = world(&cut, &[]);
    sim.set_input(v(0, 2, 5), 15);
    assert_eq!(sim.power(v(1, 1, 5)), 14);
    assert_eq!(sim.power(v(2, 2, 5)), 0);
}

/// Dust joined on one side runs on through the other, and powers the block it points into.
#[test]
fn dust_joined_on_one_side_points_on_into_the_block_past_it() {
    let parts = [
        (v(1, 1, 5), Part::Dust),
        (v(2, 1, 5), Part::Dust),
        (v(3, 1, 5), Part::Block),
        (v(4, 1, 5), Part::Torch { facing: Face::East }),
    ];
    let mut sim = world(&parts, &[]);
    assert_eq!(
        sim.sides(v(2, 1, 5)),
        [
            Connection::Side,
            Connection::None,
            Connection::Side,
            Connection::None
        ]
    );
    assert!(sim.is_on(v(4, 1, 5)));
    sim.set_input(v(1, 2, 5), 15);
    sim.step();
    assert!(!sim.is_on(v(4, 1, 5)));
}

/// Dust beside a block it does not point into leaves the block unpowered.
#[test]
fn dust_running_past_a_block_leaves_it_unpowered() {
    let mut parts = dust_row(1, 5, 5);
    parts.push((v(3, 1, 6), Part::Block));
    parts.push((
        v(3, 1, 7),
        Part::Torch {
            facing: Face::South,
        },
    ));
    let mut sim = world(&parts, &[]);
    sim.set_input(v(1, 2, 5), 15);
    assert!(sim.settle(8));
    assert!(sim.is_on(v(3, 1, 7)));
}

/// A repeater turned on stays on for its delay however short its input.
#[test]
fn a_repeater_stretches_a_short_pulse_to_its_delay() {
    let parts = [
        (v(1, 1, 5), Part::Dust),
        (
            v(2, 1, 5),
            Part::Repeater {
                facing: Face::East,
                delay: RepeaterDelay::new(3),
            },
        ),
        (v(3, 1, 5), Part::Dust),
    ];
    let mut sim = world(&parts, &[]);
    sim.set_input(v(1, 2, 5), 15);
    sim.step();
    sim.set_input(v(1, 2, 5), 0);
    let trace: Vec<u8> = (0..8)
        .map(|_| {
            sim.step();
            sim.power(v(3, 1, 5))
        })
        .collect();
    assert_eq!(trace, [0, 15, 15, 15, 0, 0, 0, 0]);
}

/// A repeater driven into another's side locks it, and it holds its output.
#[test]
fn a_repeater_driven_into_from_the_side_holds_its_output() {
    let parts = [
        (v(1, 1, 5), Part::Dust),
        (
            v(2, 1, 5),
            Part::Repeater {
                facing: Face::East,
                delay: RepeaterDelay::ONE,
            },
        ),
        (v(3, 1, 5), Part::Dust),
        (v(2, 1, 3), Part::Dust),
        (
            v(2, 1, 4),
            Part::Repeater {
                facing: Face::South,
                delay: RepeaterDelay::ONE,
            },
        ),
    ];
    let mut sim = world(&parts, &[]);
    sim.set_input(v(1, 2, 5), 15);
    assert!(sim.settle(4));
    assert_eq!(sim.power(v(3, 1, 5)), 15);
    sim.set_input(v(2, 2, 3), 15);
    assert!(sim.settle(4));
    assert!(sim.is_locked(v(2, 1, 5)));
    sim.set_input(v(1, 2, 5), 0);
    assert!(sim.settle(4));
    assert_eq!(sim.power(v(3, 1, 5)), 15);
    sim.set_input(v(2, 2, 3), 0);
    assert!(sim.settle(4));
    assert_eq!(sim.power(v(3, 1, 5)), 0);
}

/// A comparator in subtract mode outputs its rear less its side.
#[test]
fn a_subtracting_comparator_takes_its_side_from_its_rear() {
    let parts = [
        (v(1, 1, 5), Part::Dust),
        (
            v(2, 1, 5),
            Part::Comparator {
                facing: Face::East,
                subtract: true,
            },
        ),
        (v(3, 1, 5), Part::Dust),
        (v(2, 1, 6), Part::Dust),
    ];
    let mut sim = world(&parts, &[]);
    sim.set_input(v(1, 2, 5), 12);
    sim.set_input(v(2, 2, 6), 5);
    assert!(sim.settle(4));
    assert_eq!(sim.output(v(2, 1, 5)), 7);
    assert_eq!(sim.power(v(3, 1, 5)), 7);
    sim.set_input(v(2, 2, 6), 13);
    assert!(sim.settle(4));
    assert_eq!(sim.power(v(3, 1, 5)), 0);
}

/// A lit torch powers the block over it, which drives dust on it at full strength.
#[test]
fn a_torch_powers_the_block_over_it_whole() {
    let parts = [
        (v(1, 1, 5), Part::Block),
        (v(2, 1, 5), Part::Torch { facing: Face::East }),
        (v(2, 2, 5), Part::Block),
        (v(2, 3, 5), Part::Dust),
    ];
    let mut sim = world(&parts, &[]);
    assert_eq!(sim.power(v(2, 3, 5)), 15);
    sim.set_input(v(1, 2, 5), 15);
    assert!(sim.settle(4));
    assert!(!sim.is_on(v(2, 1, 5)));
    assert_eq!(sim.power(v(2, 3, 5)), 0);
}

/// A torch turned off by dust whose source is far from it unpowers, on the tick it goes out, the
/// dust two steps from it on a block beside the block over it.
#[test]
fn a_torch_turned_off_unpowers_dust_beside_the_block_over_it_on_its_tick() {
    let mut parts = dust_row(0, 5, 5);
    parts.extend([
        (v(6, 1, 5), Part::Block),
        (v(7, 1, 5), Part::Torch { facing: Face::East }),
        (v(7, 2, 5), Part::Block),
        (v(8, 1, 5), Part::Block),
        (v(8, 2, 5), Part::Dust),
    ]);
    let mut sim = world(&parts, &[]);
    let start = sim.now;
    let state = |sim: &Sim| {
        (
            sim.now - start,
            sim.is_on(v(7, 1, 5)),
            sim.power(v(8, 2, 5)),
        )
    };
    sim.set_input(v(0, 2, 5), 15);
    let mut trace = vec![state(&sim)];
    while !sim.is_settled() {
        sim.step();
        trace.push(state(&sim));
    }
    assert_eq!(trace, [(0, true, 15), (1, false, 0)]);
}

/// A torch whose dust runs back round into the block it hangs on turns itself off a tick after it
/// lights, so the circuit never rests.
#[test]
fn a_torch_that_powers_its_own_block_never_rests() {
    let mut parts = vec![
        (v(3, 1, 5), Part::Block),
        (v(4, 1, 5), Part::Torch { facing: Face::East }),
    ];
    for at in [
        v(5, 1, 5),
        v(5, 1, 6),
        v(5, 1, 7),
        v(4, 1, 7),
        v(3, 1, 7),
        v(2, 1, 7),
        v(1, 1, 7),
        v(1, 1, 6),
        v(1, 1, 5),
        v(2, 1, 5),
    ] {
        parts.push((at, Part::Dust));
    }
    for x in 0..10 {
        for z in 0..10 {
            parts.push((v(x, 0, z), Part::Block));
        }
    }
    let mut sim = Sim::new(parts, [], Order::Forward);
    let ticks = sim.rest_ticks();
    assert!(!sim.settle(ticks));
}

/// Runs `sim`'s next tick the exhaustive way: each component checked for a tick due now, and after
/// each part due, every dust repowered if the part changed and every component offered a tick.
fn step_exhaustively(sim: &mut Sim) {
    sim.now += 1;
    sim.agenda.remove(&sim.now);
    let board = Arc::clone(&sim.board);
    let mut due: Vec<usize> = board
        .components
        .iter()
        .copied()
        .filter(|&i| sim.pending[i] == Some(sim.now))
        .collect();
    if sim.order == Order::Reverse {
        due.reverse();
    }
    for i in due {
        sim.pending[i] = None;
        if sim.tick(i) {
            repower_everywhere(sim);
        }
        offer_every_component(sim);
    }
}

/// Sets the source at `voxel` to `level` the exhaustive way.
fn set_input_exhaustively(sim: &mut Sim, voxel: Voxel, level: u8) {
    if level == 0 {
        sim.inputs.remove(&voxel);
    } else {
        sim.inputs.insert(voxel, level.min(15));
    }
    repower_everywhere(sim);
    offer_every_component(sim);
}

/// Sets every dust's power from every source in the world at once, whatever wire it is on.
fn repower_everywhere(sim: &mut Sim) {
    let board = Arc::clone(&sim.board);
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); 16];
    for i in 0..board.parts.len() {
        if board.parts[i] != Part::Dust {
            continue;
        }
        let level = sim.dust_source(board.voxels[i]);
        sim.power[i] = level;
        if level > 0 {
            buckets[usize::from(level)].push(i);
        }
    }
    for level in (2..=15u8).rev() {
        while let Some(i) = buckets[usize::from(level)].pop() {
            if sim.power[i] != level {
                continue;
            }
            for &next in &board.links[i] {
                if sim.power[next] < level - 1 {
                    sim.power[next] = level - 1;
                    buckets[usize::from(level - 1)].push(next);
                }
            }
        }
    }
}

fn offer_every_component(sim: &mut Sim) {
    let board = Arc::clone(&sim.board);
    for &i in &board.components {
        sim.schedule(i);
    }
}

/// `sim` with every dust repowered and every component offered a tick the exhaustive way, from no
/// power and nothing pending.
fn exhaustive_twin(sim: &Sim) -> Sim {
    let mut twin = sim.clone();
    twin.power.fill(0);
    twin.pending.fill(None);
    twin.agenda.clear();
    repower_everywhere(&mut twin);
    offer_every_component(&mut twin);
    twin
}

/// A part's power, light and output, and the tick it has pending.
type PartState = (u8, bool, u8, Option<u32>);

/// Each part whose state in `sim` is not its state in `reference`, with the two.
fn parted(sim: &Sim, reference: &Sim) -> Vec<(Voxel, Part, PartState, PartState)> {
    let of = |sim: &Sim, i: usize| (sim.power[i], sim.on[i], sim.output[i], sim.pending[i]);
    (0..sim.board.parts.len())
        .filter(|&i| of(sim, i) != of(reference, i))
        .map(|i| {
            let board = &sim.board;
            (
                board.voxels[i],
                board.parts[i],
                of(sim, i),
                of(reference, i),
            )
        })
        .collect()
}

/// The components due on each tick, as `sim.pending` has them.
fn agenda_of_pending(sim: &Sim) -> BTreeMap<u32, Vec<usize>> {
    let mut agenda: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, due) in sim.pending.iter().enumerate() {
        if let Some(due) = due {
            agenda.entry(*due).or_default().push(i);
        }
    }
    agenda
}

/// Ticks `sim`, and `reference` the exhaustive way, until `sim` rests, failing on the first tick
/// they part on.
fn tick_alongside(sim: &mut Sim, reference: &mut Sim, run: &str) {
    for _ in 0..=sim.rest_ticks() {
        let mut agenda = sim.agenda.clone();
        for due in agenda.values_mut() {
            due.sort_unstable();
        }
        assert_eq!(agenda, agenda_of_pending(sim), "{run}, tick {}", sim.now);
        assert_eq!(parted(sim, reference), [], "{run}, tick {}", sim.now);
        if sim.is_settled() {
            return;
        }
        sim.step();
        step_exhaustively(reference);
    }
    panic!("{run} comes to rest");
}

/// Checks that the circuit of `parts` and `seeds`, from rest through every combination of the
/// sources over `pads` switched on and back off, runs tick for tick as its exhaustive twin, in
/// either order.
fn runs_as_its_exhaustive_twin(
    parts: &[(Voxel, Part)],
    seeds: &[(Voxel, bool)],
    pads: &[Voxel],
    run: &str,
) {
    for order in [Order::Forward, Order::Reverse] {
        let mut rest = Sim::new(parts.to_vec(), seeds.to_vec(), order);
        let mut reference = exhaustive_twin(&rest);
        let run = format!("{run} in {order:?}");
        tick_alongside(&mut rest, &mut reference, &format!("{run}, from rest"));
        for row in 1..1u32 << pads.len() {
            let (mut sim, mut reference) = (rest.clone(), reference.clone());
            let on: Vec<Voxel> = (0..pads.len())
                .filter(|bit| row >> bit & 1 == 1)
                .map(|bit| pads[bit])
                .collect();
            for &pad in &on {
                sim.set_input(pad, 15);
                set_input_exhaustively(&mut reference, pad, 15);
            }
            let run = format!("{run} with {on:?}");
            tick_alongside(&mut sim, &mut reference, &format!("{run} switched on"));
            for &pad in &on {
                sim.set_input(pad, 0);
                set_input_exhaustively(&mut reference, pad, 0);
            }
            tick_alongside(&mut sim, &mut reference, &format!("{run} switched off"));
        }
    }
}

/// Each example's circuit runs as its exhaustive twin with its pads switched.
#[test]
fn each_example_runs_as_it_does_with_every_part_reread_after_each_change() {
    for name in EXAMPLES {
        for edition in [Edition::Java, Edition::Bedrock] {
            let legalized = fixtures::legalized(&example(name), edition);
            for entry in &legalized.scopes {
                let Built { parts, seeds } = built(&entry.ir).expect("the example's circuit lays");
                let pads: Vec<Voxel> = entry
                    .ir
                    .tiles
                    .iter()
                    .filter(|tile| matches!(tile.kind, TileKind::Pad { .. }))
                    .map(|tile| tile.origin.up())
                    .collect();
                runs_as_its_exhaustive_twin(
                    &parts,
                    &seeds,
                    &pads,
                    &format!("{name} on {edition:?}"),
                );
            }
        }
    }
}

/// Each cell's tile, turned every way, runs as its exhaustive twin with its ports fed.
#[test]
fn each_cell_runs_as_it_does_with_every_part_reread_after_each_change() {
    let origin = v(12, 1, 12);
    for cell in EditionCell::iter() {
        let template = cell_template(cell);
        for rotation in Rotation::ALL {
            let Built { parts, seeds } = fixtures::bench(&template, rotation, origin);
            let feeds: Vec<Voxel> = template
                .ports
                .iter()
                .map(|port| rotation.place(origin, port.at).up())
                .collect();
            runs_as_its_exhaustive_twin(&parts, &seeds, &feeds, &format!("{cell:?} {rotation:?}"));
        }
    }
}
