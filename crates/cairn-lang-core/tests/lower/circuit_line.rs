//! A `circuit` line whose `region=` or `void=` reserves nothing is refused on its line, in one
//! wording for every such `void=` and once in each scope, whether lowering builds the scope or
//! skips it (`spec/redstone` "Place-and-route").

use cairn_lang_core::DiagnosticCode;

use crate::common::{Finding, findings, lowered};

/// A floored struct whose `circuit` line writes `void`, or none when `void` is empty.
fn reserving(void: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\
         struct s size=12x10\n  floor mat_slot=wall\n  circuit region=floor{void}\n"
    )
}

const FIX: &str = "Fix: set `void=3`, or `void=4` when the logic holds a `counter`";

#[test]
fn a_void_that_is_not_a_whole_number_from_1_to_4294967295_is_refused_with_the_layers_to_write() {
    for (written, described) in [
        ("3.5", "decimal `3.5`"),
        ("abc", "identifier `abc`"),
        ("\"3\"", "string `\"3\"`"),
        ("[3]", "a list"),
        ("0", "integer `0`"),
        ("4294967296", "integer `4294967296`"),
    ] {
        let source = reserving(&format!(" void={written}"));
        let primary = format!(
            "this `circuit` line reserves nothing: its `void=` must be a whole number from 1 to \
             4294967295, the layers it reserves under the base plane, not {described}"
        );
        assert_eq!(
            findings(&source, &lowered(&source)),
            [(
                DiagnosticCode::InvalidMember,
                format!("circuit region=floor void={written}").as_str(),
                primary.as_str(),
                vec![FIX],
            )],
            "{written}",
        );
    }
}

#[test]
fn a_circuit_line_with_no_void_is_told_the_layers_to_add() {
    let source = reserving("");
    assert_eq!(
        findings(&source, &lowered(&source)),
        [(
            DiagnosticCode::InvalidMember,
            "circuit region=floor",
            "this `circuit` line reserves nothing: it has no `void=<N>`, the layers it reserves \
             under the base plane, a whole number from 1 to 4294967295",
            vec!["Fix: add `void=3`, or `void=4` when the logic holds a `counter`"],
        )],
    );
}

#[test]
fn a_void_from_1_to_4294967295_is_read_without_a_finding() {
    for written in ["1", "4", "4294967295"] {
        let source = reserving(&format!(" void={written}"));
        assert_eq!(findings(&source, &lowered(&source)), [], "{written}");
    }
}

/// A `circuit` line whose `region=` is an empty label, as lowering refuses it.
fn empty_region_refusal<'a>() -> Finding<'a> {
    (
        DiagnosticCode::InvalidMember,
        "circuit region=\"\" void=3",
        "this `circuit` line reserves nothing: its `region=` is an empty label",
        vec!["Fix: give `region=` a non-empty label (`region=floor`, `region=basement`)"],
    )
}

/// `header` over a floor and a `circuit` line whose `region=` is an empty label.
fn with_empty_region(header: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n\
         {header}\n  floor mat_slot=wall\n  circuit region=\"\" void=3\n"
    )
}

#[test]
fn a_struct_too_large_to_lower_still_has_its_circuit_line_refused() {
    let source = with_empty_region("struct s size=9000x9000");
    assert_eq!(
        findings(&source, &lowered(&source)),
        [
            (
                DiagnosticCode::StructureTooLarge,
                source["theme t:\n  slot wall -> @cobblestone\n".len()..].trim_end(),
                "`s` derives a footprint of 9000x9000 voxels, whose base row alone is past the \
                 16777216-voxel maximum; block-array lowering skipped it",
                vec!["X and Z are `size=9000x9000`", "shrink `size=`"],
            ),
            empty_region_refusal(),
        ],
    );
}

#[test]
fn a_scope_with_no_size_still_has_its_circuit_line_refused() {
    let source = with_empty_region("struct s");
    assert_eq!(
        findings(&source, &lowered(&source)),
        [
            (
                DiagnosticCode::StructNoSize,
                source["theme t:\n  slot wall -> @cobblestone\n".len()..].trim_end(),
                "struct `s` has no `size=WxH`; block-array lowering skipped it",
                vec!["add a `size=WxH` header to give the struct a voxel footprint"],
            ),
            empty_region_refusal(),
        ],
    );
    let source = with_empty_region("def d:");
    assert_eq!(
        findings(&source, &lowered(&source)),
        [empty_region_refusal()]
    );
}

#[test]
fn a_def_placed_twice_has_its_circuit_line_refused_once() {
    let source = format!(
        "{}\nsite s:\n  place id=a use=d theme=t at=origin\n  \
         place id=b use=d theme=t east_of=a gap=1\n",
        with_empty_region("def d size=3x3:"),
    );
    let out = lowered(&source);
    assert_eq!(out.placements.len(), 2);
    assert_eq!(findings(&source, &out), [empty_region_refusal()]);
}
