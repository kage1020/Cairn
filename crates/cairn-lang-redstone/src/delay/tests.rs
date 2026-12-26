use cairn_lang_core::Edition;

use super::*;
use crate::fixtures::placed;
use crate::netlist_ir::PortName;
use crate::placement_ir::Wire;
use crate::routing::compile_routing;

/// A door opened off a plate across a 40-wide floor, on a wire that needs a repeater.
const LONG_WIRE: &str = "\
theme t:
  slot wall -> @oak_planks

struct pass size=40x6
  floor mat_slot=wall
  walls mat_slot=wall height=3
  door id=d side=front at=center
  pressure_plate id=p at=inside.front offset=1 y=0 -> sig.a
  door[id=d] opened_by=sig.a
  circuit region=floor void=3
";

fn routed(source: &str) -> ScopedCircuitLayout {
    let (placed, findings) = placed(source, Edition::Java);
    assert_eq!(findings, []);
    let out = compile_routing(&placed);
    assert_eq!(out.diagnostics, []);
    out.scoped
}

/// A second strand of dust beside each block of net `net`'s wire that `keep` keeps, which leaves
/// no such block joining only the two either side of it, so no repeater fits there.
fn strand_beside(routed: &mut ScopedCircuitLayout, net: usize, keep: impl Fn(Voxel) -> bool) {
    let layout = &mut routed.scopes[0].ir;
    let grid = Grid::of(layout).expect("the routed circuit lays");
    let wire = &layout.nets[net].wire;
    let strand: Vec<Voxel> =
        wire.dust
            .iter()
            .filter(|at| keep(**at))
            .filter_map(|at| {
                SIDES.into_iter().map(|face| at.step(face)).find(|beside| {
                    grid.get(*beside) == Some(Slot::Open) && !wire.air.contains(beside)
                })
            })
            .collect();
    layout.nets[net].wire.dust.extend(strand);
}

/// The net of `layout` feeding an input on `port`, and that input.
fn feeding(layout: &CircuitLayout, port: TilePort) -> (usize, NetSink) {
    layout
        .nets
        .iter()
        .enumerate()
        .find_map(|(net, circuit)| {
            let sink = circuit.sinks.iter().find(|sink| sink.port == port)?;
            Some((net, *sink))
        })
        .expect("a net feeds the port")
}

/// `E_ATTENUATION_LIMIT` at the tile `sink` stands for, with `message` after the scope.
fn refused(layout: &CircuitLayout, sink: NetSink, message: &str, fix: &str) -> Diagnostic {
    error_with_footer(
        DiagnosticCode::AttenuationLimit,
        layout.tiles[sink.tile].span.clone(),
        message.to_owned(),
        fix,
    )
}

/// The fix for an input a sensor driving `signal` feeds.
fn sensor_fix(signal: &str) -> String {
    format!(
        "Fix: move the sensor that drives `{signal}` nearer this input or line it up with it, or \
         widen the struct's `size=WxH` or increase `void`, so the wire has room for a buffer \
         repeater"
    )
}

/// The fix for an input the `cell` cell feeds.
fn cell_fix(cell: &str) -> String {
    format!(
        "Fix: widen the struct's `size=WxH` or increase `void`, so the wire from the `{cell}` cell \
         has room for a buffer repeater"
    )
}

#[test]
fn an_input_no_repeater_lifts_far_enough_is_refused_at_the_tile_that_reads_it() {
    let mut routed = routed(LONG_WIRE);
    let buffered = compile_delay(&routed);
    assert_eq!(buffered.diagnostics, []);
    assert_eq!(buffered.scoped.scopes[0].ir.nets[0].wire.buffers.len(), 1);
    strand_beside(&mut routed, 0, |_| true);
    let layout = &routed.scopes[0].ir;
    let sink = layout.nets[0].sinks[0];
    let out = compile_delay(&routed);
    assert_eq!(
        out.diagnostics,
        [refused(
            layout,
            sink,
            "struct=pass: the riser under this actuator reads `sig.a` at 0 and needs 2: the signal \
             leaves its sensor's pad at 15 and runs over 23 blocks of dust, more than the 15 a \
             signal runs, and no block of that dust is a spot where a buffer repeater fits",
            &sensor_fix("sig.a"),
        )]
    );
    assert_eq!(out.scoped, ScopedCircuitLayout::default());
}

#[test]
fn an_input_refused_in_five_layers_is_not_offered_a_deeper_void() {
    let mut routed = routed(&LONG_WIRE.replace("void=3", "void=5"));
    strand_beside(&mut routed, 0, |_| true);
    let layout = &routed.scopes[0].ir;
    let sink = layout.nets[0].sinks[0];
    assert_eq!(
        compile_delay(&routed).diagnostics,
        [refused(
            layout,
            sink,
            "struct=pass: the riser under this actuator reads `sig.a` at 0 and needs 2: the signal \
             leaves its sensor's pad at 15 and runs over 23 blocks of dust, more than the 15 a \
             signal runs, and no block of that dust is a spot where a buffer repeater fits",
            "Fix: move the sensor that drives `sig.a` nearer this input or line it up with it, or \
             widen the struct's `size=WxH`, so the wire has room for a buffer repeater",
        )]
    );
}

/// With the strand only near the riser, the buffer goes just past it, so the riser reads what is
/// left of 15 over the blocks from the one the buffer drives.
#[test]
fn the_dust_counted_starts_at_the_block_the_signal_leaves_a_restorer_on() {
    let more = ", more than the 15 a signal runs";
    for (within, reads, blocks, past) in [(14, 1, 15, ""), (15, 0, 16, more)] {
        let mut routed = routed(LONG_WIRE);
        let layout = &routed.scopes[0].ir;
        let sink = layout.nets[0].sinks[0];
        let tile = &layout.tiles[sink.tile];
        let port = tile.at(tile.kind.template().port(sink.port).expect("a port").at);
        strand_beside(&mut routed, 0, |at| {
            at.x.abs_diff(port.x) + at.y.abs_diff(port.y) + at.z.abs_diff(port.z) <= within
        });
        let layout = &routed.scopes[0].ir;
        assert_eq!(
            compile_delay(&routed).diagnostics,
            [refused(
                layout,
                sink,
                &format!(
                    "struct=pass: the riser under this actuator reads `sig.a` at {reads} and needs \
                     2: the signal leaves a buffer repeater at 15 and runs over {blocks} blocks of \
                     dust{past}, and no block of that dust is a spot where a buffer repeater fits"
                ),
                &sensor_fix("sig.a"),
            )],
            "{within}",
        );
    }
}

#[test]
fn a_riser_names_the_signal_its_actuator_line_reads() {
    let source = LONG_WIRE.replace(
        "door[id=d] opened_by=sig.a",
        "logic sig.o = sig.a\n  door[id=d] opened_by=sig.o",
    );
    let mut routed = routed(&source);
    let (net, sink) = feeding(&routed.scopes[0].ir, TilePort::Actuator);
    strand_beside(&mut routed, net, |_| true);
    let layout = &routed.scopes[0].ir;
    assert_eq!(
        compile_delay(&routed).diagnostics,
        [refused(
            layout,
            sink,
            "struct=pass: the riser under this actuator reads `sig.o` at 0 and needs 2: the signal \
             leaves its sensor's pad at 15 and runs over 23 blocks of dust, more than the 15 a \
             signal runs, and no block of that dust is a spot where a buffer repeater fits",
            &sensor_fix("sig.o"),
        )]
    );
}

/// A `mux` of three levers whose select port needs 9, with `sel` as its select operand.
fn mux(sel: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\nstruct s size=16x12\n  floor mat_slot=wall\n  \
         walls mat_slot=wall height=4\n  roof kind=flat mat_slot=wall overhang=1\n  \
         lever id=in0 at=inside.front offset=1 y=0 -> sig.a\n  \
         lever id=in1 at=inside.front offset=7 y=0 -> sig.b\n  \
         lever id=in2 at=inside.left offset=5 y=0 -> sig.s\n  \
         lamp id=out0 at=inside.back offset=1 y=1 lit_by=sig.o\n  \
         logic sig.o = mux(sel={sel}, a=sig.a, b=sig.b)\n  circuit region=floor void=4\n"
    )
}

#[test]
fn a_short_wire_into_a_port_that_needs_more_names_the_port_its_reading_and_its_need() {
    let routed = routed(&mux("sig.s"));
    let layout = &routed.scopes[0].ir;
    let (_, sink) = feeding(layout, TilePort::Cell(PortName::Sel));
    assert_eq!(
        compile_delay(&routed).diagnostics,
        [refused(
            layout,
            sink,
            "struct=s: the `sel` input of this `TorchMUX` cell reads `sig.s` at 8 and needs 9: the \
             signal leaves a buffer repeater at 15 and runs over 8 blocks of dust, and no block of \
             that dust is a spot where a buffer repeater fits",
            &sensor_fix("sig.s"),
        )]
    );
}

#[test]
fn a_signal_no_line_names_is_read_as_the_output_of_the_cell_driving_it() {
    let routed = routed(&mux("(sig.s or sig.b)"));
    let layout = &routed.scopes[0].ir;
    let (_, sink) = feeding(layout, TilePort::Cell(PortName::Sel));
    assert_eq!(
        compile_delay(&routed).diagnostics,
        [refused(
            layout,
            sink,
            "struct=s: the `sel` input of this `TorchMUX` cell reads the output of the \
             `RepeaterOR` cell at 7 and needs 9: the signal leaves a buffer repeater at 15 and \
             runs over 9 blocks of dust, and no block of that dust is a spot where a buffer \
             repeater fits",
            &cell_fix("RepeaterOR"),
        )]
    );
}

#[test]
fn a_counter_feedback_input_asks_for_room_rather_than_a_nearer_cell() {
    let mut routed = routed(
        "theme t:\n  slot wall -> @cobblestone\nstruct room size=16x9\n  floor mat_slot=wall\n  \
         lever id=l at=inside.left offset=1 y=0 -> sig.a\n  \
         lamp id=m at=inside.front offset=12 y=0 lit_by=sig.p\n  \
         logic sig.p = counter(sig.a, 2)\n  circuit region=floor void=4\n",
    );
    assert_eq!(compile_delay(&routed).diagnostics, []);
    let (net, sink) = feeding(&routed.scopes[0].ir, TilePort::Feedback);
    strand_beside(&mut routed, net, |_| true);
    let layout = &routed.scopes[0].ir;
    assert_eq!(
        compile_delay(&routed).diagnostics,
        [refused(
            layout,
            sink,
            "struct=room: the feedback input of this `RepeaterCounter` cell reads `sig.p` at 0 and \
             needs 1: the signal leaves the `RepeaterCounter` cell at 15 and runs over 16 blocks \
             of dust, more than the 15 a signal runs, and no block of that dust is a spot where a \
             buffer repeater fits",
            &cell_fix("RepeaterCounter"),
        )]
    );
}

#[test]
fn a_net_a_comparator_and_drives_runs_from_the_strength_it_passes_on() {
    let source = LONG_WIRE.replace(
        "  door[id=d] opened_by=sig.a",
        "  pressure_plate id=q at=inside.front offset=3 y=0 -> sig.b\n  \
         logic sig.f = sig.a and sig.b\n  door[id=d] opened_by=sig.f",
    );
    let mut routed = routed(&source);
    assert_eq!(compile_delay(&routed).diagnostics, []);
    let (net, sink) = feeding(&routed.scopes[0].ir, TilePort::Actuator);
    strand_beside(&mut routed, net, |_| true);
    let layout = &routed.scopes[0].ir;
    assert_eq!(
        compile_delay(&routed).diagnostics,
        [refused(
            layout,
            sink,
            "struct=pass: the riser under this actuator reads `sig.f` at 0 and needs 2: the signal \
             leaves the `ComparatorAND` cell at 8 and runs over 16 blocks of dust, more than the \
             15 a signal runs, and no block of that dust is a spot where a buffer repeater fits",
            &cell_fix("ComparatorAND"),
        )]
    );
}

/// A `size` struct over `void` circuit layers whose levers drive `sig.a`, `sig.b` and `sig.c` from
/// `offsets` along the front, the left and the right, with the lamps and the logic of `lines`.
fn three_levers(size: &str, void: u32, offsets: [u32; 3], lines: &[&str]) -> String {
    let [a, b, c] = offsets;
    let lines = lines.join("\n  ");
    format!(
        "theme t:\n  slot wall -> @cobblestone\nstruct s size={size}\n  floor mat_slot=wall\n  \
         walls mat_slot=wall height=4\n  roof kind=flat mat_slot=wall overhang=1\n  \
         lever id=la at=inside.front offset={a} y=0 -> sig.a\n  \
         lever id=lb at=inside.left offset={b} y=0 -> sig.b\n  \
         lever id=lc at=inside.right offset={c} y=0 -> sig.c\n  \
         {lines}\n  circuit region=floor void={void}\n"
    )
}

/// A lamp lit by `sig.a and sig.b` and `sig.b and sig.c`, over three comparators, two of them
/// driving the third.
fn chained(size: &str) -> String {
    let lines = [
        "lamp id=o at=inside.back offset=5 y=0 lit_by=sig.o",
        "logic sig.m = sig.a and sig.b",
        "logic sig.n = sig.b and sig.c",
        "logic sig.o = sig.m and sig.n",
    ];
    three_levers(size, 5, [1, 5, 3], &lines)
}

/// The net of `layout` that carries `signal`.
fn carrying(layout: &CircuitLayout, signal: &str) -> usize {
    let (_, source) = layout
        .signal_defs
        .iter()
        .find(|(name, _)| name.to_string() == signal)
        .expect("the source defines the signal");
    layout
        .nets
        .iter()
        .position(|net| net.source == *source)
        .expect("something reads the signal")
}

/// How many buffers delay insertion lays in the net of each of `signals`.
fn laid<const N: usize>(routed: &ScopedCircuitLayout, signals: [&str; N]) -> [usize; N] {
    let out = compile_delay(routed);
    assert_eq!(out.diagnostics, []);
    let layout = &out.scoped.scopes[0].ir;
    signals.map(|signal| layout.nets[carrying(layout, signal)].wire.buffers.len())
}

#[test]
fn an_input_a_comparator_feeds_is_lifted_by_a_buffer_in_the_net_the_comparator_reads_at_its_rear() {
    let lines = [
        "lamp id=o at=inside.back offset=2 y=0 lit_by=sig.o",
        "logic sig.o = sig.a and sig.b",
    ];
    let routed = routed(&three_levers("12x10", 5, [2, 2, 3], &lines));
    let layout = &routed.scopes[0].ir;
    let grid = Grid::of(layout).expect("the routed circuit lays");
    let short = buffered(layout, &grid, &Levels::new()).expect_err("the lamp reads too little");
    assert_eq!(short.net, carrying(layout, "sig.o"));
    assert_eq!(laid(&routed, ["sig.a", "sig.b", "sig.o"]), [1, 0, 0]);
}

/// The net `routed` stops at, by its signal, and the strength its driver leaves, with no input
/// needing more than its port does.
fn first_short(routed: &ScopedCircuitLayout) -> (String, u8) {
    let layout = &routed.scopes[0].ir;
    let grid = Grid::of(layout).expect("the routed circuit lays");
    let short = buffered(layout, &grid, &Levels::new()).expect_err("an input reads too little");
    let source = &layout.nets[short.net].source;
    let (signal, _) = layout
        .signal_defs
        .iter()
        .find(|(_, defines)| *defines == source)
        .expect("a line names the signal");
    (signal.to_string(), short.driven)
}

#[test]
fn a_comparator_needs_more_at_its_rear_where_the_comparator_it_feeds_does_and_its_net_has_no_spot()
{
    let routed = routed(&chained("12x14"));
    assert_eq!(first_short(&routed), ("sig.o".to_owned(), 1));
    assert_eq!(
        laid(
            &routed,
            ["sig.a", "sig.b", "sig.c", "sig.m", "sig.n", "sig.o"]
        ),
        [1, 0, 0, 0, 1, 1]
    );
}

#[test]
fn an_input_no_buffer_behind_a_chain_of_comparators_lifts_is_the_one_refused() {
    let routed = routed(&chained("11x11"));
    let layout = &routed.scopes[0].ir;
    let net = carrying(layout, "sig.o");
    let out = compile_delay(&routed);
    assert_eq!(
        out.diagnostics,
        [refused(
            layout,
            layout.nets[net].sinks[0],
            "struct=s: the riser under this actuator reads `sig.o` at 0 and needs 2: the signal \
             leaves the `ComparatorAND` cell at 1 and runs over 5 blocks of dust, and no block of \
             that dust is a spot where a buffer repeater fits",
            "Fix: widen the struct's `size=WxH`, so the wire from the `ComparatorAND` cell has \
             room for a buffer repeater",
        )]
    );
}

#[test]
fn a_comparator_s_net_that_lays_at_a_weaker_and_a_stronger_signal_is_given_the_stronger() {
    let lines = [
        "lamp id=o at=inside.back offset=6 y=0 lit_by=sig.o",
        "lamp id=p at=inside.back offset=2 y=0 lit_by=sig.p",
        "logic sig.m = sig.a and sig.b",
        "logic sig.o = sig.m",
        "logic sig.p = sig.m or sig.c",
    ];
    let routed = routed(&three_levers("13x10", 4, [1, 4, 2], &lines));
    let layout = &routed.scopes[0].ir;
    let grid = Grid::of(layout).expect("the routed circuit lays");
    let net = carrying(layout, "sig.m");
    let lays: Vec<u8> = (1..=15)
        .filter(|level| {
            let (mut layout, mut grid) = (layout.clone(), grid.clone());
            buffer_net(&mut layout, &mut grid, net, *level, &Levels::new()).is_ok()
        })
        .collect();
    assert_eq!(lays, [2, 3, 4, 5, 6, 7, 11, 12, 13, 14, 15]);
    assert_eq!(first_short(&routed), ("sig.m".to_owned(), 10));
    assert_eq!(laid(&routed, ["sig.a", "sig.b", "sig.m"]), [1, 0, 1]);
}

#[test]
fn a_refusal_past_a_net_a_comparator_s_rear_lifted_names_the_input_that_stays_short() {
    let lines = [
        "lamp id=o at=inside.back offset=4 y=0 lit_by=sig.o",
        "lamp id=p at=inside.back offset=1 y=0 lit_by=sig.p",
        "logic sig.m = sig.a and sig.b",
        "logic sig.o = sig.m",
        "logic sig.p = sig.m xor sig.c",
    ];
    let routed = routed(&three_levers("12x15", 5, [3, 3, 1], &lines));
    assert_eq!(first_short(&routed), ("sig.m".to_owned(), 1));
    let layout = &routed.scopes[0].ir;
    let net = carrying(layout, "sig.p");
    let out = compile_delay(&routed);
    assert_eq!(
        out.diagnostics,
        [refused(
            layout,
            layout.nets[net].sinks[0],
            "struct=s: the riser under this actuator reads `sig.p` at 0 and needs 2: the signal \
             leaves the `TorchXOR` cell at 15 and runs over 16 blocks of dust, more than the 15 a \
             signal runs, and no block of that dust is a spot where a buffer repeater fits",
            "Fix: widen the struct's `size=WxH`, so the wire from the `TorchXOR` cell has room for \
             a buffer repeater",
        )]
    );
}

#[test]
fn a_wire_laid_over_another_part_is_refused_as_a_compiler_bug_naming_where() {
    let mut routed = routed(LONG_WIRE);
    let layout = &mut routed.scopes[0].ir;
    let torch = layout
        .tiles
        .iter()
        .find(|tile| tile.kind == TileKind::Riser)
        .expect("the door's riser")
        .origin;
    layout.nets[0].wire.dust.push(torch);
    let span = layout.region.span.clone();
    let out = compile_delay(&routed);
    assert_eq!(
        out.diagnostics,
        [error_with_footer(
            DiagnosticCode::RouteCongestion,
            span,
            "struct=pass: the circuit under this struct has a part at 20,-1,5 where none fits"
                .to_owned(),
            "Fix: report this as a compiler bug, with the struct; meanwhile widen the struct's \
             `size=WxH` so the circuit is laid differently",
        )]
    );
    assert_eq!(out.scoped, ScopedCircuitLayout::default());
}

/// A repeater of another net driving into the dust from the side would lock a buffer there, so the
/// buffer moves to the next stretch one fits.
#[test]
fn no_buffer_stands_where_a_diode_drives_into_the_dust_from_the_side() {
    let mut routed = routed(LONG_WIRE);
    let first = compile_delay(&routed).scoped.scopes[0].ir.nets[0]
        .wire
        .buffers[0];
    let layout = &mut routed.scopes[0].ir;
    let grid = Grid::of(layout).expect("the routed circuit lays");
    let (side, beside) = SIDES
        .into_iter()
        .filter(|face| *face != first.facing && *face != first.facing.opposite())
        .map(|face| (face, first.at.step(face)))
        .find(|(_, beside)| grid.get(*beside) == Some(Slot::Open))
        .expect("an open voxel beside the buffer");
    let mut stray = layout.nets[0].clone();
    stray.sinks.clear();
    stray.wire = Wire {
        dust: vec![beside],
        buffers: vec![Buffer {
            at: beside,
            facing: side.opposite(),
        }],
        ..Wire::default()
    };
    layout.nets.push(stray);
    let out = compile_delay(&routed);
    assert_eq!(out.diagnostics, []);
    let buffers = &out.scoped.scopes[0].ir.nets[0].wire.buffers;
    assert_eq!(buffers.len(), 1, "{buffers:?}");
    assert_ne!(buffers[0].at, first.at, "{buffers:?}");
}

/// A `mux` lighting a lamp across a 28x24 floor, whose output wire needs two buffers.
const WIDE_MUX: &str = "\
theme t:
  slot wall -> @cobblestone

struct s size=28x24
  floor mat_slot=wall
  walls mat_slot=wall height=4
  roof kind=flat mat_slot=wall overhang=1
  lever id=in0 at=inside.front offset=1 y=0 -> sig.a
  lever id=in1 at=inside.front offset=3 y=0 -> sig.b
  lever id=in2 at=inside.left offset=1 y=0 -> sig.s
  lamp id=out0 at=inside.back offset=1 y=1 lit_by=sig.o
  logic sig.o = mux(sel=sig.s, a=sig.a, b=sig.b)
  circuit region=floor void=4
";

/// Of the two buffers the `mux`'s output takes, the one only the other `TorchMUX` group's signal
/// reaches, kept alone, restores nothing of this group's: the way back runs through it to the cell.
#[test]
fn a_buffer_only_the_other_part_s_signal_reaches_is_run_through_and_not_counted_as_dust() {
    let mut routed = routed(WIDE_MUX);
    let (net, sink) = feeding(&routed.scopes[0].ir, TilePort::Actuator);
    let foreign = Buffer {
        at: Voxel { x: 21, y: 1, z: 2 },
        facing: Face::East,
    };
    let buffered = compile_delay(&routed);
    assert_eq!(buffered.diagnostics, []);
    assert_eq!(
        buffered.scoped.scopes[0].ir.nets[net].wire.buffers,
        [
            Buffer {
                at: Voxel { x: 17, y: 1, z: 2 },
                facing: Face::East,
            },
            foreign,
        ],
    );
    routed.scopes[0].ir.nets[net].wire.buffers.push(foreign);
    strand_beside(&mut routed, net, |_| true);
    let layout = &routed.scopes[0].ir;
    assert_eq!(
        compile_delay(&routed).diagnostics,
        [refused(
            layout,
            sink,
            "struct=s: the riser under this actuator reads `sig.o` at 0 and needs 2: the signal \
             leaves the `TorchMUX` cell at 15 and runs over 21 blocks of dust, more than the 15 a \
             signal runs, and no block of that dust is a spot where a buffer repeater fits",
            &cell_fix("TorchMUX"),
        )]
    );
}

/// The dust behind a repeater this part's signal does not reach joins a strand beside it, not the
/// repeater, so the buffer goes one block further back, on dust joining only the two either side.
#[test]
fn no_buffer_stands_on_the_dust_behind_a_repeater_that_a_strand_joins_from_the_side() {
    let mut routed = routed(WIDE_MUX);
    let (net, _) = feeding(&routed.scopes[0].ir, TilePort::Actuator);
    let foreign = Buffer {
        at: Voxel { x: 18, y: 1, z: 2 },
        facing: Face::East,
    };
    routed.scopes[0].ir.nets[net].wire.buffers.push(foreign);
    strand_beside(&mut routed, net, |at| at == Voxel { x: 17, y: 1, z: 2 });
    let out = compile_delay(&routed);
    assert_eq!(out.diagnostics, []);
    assert_eq!(
        out.scoped.scopes[0].ir.nets[net].wire.buffers,
        [
            Buffer {
                at: Voxel { x: 16, y: 1, z: 2 },
                facing: Face::East,
            },
            foreign,
        ],
    );
}
