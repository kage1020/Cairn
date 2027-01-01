//! A `connect` row joins two different ports, so one that names a port at both ends is refused
//! and records no walkway (`spec/components-editing-sites` "Ports and `connect`").

use cairn_lang_core::check::DiagnosticCode;
use cairn_lang_core::resolve::{Resolution, resolve};
use cairn_lang_core::{lower, parse};

use crate::common::{code_spans, span_of};

/// A finding as its code, the text it points at, its primary and its notes.
type Found<'a> = (DiagnosticCode, &'a str, &'a str, Vec<&'a str>);

fn resolved(source: &str) -> Resolution {
    resolve(&lower(&parse(source).expect("parse")), None)
}

fn found<'a>(source: &'a str, resolution: &'a Resolution) -> Vec<Found<'a>> {
    resolution
        .diagnostics
        .iter()
        .map(|d| {
            (
                d.code,
                &source[d.span.clone()],
                d.primary.as_str(),
                d.notes.iter().map(|n| n.message.as_str()).collect(),
            )
        })
        .collect()
}

/// A site of two `hut`s, whose def carries the ports `ports`, and the `connect` row `row`.
fn site(ports: &str, row: &str) -> String {
    format!(
        "theme t:\n  slot floor -> @oak_planks\n  slot wall -> @stone_bricks\n  \
         slot step -> @oak_stairs\n\n\
         def hut size=5x5:\n  floor mat_slot=floor\n  walls mat_slot=wall height=3\n{ports}\n\
         site s:\n  place id=a use=hut theme=t at=origin\n  \
         place id=b use=hut theme=t east_of=a gap=2\n  {row}\n"
    )
}

/// A door, a window, a second door and a window under a `level`, and an eave stair with an id.
const FOUR_PORTS: &str = "  door id=d side=front at=center\n  \
                          window id=w side=left offset=1 y=1 size=1x1 mat_slot=wall\n  \
                          door id=back side=back at=center\n  \
                          roof kind=flat mat_slot=wall overhang=1\n  \
                          stair id=eave kind=stairs side=right half=bottom mat_slot=step\n  \
                          level y=0\n    \
                          window id=up side=right offset=1 y=1 size=1x1 mat_slot=wall\n";

#[test]
fn a_connect_naming_one_port_at_both_ends_names_the_other_ports_of_its_placement() {
    let source = site(FOUR_PORTS, "connect a.d to a.d path=@gravel");
    let resolution = resolved(&source);
    assert_eq!(
        found(&source, &resolution),
        [(
            DiagnosticCode::SelfConnect,
            "connect a.d to a.d path=@gravel",
            "`connect a.d to a.d` joins port `a.d` to itself",
            vec![
                "a walkway runs between two different ports: write another port of `def hut` \
                 (used by `place a`) at one end, such as `a.w`, `a.back`, or `a.up`, or a port of \
                 another `place` of site `s`",
            ],
        )],
    );
    assert_eq!(resolution.connects, []);
}

#[test]
fn a_connect_naming_the_only_port_of_its_def_at_both_ends_asks_for_another_place() {
    let source = site("  door id=d side=front at=center\n", "connect b.d to b.d");
    let resolution = resolved(&source);
    assert_eq!(
        found(&source, &resolution),
        [
            (
                DiagnosticCode::SelfConnect,
                "connect b.d to b.d",
                "`connect b.d to b.d` joins port `b.d` to itself",
                vec![
                    "a walkway runs between two different ports: write a port of another \
                     `place` of site `s` at one end, or give `def hut` (used by `place b`) \
                     another `door` or `window` with an `id=`",
                ],
            ),
            (
                DiagnosticCode::MissingPathMaterial,
                "connect b.d to b.d",
                "`connect` requires a `path=` material to lay the walkway",
                vec!["add `path=@gravel` (or another `@token`) to the end of the `connect` line"],
            ),
        ],
    );
    assert_eq!(resolution.connects, []);
}

#[test]
fn a_connect_joining_two_ports_of_one_placement_or_one_port_of_two_resolves() {
    for row in [
        "connect a.d to a.back path=@gravel",
        "connect a.d to b.d path=@gravel",
    ] {
        let source = site(FOUR_PORTS, row);
        let resolution = resolved(&source);
        assert_eq!(found(&source, &resolution), [], "{row}");
        assert_eq!(resolution.connects.len(), 1, "{row}");
    }
}

#[test]
fn a_self_connect_through_a_port_that_does_not_resolve_is_only_the_port_finding() {
    let source = site(FOUR_PORTS, "connect a.dd to a.dd path=@gravel");
    let resolution = resolved(&source);
    assert_eq!(
        code_spans(&resolution.diagnostics),
        [
            ("E_UNRESOLVED_PORT", span_of(&source, "a.dd", 0)),
            ("E_UNRESOLVED_PORT", span_of(&source, "a.dd", 1)),
        ],
    );
}

#[test]
fn a_connect_naming_one_id_of_no_opening_at_both_ends_is_a_port_finding_at_each() {
    let source = site(FOUR_PORTS, "connect a.eave to a.eave path=@gravel");
    let resolution = resolved(&source);
    let refusal = (
        DiagnosticCode::UnresolvedPort,
        "a.eave",
        "port `eave` of `def hut` (used by `place a`) names a `stair`, and only a door or window \
         is a port",
        vec![
            "a walkway enters through a wall the source opened: put `id=eave` on a `door` or \
             `window` of `def hut` instead",
        ],
    );
    assert_eq!(found(&source, &resolution), [refusal.clone(), refusal]);
    assert_eq!(
        code_spans(&resolution.diagnostics),
        [
            ("E_UNRESOLVED_PORT", span_of(&source, "a.eave", 0)),
            ("E_UNRESOLVED_PORT", span_of(&source, "a.eave", 1)),
        ],
    );
    assert_eq!(resolution.connects, []);
}

#[test]
fn a_self_connect_names_up_to_three_other_ports_none_of_them_ambiguous() {
    // `w` is carried in the body and under the `level`, so writing it would be ambiguous.
    let ports = "  door id=d side=front at=center\n  \
                 window id=w side=left offset=1 y=1 size=1x1 mat_slot=wall\n  \
                 level y=0\n    \
                 window id=w side=right offset=1 y=1 size=1x1 mat_slot=wall\n    \
                 window id=x side=right offset=3 y=1 size=1x1 mat_slot=wall\n";
    let more = "    window id=y side=back offset=1 y=1 size=1x1 mat_slot=wall\n    \
                window id=z side=back offset=3 y=1 size=1x1 mat_slot=wall\n";
    for (ports, listed) in [
        (ports.to_owned(), "such as `a.x`"),
        (format!("{ports}{more}"), "such as `a.x`, `a.y`, or `a.z`"),
        (
            format!("{ports}{more}    window id=v side=left offset=3 y=1 size=1x1 mat_slot=wall\n"),
            "such as `a.x`, `a.y`, `a.z`, or 1 more",
        ),
    ] {
        let source = site(&ports, "connect a.d to a.d path=@gravel");
        let resolution = resolved(&source);
        let note = format!(
            "a walkway runs between two different ports: write another port of `def hut` (used \
             by `place a`) at one end, {listed}, or a port of another `place` of site `s`"
        );
        assert_eq!(
            found(&source, &resolution),
            [(
                DiagnosticCode::SelfConnect,
                "connect a.d to a.d path=@gravel",
                "`connect a.d to a.d` joins port `a.d` to itself",
                vec![note.as_str()],
            )],
            "{listed}",
        );
    }
}
