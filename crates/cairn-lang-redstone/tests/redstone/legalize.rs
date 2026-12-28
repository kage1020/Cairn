//! `compile_legalize`: every part of the reservation as the block it is built as, each torch,
//! repeater, comparator and dust in the state the circuit rests in with its sensors off
//! (`spec/redstone` "Place-and-route").

use std::collections::BTreeSet;
use std::fmt::Write as _;

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::{BlockIdSet, BlockState, TargetRegistry};
use cairn_lang_redstone::geometry::{Rel, Voxel};
use cairn_lang_redstone::{
    CircuitBlock, CircuitLayout, LayoutStage, ScopedCircuitLayout, TileKind, compile_delay,
    compile_legalize, compile_placement, compile_routing,
};

use crate::common::{
    COMPILER_BUG_FIX, EXAMPLES, LONG_WIRE_SOURCE, Named, UNREAD_FILL, UNREAD_POWERING,
    built_against, coord, delayed, edition_netlist_from_source, findings, load_example,
    unread_over_a_circuit,
};

/// A target that spells every token `test:<token>`.
struct Spelled;

impl TargetRegistry for Spelled {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        Some(BlockState::bare(format!("test:{token}")))
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }
}

/// A target that declares the circuit's block and none of its redstone.
struct BlockOnly;

impl TargetRegistry for BlockOnly {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        (token == "circuit.block").then(|| BlockState::bare("test:circuit.block"))
    }

    fn known_tokens(&self) -> Vec<String> {
        vec!["circuit.block".to_owned()]
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }
}

fn legalized(
    source: &str,
    edition: Edition,
    registry: Option<&dyn TargetRegistry>,
) -> CircuitLayout {
    let out = compile_legalize(&delayed(source, edition), registry);
    assert_eq!(out.diagnostics, [], "{edition:?}");
    out.scoped.scopes[0].ir.clone()
}

/// `state` as `id[key=value,...]`.
fn spelled(state: &BlockState) -> String {
    let properties: Vec<String> = state
        .properties
        .iter()
        .map(|(key, value)| format!("{key}={value}"))
        .collect();
    format!("{}[{}]", state.id, properties.join(","))
}

fn block_at(layout: &CircuitLayout, at: Voxel) -> &CircuitBlock {
    layout
        .blocks
        .iter()
        .find(|block| block.at == at)
        .unwrap_or_else(|| panic!("a block at {at:?}"))
}

#[test]
fn each_example_legalizes_to_one_block_per_part_inside_its_reservation() {
    for (name, _) in EXAMPLES {
        for edition in [Edition::Java, Edition::Bedrock] {
            let layout = legalized(&load_example(name), edition, None);
            assert_eq!(layout.stage(), LayoutStage::Legalized);
            let voxels: BTreeSet<_> = layout.blocks.iter().map(|block| block.at).collect();
            assert_eq!(
                voxels.len(),
                layout.blocks.len(),
                "{name}: one block a voxel"
            );
            assert!(
                layout
                    .blocks
                    .iter()
                    .all(|block| layout.region.contains(block.at)),
                "{name}: every block inside the reservation",
            );
            let ids: BTreeSet<&str> = layout.blocks.iter().map(|b| b.state.id.as_str()).collect();
            assert!(
                ids.is_subset(&BTreeSet::from([
                    "minecraft:comparator",
                    "minecraft:redstone_wall_torch",
                    "minecraft:redstone_wire",
                    "minecraft:repeater",
                    "minecraft:stone",
                ])),
                "{name}: {ids:?}",
            );
            for block in &layout.blocks {
                assert_eq!(
                    block.entity.is_some(),
                    block.state.id == "minecraft:comparator",
                    "{name}: {block:?}",
                );
            }
            let floor = (0..coord(layout.region.depth))
                .flat_map(|z| (0..coord(layout.region.width)).map(move |x| (x, z)))
                .all(|(x, z)| block_at(&layout, Voxel::new(x, 0, z)).state.id == "minecraft:stone");
            assert!(floor, "{name}: the bottom layer is laid whole");
        }
    }
}

/// `layout`'s blocks drawn layer by layer from the top, a row of text per `z` along `x`: `#` a
/// circuit block, `-` dust and `=` powered dust, `*` a lit torch and `i` an unlit one, a repeater
/// as the arrow it drives along, `c` or `s` a comparator comparing or subtracting, `.` air.
fn drawn(layout: &CircuitLayout) -> String {
    let mut out = String::new();
    for y in (0..=layout.region.top()).rev() {
        writeln!(out, "y={y}").expect("a String takes every write");
        for z in 0..coord(layout.region.depth) {
            for x in 0..coord(layout.region.width) {
                let block = layout
                    .blocks
                    .iter()
                    .find(|block| block.at == Voxel::new(x, y, z));
                out.push(block.map_or('.', |block| {
                    let state = &block.state;
                    let property = |key: &str| state.properties.get(key).map(String::as_str);
                    match state.id.as_str() {
                        "minecraft:redstone_wire" if property("power") == Some("0") => '-',
                        "minecraft:redstone_wire" => '=',
                        "minecraft:redstone_wall_torch" if property("lit") == Some("true") => '*',
                        "minecraft:redstone_wall_torch" => 'i',
                        "minecraft:comparator" if property("mode") == Some("subtract") => 's',
                        "minecraft:comparator" => 'c',
                        "minecraft:repeater" => match property("facing") {
                            Some("east") => '<',
                            Some("west") => '>',
                            Some("north") => 'v',
                            _ => '^',
                        },
                        _ => '#',
                    }
                }));
            }
            out.push('\n');
        }
    }
    out
}

/// Two levers at the front of an 11x7 room and the lamp they light together at the back, each in
/// the floor row, with `floor` and `roof` as the lines of the body that lay them.
fn lamp_room(floor: &str, roof: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         struct s size=11x7\n{floor}  walls mat_slot=wall height=3\n{roof}  \
         lever id=in0 at=inside.front offset=1 y=0 -> sig.a\n  \
         lever id=in1 at=inside.front offset=3 y=0 -> sig.b\n  \
         lamp id=out0 at=inside.back offset=2 y=0 lit_by=sig.o\n  \
         logic sig.o = sig.a and sig.b\n  \
         circuit region=floor void=4\n"
    )
}

const FLOOR: &str = "  floor mat_slot=wall\n";

/// The top layer of `layout` as [`drawn`] draws it.
fn top_layer(layout: &CircuitLayout) -> Vec<String> {
    let rows = layout.region.depth as usize;
    drawn(layout)
        .lines()
        .skip(1)
        .take(rows)
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_top_layer_is_filled_the_same_under_a_floor_and_under_none() {
    let both = [Edition::Java, Edition::Bedrock].map(|edition| {
        let floored = legalized(&lamp_room(FLOOR, ""), edition, None);
        let bare = legalized(&lamp_room("", ""), edition, None);
        assert_eq!(bare.blocks, floored.blocks, "{edition:?}");
        top_layer(&bare)
    });
    assert_eq!(
        both,
        [
            [
                "###########",
                "########i##",
                "###########",
                "###########",
                "###---.####",
                ".-.-#######",
                "###.#######",
            ],
            [
                "###########",
                "####.###i##",
                "#.##-######",
                "#-##---####",
                "#-#.##--.##",
                "#-#-#######",
                "#..-#######",
            ],
        ],
    );
}

#[test]
fn the_top_layer_is_filled_under_the_ring_an_overhang_adds() {
    let roof = "  roof kind=flat mat_slot=wall overhang=1\n";
    let both = [Edition::Java, Edition::Bedrock]
        .map(|edition| top_layer(&legalized(&lamp_room(FLOOR, roof), edition, None)));
    assert_eq!(
        both,
        [
            [
                "#############",
                "#############",
                "#########i###",
                "#############",
                "#############",
                "####---.#####",
                "#.-.-########",
                "####.########",
                "#############",
            ],
            [
                "#############",
                "#############",
                "#########i###",
                "##.##########",
                "##-##########",
                "##-#.########",
                "##-#-########",
                "##..-########",
                "#############",
            ],
        ],
    );
}

/// Every choice in the stages is ordered, so one source lays one circuit, the circuit block filling
/// the top layer wherever it powers nothing and cuts no climb.
#[test]
fn each_example_lays_the_circuit_it_always_lays() {
    for (name, _) in EXAMPLES {
        let stem = name.trim_end_matches(".crn").replace('-', "_");
        for edition in [Edition::Java, Edition::Bedrock] {
            let layout = legalized(&load_example(name), edition, None);
            insta::assert_snapshot!(
                format!("lays_{stem}_on_{}", edition.as_str()),
                drawn(&layout)
            );
        }
    }
}

#[test]
fn a_riser_rests_with_its_lower_torch_lit_and_the_one_under_the_actuator_out() {
    let layout = legalized(&load_example("redstone-door.crn"), Edition::Java, None);
    let riser = layout
        .tiles
        .iter()
        .find(|tile| tile.kind == TileKind::Riser)
        .expect("the door's riser");
    let facing = |rel| spelled(&block_at(&layout, riser.at(rel)).state);
    let parts: Vec<String> = [
        Rel::new(0, 0, 0),
        Rel::new(-1, 0, 0),
        Rel::new(-1, -1, 0),
        Rel::new(-2, -1, 0),
        Rel::new(-3, -1, 0),
    ]
    .into_iter()
    .map(facing)
    .collect();
    assert_eq!(
        parts,
        [
            "minecraft:redstone_wall_torch[facing=west,lit=false]",
            "minecraft:stone[]",
            "minecraft:redstone_wall_torch[facing=west,lit=true]",
            "minecraft:stone[]",
            "minecraft:redstone_wire[east=side,north=none,power=0,south=none,west=side]",
        ],
    );
}

/// A target that spells every token as [`Named`] does but a pressure plate, which it spells
/// `minecraft:stone`.
struct PlateAsStone;

impl TargetRegistry for PlateAsStone {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        if token.split('.').next() == Some("pressure_plate") {
            Some(BlockState::bare("minecraft:stone"))
        } else {
            Named.lookup(token)
        }
    }

    fn known_tokens(&self) -> Vec<String> {
        Vec::new()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn conducts(&self, state: &BlockState) -> Option<bool> {
        Named.conducts(state)
    }
}

/// The blocks `[top, top - 1]` of the circuit `source` lays against `target`, under the floor-row
/// cell of the member on the line `line` starts.
fn under_member(
    source: &str,
    edition: Edition,
    target: &dyn TargetRegistry,
    line: &str,
) -> Vec<Option<String>> {
    let (netlist, intent) = edition_netlist_from_source(source, edition);
    let built = built_against(&intent, edition, target);
    let placed = compile_placement(&netlist, &intent, &built, Some(target));
    let routed = compile_routing(&placed.scoped);
    let delayed = compile_delay(&routed.scoped);
    let legalized = compile_legalize(&delayed.scoped, None);
    let found = [
        &placed.diagnostics,
        &routed.diagnostics,
        &delayed.diagnostics,
        &legalized.diagnostics,
    ];
    assert!(
        found.iter().all(|found| found.is_empty()),
        "{edition:?}: {found:#?}"
    );
    let start = source.find(line).expect("the member's line");
    let (x, _, z) = built.members["struct::s"]
        .iter()
        .find(|member| member.span.start == start)
        .and_then(|member| member.resolved_state.first())
        .and_then(|block| block.cells().next())
        .expect("the member's block");
    let layout = &legalized.scoped.scopes[0].ir;
    let top = layout.region.top();
    [top, top - 1]
        .into_iter()
        .map(|y| {
            let at = Voxel::new(coord(x), y, coord(z));
            let block = layout.blocks.iter().find(|block| block.at == at);
            block.map(|block| spelled(&block.state))
        })
        .collect()
}

/// The plate whose signal [`unread_over_a_circuit`] runs to its lamp.
const READ_PLATE: &str = "pressure_plate id=sb";

const CIRCUIT_BLOCK: &str = "minecraft:stone[]";

/// The dust [`UNREAD_FILL`]'s wire runs under its cell when that cell powers no block under it.
const WIRE_ALONG_X: &str =
    "minecraft:redstone_wire[east=side,north=none,power=0,south=none,west=side]";

/// The dust the plate [`READ_PLATE`]'s pad lays under it.
const PAD_DUST: &str = "minecraft:redstone_wire[east=none,north=side,power=0,south=side,west=none]";

/// A floor-row block that powers the block under it whole stands over the circuit block, and no
/// signal's dust lies under that block to read it, but for the read plate's own pad.
#[test]
fn no_dust_lies_under_the_circuit_block_a_floor_cell_nothing_reads_powers_whole() {
    let mut columns = Vec::new();
    for powering in UNREAD_POWERING {
        let (unread, _, _) = powering;
        let source = unread_over_a_circuit("trapped_chest", powering);
        for edition in [Edition::Java, Edition::Bedrock] {
            let under = |line| under_member(&source, edition, &Named, line);
            columns.push((unread, edition, under(unread), under(READ_PLATE)));
        }
    }
    let expected: Vec<_> = UNREAD_POWERING
        .into_iter()
        .flat_map(|(unread, _, _)| {
            [Edition::Java, Edition::Bedrock].map(|edition| {
                let read = vec![Some(CIRCUIT_BLOCK.to_owned()), Some(PAD_DUST.to_owned())];
                (
                    unread,
                    edition,
                    vec![Some(CIRCUIT_BLOCK.to_owned()), None],
                    read,
                )
            })
        })
        .collect();
    assert_eq!(columns, expected);
}

/// Whether a floor-row block powers the block under it whole, by its id and state.
const POWERS_UNDER: [(&str, bool); 28] = [
    ("stone", false),
    ("redstone_block", false),
    ("redstone_wire", false),
    ("lever", false),
    ("lever[face=wall]", false),
    ("lever[face=ceiling]", false),
    ("lever[face=floor]", true),
    ("stone_button", false),
    ("stone_button[face=wall]", false),
    ("stone_button[face=floor]", true),
    ("wooden_button[face=floor]", true),
    ("observer", false),
    ("observer[facing=north]", false),
    ("observer[facing=down]", false),
    ("observer[facing=up]", true),
    ("lightning_rod", true),
    ("lightning_rod[facing=up]", true),
    ("lightning_rod[facing=down]", false),
    ("lightning_rod[facing=north]", false),
    ("lectern", true),
    ("detector_rail", true),
    ("sculk_sensor", true),
    ("calibrated_sculk_sensor", true),
    ("stone_pressure_plate", true),
    ("heavy_weighted_pressure_plate", true),
    ("wooden_pressure_plate", true),
    ("trapped_chest", true),
    ("chest", false),
];

/// Dust runs under a floor-row block in the layer under the top one unless the block, by its id
/// and state, powers the block under it whole.
#[test]
fn dust_runs_under_the_top_layer_under_each_floor_block_that_powers_no_block_under_it_whole() {
    let (fill, _, _) = UNREAD_FILL;
    let mut columns = Vec::new();
    for (token, _) in POWERS_UNDER {
        let source = unread_over_a_circuit(token, UNREAD_FILL);
        for edition in [Edition::Java, Edition::Bedrock] {
            columns.push((token, edition, under_member(&source, edition, &Named, fill)));
        }
    }
    let expected: Vec<_> = POWERS_UNDER
        .into_iter()
        .flat_map(|(token, powers)| {
            let under = (!powers).then(|| WIRE_ALONG_X.to_owned());
            [Edition::Java, Edition::Bedrock].map(|edition| {
                (
                    token,
                    edition,
                    vec![Some(CIRCUIT_BLOCK.to_owned()), under.clone()],
                )
            })
        })
        .collect();
    assert_eq!(columns, expected);
}

/// A `pressure_plate` member powers the block under it whole whatever block the target spells it
/// with.
#[test]
fn no_dust_lies_under_a_pressure_plate_member_the_target_spells_as_stone() {
    let row @ (unread, _, _) = UNREAD_POWERING[0];
    let source = unread_over_a_circuit("trapped_chest", row);
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            under_member(&source, edition, &PlateAsStone, unread),
            [Some(CIRCUIT_BLOCK.to_owned()), None],
            "{edition:?}",
        );
    }
}

/// The delay alone takes 264 ticks to light the riser.
#[test]
fn a_circuit_rests_with_its_sensors_off_however_long_its_path() {
    let source = "theme t:\n  slot wall -> @oak_planks\n\n\
                  struct slow size=272x6\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
                  door id=d side=front at=center\n  \
                  lever id=l at=inside.back offset=1 y=0 -> sig.a\n  \
                  logic sig.d = delay(not sig.a, 132)\n  \
                  door[id=d] opened_by=sig.d\n  \
                  circuit region=floor void=3\n";
    for edition in [Edition::Java, Edition::Bedrock] {
        let layout = legalized(source, edition, None);
        let riser = layout
            .tiles
            .iter()
            .find(|tile| tile.kind == TileKind::Riser)
            .expect("the door's riser");
        let torches: Vec<String> = [Rel::new(0, 0, 0), Rel::new(-1, -1, 0)]
            .into_iter()
            .map(|rel| spelled(&block_at(&layout, riser.at(rel)).state))
            .collect();
        assert_eq!(
            torches,
            [
                "minecraft:redstone_wall_torch[facing=south,lit=true]",
                "minecraft:redstone_wall_torch[facing=south,lit=false]",
            ],
            "{edition:?}",
        );
    }
}

#[test]
fn every_block_takes_its_id_from_the_target() {
    let layout = legalized(
        &load_example("control-room.crn"),
        Edition::Bedrock,
        Some(&Spelled),
    );
    let ids: BTreeSet<&str> = layout.blocks.iter().map(|b| b.state.id.as_str()).collect();
    assert_eq!(
        ids,
        BTreeSet::from([
            "test:circuit.block",
            "test:redstone_dust.default",
            "test:redstone_torch.wall",
            "test:repeater.default",
        ]),
    );
}

#[test]
fn a_target_lacking_a_circuit_token_refuses_the_circuit_naming_each_it_lacks() {
    let source = load_example("control-room.crn");
    let out = compile_legalize(&delayed(&source, Edition::Bedrock), Some(&BlockOnly));
    assert_eq!(
        findings(&source, &out.diagnostics),
        [(
            "E_UNKNOWN_ABSTRACT_TOKEN",
            "circuit region=floor void=4",
            "struct=control_room: the circuit under this struct is built of \
             `@redstone_dust.default`, `@redstone_torch.wall`, `@repeater.default`, which the \
             registry pack's materials catalog does not declare"
                .to_owned(),
            vec![(
                None,
                "Fix: declare each in the pack's `materials` catalog (see \
                 `spec/materials-themes` \"Tier-1 tokens\")"
                    .to_owned(),
            )],
        )],
    );
    assert_eq!(out.scoped, ScopedCircuitLayout::default());
}

#[test]
fn a_buffer_on_another_net_dust_is_refused_as_a_compiler_bug_naming_where() {
    let mut delayed = delayed(LONG_WIRE_SOURCE, Edition::Java);
    let layout = &mut delayed.scopes[0].ir;
    let at = layout.nets[1].wire.dust[0];
    layout.nets[0].wire.buffers[0].at = at;
    let out = compile_legalize(&delayed, None);
    assert_eq!(
        findings(LONG_WIRE_SOURCE, &out.diagnostics),
        [(
            "E_ROUTE_CONGESTION",
            "circuit region=floor void=4",
            "struct=reach: the circuit under this struct has a part at 1,-2,3 where none fits"
                .to_owned(),
            vec![(None, COMPILER_BUG_FIX.to_owned())],
        )],
    );
    assert_eq!(out.scoped, ScopedCircuitLayout::default());
}

#[test]
fn no_circuit_legalizes_to_nothing() {
    let out = compile_legalize(&ScopedCircuitLayout::default(), None);
    assert_eq!(out.diagnostics, []);
    assert_eq!(out.scoped, ScopedCircuitLayout::default());
}
