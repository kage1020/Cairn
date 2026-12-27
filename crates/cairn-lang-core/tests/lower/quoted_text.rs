//! A finding that quotes a member's `id=` or another value, which a string literal may spell with a
//! character that would not read as itself, writes that character as its escape.

use cairn_lang_core::check::DiagnosticCode;

use crate::common::{Finding, findings, lowered};

/// A 7x5 struct with a floor and 3-row walls, `members` after them.
fn room(members: &str) -> String {
    format!(
        "theme t:\n  slot wall -> @cobblestone\n  slot frame -> @spruce_log\n\n\
         struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  {members}\n"
    )
}

/// [`room`] with a plate driving `sig.a`, `members` and a circuit under the floor.
fn wired(members: &str) -> String {
    room(&format!(
        "pressure_plate id=p at=inside.front offset=1 y=0 -> sig.a\n  {members}\n  \
         circuit region=floor void=2"
    ))
}

#[test]
fn a_patch_quotes_the_id_it_selects_and_the_ids_it_knows_as_their_escapes() {
    let unknown = "door[id=\"zz\u{200b}q\"] opened_by=sig.a";
    let ambiguous = "door[id=\"ev\u{202e}il\"] opened_by=sig.a";
    for (members, patch, primary, notes) in [
        (
            format!("door side=front at=center\n  {unknown}"),
            unknown,
            "door actuator patch selects `id=zz\\u{200b}q` but no physical door with that id \
             exists (1 physical door is declared in this scope, without an `id=`)",
            vec!["Fix: add `id=zz\\u{200b}q` to the `door` this patch is meant to bind."],
        ),
        (
            format!("door id=\"ev\u{202e}il\" side=front at=center\n  {unknown}"),
            unknown,
            "door actuator patch selects `id=zz\\u{200b}q` but no physical door with that id \
             exists (known door ids: ev\\u{202e}il)",
            vec![],
        ),
        (
            format!(
                "door id=\"ev\u{202e}il\" side=front at=center\n  level y=1\n    \
                 door id=\"ev\u{202e}il\" side=back at=center\n  {ambiguous}"
            ),
            ambiguous,
            "door actuator patch selects `id=ev\\u{202e}il` but the same id is declared on 2 \
             physical doors in this scope",
            vec!["Fix: give the 2 `door` members distinct ids, so the selector names one."],
        ),
    ] {
        let src = wired(&members);
        let out = lowered(&src);
        let expected: Vec<Finding<'_>> =
            vec![(DiagnosticCode::InvalidMember, patch, primary, notes)];
        assert_eq!(findings(&src, &out), expected, "{members}");
    }
}

#[test]
fn an_actuator_not_placed_names_the_patch_that_binds_it_with_its_id_escaped() {
    let lamp = "lamp id=\"l\u{202e}1\" at=inside.back offset=9 y=1";
    let src = room(&format!("{lamp}\n  lamp[id=\"l\u{202e}1\"] lit_by=sig.go"));
    let out = lowered(&src);
    let expected: Vec<Finding<'_>> = vec![(
        DiagnosticCode::InvalidMember,
        lamp,
        "lamp `offset=9` runs past the back wall (length 7)",
        vec![
            "an `at=inside.back` lamp takes an `offset=` from 1 to 5, clear of the wall's corners",
            "the `lit_by=` binding the `lamp[id=l\\u{202e}1]` patch gives it still reaches the \
             netlist, with no lamp placed for it to drive",
        ],
    )];
    assert_eq!(findings(&src, &out), expected);
}

#[test]
fn a_suggestion_spells_an_id_as_its_escape() {
    let beam_note = "write `at=<side>.top` to lay the beam along the top row of a wall, where \
                     `<side>` is front, back, left or right, or `at=<id>.top` to lay it over the \
                     `door` or `window` with that `id=`";
    let beam = "beam kind=pillar mat_slot=frame at=evil.top";
    let bottom = "beam kind=pillar mat_slot=frame at=evil.bottom";
    let trade = "trade villager=evil buy=emerald sell=bread";
    for (members, line, primary, notes) in [
        (
            format!("door id=\"ev\u{202e}il\" side=front at=center\n  {beam}"),
            beam,
            "beam `at=evil.top`: `evil` is no wall side, and no `door` or `window` in this body \
             has `id=evil`",
            vec![beam_note, "did you mean `at=ev\\u{202e}il.top`?"],
        ),
        (
            format!("door id=\"ev\u{202e}il\" side=front at=center\n  {bottom}"),
            bottom,
            "beam `at=evil.bottom` does not end in `.top`, the top a beam rests on",
            vec![beam_note, "did you mean `at=ev\\u{202e}il.top`?"],
        ),
        (
            format!("villager id=\"ev\u{202e}il\" at=2,1,2\n  {trade}"),
            trade,
            "trade `villager=evil`: no villager of this body has `id=evil`",
            vec![
                "did you mean `villager=ev\\u{202e}il`?",
                "this body's villagers are ev\\u{202e}il",
            ],
        ),
    ] {
        let src = room(&members);
        let out = lowered(&src);
        let expected: Vec<Finding<'_>> =
            vec![(DiagnosticCode::InvalidMember, line, primary, notes)];
        assert_eq!(findings(&src, &out), expected, "{members}");
    }
}

#[test]
fn a_value_of_the_wrong_kind_is_quoted_with_its_string_escaped() {
    for (line, primary) in [
        (
            "door side=\"fr\u{1b}[2J\" at=center",
            "`side=` must be one of front, back, left, right, not string `\"fr\\u{1b}[2J\"`",
        ),
        (
            "lever at={a:\"x\u{202e}\"} offset=1",
            "lever `at=` must be a two-segment reference, not NBT compound `{a:\"x\\u{202e}\"}`",
        ),
    ] {
        let src = room(line);
        let out = lowered(&src);
        assert_eq!(
            findings(&src, &out)
                .into_iter()
                .map(|(code, at, primary, _)| (code, at, primary))
                .collect::<Vec<_>>(),
            [(DiagnosticCode::InvalidMember, line, primary)],
        );
    }
}
