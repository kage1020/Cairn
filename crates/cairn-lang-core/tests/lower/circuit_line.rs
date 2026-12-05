//! A `circuit` line whose `void=` reserves no layers is refused on its line, in one wording for
//! every such value (`spec/redstone` "Place-and-route").

use cairn_lang_core::DiagnosticCode;

use crate::common::{findings, lowered};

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
