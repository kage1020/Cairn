//! `compile_placement`: each sensor and actuator coupled to the layers under its struct's base
//! plane, and each cell laid there as a tile, or the finding that says why they cannot be
//! (`spec/redstone` "Place-and-route").

use std::fmt::Write as _;

use cairn_lang_core::Edition;
use cairn_lang_redstone::geometry::{Rel, Voxel};
use cairn_lang_redstone::{EditionCell, LayoutStage, PadKind, PlacementOutput, TileKind};

use cairn_lang_core::block_array::{
    BlockIdSet, BlockState, Face, Faces, JoinKind, Joins, TargetRegistry,
};

use crate::common::{
    EXAMPLES, Finding, Named, findings, load_example, placed, placement_against, placement_of,
};

/// A floored and walled struct `room size=15x11`, `body` after its walls.
fn room(body: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n\n\
         struct room size=15x11\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n\
         {body}"
    )
}

/// A plate opening a door through an `or` with a lever, `circuit` the reservation line.
fn gate(circuit: &str) -> String {
    room(&format!(
        "  door id=d side=front at=center\n  \
         pressure_plate id=p at=inside.front offset=3 y=0 -> sig.a\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.b\n  \
         logic sig.open = sig.a or sig.b\n  \
         door[id=d] opened_by=sig.open\n{circuit}"
    ))
}

fn java(source: &str) -> PlacementOutput {
    placement_of(source, Edition::Java)
}

/// The one finding `out` holds, failing on none or several.
fn only_finding<'a>(source: &'a str, out: &PlacementOutput) -> Finding<'a> {
    let [finding] = findings(source, &out.diagnostics)
        .try_into()
        .unwrap_or_else(|found: Vec<Finding<'_>>| panic!("one finding: {found:#?}"));
    finding
}

/// One example's circuit as placement lays it: its cells on each edition, the pad of each sensor,
/// the risers that follow them, and its reservation's `void`, width and depth.
struct Laid {
    name: &'static str,
    java: &'static [EditionCell],
    bedrock: &'static [EditionCell],
    pads: &'static [PadKind],
    risers: usize,
    reservation: (u32, u32, u32),
}

/// What each of [`EXAMPLES`] lays, in their order.
const LAID: [Laid; 6] = [
    Laid {
        name: "redstone-door.crn",
        java: &[EditionCell::JavaRepeaterOr],
        bedrock: &[EditionCell::BedrockRepeaterOr],
        pads: &[PadKind::Block, PadKind::Dust],
        risers: 1,
        reservation: (3, 9, 7),
    },
    Laid {
        name: "control-room.crn",
        java: &[
            EditionCell::JavaInverterTorch,
            EditionCell::JavaComparatorAnd,
        ],
        bedrock: &[
            EditionCell::BedrockInverterTorch,
            EditionCell::BedrockTorchAnd,
        ],
        pads: &[
            PadKind::Dust,
            PadKind::Repeater,
            PadKind::Dust,
            PadKind::Observer,
        ],
        risers: 3,
        reservation: (4, 19, 15),
    },
    Laid {
        name: "crossbar.crn",
        java: &[EditionCell::JavaComparatorAnd, EditionCell::JavaRepeaterOr],
        bedrock: &[EditionCell::BedrockTorchAnd, EditionCell::BedrockRepeaterOr],
        pads: &[PadKind::Block, PadKind::Block],
        risers: 2,
        reservation: (4, 14, 12),
    },
    Laid {
        name: "longhouse.crn",
        java: &[EditionCell::JavaTorchXor],
        bedrock: &[EditionCell::BedrockTorchXor],
        pads: &[PadKind::Dust, PadKind::Dust],
        risers: 3,
        reservation: (3, 21, 11),
    },
    Laid {
        name: "garden.crn",
        java: &[EditionCell::JavaInverterTorch, EditionCell::JavaRepeaterOr],
        bedrock: &[
            EditionCell::BedrockInverterTorch,
            EditionCell::BedrockRepeaterOr,
        ],
        pads: &[PadKind::Repeater, PadKind::Dust],
        risers: 4,
        reservation: (4, 15, 11),
    },
    Laid {
        name: "vault.crn",
        java: &[
            EditionCell::JavaInverterTorch,
            EditionCell::JavaComparatorAnd,
            EditionCell::JavaComparatorAnd,
            EditionCell::JavaTorchLatch,
        ],
        bedrock: &[
            EditionCell::BedrockInverterTorch,
            EditionCell::BedrockTorchAnd,
            EditionCell::BedrockTorchAnd,
            EditionCell::BedrockTorchLatch,
        ],
        pads: &[PadKind::Dust, PadKind::Dust, PadKind::Dust, PadKind::Dust],
        risers: 2,
        reservation: (4, 23, 15),
    },
];

#[test]
fn each_example_lays_a_pad_per_sensor_a_riser_per_actuator_and_a_tile_per_cell() {
    assert_eq!(EXAMPLES.len(), LAID.len());
    for ((name, structure), laid) in EXAMPLES.into_iter().zip(LAID) {
        assert_eq!(name, laid.name);
        for (edition, cells) in [(Edition::Java, laid.java), (Edition::Bedrock, laid.bedrock)] {
            let scoped = placed(&load_example(name), edition);
            let [entry] = scoped.scopes.as_slice() else {
                panic!("{name}: one circuit: {:#?}", scoped.scopes);
            };
            let layout = &entry.ir;
            assert_eq!(layout.structure, format!("struct::{structure}"), "{name}");
            assert_eq!(layout.stage(), LayoutStage::Placed, "{name}");
            assert_eq!(
                (
                    layout.region.label.as_str(),
                    (
                        layout.region.void(),
                        layout.region.width,
                        layout.region.depth
                    ),
                ),
                ("floor", laid.reservation),
                "{name}: the reservation spans the built struct",
            );
            let kinds: Vec<TileKind> = (cells.iter().map(|&cell| TileKind::Cell { cell }))
                .chain(laid.pads.iter().map(|&pad| TileKind::Pad { pad }))
                .chain(std::iter::repeat_n(TileKind::Riser, laid.risers))
                .collect();
            let tiles: Vec<TileKind> = layout.tiles.iter().map(|tile| tile.kind).collect();
            assert_eq!(tiles, kinds, "{name} on {edition:?}");
        }
    }
}

#[test]
fn a_pad_lies_in_the_top_layer_under_its_sensor_and_a_riser_under_its_actuator() {
    let source = load_example("redstone-door.crn");
    let scoped = placed(&source, Edition::Java);
    let layout = &scoped.scopes[0].ir;
    let fixed: Vec<(TileKind, Voxel)> = layout
        .tiles
        .iter()
        .filter(|tile| !matches!(tile.kind, TileKind::Cell { .. }))
        .map(|tile| (tile.kind, tile.origin))
        .collect();
    assert_eq!(
        fixed,
        [
            (
                TileKind::Pad {
                    pad: PadKind::Block
                },
                Voxel::new(4, 2, 6)
            ),
            (TileKind::Pad { pad: PadKind::Dust }, Voxel::new(3, 2, 4)),
            (TileKind::Riser, Voxel::new(4, 2, 5)),
        ],
    );
}

/// `source` with its theme laying a stone frame round the door `d`.
fn framed(source: &str) -> String {
    let wall = "  slot wall -> @oak_planks\n";
    assert!(source.contains(wall), "{source}");
    source.replacen(wall, &format!("{wall}  door[id=d] -> frame=@stone\n"), 1)
}

/// Each pad and riser of `source`'s one circuit, with the voxel its tile is laid from.
fn terminals(source: &str, edition: Edition) -> Vec<(TileKind, Voxel)> {
    placed(source, edition).scopes[0]
        .ir
        .tiles
        .iter()
        .filter(|tile| !matches!(tile.kind, TileKind::Cell { .. }))
        .map(|tile| (tile.kind, tile.origin))
        .collect()
}

#[test]
fn a_framed_door_is_driven_from_under_the_door() {
    let source = framed(&gate("  circuit region=floor void=4\n"));
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            terminals(&source, edition),
            [
                (
                    TileKind::Pad {
                        pad: PadKind::Block
                    },
                    Voxel::new(3, 3, 9)
                ),
                (TileKind::Pad { pad: PadKind::Dust }, Voxel::new(10, 3, 1)),
                (TileKind::Riser, Voxel::new(7, 3, 10)),
            ],
            "{edition:?}",
        );
    }
}

#[test]
fn a_sensor_beside_a_door_frame_gives_the_door_no_power() {
    let source = framed(&room(
        "  door id=d side=front at=center\n  \
         pressure_plate id=p at=inside.front offset=6 y=1 -> sig.a\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.b\n  \
         logic sig.open = sig.a and sig.b\n  \
         door[id=d] opened_by=sig.open\n  \
         circuit region=floor void=4\n",
    ));
    for edition in [Edition::Java, Edition::Bedrock] {
        let out = placement_of(&source, edition);
        assert_eq!(findings(&source, &out.diagnostics), [], "{edition:?}");
    }
}

#[test]
fn a_standing_switch_reaches_the_circuit_through_the_block_under_it() {
    for (written, kind) in [
        ("y=0", PadKind::Dust),
        ("y=0 facing=down", PadKind::Dust),
        ("y=0 facing=up", PadKind::Block),
        ("y=1 facing=up", PadKind::Dust),
    ] {
        for keyword in ["lever", "button"] {
            let source = room(&format!(
                "  door id=d side=front at=center\n  \
                 {keyword} id=s at=inside.back offset=4 {written} -> sig.a\n  \
                 door[id=d] opened_by=sig.a\n  \
                 circuit region=floor void=3\n"
            ));
            for edition in [Edition::Java, Edition::Bedrock] {
                let pads: Vec<PadKind> = terminals(&source, edition)
                    .into_iter()
                    .filter_map(|(tile, _)| match tile {
                        TileKind::Pad { pad } => Some(pad),
                        _ => None,
                    })
                    .collect();
                assert_eq!(pads, [kind], "{source}");
            }
        }
    }
}

#[test]
fn a_sensor_nothing_reads_has_no_pad() {
    let source = room(
        "  door id=d side=front at=center\n  \
         pressure_plate id=p at=inside.front offset=3 y=0 -> sig.a\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.unused\n  \
         door[id=d] opened_by=sig.a\n  \
         circuit region=floor void=3\n",
    );
    let scoped = placed(&source, Edition::Java);
    let kinds: Vec<TileKind> = scoped.scopes[0]
        .ir
        .tiles
        .iter()
        .map(|tile| tile.kind)
        .collect();
    assert_eq!(
        kinds,
        [
            TileKind::Pad {
                pad: PadKind::Block
            },
            TileKind::Riser
        ]
    );
}

#[test]
fn a_def_lays_its_circuit_under_each_place_of_it() {
    let source = "theme t:\n  slot wall -> @oak_planks\n\n\
                  def booth size=9x7:\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  door id=d side=front at=center\n  \
                  pressure_plate id=p at=inside.front offset=2 y=0 -> sig.a\n  \
                  logic sig.n = not sig.a\n  door[id=d] opened_by=sig.n\n  \
                  circuit region=floor void=3\n\n\
                  site row:\n  place id=one use=booth theme=t at=origin\n  \
                  place id=two use=booth theme=t east_of=one gap=3\n";
    let scoped = placed(source, Edition::Bedrock);
    let structures: Vec<(&str, &str)> = scoped
        .scopes
        .iter()
        .map(|entry| (entry.name.as_str(), entry.ir.structure.as_str()))
        .collect();
    assert_eq!(
        structures,
        [("booth", "site::row::one"), ("booth", "site::row::two")]
    );
}

#[test]
fn a_reservation_too_shallow_for_its_layers_is_refused_on_its_circuit_line() {
    let source = gate("  circuit region=floor void=2\n");
    assert_eq!(
        only_finding(&source, &java(&source)),
        (
            "E_ROUTE_CONGESTION",
            "circuit region=floor void=2",
            "struct=room: `void=2` reserves too few layers: a circuit needs the bottom layer, a layer of cells and the layer under the floor that reaches its sensors and actuators, 3 in all".to_owned(),
            vec![(None, "Fix: set `void=3` or more".to_owned())],
        ),
    );
    assert_eq!(
        java(&gate("  circuit region=floor void=3\n")).diagnostics,
        []
    );
}

#[test]
fn a_counter_fits_the_fewest_layers_a_circuit_needs() {
    let source = room(
        "  door id=d side=front at=center\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
         logic sig.c = counter(sig.a, 2)\n  \
         door[id=d] opened_by=sig.c\n  \
         circuit region=floor void=3\n",
    );
    assert_eq!(java(&source).diagnostics, []);
}

#[test]
fn a_reservation_past_the_structure_volume_is_refused() {
    let source = gate("  circuit region=floor void=200000\n");
    assert_eq!(
        only_finding(&source, &java(&source)),
        (
            "E_ROUTE_CONGESTION",
            "circuit region=floor void=200000",
            "struct=room: `void=200000` takes the struct past 16777216 blocks, the most one structure holds".to_owned(),
            vec![(None, "Fix: lower `void`, or narrow the struct's `size=WxH`".to_owned())],
        ),
    );
}

/// The volume is counted before any member is coupled, so a struct a circuit could never fit
/// under is refused without a search; the observer that cannot couple shows the order.
#[test]
fn a_reservation_past_the_structure_volume_is_refused_before_its_members_are_coupled() {
    let observed = |void: &str| {
        room(&format!(
            "  door id=d side=front at=center\n  \
             observer id=o at=inside.back offset=1 y=0 facing=out -> sig.a\n  \
             door[id=d] opened_by=sig.a\n  \
             circuit region=floor void={void}\n"
        ))
    };
    let shallow = observed("3");
    assert_eq!(
        findings(&shallow, &java(&shallow).diagnostics)
            .into_iter()
            .map(|(code, line, ..)| (code, line))
            .collect::<Vec<_>>(),
        [(
            "E_ROUTE_UNREACHABLE_COMPONENT",
            "observer id=o at=inside.back offset=1 y=0 facing=out -> sig.a"
        )],
    );
    let deep = observed("200000");
    assert_eq!(
        only_finding(&deep, &java(&deep)),
        (
            "E_ROUTE_CONGESTION",
            "circuit region=floor void=200000",
            "struct=room: `void=200000` takes the struct past 16777216 blocks, the most one structure holds".to_owned(),
            vec![(None, "Fix: lower `void`, or narrow the struct's `size=WxH`".to_owned())],
        ),
    );
}

/// No deeper `void` or split of the logic shortens a tile the region holds in no turn.
#[test]
fn a_cell_longer_than_the_struct_is_refused_at_that_cell() {
    let other = "lever id=k at=inside.back offset=8 y=0 -> sig.b\n  \
                 lamp id=m at=inside.left offset=4 y=0 lit_by=sig.q\n  \
                 logic sig.q = sig.a and sig.b\n  ";
    for (void, other) in [(3, ""), (8, ""), (3, other)] {
        let source = room(&format!(
            "  door id=d side=front at=center\n  \
             lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
             logic sig.p = pulse(sig.a, 6)\n  \
             door[id=d] opened_by=sig.p\n  \
             {other}circuit region=floor void={void}\n",
        ));
        let out = java(&source);
        assert!(out.scoped.scopes.is_empty(), "a refused scope is left out");
        assert_eq!(
            only_finding(&source, &out),
            (
                "E_ROUTE_CONGESTION",
                "logic sig.p = pulse(sig.a, 6)",
                format!("struct=room: the reservation has no room left for this `TorchPulse` cell: its tile needs 19x3 columns clear of the other tiles' (region 15x11, void={void})"),
                vec![(
                    None,
                    "Fix: widen the struct's `size=WxH` so the region holds the tile's 19x3 columns".to_owned(),
                )],
            ),
            "{source}",
        );
    }
}

/// The pads and risers stand in the top two layers, nearer the cells' ports the shallower the
/// reservation, so a deeper `void` can give a cell room.
#[test]
fn a_cell_the_pads_and_risers_crowd_is_offered_a_deeper_void() {
    let crossbar = |void: u32| {
        load_example("crossbar.crn")
            .replace("struct crossbar size=12x10", "struct crossbar size=8x6")
            .replace("void=4", &format!("void={void}"))
    };
    let source = crossbar(3);
    let out = java(&source);
    assert!(out.scoped.scopes.is_empty(), "a refused scope is left out");
    assert_eq!(
        only_finding(&source, &out),
        (
            "E_ROUTE_CONGESTION",
            "logic sig.f1 = sig.a and sig.b",
            "struct=crossbar: the reservation has no room left for this `ComparatorAND` cell: its tile needs 3x6 columns clear of the other tiles' (region 10x8, void=3)".to_owned(),
            vec![(
                None,
                "Fix: widen the struct's `size=WxH` so the region has room for the tile's 3x6 columns clear of the other tiles', increase `void`, or split the logic across several scopes, each with its own `circuit` line".to_owned(),
            )],
        ),
    );
    let deeper = java(&crossbar(4));
    assert_eq!(deeper.diagnostics, []);
    assert_eq!(deeper.scoped.scopes.len(), 1);
}

#[test]
fn a_lone_cell_with_no_room_is_offered_no_split_of_the_logic() {
    for (void, deeper) in [(4, ", or increase `void`"), (5, "")] {
        let source = load_example("crossbar.crn")
            .replace("struct crossbar size=12x10", "struct crossbar size=6x4")
            .replace("void=4", &format!("void={void}"))
            .replace("  door  id=back  side=back  at=center\n", "")
            .replace("  logic sig.f2 = sig.a or sig.b\n", "")
            .replace("  door[id=back]  opened_by=sig.f2\n", "");
        assert_eq!(
            only_finding(&source, &java(&source)),
            (
                "E_ROUTE_CONGESTION",
                "logic sig.f1 = sig.a and sig.b",
                format!(
                    "struct=crossbar: the reservation has no room left for this `ComparatorAND` cell: its tile needs 3x6 columns clear of the other tiles' (region 8x6, void={void})"
                ),
                vec![(
                    None,
                    format!(
                        "Fix: widen the struct's `size=WxH` so the region has room for the tile's 3x6 columns clear of the other tiles'{deeper}"
                    ),
                )],
            ),
        );
    }
}

/// A region 8 wide holds the 9x3 tile turned.
#[test]
fn a_cell_with_no_room_beside_the_others_is_offered_a_split_of_the_logic() {
    for (size, region) in [("8x6", "10x8"), ("6x8", "8x10")] {
        let source = load_example("crossbar.crn")
            .replace(
                "struct crossbar size=12x10",
                &format!("struct crossbar size={size}"),
            )
            .replace("void=4", "void=5");
        let out = placement_of(&source, Edition::Bedrock);
        assert!(out.scoped.scopes.is_empty(), "a refused scope is left out");
        assert_eq!(
            only_finding(&source, &out),
            (
                "E_ROUTE_CONGESTION",
                "logic sig.f1 = sig.a and sig.b",
                format!("struct=crossbar: the reservation has no room left for this `TorchAND` cell: its tile needs 9x3 columns clear of the other tiles' (region {region}, void=5)"),
                vec![(
                    None,
                    "Fix: widen the struct's `size=WxH` so the region has room for the tile's 9x3 columns clear of the other tiles', or split the logic across several scopes, each with its own `circuit` line".to_owned(),
                )],
            ),
            "{size}",
        );
    }
}

/// A lever through `logic` to a door in [`room`], over a reservation of `void=3`.
fn lever_through(logic: &str) -> String {
    room(&format!(
        "  door id=d side=front at=center\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.a\n  {logic}\n  \
         door[id=d] opened_by=sig.p\n  circuit region=floor void=3\n"
    ))
}

#[test]
fn a_delay_whose_row_outruns_the_struct_is_refused_before_it_is_laid() {
    let fits = lever_through("logic sig.p = delay(sig.a, 6)");
    assert_eq!(java(&fits).diagnostics, []);
    for (stages, columns) in [(7, 16), (u32::MAX, 8_589_934_592_u64)] {
        let line = format!("logic sig.p = delay(sig.a, {stages})");
        let source = lever_through(&line);
        assert_eq!(
            only_finding(&source, &java(&source)),
            (
                "E_ROUTE_CONGESTION",
                line.as_str(),
                format!(
                    "struct=room: a `RepeaterDelay` of {stages} stages cannot be laid: its repeaters \
                     run in one row of {columns} columns, longer than the 15x11 struct it lies under"
                ),
                vec![(
                    None,
                    "Fix: use fewer stages, or widen the struct's `size=WxH`".to_owned()
                )],
            ),
        );
    }
}

#[test]
fn a_macro_of_more_stages_than_its_dust_carries_is_refused_at_its_line() {
    for (macro_, line, what, max, instead) in [
        (
            "pulse",
            "logic sig.p = pulse(sig.a, 7)",
            "a `pulse`'s inverted operand runs one block of dust past each of its repeaters",
            6,
            ", or write a longer pulse of `x` as `x and not delay(x, n)`",
        ),
        (
            "counter",
            "logic sig.p = counter(sig.a, 6)",
            "a `counter`'s lock runs past every stage on one strand of dust",
            5,
            "",
        ),
    ] {
        let source = room(&format!(
            "  door id=d side=front at=center\n  \
             lever id=l at=inside.back offset=4 y=0 -> sig.a\n  {line}\n  \
             door[id=d] opened_by=sig.p\n  circuit region=floor void=4\n"
        ));
        let name = if macro_ == "pulse" {
            "TorchPulse"
        } else {
            "RepeaterCounter"
        };
        let stages = max + 1;
        assert_eq!(
            only_finding(&source, &java(&source)),
            (
                "E_ATTENUATION_LIMIT",
                line,
                format!(
                    "struct=room: a {name} of {stages} stages cannot be built: {what}, so it holds at most {max} stages before the dust goes dark"
                ),
                vec![(None, format!("Fix: use at most {max} stages{instead}"))],
            ),
        );
    }
}

/// Components written where the circuit under the floor cannot reach them, and why.
struct Unreachable {
    /// The members, after the door.
    body: &'static str,
    /// Each refused component's line, the finding's text after `struct=room: `, and the lines its
    /// notes point at.
    refused: &'static [(&'static str, &'static str, &'static [&'static str])],
    fix: &'static str,
}

/// Levers and buttons written where or as no pad under the floor reaches them.
fn switches_out_of_reach() -> [Unreachable; 6] {
    [
        Unreachable {
            body: "  button id=b at=inside.back offset=4 y=1 -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "button id=b at=inside.back offset=4 y=1 -> sig.a",
                "the button `b` at y=1 cannot reach the circuit under the floor: a lever or button reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing up, `facing=up`, on a block that passes power, which it powers whole",
                &[],
            )],
            fix: "Fix: write `facing=up` to stand it on the floor, or set `y=0` on it",
        },
        Unreachable {
            body: "  lever id=l at=inside.left offset=4 y=1 facing=down -> sig.a\n  door[id=d] opened_by=sig.a\n  \
                   raw_block mat=minecraft:glass at=1,0,4\n",
            refused: &[(
                "lever id=l at=inside.left offset=4 y=1 facing=down -> sig.a",
                "the lever `l` at y=1 cannot reach the circuit under the floor: a lever or button reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing up, `facing=up`, on a block that passes power, which it powers whole",
                &[],
            )],
            fix: "Fix: write `facing=up` to stand it on the floor, and build the floor under it of a block that passes power, such as `@stone`, or set `y=0` on it",
        },
        Unreachable {
            body: "  lever id=l at=inside.left offset=4 y=1 -> sig.a\n  door[id=d] opened_by=sig.a\n  \
                   raw_block mat=minecraft:air at=1,0,4\n",
            refused: &[(
                "lever id=l at=inside.left offset=4 y=1 -> sig.a",
                "the lever `l` at y=1 cannot reach the circuit under the floor: a lever or button reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing up, `facing=up`, on a block that passes power, which it powers whole",
                &[],
            )],
            fix: "Fix: write `facing=up` and stand it on a floor block that passes power, or set `y=0` on it",
        },
        Unreachable {
            body: "  lever id=l at=inside.left offset=4 y=1 facing=up -> sig.a\n  door[id=d] opened_by=sig.a\n  \
                   raw_block mat=minecraft:air at=1,0,4\n",
            refused: &[(
                "lever id=l at=inside.left offset=4 y=1 facing=up -> sig.a",
                "the lever `l` at y=1 cannot reach the circuit under the floor: a lever or button reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing up, `facing=up`, on a block that passes power, which it powers whole",
                &[],
            )],
            fix: "Fix: stand it on a floor block that passes power, or set `y=0` on it",
        },
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=2 -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "lever id=l at=inside.back offset=4 y=2 -> sig.a",
                "the lever `l` at y=2 cannot reach the circuit under the floor: a lever or button reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing up, `facing=up`, on a block that passes power, which it powers whole",
                &[],
            )],
            fix: "Fix: set `y=1 facing=up` on it over a floor block that passes power, or `y=0`",
        },
        Unreachable {
            body: "  button id=b at=inside.back offset=4 y=2 facing=up -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "button id=b at=inside.back offset=4 y=2 facing=up -> sig.a",
                "the button `b` at y=2 cannot reach the circuit under the floor: a lever or button reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing up, `facing=up`, on a block that passes power, which it powers whole",
                &[],
            )],
            fix: "Fix: set `y=1` on it over a floor block that passes power, or `y=0`",
        },
    ]
}

/// Daylight detectors and pressure plates written where no pad under the floor reaches them.
fn sensors_out_of_reach() -> [Unreachable; 2] {
    [
        Unreachable {
            body: "  daylight id=s at=inside.back offset=4 y=1 -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "daylight id=s at=inside.back offset=4 y=1 -> sig.a",
                "the daylight `s` at y=1 cannot reach the circuit under the floor: a daylight detector reaches the layer under the floor only from the floor row `y = 0`, the row over it",
                &[],
            )],
            fix: "Fix: set `y=0` on it",
        },
        Unreachable {
            body: "  pressure_plate id=p at=inside.back offset=4 y=2 -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "pressure_plate id=p at=inside.back offset=4 y=2 -> sig.a",
                "the pressure_plate `p` at y=2 cannot reach the circuit under the floor: a pressure plate reaches the layer under the floor from the floor row `y = 0`, or from `y = 1` standing on a block that passes power, which it powers whole",
                &[],
            )],
            fix: "Fix: set `y=0` on the plate, or `y=1` over a floor block that passes power",
        },
    ]
}

/// Observers written where or as no pad under the floor reaches them.
fn observers_out_of_reach() -> [Unreachable; 8] {
    [
        Unreachable {
            body: "  observer id=o at=inside.back offset=4 y=1 facing=out -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "observer id=o at=inside.back offset=4 y=1 facing=out -> sig.a",
                "the observer `o` at y=1 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: write `facing=up` on the observer",
        },
        Unreachable {
            body: "  observer id=o at=inside.back offset=4 y=0 facing=out -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "observer id=o at=inside.back offset=4 y=0 facing=out -> sig.a",
                "the observer `o` at y=0 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: write `facing=up` on the observer",
        },
        Unreachable {
            body: "  observer id=o at=inside.back offset=4 y=2 facing=up -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "observer id=o at=inside.back offset=4 y=2 facing=up -> sig.a",
                "the observer `o` at y=2 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: set `y=0` on it, or `y=1` over a floor block that passes power",
        },
        Unreachable {
            body: "  observer id=o at=inside.back offset=4 y=2 facing=out -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "observer id=o at=inside.back offset=4 y=2 facing=out -> sig.a",
                "the observer `o` at y=2 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: write `facing=up` on the observer, and set `y=0`, or `y=1` over a floor block that passes power",
        },
        Unreachable {
            body: "  observer id=o at=inside.left offset=4 y=1 facing=out -> sig.a\n  door[id=d] opened_by=sig.a\n  \
                   raw_block mat=minecraft:glass at=1,0,4\n",
            refused: &[(
                "observer id=o at=inside.left offset=4 y=1 facing=out -> sig.a",
                "the observer `o` at y=1 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: write `facing=up` on the observer, and set `y=0` on it, or build the floor under it of a block that passes power, such as `@stone`",
        },
        Unreachable {
            body: "  observer id=o at=inside.left offset=4 y=1 facing=out -> sig.a\n  door[id=d] opened_by=sig.a\n  \
                   raw_block mat=minecraft:air at=1,0,4\n",
            refused: &[(
                "observer id=o at=inside.left offset=4 y=1 facing=out -> sig.a",
                "the observer `o` at y=1 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: write `facing=up` on the observer, and set `y=0` on it, or stand it on a floor block that passes power",
        },
        Unreachable {
            body: "  observer id=o at=inside.left offset=4 y=1 facing=up -> sig.a\n  door[id=d] opened_by=sig.a\n  \
                   raw_block mat=minecraft:air at=1,0,4\n",
            refused: &[(
                "observer id=o at=inside.left offset=4 y=1 facing=up -> sig.a",
                "the observer `o` at y=1 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: set `y=0` on it, or stand it on a floor block that passes power",
        },
        Unreachable {
            body: "  observer id=o at=inside.back offset=4 y=0 facing=down -> sig.a\n  door[id=d] opened_by=sig.a\n",
            refused: &[(
                "observer id=o at=inside.back offset=4 y=0 facing=down -> sig.a",
                "the observer `o` at y=0 cannot reach the circuit under the floor: an observer reaches the layer under the floor only looking up, so that its back powers the cell under it, from the floor row `y = 0` or from `y = 1` over a block that passes power",
                &[],
            )],
            fix: "Fix: write `facing=up` on the observer",
        },
    ]
}

/// Actuators that no riser under the floor can drive as they are written.
fn actuators_out_of_reach() -> [Unreachable; 7] {
    [
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  lamp id=m at=inside.left offset=4 y=3 lit_by=sig.a\n",
            refused: &[(
                "lamp id=m at=inside.left offset=4 y=3 lit_by=sig.a",
                "the lamp `m` at y=3 cannot reach the circuit under the floor: an actuator is driven from the layer under the floor, so it must stand in the floor row `y = 0`, or at `y = 1` over a floor block that passes power",
                &[],
            )],
            fix: "Fix: set `y=0` on it, or `y=1` over a floor block that passes power",
        },
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
                   lamp id=m at=inside.left offset=4 y=1 lit_by=sig.a\n  \
                   raw_block mat=minecraft:air at=1,0,4\n",
            refused: &[(
                "lamp id=m at=inside.left offset=4 y=1 lit_by=sig.a",
                "the lamp `m` at y=1 cannot reach the circuit under the floor: an actuator is driven from the layer under the floor, so it must stand in the floor row `y = 0`, or at `y = 1` over a floor block that passes power",
                &[],
            )],
            fix: "Fix: set `y=0` on it, or `y=1` over a floor block that passes power",
        },
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  door[id=d] opened_by=sig.a\n  \
                   raw_block mat=minecraft:air at=7,0,10\n",
            refused: &[(
                "door id=d side=front at=center",
                "the door `d` at y=1 cannot reach the circuit under the floor: a door is driven through the block under its lower half, so it must stand at `y = 1` over a floor block that passes power",
                &[],
            )],
            fix: "Fix: stand the door on a floor block that passes power",
        },
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  piston id=r at=inside.left offset=4 y=2 facing=down powered_by=sig.a\n",
            refused: &[(
                "piston id=r at=inside.left offset=4 y=2 facing=down powered_by=sig.a",
                "the piston `r` at y=2 cannot reach the circuit under the floor: a piston looking down would push into the torch that drives it from under the floor",
                &[],
            )],
            fix: "Fix: turn the piston with another `facing=`",
        },
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
                   lever id=k at=inside.back offset=8 y=0 -> sig.b\n  \
                   lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a\n  \
                   lamp id=n at=inside.left offset=5 y=0 lit_by=sig.b\n",
            refused: &[
                (
                    "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a",
                    "the lamp `m` at y=0 cannot reach the circuit under the floor: the block that drives it from under the floor would power what stands beside that block too",
                    &["lamp id=n at=inside.left offset=5 y=0 lit_by=sig.b"],
                ),
                (
                    "lamp id=n at=inside.left offset=5 y=0 lit_by=sig.b",
                    "the lamp `n` at y=0 cannot reach the circuit under the floor: the block that drives it from under the floor would power what stands beside that block too",
                    &["lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a"],
                ),
            ],
            fix: "Fix: move it, or what stands beside the block under it, so that no other actuator or block that power moves, and no Tier 0 part or raw member, touches that block",
        },
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
                   lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a\n  \
                   raw_block mat=minecraft:stone at=2,0,4\n",
            refused: &[(
                "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a",
                "the lamp `m` at y=0 cannot reach the circuit under the floor: the block that drives it from under the floor would power what stands beside that block too",
                &["raw_block mat=minecraft:stone at=2,0,4"],
            )],
            fix: "Fix: move it, or what stands beside the block under it, so that no other actuator or block that power moves, and no Tier 0 part or raw member, touches that block",
        },
        Unreachable {
            body: "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
                   lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a\n  \
                   redstone_dust at=2,0,4\n",
            refused: &[(
                "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a",
                "the lamp `m` at y=0 cannot reach the circuit under the floor: the block that drives it from under the floor would power what stands beside that block too",
                &["redstone_dust at=2,0,4"],
            )],
            fix: "Fix: move it, or what stands beside the block under it, so that no other actuator or block that power moves, and no Tier 0 part or raw member, touches that block",
        },
    ]
}

#[test]
fn a_component_the_circuit_cannot_reach_is_refused_on_its_line_with_its_reason() {
    for case in switches_out_of_reach()
        .into_iter()
        .chain(sensors_out_of_reach())
        .chain(observers_out_of_reach())
        .chain(actuators_out_of_reach())
    {
        let source = room(&format!(
            "  door id=d side=front at=center\n{body}  circuit region=floor void=3\n",
            body = case.body,
        ));
        for edition in [Edition::Java, Edition::Bedrock] {
            let out = placement_of(&source, edition);
            assert!(out.scoped.scopes.is_empty(), "{source}");
            let expected: Vec<_> = case
                .refused
                .iter()
                .map(|(line, primary, beside)| {
                    let notes = beside.iter().map(|line| {
                        (
                            Some(*line),
                            "the block that drives it touches this member, which it would power too"
                                .to_owned(),
                        )
                    });
                    (
                        "E_ROUTE_UNREACHABLE_COMPONENT",
                        *line,
                        format!("struct=room: {primary}"),
                        notes
                            .chain([(None, case.fix.to_owned())])
                            .collect::<Vec<_>>(),
                    )
                })
                .collect();
            assert_eq!(findings(&source, &out.diagnostics), expected, "{source}");
        }
    }
}

/// The reason a refusal gives for a lever or button out of reach of the circuit.
const SWITCH_REACH: &str = "a lever or button reaches the layer under the floor from the floor \
                            row `y = 0`, or from `y = 1` standing up, `facing=up`, on a block \
                            that passes power, which it powers whole";

/// The reason a refusal gives for an observer out of reach of the circuit.
const OBSERVER_REACH: &str = "an observer reaches the layer under the floor only looking up, so \
                              that its back powers the cell under it, from the floor row `y = 0` \
                              or from `y = 1` over a block that passes power";

/// The refusal of `named` on `line`, standing at `row` under `level y={lift}`, with `reason`,
/// the notes `laid` and `fix`.
fn lifted(
    line: &'static str,
    (named, row, lift): (&str, u32, u32),
    reason: &str,
    laid: Option<(&'static str, &str)>,
    fix: &str,
) -> Finding<'static> {
    let laid = laid.map(|(line, note)| (Some(line), note.to_owned()));
    (
        "E_ROUTE_UNREACHABLE_COMPONENT",
        line,
        format!(
            "struct=room: {named} at y={row}, under `level y={lift}`, cannot reach the circuit \
             under the floor: {reason}"
        ),
        laid.into_iter()
            .chain([(None, format!("Fix: {fix}"))])
            .collect(),
    )
}

#[test]
fn a_component_a_level_lifts_out_of_reach_is_moved_out_of_the_level() {
    let source = room(
        "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
         raw_block mat=minecraft:glass at=1,0,8\n  \
         level y=2\n    \
         button id=b at=inside.back offset=8 y=0 -> sig.b\n    \
         daylight id=s at=inside.back offset=11 y=0 -> sig.s\n    \
         pressure_plate id=p at=inside.front offset=3 y=0 -> sig.c\n    \
         observer id=q at=inside.front offset=11 y=0 facing=out -> sig.f\n    \
         lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a\n  \
         level y=1\n    \
         observer id=o at=inside.front offset=8 y=1 facing=up -> sig.d\n    \
         door id=d side=front at=center\n    \
         lamp id=n at=inside.left offset=8 y=0 lit_by=sig.a\n  \
         logic sig.e = sig.b or sig.c or sig.d or sig.f or sig.s\n  \
         door[id=d] opened_by=sig.e\n  \
         circuit region=floor void=3\n",
    );
    let out_of_level = "move it out of the `level` to the scope's top level, and set `y=0` on it";
    let expected = [
        lifted(
            "button id=b at=inside.back offset=8 y=0 -> sig.b",
            ("the button `b`", 2, 2),
            SWITCH_REACH,
            None,
            "move it out of the `level` to the scope's top level, and set `y=1 facing=up` on it \
             over a floor block that passes power, or `y=0`",
        ),
        lifted(
            "daylight id=s at=inside.back offset=11 y=0 -> sig.s",
            ("the daylight `s`", 2, 2),
            "a daylight detector reaches the layer under the floor only from the floor row \
             `y = 0`, the row over it",
            None,
            out_of_level,
        ),
        lifted(
            "pressure_plate id=p at=inside.front offset=3 y=0 -> sig.c",
            ("the pressure_plate `p`", 2, 2),
            "a pressure plate reaches the layer under the floor from the floor row `y = 0`, or \
             from `y = 1` standing on a block that passes power, which it powers whole",
            None,
            "move the plate out of the `level` to the scope's top level, and set `y=0` on it, or \
             `y=1` over a floor block that passes power",
        ),
        lifted(
            "observer id=q at=inside.front offset=11 y=0 facing=out -> sig.f",
            ("the observer `q`", 2, 2),
            OBSERVER_REACH,
            None,
            "write `facing=up` on the observer, move it out of the `level` to the scope's top \
             level, and set `y=0` on it, or `y=1` over a floor block that passes power",
        ),
        lifted(
            "observer id=o at=inside.front offset=8 y=1 facing=up -> sig.d",
            ("the observer `o`", 2, 1),
            OBSERVER_REACH,
            None,
            "move it out of the `level` to the scope's top level, and set `y=0` on it, or `y=1` \
             over a floor block that passes power",
        ),
        lifted(
            "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a",
            ("the lamp `m`", 2, 2),
            "an actuator is driven from the layer under the floor, so it must stand in the floor \
             row `y = 0`, or at `y = 1` over a floor block that passes power",
            None,
            &format!("{out_of_level}, or `y=1` over a floor block that passes power"),
        ),
        lifted(
            "lamp id=n at=inside.left offset=8 y=0 lit_by=sig.a",
            ("the lamp `n`", 1, 1),
            "the floor block under it, `minecraft:glass`, passes no power between it and the \
             layer under the floor",
            Some((
                "raw_block mat=minecraft:glass at=1,0,8",
                "the `minecraft:glass` under the lamp `n` is laid here",
            )),
            &format!(
                "build the floor under it of a block that passes power, such as `@stone`, or \
                 {out_of_level}"
            ),
        ),
        lifted(
            "door id=d side=front at=center",
            ("the door `d`", 2, 1),
            "a door is driven through the block under its lower half, so it must stand at \
             `y = 1` over a floor block that passes power",
            None,
            "move the door out of the `level` to the scope's top level, and stand it on a floor \
             block that passes power",
        ),
    ];
    for edition in [Edition::Java, Edition::Bedrock] {
        let out = placement_of(&source, edition);
        assert!(out.scoped.scopes.is_empty(), "{edition:?}");
        assert_eq!(findings(&source, &out.diagnostics), expected, "{edition:?}");
    }
}

#[test]
fn a_component_level_y_1_stands_over_the_floor_is_offered_first_what_that_row_needs() {
    let source = room(
        "  raw_block mat=minecraft:air at=6,0,9\n  \
         raw_block mat=minecraft:air at=10,0,9\n  \
         raw_block mat=minecraft:glass at=11,0,1\n  \
         raw_block mat=minecraft:air at=8,0,1\n  \
         raw_block mat=minecraft:glass at=4,0,1\n  \
         raw_block mat=minecraft:air at=1,0,4\n  \
         level y=1\n    \
         observer id=a at=inside.front offset=3 y=0 facing=down -> sig.a\n    \
         observer id=b at=inside.front offset=6 y=0 facing=up -> sig.b\n    \
         observer id=c at=inside.front offset=10 y=0 facing=down -> sig.c\n    \
         observer id=e at=inside.back offset=3 y=0 facing=down -> sig.e\n    \
         pressure_plate id=p at=inside.back offset=6 y=0 -> sig.p\n    \
         pressure_plate id=q at=inside.back offset=10 y=0 -> sig.q\n    \
         button id=t at=inside.left offset=8 y=0 -> sig.t\n    \
         lamp id=m at=inside.left offset=4 y=0 lit_by=sig.f\n  \
         logic sig.f = sig.a or sig.b or sig.c or sig.e or sig.p or sig.q or sig.t\n  \
         circuit region=floor void=3\n",
    );
    let out_of_level = "move it out of the `level` to the scope's top level, and set `y=0` on it";
    let raised =
        |line, named: &str, reason: &str, fix: &str| lifted(line, (named, 1, 1), reason, None, fix);
    let expected = [
        raised(
            "observer id=a at=inside.front offset=3 y=0 facing=down -> sig.a",
            "the observer `a`",
            OBSERVER_REACH,
            "write `facing=up` on the observer",
        ),
        raised(
            "observer id=b at=inside.front offset=6 y=0 facing=up -> sig.b",
            "the observer `b`",
            OBSERVER_REACH,
            &format!("stand the observer on a floor block that passes power, or {out_of_level}"),
        ),
        raised(
            "observer id=c at=inside.front offset=10 y=0 facing=down -> sig.c",
            "the observer `c`",
            OBSERVER_REACH,
            &format!(
                "write `facing=up` on the observer, and stand it on a floor block that passes \
                 power, or {out_of_level}"
            ),
        ),
        raised(
            "observer id=e at=inside.back offset=3 y=0 facing=down -> sig.e",
            "the observer `e`",
            OBSERVER_REACH,
            &format!(
                "write `facing=up` on the observer, and build the floor under it of a block that \
                 passes power, such as `@stone`, or {out_of_level}"
            ),
        ),
        raised(
            "pressure_plate id=p at=inside.back offset=6 y=0 -> sig.p",
            "the pressure_plate `p`",
            "a pressure plate reaches the layer under the floor from the floor row `y = 0`, or \
             from `y = 1` standing on a block that passes power, which it powers whole",
            &format!("stand the plate on a floor block that passes power, or {out_of_level}"),
        ),
        lifted(
            "pressure_plate id=q at=inside.back offset=10 y=0 -> sig.q",
            ("the pressure_plate `q`", 1, 1),
            "the floor block under it, `minecraft:glass`, passes no power between it and the \
             layer under the floor",
            Some((
                "raw_block mat=minecraft:glass at=4,0,1",
                "the `minecraft:glass` under the pressure_plate `q` is laid here",
            )),
            &format!(
                "build the floor under it of a block that passes power, such as `@stone`, or \
                 {out_of_level}"
            ),
        ),
        raised(
            "button id=t at=inside.left offset=8 y=0 -> sig.t",
            "the button `t`",
            SWITCH_REACH,
            "write `facing=up` to stand it on the floor",
        ),
        raised(
            "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.f",
            "the lamp `m`",
            "an actuator is driven from the layer under the floor, so it must stand in the floor \
             row `y = 0`, or at `y = 1` over a floor block that passes power",
            &format!("stand it on a floor block that passes power, or {out_of_level}"),
        ),
    ];
    for edition in [Edition::Java, Edition::Bedrock] {
        let out = placement_of(&source, edition);
        assert!(out.scoped.scopes.is_empty(), "{edition:?}");
        assert_eq!(findings(&source, &out.diagnostics), expected, "{edition:?}");
    }
}

#[test]
fn a_level_at_y_0_lifts_nothing_and_one_onto_a_floor_block_keeps_a_component_in_reach() {
    let source = room(
        "  door id=d side=front at=center\n  \
         level y=0\n    \
         lever id=l at=inside.back offset=4 y=2 -> sig.a\n  \
         door[id=d] opened_by=sig.a\n  \
         circuit region=floor void=3\n",
    );
    assert_eq!(
        findings(&source, &java(&source).diagnostics),
        [(
            "E_ROUTE_UNREACHABLE_COMPONENT",
            "lever id=l at=inside.back offset=4 y=2 -> sig.a",
            format!(
                "struct=room: the lever `l` at y=2 cannot reach the circuit under the floor: \
                 {SWITCH_REACH}"
            ),
            vec![(
                None,
                "Fix: set `y=1 facing=up` on it over a floor block that passes power, or `y=0`"
                    .to_owned()
            )],
        )],
    );
    let source = room(
        "  lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
         level y=1\n    \
         lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a\n  \
         circuit region=floor void=3\n",
    );
    let out = java(&source);
    assert_eq!(out.diagnostics, []);
    assert_eq!(out.scoped.scopes.len(), 1);
}

/// A room with a lamp in its floor row and `beside` the line of a member, bound to `@{token}`
/// through the slot `b`, that lays a block beside the lamp.
fn lamp_beside(token: &str, beside: &str) -> String {
    lamp_at(0, token, beside)
}

/// [`lamp_beside`] with the lamp at `y`.
fn lamp_at(y: u32, token: &str, beside: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n  slot b -> @{token}\n\n\
         struct room size=15x11\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  \
         door id=d side=front at=center\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
         lamp id=m at=inside.left offset=4 y={y} lit_by=sig.a\n  \
         {beside}\n  circuit region=floor void=3\n"
    )
}

#[test]
fn an_actuator_beside_or_under_a_block_that_power_moves_is_refused_whatever_member_lays_it() {
    let both = [Edition::Java, Edition::Bedrock].as_slice();
    let bedrock = [Edition::Bedrock].as_slice();
    let cases = [
        (
            "oak_trapdoor",
            "trapdoor id=h at=inside.left offset=5 y=0 mat_slot=b",
            [Edition::Java, Edition::Bedrock].as_slice(),
        ),
        (
            "note_block",
            "fill mat_slot=b from=2,0,4 to=2,0,4",
            &[Edition::Java, Edition::Bedrock],
        ),
        (
            "redstone_lamp",
            "floor mat_slot=b from=2,0,3 to=3,0,5",
            &[Edition::Java, Edition::Bedrock],
        ),
        ("note_block", "fill mat_slot=b from=1,1,4 to=1,1,4", both),
        ("redstone_wire", "fill mat_slot=b from=2,0,4 to=2,0,4", both),
        (
            "redstone_wall_torch",
            "fill mat_slot=b from=2,0,4 to=2,0,4",
            both,
        ),
        ("piglin_head", "fill mat_slot=b from=2,0,4 to=2,0,4", both),
        ("noteblock", "fill mat_slot=b from=2,0,4 to=2,0,4", bedrock),
        ("trapdoor", "fill mat_slot=b from=2,0,4 to=2,0,4", bedrock),
        (
            "golden_rail",
            "fill mat_slot=b from=2,0,4 to=2,0,4",
            bedrock,
        ),
        (
            "unpowered_repeater",
            "fill mat_slot=b from=2,0,4 to=2,0,4",
            bedrock,
        ),
        (
            "lit_redstone_lamp",
            "fill mat_slot=b from=2,0,4 to=2,0,4",
            bedrock,
        ),
        (
            "underwater_tnt",
            "fill mat_slot=b from=2,0,4 to=2,0,4",
            bedrock,
        ),
    ];
    for (token, beside, editions) in cases {
        let source = lamp_beside(token, beside);
        for &edition in editions {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [(
                    "E_ROUTE_UNREACHABLE_COMPONENT",
                    "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a",
                    "struct=room: the lamp `m` at y=0 cannot reach the circuit under the floor: the block that drives it from under the floor would power what stands beside that block too".to_owned(),
                    vec![
                        (
                            Some(beside),
                            "the block that drives it touches this member, which it would power too"
                                .to_owned(),
                        ),
                        (
                            None,
                            "Fix: move it, or what stands beside the block under it, so that no other actuator or block that power moves, and no Tier 0 part or raw member, touches that block".to_owned(),
                        ),
                    ],
                )],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// An observer gives power only to the block at its back, which faces away from the lamp.
#[test]
fn an_actuator_beside_a_block_that_gives_it_no_power_and_that_power_does_not_move_is_placed() {
    let both = [Edition::Java, Edition::Bedrock].as_slice();
    let cases = [
        ("stone", both),
        ("observer[facing=north]", both),
        ("noteblock", &[Edition::Java]),
        ("trapdoor", &[Edition::Java]),
    ];
    for (token, editions) in cases {
        let source = lamp_beside(token, "fill mat_slot=b from=2,0,4 to=2,0,4");
        for &edition in editions {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [],
                "{edition:?}\n{source}",
            );
        }
    }
}

const POWERED_OUTSIDE_FIX: &str = "Fix: move it, or what gives it power, so that no block that \
                                   gives power stands beside it or powers a block beside it, \
                                   other than a sensor whose signal drives it unchanged";

/// The refusal of `named` at `y`, on the line `line`, for power from outside the circuit that the
/// blocks `notes` lay give it, each beside it with `true`.
fn powered_outside<'a>(
    line: &'a str,
    named: &str,
    y: u32,
    notes: &[(&'a str, bool)],
) -> Finding<'a> {
    (
        "E_ROUTE_UNREACHABLE_COMPONENT",
        line,
        format!(
            "struct=room: {named} at y={y} cannot reach the circuit under the floor: a block \
             outside the circuit gives it power as well, so it would not follow its signal alone"
        ),
        notes
            .iter()
            .map(|&(laid, beside)| {
                let note = if beside {
                    format!("a block laid here gives {named} power from outside the circuit")
                } else {
                    format!(
                        "a block laid here powers a block beside {named}, which gives it power \
                         from outside the circuit"
                    )
                };
                (Some(laid), note)
            })
            .chain([(None, POWERED_OUTSIDE_FIX.to_owned())])
            .collect(),
    )
}

#[test]
fn an_actuator_beside_a_block_that_gives_power_is_refused_whatever_member_lays_it() {
    let both = [Edition::Java, Edition::Bedrock].as_slice();
    let floor_row = "fill mat_slot=b from=2,0,4 to=2,0,4";
    let row_over = "fill mat_slot=b from=2,1,4 to=2,1,4";
    let unread = "lever id=k at=inside.left offset=5 y=0 -> sig.unread";
    let cases = [
        ("redstone_block", 0, floor_row, both),
        ("lever", 0, floor_row, both),
        ("waxed_lightning_rod", 0, floor_row, both),
        ("target", 0, floor_row, both),
        ("daylight_detector", 0, floor_row, both),
        ("observer[facing=east]", 0, floor_row, both),
        (
            "daylight_detector_inverted",
            0,
            floor_row,
            &[Edition::Bedrock],
        ),
        ("redstone_block", 1, row_over, both),
        ("redstone_torch", 1, row_over, both),
        ("stone", 0, unread, both),
    ];
    for (token, y, beside, editions) in cases {
        let source = lamp_at(y, token, beside);
        let lamp = format!("lamp id=m at=inside.left offset=4 y={y} lit_by=sig.a");
        for &edition in editions {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [powered_outside(&lamp, "the lamp `m`", y, &[(beside, true)])],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// A lever hung on one face of a wall block and a lamp on the other.
const LEVER_BEHIND_LAMP: &str = "\
theme t:
  slot wall -> @cobblestone
struct room size=16x12
  floor mat_slot=wall
  walls mat_slot=wall height=4
  roof kind=flat mat_slot=wall overhang=1
  lever id=la at=inside.front offset=5 y=0 -> sig.a
  lamp id=o at=front.outside offset=5 y=0 lit_by=sig.o
  logic sig.o = not sig.a
  circuit region=floor void=4
";

/// A plate nothing reads, at `y=1` on the floor block beside a lamp.
const PLATE_BY_LAMP: &str = "\
theme t:
  slot wall -> @cobblestone
struct room size=16x12
  floor mat_slot=wall
  walls mat_slot=wall height=4
  roof kind=flat mat_slot=wall overhang=1
  pressure_plate id=pa at=inside.back offset=6 y=1
  lever id=lb at=inside.front offset=3 y=0 -> sig.b
  lamp id=o at=inside.back offset=7 y=0 lit_by=sig.o
  logic sig.o = sig.b
  circuit region=floor void=4
";

#[test]
fn an_actuator_beside_a_block_a_sensor_powers_whole_is_refused() {
    let cases = [
        (
            LEVER_BEHIND_LAMP,
            "lamp id=o at=front.outside offset=5 y=0 lit_by=sig.o",
            "lever id=la at=inside.front offset=5 y=0 -> sig.a",
        ),
        (
            PLATE_BY_LAMP,
            "lamp id=o at=inside.back offset=7 y=0 lit_by=sig.o",
            "pressure_plate id=pa at=inside.back offset=6 y=1",
        ),
    ];
    for (source, lamp, sensor) in cases {
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(source, &placement_of(source, edition).diagnostics),
                [powered_outside(lamp, "the lamp `o`", 0, &[(sensor, false)])],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// A sensor whose signal drives an actuator unchanged only gives it, earlier, the power the circuit
/// gives it.
#[test]
fn an_actuator_beside_a_sensor_whose_signal_drives_it_unchanged_is_placed() {
    let renamed = LEVER_BEHIND_LAMP.replace("logic sig.o = not sig.a", "logic sig.o = sig.a");
    let bound = LEVER_BEHIND_LAMP
        .replace("lit_by=sig.o", "lit_by=sig.a")
        .replace("  logic sig.o = not sig.a\n", "");
    for source in [renamed, bound] {
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [],
                "{edition:?}\n{source}",
            );
        }
    }
}

#[test]
fn a_sensor_whose_signal_drives_the_actuator_leaves_another_that_gives_it_power_refused() {
    let k = "lever id=k at=front.outside offset=6 y=0 -> sig.u";
    let source = LEVER_BEHIND_LAMP
        .replace("lit_by=sig.o", "lit_by=sig.a")
        .replace("  logic sig.o = not sig.a\n", &format!("  {k}\n"));
    let lamp = "lamp id=o at=front.outside offset=5 y=0 lit_by=sig.a";
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            findings(&source, &placement_of(&source, edition).diagnostics),
            [powered_outside(lamp, "the lamp `o`", 0, &[(k, true)])],
            "{edition:?}\n{source}",
        );
    }
}

/// Glass passes none of the lever's power to the lamp on its other face, and a block the target
/// cannot say of is taken to pass none.
#[test]
fn an_actuator_beside_a_block_a_sensor_powers_that_passes_no_power_is_placed() {
    for wall in ["@glass", "@dirt"] {
        let source = LEVER_BEHIND_LAMP.replace("@cobblestone", wall);
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// The lever the fill lays by the lamp gives it power, and the one by the floor block beside the
/// lamp powers that block, so the fill's one note says it gives the lamp power.
#[test]
fn a_member_laying_several_blocks_that_give_an_actuator_power_has_one_note() {
    let fill = "fill mat_slot=b from=2,0,3 to=2,0,4";
    let source = lamp_at(0, "lever[face=wall,facing=east]", fill);
    let lamp = "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a";
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            findings(&source, &placement_of(&source, edition).diagnostics),
            [powered_outside(lamp, "the lamp `m`", 0, &[(fill, true)])],
            "{edition:?}\n{source}",
        );
    }
}

/// The lever hangs on the wall block beside the door's upper half.
#[test]
fn an_actuator_of_two_cells_is_refused_for_power_its_upper_cell_takes() {
    let k = "lever id=k at=inside.front offset=6 y=2";
    let source = room(&format!(
        "  door id=d side=front at=center opened_by=sig.a\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.a\n  {k}\n  \
         circuit region=floor void=3\n"
    ));
    let door = "door id=d side=front at=center opened_by=sig.a";
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            findings(&source, &placement_of(&source, edition).diagnostics),
            [powered_outside(door, "the door `d`", 1, &[(k, false)])],
            "{edition:?}\n{source}",
        );
    }
}

/// A torch gives no power to the block it is attached to, on top of the lamp or hung on its side.
#[test]
fn an_actuator_a_torch_is_attached_to_is_placed() {
    for torch in [
        "redstone_torch at=1,2,4",
        "redstone_torch at=2,1,4 facing=east",
    ] {
        let source = lamp_at(1, "stone", torch);
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// [`lamp_at`] at `y=0` with a piston looking up in place of the lamp.
fn piston_beside(token: &str, beside: &str) -> String {
    lamp_at(0, token, beside).replace(
        "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a",
        PISTON_UP,
    )
}

const PISTON_UP: &str = "piston id=m at=inside.left offset=4 y=0 facing=up powered_by=sig.a";

/// A redstone block on the piston's head, or a lever hung on the block there, gives it no power.
#[test]
fn a_piston_given_power_only_through_its_front_is_placed() {
    let cases = [
        ("redstone_block", "fill mat_slot=b from=1,1,4 to=1,1,4"),
        (
            "lever[face=wall,facing=east]",
            "fill mat_slot=wall from=1,1,4 to=1,1,4\n  fill mat_slot=b from=2,1,4 to=2,1,4",
        ),
    ];
    for (token, lines) in cases {
        let source = piston_beside(token, lines);
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [],
                "{edition:?}\n{source}",
            );
        }
    }
}

#[test]
fn a_piston_given_power_through_a_side_is_refused() {
    let fill = "fill mat_slot=b from=2,0,4 to=2,0,4";
    let source = piston_beside("redstone_block", fill);
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            findings(&source, &placement_of(&source, edition).diagnostics),
            [powered_outside(
                PISTON_UP,
                "the piston `m`",
                0,
                &[(fill, true)]
            )],
            "{edition:?}\n{source}",
        );
    }
}

/// [`Named`], spelling `redstone_dust` as the game's `redstone_wire`, with what dust, a redstone
/// block and a full block are to the rules joining dust.
struct Joining;

impl TargetRegistry for Joining {
    fn lookup(&self, token: &str) -> Option<BlockState> {
        match token.split('.').next()? {
            "redstone_dust" => Some(BlockState::bare("minecraft:redstone_wire")),
            _ => Named.lookup(token),
        }
    }

    fn known_tokens(&self) -> Vec<String> {
        Named.known_tokens()
    }

    fn block_ids(&self) -> Option<BlockIdSet<'_>> {
        None
    }

    fn conducts(&self, state: &BlockState) -> Option<bool> {
        Named.conducts(state)
    }

    fn joins(&self, state: &BlockState) -> Option<Joins> {
        let sides: Faces = Face::SIDES.into_iter().collect();
        Some(match state.id.strip_prefix("minecraft:")? {
            "redstone_wire" => Joins {
                kind: Some(JoinKind::Dust),
                ..Joins::default()
            },
            "redstone_block" => Joins {
                sturdy: Faces::ALL,
                dust: sides,
                ..Joins::default()
            },
            "oak_planks" | "stone" | "redstone_lamp" => Joins {
                sturdy: Faces::ALL,
                ..Joins::default()
            },
            _ => return None,
        })
    }
}

/// Dust a redstone block joins runs straight through, into the lamp on its other side, whatever
/// sides its state writes; on Bedrock, which keeps no dot, a lone dust is a cross.
#[test]
fn an_actuator_dust_runs_into_is_refused_whatever_sides_the_dust_writes() {
    let both = [Edition::Java, Edition::Bedrock].as_slice();
    let block = "fill mat_slot=b from=3,1,4 to=3,1,4";
    let cases = [
        ("redstone_dust at=2,1,4 connect=none", Some(block), both),
        (
            "raw_block mat=minecraft:redstone_wire at=2,1,4",
            Some(block),
            both,
        ),
        (
            "raw_block mat=minecraft:redstone_wire[north=side,south=side,east=none,west=none] \
             at=2,1,4",
            Some(block),
            both,
        ),
        ("redstone_dust at=2,1,4", Some(block), both),
        ("redstone_dust at=2,1,4", None, both),
        (
            "redstone_dust at=2,1,4 connect=none",
            None,
            &[Edition::Bedrock],
        ),
    ];
    for (dust, block, editions) in cases {
        let lines = block.map_or_else(|| dust.to_owned(), |block| format!("{dust}\n  {block}"));
        let source = lamp_at(1, "redstone_block", &lines);
        let lamp = "lamp id=m at=inside.left offset=4 y=1 lit_by=sig.a";
        for &edition in editions {
            assert_eq!(
                findings(
                    &source,
                    &placement_against(&source, edition, &Joining).diagnostics
                ),
                [powered_outside(lamp, "the lamp `m`", 1, &[(dust, true)])],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// Java keeps a dot that nothing joins a dot, and a line of dust beside the lamp runs past it.
#[test]
fn an_actuator_beside_dust_that_does_not_run_into_it_is_placed() {
    let cases = [
        (
            "redstone_dust at=2,1,4 connect=none",
            [Edition::Java].as_slice(),
        ),
        (
            "redstone_dust at=1,1,3\n  redstone_dust at=2,1,3",
            &[Edition::Java, Edition::Bedrock],
        ),
    ];
    for (lines, editions) in cases {
        let source = lamp_at(1, "stone", lines);
        for &edition in editions {
            assert_eq!(
                findings(
                    &source,
                    &placement_against(&source, edition, &Joining).diagnostics
                ),
                [],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// Dust a row up on the far side joins the dot past glass, which conducts no power, and turns it
/// toward the lamp; stone there cuts the diagonal and leaves it a dot.
#[test]
fn a_dot_joined_past_a_block_that_does_not_conduct_runs_into_the_actuator_beyond_it() {
    let dot = "redstone_dust at=2,1,4 connect=none";
    let lamp = "lamp id=m at=inside.left offset=4 y=1 lit_by=sig.a";
    let refused = || powered_outside(lamp, "the lamp `m`", 1, &[(dot, true)]);
    for (over, expected) in [("glass", vec![refused()]), ("stone", Vec::new())] {
        let lines = format!(
            "{dot}\n  fill mat_slot=b from=3,1,4 to=3,1,4\n  redstone_dust at=3,2,4\n  \
             raw_block mat=minecraft:{over} at=2,2,4"
        );
        let source = lamp_at(1, "stone", &lines);
        assert_eq!(
            findings(
                &source,
                &placement_against(&source, Edition::Java, &Joining).diagnostics
            ),
            expected,
            "{over}\n{source}",
        );
    }
}

/// The dust on the floor block beside the lamp powers that block, which gives the lamp power.
#[test]
fn an_actuator_beside_a_block_dust_runs_into_is_refused() {
    let dust = "redstone_dust at=2,1,4 connect=none";
    let source = lamp_at(0, "stone", dust);
    let lamp = "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a";
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            findings(
                &source,
                &placement_against(&source, edition, &Joining).diagnostics
            ),
            [powered_outside(lamp, "the lamp `m`", 0, &[(dust, false)])],
            "{edition:?}\n{source}",
        );
    }
}

/// The lamp of [`over_floor`], at `y=1` over the floor cell [`UNDER_LAMP`].
const LAMP: &str = "lamp id=m at=inside.left offset=4 y=1 lit_by=sig.a";

/// The door of [`over_floor`], over the floor cell [`UNDER_DOOR`].
const DOOR: &str = "door id=d side=front at=center";

/// The floor cell under [`LAMP`].
const UNDER_LAMP: &str = "1,0,4";

/// The floor cell under [`DOOR`]'s lower half.
const UNDER_DOOR: &str = "7,0,10";

/// A room whose theme adds `rows`, with [`LAMP`] and [`DOOR`] driven by one lever, and `lines`
/// after them.
fn over_floor(rows: &str, lines: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n{rows}\n\
         struct room size=15x11\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  {DOOR}\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.a\n  {LAMP}\n  door[id=d] opened_by=sig.a\n\
         {lines}  circuit region=floor void=3\n"
    )
}

/// A `fill` of slot `b` from `from` to `to`.
fn fill(from: &str, to: &str) -> String {
    format!("fill mat_slot=b from={from} to={to}")
}

/// The refusal of `named` on `line` at `y=1`, for `reason`, with `notes` at their lines and `fix`.
fn refused_at_y_1<'a>(
    line: &'a str,
    named: &str,
    reason: &str,
    notes: &[(&'a str, String)],
    fix: &str,
) -> Finding<'a> {
    (
        "E_ROUTE_UNREACHABLE_COMPONENT",
        line,
        format!("struct=room: {named} at y=1 cannot reach the circuit under the floor: {reason}"),
        notes
            .iter()
            .map(|(line, note)| (Some(*line), note.clone()))
            .chain([(None, format!("Fix: {fix}"))])
            .collect(),
    )
}

/// The note at the member that lays the floor block under `named`.
fn laid_under(named: &str) -> String {
    format!("the floor block under {named} is laid here, and the riser would drive it too")
}

/// The note at the member that lays both the floor block under `named` and a block beside it.
fn laid_under_and_beside(named: &str) -> String {
    format!(
        "the floor block under {named} and a block beside it are laid here, and the riser would \
         drive them too"
    )
}

const MOVED_FIX: &str = "set `y=0` on it, or build the floor under it of a block that passes \
                         power and that power does not move, such as `@stone`";
const DOOR_MOVED_FIX: &str = "build the floor under the door of a block that passes power and \
                              that power does not move, such as `@stone`";
const PART_FIX: &str = "set `y=0` on it, or lay the floor under it with a member that is no Tier \
                        0 part or raw member, such as a `fill` of `@stone`";
const DOOR_PART_FIX: &str = "lay the floor under the door with a member that is no Tier 0 part \
                             or raw member, such as a `fill` of `@stone`";
const UNDER_AND_BESIDE_FIX: &str = "move it, or rebuild the floor block under it and what stands \
                                    beside that block, so that no other actuator or block that \
                                    power moves, and no Tier 0 part or raw member, is that block \
                                    or touches it";
const BESIDE_FIX: &str = "move it, or what stands beside the block under it, so that no other \
                          actuator or block that power moves, and no Tier 0 part or raw member, \
                          touches that block";
const BESIDE_NOTE: &str = "the block that drives it touches this member, which it would power too";

/// A `fill` of `@repeater` lays a block that power moves, not a Tier 0 part.
#[test]
fn an_actuator_over_a_floor_block_that_power_moves_is_refused_whatever_member_lays_it() {
    let both = [Edition::Java, Edition::Bedrock].as_slice();
    let under_lamp = fill(UNDER_LAMP, UNDER_LAMP);
    let under_door = fill(UNDER_DOOR, UNDER_DOOR);
    let cases = [
        (
            "note_block",
            &under_lamp,
            LAMP,
            "the lamp `m`",
            MOVED_FIX,
            both,
        ),
        (
            "redstone_lamp",
            &under_lamp,
            LAMP,
            "the lamp `m`",
            MOVED_FIX,
            both,
        ),
        (
            "repeater",
            &under_lamp,
            LAMP,
            "the lamp `m`",
            MOVED_FIX,
            both,
        ),
        (
            "note_block",
            &under_door,
            DOOR,
            "the door `d`",
            DOOR_MOVED_FIX,
            both,
        ),
        (
            "noteblock",
            &under_lamp,
            LAMP,
            "the lamp `m`",
            MOVED_FIX,
            &[Edition::Bedrock],
        ),
    ];
    for (token, under, refused, named, fix, editions) in cases {
        let source = over_floor(&format!("  slot b -> @{token}\n"), &format!("  {under}\n"));
        let block = format!("minecraft:{token}");
        for &edition in editions {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [refused_at_y_1(
                    refused,
                    named,
                    &format!(
                        "the floor block under it, `{block}`, is one that power moves, so the \
                         riser that drives it would drive that block too"
                    ),
                    &[(under.as_str(), laid_under(named))],
                    fix,
                )],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// Coupling takes a Tier 0 part or raw member for one that power moves, whatever block it lays.
#[test]
fn an_actuator_over_a_floor_block_a_raw_member_lays_is_offered_another_member_to_lay_it() {
    let under_lamp = format!("raw_block mat=minecraft:stone at={UNDER_LAMP}");
    let under_door = format!("raw_block mat=minecraft:stone at={UNDER_DOOR}");
    for (under, refused, named, fix) in [
        (&under_lamp, LAMP, "the lamp `m`", PART_FIX),
        (&under_door, DOOR, "the door `d`", DOOR_PART_FIX),
    ] {
        let source = over_floor("", &format!("  {under}\n"));
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [refused_at_y_1(
                    refused,
                    named,
                    "the floor block under it, `minecraft:stone`, is one a Tier 0 part or raw \
                     member lays, so the riser that drives it would drive that block too",
                    &[(under.as_str(), laid_under(named))],
                    fix,
                )],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// Setting `y=0`, or rebuilding the floor block alone, would leave what stands beside it.
#[test]
fn an_actuator_over_a_floor_block_beside_more_the_riser_would_drive_is_offered_a_fix_for_both() {
    let row = fill("1,0,3", "1,0,5");
    let beside = "raw_block mat=minecraft:stone at=2,0,4";
    let under = fill(UNDER_LAMP, UNDER_LAMP);
    let reason = "the floor block under it, `minecraft:note_block`, is one that power moves, so \
                  the riser that drives it would drive that block and what stands beside that \
                  block too";
    let both_laid = laid_under_and_beside("the lamp `m`");
    let cases = [
        (row.clone(), vec![(row.as_str(), both_laid)]),
        (
            format!("{under}\n  {beside}"),
            vec![
                (under.as_str(), laid_under("the lamp `m`")),
                (beside, BESIDE_NOTE.to_owned()),
            ],
        ),
    ];
    for (lines, notes) in &cases {
        let source = over_floor("  slot b -> @note_block\n", &format!("  {lines}\n"));
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [refused_at_y_1(
                    LAMP,
                    "the lamp `m`",
                    reason,
                    notes,
                    UNDER_AND_BESIDE_FIX
                )],
                "{edition:?}\n{source}",
            );
        }
    }
}

#[test]
fn an_actuator_at_y_1_beside_whose_floor_block_stands_one_that_power_moves_is_refused() {
    let beside_lamp = fill("2,0,4", "2,0,4");
    let beside_door = fill("6,0,10", "6,0,10");
    for (beside, refused, named) in [
        (&beside_lamp, LAMP, "the lamp `m`"),
        (&beside_door, DOOR, "the door `d`"),
    ] {
        let source = over_floor("  slot b -> @note_block\n", &format!("  {beside}\n"));
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [refused_at_y_1(
                    refused,
                    named,
                    "the block that drives it from under the floor would power what stands beside \
                     that block too",
                    &[(beside.as_str(), BESIDE_NOTE.to_owned())],
                    BESIDE_FIX,
                )],
                "{edition:?}\n{source}",
            );
        }
    }
}

#[test]
fn an_actuator_level_y_1_stands_over_a_floor_block_the_riser_would_drive_is_moved_out_of_the_level()
{
    let out_of_level = "move it out of the `level` to the scope's top level, and set `y=0` on it";
    let lamp = "lamp id=n at=inside.left offset=8 y=0 lit_by=sig.a";
    let moved = "fill mat_slot=b from=1,0,8 to=1,0,8";
    let part = "raw_block mat=minecraft:stone at=1,0,8";
    let cases = [
        (
            moved,
            "one that power moves",
            "minecraft:note_block",
            format!(
                "build the floor under it of a block that passes power and that power does not \
                 move, such as `@stone`, or {out_of_level}"
            ),
        ),
        (
            part,
            "one a Tier 0 part or raw member lays",
            "minecraft:stone",
            format!(
                "lay the floor under it with a member that is no Tier 0 part or raw member, such \
                 as a `fill` of `@stone`, or {out_of_level}"
            ),
        ),
    ];
    for (under, laid_by, block, fix) in cases {
        let source = over_floor(
            "  slot b -> @note_block\n",
            &format!("  {under}\n  level y=1\n    {lamp}\n"),
        );
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                findings(&source, &placement_of(&source, edition).diagnostics),
                [lifted(
                    lamp,
                    ("the lamp `n`", 1, 1),
                    &format!(
                        "the floor block under it, `{block}`, is {laid_by}, so the riser that \
                         drives it would drive that block too"
                    ),
                    Some((under, &laid_under("the lamp `n`"))),
                    &fix,
                )],
                "{edition:?}\n{source}",
            );
        }
    }
}

/// A floor block that power does not move and that gives no power may stand under an actuator.
#[test]
fn an_actuator_over_a_floor_block_power_does_not_move_is_placed_with_its_riser() {
    let both = [Edition::Java, Edition::Bedrock].as_slice();
    for (token, editions) in [("stone", both), ("noteblock", &[Edition::Java])] {
        let source = over_floor(
            &format!("  slot b -> @{token}\n"),
            &format!("  {}\n", fill(UNDER_LAMP, UNDER_LAMP)),
        );
        for &edition in editions {
            let risers = placed(&source, edition).scopes[0]
                .ir
                .tiles
                .iter()
                .filter(|tile| tile.kind == TileKind::Riser)
                .count();
            assert_eq!(risers, 2, "{edition:?}\n{source}");
        }
    }
}

/// The column of the block that the riser of `source`'s one actuator hangs its upper torch on.
fn upper_block_column(source: &str, edition: Edition) -> (i32, i32) {
    let scoped = placed(source, edition);
    let riser = scoped.scopes[0]
        .ir
        .tiles
        .iter()
        .find(|tile| tile.kind == TileKind::Riser)
        .expect("the actuator's riser");
    let at = riser.at(Rel::new(-1, 0, 0));
    (at.x, at.z)
}

/// The riser of a lamp over the floor turns towards the reservation's middle, its upper block
/// under `2,0,4`, when that cell lets it, which is not beside the lamp.
#[test]
fn a_riser_hangs_its_upper_torch_only_under_a_cell_holding_no_component_and_no_block_giving_power()
{
    let block = "fill mat_slot=b from=2,0,4 to=2,0,4";
    let sensor = "lever id=k at=inside.left offset=5 y=0 -> sig.unread";
    let cases = [
        ("stone", block.to_owned(), (2, 4)),
        ("redstone_block", block.to_owned(), (1, 5)),
        ("lever", block.to_owned(), (1, 5)),
        ("redstone_block", format!("{block}\n  {sensor}"), (1, 3)),
    ];
    for (token, beside, column) in cases {
        let source = lamp_at(1, token, &beside);
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                upper_block_column(&source, edition),
                column,
                "{edition:?}\n{source}",
            );
        }
    }
}

/// A room floored with `floor`, with a plate, a lamp and a door standing on it at `y=1`.
fn floored(floor: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n  slot fl -> {floor}\n\n\
         struct room size=15x11\n  floor mat_slot=fl\n  walls mat_slot=wall height=3\n  \
         door id=d side=front at=center\n  \
         pressure_plate id=p at=inside.back offset=4 y=1 -> sig.a\n  \
         lever id=l at=inside.back offset=8 y=0 -> sig.b\n  \
         lamp id=m at=inside.left offset=4 y=1 lit_by=sig.b\n  \
         door[id=d] opened_by=sig.a\n  circuit region=floor void=3\n"
    )
}

/// The refusal of `named`, on the line `line`, over glass that `laid` lays, with `fix`.
fn over_glass(line: &'static str, named: &str, laid: &'static str, fix: &str) -> Finding<'static> {
    (
        "E_ROUTE_UNREACHABLE_COMPONENT",
        line,
        format!(
            "struct=room: {named} at y=1 cannot reach the circuit under the floor: the floor block \
             under it, `minecraft:glass`, passes no power between it and the layer under the floor"
        ),
        vec![
            (
                Some(laid),
                format!("the `minecraft:glass` under {named} is laid here"),
            ),
            (None, format!("Fix: {fix}")),
        ],
    )
}

/// The fix of a component but a door over a floor block that passes no power.
const OFF_GLASS: &str =
    "set `y=0` on it, or build the floor under it of a block that passes power, such as `@stone`";

#[test]
fn a_component_over_a_floor_block_that_passes_no_power_is_refused_at_its_line() {
    let source = floored("@glass");
    for edition in [Edition::Java, Edition::Bedrock] {
        let out = placement_of(&source, edition);
        assert!(out.scoped.scopes.is_empty(), "{edition:?}");
        assert_eq!(
            findings(&source, &out.diagnostics),
            [
                over_glass(
                    "pressure_plate id=p at=inside.back offset=4 y=1 -> sig.a",
                    "the pressure_plate `p`",
                    "floor mat_slot=fl",
                    OFF_GLASS,
                ),
                over_glass(
                    "lamp id=m at=inside.left offset=4 y=1 lit_by=sig.b",
                    "the lamp `m`",
                    "floor mat_slot=fl",
                    OFF_GLASS,
                ),
                over_glass(
                    "door id=d side=front at=center",
                    "the door `d`",
                    "floor mat_slot=fl",
                    "build the floor under the door of a block that passes power, such as `@stone`",
                ),
            ],
            "{edition:?}",
        );
    }
}

#[test]
fn an_observer_looking_up_a_piston_or_a_dispenser_over_glass_is_refused_at_its_line() {
    let source = "theme t:\n  slot wall -> @oak_planks\n  slot fl -> @glass\n\n\
                  struct room size=15x11\n  floor mat_slot=fl\n  walls mat_slot=wall height=3\n  \
                  observer id=o at=inside.back offset=4 y=1 facing=up -> sig.a\n  \
                  piston id=r at=inside.left offset=4 y=1 powered_by=sig.a\n  \
                  dispenser id=s at=inside.right offset=4 y=1 fired_by=sig.a\n  \
                  circuit region=floor void=3\n";
    let out = placement_of(source, Edition::Java);
    assert_eq!(
        findings(source, &out.diagnostics),
        [
            over_glass(
                "observer id=o at=inside.back offset=4 y=1 facing=up -> sig.a",
                "the observer `o`",
                "floor mat_slot=fl",
                OFF_GLASS,
            ),
            over_glass(
                "piston id=r at=inside.left offset=4 y=1 powered_by=sig.a",
                "the piston `r`",
                "floor mat_slot=fl",
                OFF_GLASS,
            ),
            over_glass(
                "dispenser id=s at=inside.right offset=4 y=1 fired_by=sig.a",
                "the dispenser `s`",
                "floor mat_slot=fl",
                OFF_GLASS,
            ),
        ],
    );
}

#[test]
fn the_note_points_at_the_member_that_lays_the_block_under_the_component() {
    let floor = "floor mat_slot=fl";
    let source = floored("@stone").replace(
        floor,
        "floor mat_slot=fl\n  raw_block mat=minecraft:glass at=10,0,1\n  \
         raw_block mat=minecraft:glass at=12,0,8",
    );
    let out = placement_of(&source, Edition::Java);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [over_glass(
            "pressure_plate id=p at=inside.back offset=4 y=1 -> sig.a",
            "the pressure_plate `p`",
            "raw_block mat=minecraft:glass at=10,0,1",
            OFF_GLASS,
        )],
    );
    let source = floored("@glass").replace(
        floor,
        "floor mat_slot=fl\n  raw_block mat=minecraft:glass at=10,0,1",
    );
    let out = placement_of(&source, Edition::Java);
    assert_eq!(
        findings(&source, &out.diagnostics),
        [
            over_glass(
                "pressure_plate id=p at=inside.back offset=4 y=1 -> sig.a",
                "the pressure_plate `p`",
                "raw_block mat=minecraft:glass at=10,0,1",
                OFF_GLASS,
            ),
            over_glass(
                "lamp id=m at=inside.left offset=4 y=1 lit_by=sig.b",
                "the lamp `m`",
                floor,
                OFF_GLASS,
            ),
            over_glass(
                "door id=d side=front at=center",
                "the door `d`",
                floor,
                "build the floor under the door of a block that passes power, such as `@stone`",
            ),
        ],
    );
}

#[test]
fn a_component_over_a_floor_block_that_passes_power_or_that_the_target_cannot_say_of_is_met() {
    for floor in ["@oak_planks", "@cobblestone", "@dirt"] {
        let source = floored(floor);
        for edition in [Edition::Java, Edition::Bedrock] {
            let out = placement_of(&source, edition);
            assert_eq!(out.diagnostics, [], "{floor} {edition:?}");
            assert_eq!(out.scoped.scopes.len(), 1, "{floor} {edition:?}");
        }
    }
}

/// The lever beside the lamp gives it power, but its signal drives the lamp unchanged, so the lamp
/// is not refused for it; the lever's pad and the riser's torches have no room side by side.
#[test]
fn a_pad_and_a_riser_side_by_side_have_no_room_under_the_floor() {
    let source = room(
        "  door id=d side=front at=center\n  \
         lever id=l at=inside.left offset=5 y=0 -> sig.a\n  \
         lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a\n  \
         circuit region=floor void=3\n",
    );
    for edition in [Edition::Java, Edition::Bedrock] {
        let out = placement_of(&source, edition);
        assert!(out.scoped.scopes.is_empty(), "{edition:?}");
        assert_eq!(
            findings(&source, &out.diagnostics),
            [(
                "E_ROUTE_CONGESTION",
                "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.a",
                "struct=room: the layers under this component have no room for the torches that \
                 carry its signal up to it: each way of laying them leaves the reservation or \
                 meets another component's"
                    .to_owned(),
                vec![(
                    None,
                    "Fix: move the component away from the struct's edge and from the other \
                     components beside it"
                        .to_owned(),
                )],
            )],
            "{edition:?}",
        );
    }
}

/// [`a_pad_and_a_riser_side_by_side_have_no_room_under_the_floor`] with the lever's signal
/// inverted before it drives the lamp.
#[test]
fn a_sensor_beside_an_actuator_its_signal_drives_changed_gives_it_power_from_outside() {
    let lever = "lever id=l at=inside.left offset=5 y=0 -> sig.a";
    let lamp = "lamp id=m at=inside.left offset=4 y=0 lit_by=sig.o";
    let source = room(&format!(
        "  door id=d side=front at=center\n  {lever}\n  {lamp}\n  logic sig.o = not sig.a\n  \
         circuit region=floor void=3\n"
    ));
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            findings(&source, &placement_of(&source, edition).diagnostics),
            [powered_outside(lamp, "the lamp `m`", 0, &[(lever, true)])],
            "{edition:?}\n{source}",
        );
    }
}

/// A lamp in a corner whose riser could turn only two ways the reservation holds, with `west` and a
/// trapped chest on the floor row over where each of those would run its dust, lit by `sensor`'s
/// signal.
fn riser_cornered(west: &str, sensor: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot chest -> @trapped_chest\n\
         struct s size=16x14\n  floor mat_slot=wall\n  walls mat_slot=wall height=4\n  \
         roof kind=flat mat_slot=wall overhang=1\n  \
         {west}\n  {SOUTH_CHEST}\n  {sensor}\n  \
         lamp id=o at=inside.back offset=2 y=0 lit_by=sig.b\n  \
         circuit region=floor void=4\n"
    )
}

const WEST_CHEST: &str = "fill mat_slot=chest from=10,0,1 to=10,0,1";

const WEST_PLATE: &str = "pressure_plate id=sa at=inside.back offset=5 y=0";

const SOUTH_CHEST: &str = "fill mat_slot=chest from=13,0,4 to=13,0,4";

/// A riser no turn of which keeps its dust from under a floor-row block that powers the block
/// under it whole is refused, naming each such block under a turn that otherwise keeps room. Lit
/// by a lever beside it, the turn whose upper block would stand under the lever keeps no room.
#[test]
fn a_riser_whose_every_turn_runs_dust_under_a_powered_circuit_block_names_what_powers_it() {
    let plate = "pressure_plate id=sb at=inside.left offset=11 y=0 -> sig.b";
    let lever = "lever id=l at=inside.back offset=3 y=0 -> sig.b";
    let note = |block: &str| {
        format!(
            "the `{block}` this lays on the floor row powers the circuit block under it whole, \
             and dust under that block would read it"
        )
    };
    let chest = note("minecraft:trapped_chest");
    let cases = [
        (
            WEST_CHEST,
            plate,
            vec![(WEST_CHEST, chest.clone()), (SOUTH_CHEST, chest.clone())],
        ),
        (WEST_CHEST, lever, vec![(SOUTH_CHEST, chest.clone())]),
        (
            WEST_PLATE,
            plate,
            vec![
                (WEST_PLATE, note("pressure_plate")),
                (SOUTH_CHEST, chest.clone()),
            ],
        ),
    ];
    for (west, sensor, noted) in cases {
        let source = riser_cornered(west, sensor);
        let notes: Vec<_> = noted
            .into_iter()
            .map(|(line, note)| (Some(line), note))
            .chain([(
                None,
                "Fix: move the component away from the struct's edge, from the other components \
                 beside it and from the floor-row blocks noted, or move those blocks"
                    .to_owned(),
            )])
            .collect();
        for edition in [Edition::Java, Edition::Bedrock] {
            let out = placement_of(&source, edition);
            assert!(out.scoped.scopes.is_empty(), "{edition:?}");
            assert_eq!(
                findings(&source, &out.diagnostics),
                [(
                    "E_ROUTE_CONGESTION",
                    "lamp id=o at=inside.back offset=2 y=0 lit_by=sig.b",
                    "struct=s: the layers under this component have no room for the torches that \
                     carry its signal up to it: each way of laying them leaves the reservation, \
                     meets another component's or runs dust under the circuit block that a \
                     floor-row block powers whole"
                        .to_owned(),
                    notes.clone(),
                )],
                "{edition:?} {west} {sensor}",
            );
        }
    }
}

/// One `circuit` line that reserves nothing where it stands, and the finding the pass makes of it.
struct RejectedLine {
    /// `size=` header of the scope, or empty for none.
    size: &'static str,
    /// How many `level` blocks the line is nested under.
    levels: usize,
    line: &'static str,
    /// The primary after `this ``circuit`` line reserves no room ...: `.
    reason: &'static str,
    fix: &'static str,
}

/// One case per `CircuitRegionDefect` variant of where the line stands, plus a second `level` for
/// the nesting one.
fn rejected_lines() -> [RejectedLine; 3] {
    let nested = RejectedLine {
        size: " size=15x11",
        levels: 1,
        line: "circuit region=floor void=3",
        reason: "it is written under a `level`, and only a `circuit` line at the scope's top level is read as a reservation",
        fix: "Fix: move the `circuit` line out of the `level` to the scope's top level. That changes nothing else about it: a reservation lies under the scope's base plane, and no pass reads a `level`'s `y=` for a `circuit` line",
    };
    [
        RejectedLine {
            levels: 2,
            ..nested
        },
        nested,
        RejectedLine {
            size: "",
            levels: 0,
            line: "circuit region=floor void=3",
            reason: "the enclosing scope has no `size=WxH` header for it to reserve within",
            fix: "Fix: give the enclosing scope a `size=WxH` header",
        },
    ]
}

/// One `circuit` line per `CircuitRegionDefect` and `VoidDefect` variant of the line's own
/// `region=` or `void=`.
const LINES_THAT_RESERVE_NOTHING_AS_WRITTEN: [&str; 5] = [
    "circuit void=3",
    "circuit region=3 void=3",
    "circuit region=\"\" void=3",
    "circuit region=floor",
    "circuit region=floor void=deep",
];

/// [`gate`]'s members in `keyword s{size}`, then `lines` at the body's top level.
fn gate_with_lines(keyword: &str, size: &str, lines: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @oak_planks\n\n\
         {keyword} s{size}\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  door id=d side=front at=center\n  \
         pressure_plate id=p at=inside.front offset=3 y=0 -> sig.a\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.b\n  \
         logic sig.open = sig.a or sig.b\n  door[id=d] opened_by=sig.open\n{lines}"
    )
}

/// Each case runs under a `struct` and a `def`, since the walk reads the two in separate loops.
#[test]
fn each_circuit_line_that_reserves_nothing_where_it_stands_is_refused_on_that_line() {
    for case in &rejected_lines() {
        for keyword in ["struct", "def"] {
            let mut lines = String::new();
            let mut indent = String::from("  ");
            for y in 0..case.levels {
                let _ = writeln!(lines, "{indent}level y={y}");
                indent.push_str("  ");
            }
            let _ = writeln!(lines, "{indent}{}", case.line);
            let source = gate_with_lines(keyword, case.size, &lines);
            let out = java(&source);
            assert!(out.scoped.scopes.is_empty(), "{source}");
            assert_eq!(
                only_finding(&source, &out),
                (
                    "E_NO_CIRCUIT_REGION",
                    case.line,
                    format!(
                        "this `circuit` line reserves no room for the scope's redstone cells or actuators: {}",
                        case.reason,
                    ),
                    vec![(None, case.fix.to_owned())],
                ),
                "{source}",
            );
        }
    }
}

/// Block-array lowering refuses such a line as `E_INVALID_MEMBER` in every scope, and a build it
/// refuses never places.
#[test]
fn a_circuit_line_whose_own_arguments_reserve_nothing_is_left_to_lowering() {
    for line in LINES_THAT_RESERVE_NOTHING_AS_WRITTEN {
        for keyword in ["struct", "def"] {
            let source = gate_with_lines(keyword, " size=15x11", &format!("  {line}\n"));
            let out = java(&source);
            assert!(out.scoped.scopes.is_empty(), "{source}");
            assert_eq!(out.diagnostics, [], "{source}");
        }
    }
}

#[test]
fn the_first_of_two_rejected_lines_is_the_one_reported() {
    let source = gate_with_lines(
        "struct",
        "",
        "  circuit region=floor void=3\n  circuit region=basement void=3\n",
    );
    let (code, line, primary, _) = only_finding(&source, &java(&source));
    assert_eq!(
        (code, line, primary.as_str()),
        (
            "E_NO_CIRCUIT_REGION",
            "circuit region=floor void=3",
            "this `circuit` line reserves no room for the scope's redstone cells or actuators: \
             the enclosing scope has no `size=WxH` header for it to reserve within",
        ),
    );
}

/// Refusing the second line is `check`'s `E_DUPLICATE_CIRCUIT`.
#[test]
fn a_usable_circuit_line_beside_a_rejected_one_places_with_no_finding() {
    for lines in [
        "  circuit region=floor void=0\n  circuit region=basement void=3\n",
        "  circuit region=basement void=3\n  circuit region=3 void=0\n",
        "  circuit region=basement void=3\n  circuit region=floor void=4\n",
    ] {
        let out = java(&gate_with_lines("struct", " size=15x11", lines));
        assert_eq!(out.diagnostics, [], "{lines}");
        let [scope] = out.scoped.scopes.as_slice() else {
            panic!("the scope places: {lines}{:?}", out.scoped.scopes);
        };
        assert_eq!(
            (scope.ir.region.label.as_str(), scope.ir.region.void()),
            ("basement", 3),
            "{lines}"
        );
    }
}

#[test]
fn a_scope_with_no_circuit_line_is_told_what_its_kind_can_do() {
    let structure = gate_with_lines("struct", " size=15x11", "");
    assert_eq!(
        only_finding(&structure, &java(&structure)),
        (
            "E_NO_CIRCUIT_REGION",
            "logic sig.open = sig.a or sig.b",
            "this scope has redstone cells or actuators to build but no `circuit` line at its top level to reserve room for them".to_owned(),
            vec![(
                None,
                "Fix: add a `circuit region=<label> void=3` line at the top level of the scope, with a non-empty label naming the reservation (`region=floor`, `region=basement`). `void=` reserves the layers under the scope's base plane, and a circuit needs 3".to_owned(),
            )],
        ),
    );

    let wired = room(
        "  door id=d side=front at=center\n  \
         lever id=l at=inside.back offset=4 y=0 -> sig.a\n  \
         door[id=d] opened_by=sig.a\n",
    );
    let found = java(&wired).diagnostics;
    let read = wired.find("opened_by=sig.a").expect("the binding") + "opened_by=".len();
    assert_eq!(
        found
            .iter()
            .map(|d| (d.code.as_str(), d.span.clone()))
            .collect::<Vec<_>>(),
        [("E_NO_CIRCUIT_REGION", read..read + "sig.a".len())],
        "a scope with no cell is told at the signal its actuator reads",
    );

    // `check` refuses these rows in a `site`; a library caller reaches placement without it.
    let site = "theme t:\n  slot wall -> @oak_planks\n\n\
                site s\n  \
                pressure_plate id=p at=front.outside offset=0 y=0 -> sig.a\n  \
                pressure_plate id=q at=inside.front  offset=1 y=0 -> sig.b\n  \
                logic sig.open = sig.a or sig.b\n  \
                door id=d side=front at=center opened_by=sig.open\n  \
                circuit region=floor void=3\n";
    assert_eq!(
        only_finding(site, &java(site)),
        (
            "E_NO_CIRCUIT_REGION",
            "logic sig.open = sig.a or sig.b",
            "this `site` has redstone cells or actuators to build, and a `site` has no base plane of its own to reserve room under".to_owned(),
            vec![(
                None,
                "Fix: move the redstone into a `struct` or `def` with a `size=WxH` header and a `circuit region=<label> void=<N>` line at its top level".to_owned(),
            )],
        ),
    );
}

#[test]
fn multiple_scopes_place_independently() {
    let source = "theme t:\n  slot wall -> @oak_planks\n\n\
                  struct alpha size=9x7\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  door id=d side=front at=center\n  \
                  pressure_plate id=p at=inside.front offset=2 y=0 -> sig.a\n  \
                  logic sig.na = not sig.a\n  door[id=d] opened_by=sig.na\n  \
                  circuit region=floor void=3\n\n\
                  struct beta size=9x7\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  door id=e side=front at=center\n  \
                  pressure_plate id=q at=inside.front offset=2 y=0 -> sig.b\n  \
                  logic sig.nb = not sig.b\n  door[id=e] opened_by=sig.nb\n";
    let out = placement_of(source, Edition::Bedrock);
    let names: Vec<&str> = out.scoped.scopes.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["alpha"], "beta declares no reservation");
    let codes: Vec<&str> = out.diagnostics.iter().map(|d| d.code.as_str()).collect();
    assert_eq!(codes, ["E_NO_CIRCUIT_REGION"]);
}

#[test]
fn an_actuator_over_a_floor_of_a_block_that_power_moves_is_refused_and_a_sensor_is_placed() {
    let source = floored("@command_block");
    let reason = "the floor block under it, `minecraft:command_block`, is one that power moves, so \
                  the riser that drives it would drive that block and what stands beside that \
                  block too";
    let refused = |line: &'static str, named: &str| {
        refused_at_y_1(
            line,
            named,
            reason,
            &[("floor mat_slot=fl", laid_under_and_beside(named))],
            UNDER_AND_BESIDE_FIX,
        )
    };
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(
            findings(&source, &placement_of(&source, edition).diagnostics),
            [
                refused(
                    "lamp id=m at=inside.left offset=4 y=1 lit_by=sig.b",
                    "the lamp `m`",
                ),
                refused("door id=d side=front at=center", "the door `d`"),
            ],
            "{edition:?}",
        );
    }
}
