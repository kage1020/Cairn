//! `E_NO_PORTABLE_IMPL`: a component of the built struct that reads another through a block
//! update (`spec/redstone` "Edition differences").

use cairn_lang_core::Edition;
use cairn_lang_core::block_array::TargetRegistry;
use cairn_lang_redstone::{Diagnostic, verify_portable};

use crate::common::{Named, built, edition_netlist_from_source};

/// What [`verify_portable`] finds in `src` built for `edition` against [`Named`], with `registry`
/// saying which blocks pass power.
fn verified(src: &str, edition: Edition, registry: Option<&dyn TargetRegistry>) -> Vec<Diagnostic> {
    let (netlist, intent) = edition_netlist_from_source(src, edition);
    verify_portable(&netlist, &intent, &built(&intent, edition), registry)
}

/// A 7x5 struct of 4-row walls under a flat roof one voxel past them, then `members`; the
/// overhang puts the back wall at `z=1`, and along it `offset=2` is `x=5`.
fn room(members: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\n\
         struct s size=7x5\n  walls mat_slot=wall height=4\n  \
         roof kind=flat mat_slot=wall overhang=1\n{members}  circuit region=floor void=2\n"
    )
}

/// Each finding on `edition` as the text it points at, its primary and its notes.
fn found(src: &str, edition: Edition) -> Vec<(String, String, Vec<String>)> {
    found_with(src, edition, Some(&Named))
}

/// [`found`], with `registry` saying which blocks pass power.
fn found_with(
    src: &str,
    edition: Edition,
    registry: Option<&dyn TargetRegistry>,
) -> Vec<(String, String, Vec<String>)> {
    verified(src, edition, registry)
        .into_iter()
        .map(|d| {
            assert_eq!(d.code.as_str(), "E_NO_PORTABLE_IMPL");
            (
                src[d.span.clone()].to_owned(),
                d.primary,
                d.notes.into_iter().map(|note| note.message).collect(),
            )
        })
        .collect()
}

/// The finding the line `actuator`, called `named`, gets on Java when what is called `source`
/// powers the cell above it.
fn quasi_connected(actuator: &str, named: &str, source: &str) -> (String, String, Vec<String>) {
    (
        actuator.to_owned(),
        format!(
            "struct=s: on java, {named} also takes power from {source} through the cell above \
             it, and acts on it only once a block update reaches it: this circuit requires \
             update-order (quasi-connectivity) semantics"
        ),
        vec![
            format!("{source} powers the cell above {named} from here"),
            "bedrock has no quasi-connectivity, so this is no dependence on order there".to_owned(),
            format!(
                "Fix: move {source} so that no block that gives power, and no block it powers \
                 through, stands beside the cell above {named}, or redesign the logic to be \
                 order-independent; or build it by hand as raw members under an `@edition java` \
                 guard"
            ),
        ],
    )
}

/// The piston every QC case below drives.
const PISTON: &str = "piston id=p at=inside.back offset=2 y=1 powered_by=sig.p";

/// [`room`] holding `lines` and driving the piston and dispenser `p` from the sensor's `sig.a`.
fn wired(lines: &[&str]) -> String {
    let mut members = String::new();
    for line in lines {
        members.push_str("  ");
        members.push_str(line);
        members.push('\n');
    }
    members.push_str("  logic sig.p = not sig.a\n");
    room(&members)
}

#[test]
fn a_java_piston_or_dispenser_a_sensor_powers_only_through_the_cell_above_it_is_refused() {
    for (actuator, keyword) in [
        (
            "piston id=p at=inside.back offset=2 y=1 powered_by=sig.p",
            "piston",
        ),
        (
            "dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p",
            "dispenser",
        ),
    ] {
        let named = format!("the {keyword} `p`");
        // Two rows up and diagonally above, each beside the cell above; behind the wall, through
        // the block it hangs on.
        for (sensor, source) in [
            (
                "lever id=sw at=inside.back offset=2 y=3 -> sig.a",
                "the lever `sw`",
            ),
            (
                "lever id=sw at=inside.back offset=3 y=2 -> sig.a",
                "the lever `sw`",
            ),
            (
                "lever id=sw at=back.outside offset=2 y=2 -> sig.a",
                "the lever `sw`",
            ),
            (
                "button id=sw at=inside.back offset=2 y=3 -> sig.a",
                "the button `sw`",
            ),
            (
                "button id=sw at=back.outside offset=2 y=2 -> sig.a",
                "the button `sw`",
            ),
        ] {
            let src = wired(&[actuator, sensor]);
            assert_eq!(
                found(&src, Edition::Java),
                [quasi_connected(actuator, &named, source)],
                "{sensor}"
            );
            assert_eq!(found(&src, Edition::Bedrock), [], "{sensor}");
        }
    }
}

#[test]
fn a_piston_takes_no_power_through_its_front_and_a_dispenser_takes_it_through_every_face() {
    let lever = "lever id=sw at=inside.back offset=2 y=2 -> sig.a";
    let piston = "piston id=p at=inside.back offset=2 y=1 facing=up powered_by=sig.p";
    let src = wired(&[piston, lever]);
    assert_eq!(
        found(&src, Edition::Java),
        [quasi_connected(piston, "the piston `p`", "the lever `sw`")],
    );
    assert_eq!(found(&src, Edition::Bedrock), []);
    let dispenser = "dispenser id=p at=inside.back offset=2 y=1 facing=up fired_by=sig.p";
    assert_eq!(found(&wired(&[dispenser, lever]), Edition::Java), []);
}

#[test]
fn an_observer_powers_the_cell_behind_it_and_the_block_there_whole() {
    let behind_is_the_wall = "observer id=sw at=inside.back offset=2 y=2 -> sig.a";
    assert_eq!(
        found(&wired(&[PISTON, behind_is_the_wall]), Edition::Java),
        [quasi_connected(
            PISTON,
            "the piston `p`",
            "the observer `sw`"
        )],
    );
    let behind_is_the_piston = "observer id=sw at=inside.back offset=2 y=2 facing=up -> sig.a";
    assert_eq!(
        found(&wired(&[PISTON, behind_is_the_piston]), Edition::Java),
        []
    );
}

#[test]
fn power_passes_through_any_block_but_air_a_sensor_a_piston_and_a_door() {
    // Beside the cell above, with the observer's back to it.
    let observer = "observer id=sw at=inside.back offset=4 y=2 facing=right -> sig.a";
    for block in [
        "lamp id=lp at=inside.back offset=3 y=2",
        "dispenser id=lp at=inside.back offset=3 y=2",
        "raw_block mat=minecraft:cobblestone at=3,2,1",
    ] {
        assert_eq!(
            found(&wired(&[PISTON, block, observer]), Edition::Java),
            [quasi_connected(
                PISTON,
                "the piston `p`",
                "the observer `sw`"
            )],
            "{block}"
        );
    }
    let piston = "piston id=lp at=inside.back offset=3 y=2";
    assert_eq!(
        found(&wired(&[PISTON, piston, observer]), Edition::Java),
        []
    );
    let over_air = "observer id=sw at=inside.back offset=3 y=3 facing=up -> sig.a";
    assert_eq!(found(&wired(&[PISTON, over_air]), Edition::Java), []);
}

#[test]
fn a_block_the_target_says_passes_no_power_carries_none_to_the_cell_above() {
    let observer = "observer id=sw at=inside.back offset=4 y=2 facing=right -> sig.a";
    let src = wired(&[PISTON, "raw_block mat=minecraft:glass at=3,2,1", observer]);
    assert_eq!(found(&src, Edition::Java), []);
    assert_eq!(
        found_with(&src, Edition::Java, None),
        [quasi_connected(
            PISTON,
            "the piston `p`",
            "the observer `sw`"
        )],
    );
}

#[test]
fn a_pressure_plate_powers_the_block_under_it_whole_and_daylight_powers_none() {
    let stone = "raw_block mat=minecraft:stone at=4,2,1";
    let plate = "pressure_plate id=sw at=inside.back offset=2 y=3 -> sig.a";
    assert_eq!(found(&wired(&[PISTON, stone, plate]), Edition::Java), []);
    let daylight = "daylight id=sw at=inside.back offset=2 y=3 -> sig.a";
    assert_eq!(
        found(&wired(&[PISTON, stone, daylight]), Edition::Java),
        [quasi_connected(
            PISTON,
            "the piston `p`",
            "the daylight `sw`"
        )],
    );
}

#[test]
fn an_unnamed_piston_and_lever_are_called_by_their_keywords() {
    let piston = "piston at=inside.back offset=2 y=1 powered_by=sig.p";
    let lever = "lever at=inside.back offset=2 y=3 -> sig.a";
    assert_eq!(
        found(&wired(&[piston, lever]), Edition::Java),
        [quasi_connected(piston, "the piston", "the lever")],
    );
}

#[test]
fn findings_follow_the_order_of_their_lines() {
    let dispenser = "dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p";
    let observer = "observer id=ob at=inside.back offset=5 y=2 facing=left -> sig.o";
    let src = wired(&[
        dispenser,
        "lever id=sw at=inside.back offset=2 y=3 -> sig.a",
        "lamp id=lp at=inside.back offset=4 y=2 lit_by=sig.l",
        observer,
        "logic sig.l = sig.a and not sig.o",
    ]);
    let pointed: Vec<String> = found(&src, Edition::Java)
        .into_iter()
        .map(|(line, _, _)| line)
        .collect();
    assert_eq!(pointed, [dispenser, observer]);
}

#[test]
fn a_piston_a_sensor_powers_directly_or_not_at_all_is_left_alone() {
    for (actuator, lever) in [
        // The lever above the piston powers it on both editions.
        (
            "piston id=p at=inside.back offset=2 y=1 powered_by=sig.p",
            "lever id=sw at=inside.back offset=2 y=2 -> sig.a",
        ),
        // Too far to reach the cell above.
        (
            "piston id=p at=inside.back offset=2 y=1 powered_by=sig.p",
            "lever id=sw at=inside.back offset=4 y=2 -> sig.a",
        ),
        // A piston no binding drives is no part of the circuit.
        (
            "piston id=p at=inside.back offset=2 y=1",
            "lever id=sw at=inside.back offset=2 y=3 -> sig.a",
        ),
        // A lamp acts on its power at once.
        (
            "lamp id=p at=inside.back offset=2 y=1 lit_by=sig.p",
            "lever id=sw at=inside.back offset=2 y=3 -> sig.a",
        ),
    ] {
        let src = room(&format!(
            "  {actuator}\n  {lever}\n  lamp id=lp at=inside.front offset=1 y=1 lit_by=sig.a\n  \
             logic sig.p = not sig.a\n"
        ));
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                found(&src, edition),
                [],
                "{actuator}\n{lever} on {edition:?}"
            );
        }
    }
}

/// [`room`] holding `lines`, whose piston or dispenser `p` a lever far from it drives inverted.
fn beside_a_block(lines: &[&str]) -> String {
    let mut lines = lines.to_vec();
    lines.push("lever id=sw at=inside.front offset=1 y=1 -> sig.a");
    wired(&lines)
}

#[test]
fn a_block_that_gives_power_over_the_cell_above_a_java_actuator_is_refused_whatever_lays_it() {
    for (actuator, named) in [
        (PISTON, "the piston `p`"),
        (
            "dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p",
            "the dispenser `p`",
        ),
    ] {
        for (giver, source) in [
            // Over the cell above, then diagonally over the actuator.
            (
                "raw_block mat=minecraft:redstone_block at=4,3,1",
                "the block `minecraft:redstone_block`",
            ),
            (
                "raw_block mat=minecraft:redstone_block at=5,2,1",
                "the block `minecraft:redstone_block`",
            ),
            (
                "raw_block mat=minecraft:redstone_block at=4,2,2",
                "the block `minecraft:redstone_block`",
            ),
            (
                "raw_block mat=minecraft:target at=4,3,1",
                "the block `minecraft:target`",
            ),
            (
                "raw_block mat=minecraft:daylight_detector at=4,3,1",
                "the block `minecraft:daylight_detector`",
            ),
            (
                "redstone_torch at=inside.back offset=2 y=3",
                "the block `minecraft:redstone_torch`",
            ),
        ] {
            let src = beside_a_block(&[actuator, giver]);
            assert_eq!(
                found(&src, Edition::Java),
                [quasi_connected(actuator, named, source)],
                "{giver}"
            );
            assert_eq!(found(&src, Edition::Bedrock), [], "{giver}");
        }
    }
}

#[test]
fn power_that_may_also_reach_a_java_actuator_through_a_block_the_target_cannot_answer_for_is_refused()
 {
    let lever = "raw_block mat=minecraft:lever[face=floor,facing=south] at=5,2,1";
    let unknown = "raw_block mat=create:brass_block at=5,1,1";
    assert_eq!(
        found(&beside_a_block(&[PISTON, unknown, lever]), Edition::Java),
        [quasi_connected(
            PISTON,
            "the piston `p`",
            "the block `minecraft:lever`"
        )],
    );
    // Coupling refuses power that surely reaches the piston.
    let stone = "raw_block mat=minecraft:stone at=5,1,1";
    assert_eq!(
        found(&beside_a_block(&[PISTON, stone, lever]), Edition::Java),
        []
    );
}

#[test]
fn dust_that_points_into_the_cell_above_a_java_piston_is_refused_and_a_dot_is_not() {
    let line = "raw_block mat=minecraft:redstone_wire[east=side,west=side] at=3,2,1";
    assert_eq!(
        found(&beside_a_block(&[PISTON, line]), Edition::Java),
        [quasi_connected(
            PISTON,
            "the piston `p`",
            "the block `minecraft:redstone_wire`"
        )],
    );
    let dot = "raw_block mat=minecraft:redstone_wire at=3,2,1";
    assert_eq!(found(&beside_a_block(&[PISTON, dot]), Edition::Java), []);
}

#[test]
fn a_redstone_block_in_front_of_a_java_pistons_head_gives_the_cell_it_stands_in_no_power() {
    let piston = "piston id=p at=inside.back offset=2 y=1 facing=up powered_by=sig.p";
    let block = "raw_block mat=minecraft:redstone_block at=4,2,1";
    assert_eq!(found(&beside_a_block(&[piston, block]), Edition::Java), []);
}

#[test]
fn a_sensor_whose_signal_drives_a_java_dispenser_unchanged_may_power_the_cell_above_it() {
    let lever = "lever id=sw at=inside.back offset=2 y=3 -> sig.a";
    for (bound, logic) in [
        ("sig.a", ""),
        ("sig.p", "  logic sig.p = sig.a\n"),
        ("sig.p", "  logic sig.n = sig.a\n  logic sig.p = sig.n\n"),
    ] {
        let dispenser = format!("dispenser id=p at=inside.back offset=2 y=1 fired_by={bound}");
        let src = room(&format!("  {dispenser}\n  {lever}\n{logic}"));
        assert_eq!(found(&src, Edition::Java), [], "{logic}");
        let beside = "raw_block mat=minecraft:redstone_block at=5,2,1";
        let src = room(&format!("  {dispenser}\n  {lever}\n  {beside}\n{logic}"));
        assert_eq!(
            found(&src, Edition::Java),
            [quasi_connected(
                &dispenser,
                "the dispenser `p`",
                "the block `minecraft:redstone_block`"
            )],
            "{logic}"
        );
    }
}

#[test]
fn an_observer_watching_what_the_circuit_drives_is_refused_on_every_edition() {
    let watches_the_lamp = (
        "  lamp id=lp at=inside.back offset=2 y=2 lit_by=sig.l\n",
        "observer id=ob at=inside.back offset=3 y=2 facing=left -> sig.o",
        "the lamp `lp`",
        "the lamp `lp`, which the circuit drives",
    );
    let watches_the_head = (
        "  piston id=pi at=inside.back offset=2 y=1 powered_by=sig.l\n",
        "observer id=ob at=inside.front offset=4 y=1 facing=in -> sig.o",
        "the piston `pi`",
        "the cell the piston `pi`'s head moves into, and the circuit drives that piston",
    );
    let signal = "sig.l";
    for (actuator, observer, named, watches) in [watches_the_lamp, watches_the_head] {
        let src = room(&format!(
            "{actuator}  {observer}\n  lever id=sw at=inside.front offset=1 y=2 -> sig.a\n  \
             logic sig.l = sig.a and not sig.o\n"
        ));
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(
                found(&src, edition),
                [(
                    observer.to_owned(),
                    format!(
                        "struct=s: this observer watches {watches}, so its signal is the \
                         circuit's own change read back through a block update: this circuit \
                         requires update-order (BUD) semantics"
                    ),
                    vec![
                        format!("{named} is driven by {signal} here"),
                        format!(
                            "Fix: redesign the logic to be order-independent: an observer \
                             pulses on each change, as `edge_rising({signal}) or \
                             edge_falling({signal})` does in `logic`; or build the observer by \
                             hand as a raw member"
                        ),
                    ],
                )],
                "{observer} on {edition:?}",
            );
        }
    }
}

#[test]
fn the_note_points_at_the_binding_that_drives_the_actuator() {
    let src = room(
        "  door id=d side=front at=center\n  door[id=d] opened_by=sig.l\n  \
         observer id=ob at=inside.front offset=3 y=1 facing=out -> sig.o\n  \
         lever id=sw at=inside.back offset=1 y=1 -> sig.a\n  logic sig.l = sig.a or sig.o\n",
    );
    let pointed: Vec<(&str, Vec<Option<&str>>)> = verified(&src, Edition::Java, Some(&Named))
        .iter()
        .map(|d| {
            (
                &src[d.span.clone()],
                d.notes
                    .iter()
                    .map(|note| note.span.clone().map(|span| &src[span]))
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        pointed,
        [(
            "observer id=ob at=inside.front offset=3 y=1 facing=out -> sig.o",
            vec![Some("sig.l"), None],
        )],
    );
}

#[test]
fn a_quasi_connected_actuator_notes_each_member_that_powers_the_cell_above_it() {
    let lever = "lever id=sw at=inside.back offset=2 y=3 -> sig.a";
    let block = "raw_fill mat=minecraft:redstone_block from=5,2,1 to=5,2,2";
    let src = wired(&[block, PISTON, lever]);
    let reported: Vec<(String, Vec<Option<&str>>)> = verified(&src, Edition::Java, Some(&Named))
        .into_iter()
        .map(|d| {
            let pointed = d.notes.iter().map(|note| Some(&src[note.span.clone()?]));
            (d.primary, pointed.collect())
        })
        .collect();
    let (_, primary, _) = quasi_connected(
        PISTON,
        "the piston `p`",
        "the block `minecraft:redstone_block` and the lever `sw`",
    );
    assert_eq!(
        reported,
        [(primary, vec![Some(block), Some(lever), None, None])],
    );
}

#[test]
fn an_observer_with_no_tail_or_watching_what_nothing_drives_is_left_alone() {
    for (lamp, observer) in [
        (
            "lamp id=lp at=inside.back offset=2 y=2",
            "observer id=ob at=inside.back offset=3 y=2 facing=left -> sig.o",
        ),
        (
            "lamp id=lp at=inside.back offset=2 y=2 lit_by=sig.x",
            "observer id=ob at=inside.back offset=3 y=2 facing=left",
        ),
        (
            "lamp id=lp at=inside.back offset=2 y=2 lit_by=sig.o",
            "observer id=ob at=inside.back offset=3 y=2 facing=right -> sig.o",
        ),
    ] {
        let src = room(&format!(
            "  {lamp}\n  {observer}\n  lever id=sw at=inside.front offset=1 y=2 -> sig.a\n  \
             logic sig.x = sig.a\n  lamp id=l2 at=inside.front offset=2 y=2 lit_by=sig.x\n"
        ));
        for edition in [Edition::Java, Edition::Bedrock] {
            assert_eq!(found(&src, edition), [], "{lamp}\n{observer}");
        }
    }
}

#[test]
fn an_observer_watching_the_frame_round_a_driven_door_is_left_alone() {
    let wall = "  slot wall -> @cobblestone\n";
    let src = room(
        "  door id=d side=front at=center opened_by=sig.a\n  \
         observer id=ob at=inside.front offset=2 y=2 facing=out -> sig.o\n  \
         lever id=sw at=inside.back offset=1 y=2 -> sig.a\n",
    )
    .replacen(wall, &format!("{wall}  door[id=d] -> frame=@stone\n"), 1);
    for edition in [Edition::Java, Edition::Bedrock] {
        assert_eq!(found(&src, edition), [], "{edition:?}");
    }
}

#[test]
fn a_def_placed_twice_is_reported_once_under_the_def() {
    let src = "theme t:\n  slot wall -> @cobblestone\n\n\
               def hut size=7x5:\n  walls mat_slot=wall height=4\n  \
               roof kind=flat mat_slot=wall overhang=1\n  \
               dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p\n  \
               lever id=sw at=inside.back offset=2 y=3 -> sig.a\n  logic sig.p = not sig.a\n  \
               circuit region=floor void=2\n\n\
               site v:\n  place id=a use=hut theme=t at=origin\n  \
               place id=b use=hut theme=t east_of=a gap=2\n";
    let (actuator, primary, notes) = quasi_connected(
        "dispenser id=p at=inside.back offset=2 y=1 fired_by=sig.p",
        "the dispenser `p`",
        "the lever `sw`",
    );
    assert_eq!(
        found(src, Edition::Java),
        [(actuator, primary.replace("struct=s:", "def=hut:"), notes)],
    );
}
