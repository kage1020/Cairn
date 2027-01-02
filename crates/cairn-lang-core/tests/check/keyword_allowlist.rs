//! `E_UNKNOWN_KEYWORD`: a member or selector keyword no role defines is an error at the keyword.

use cairn_lang_core::DiagnosticCode;
use serde_json::json;

use crate::common::{diagnose, exactly_one, notes, slice};

#[test]
fn unknown_top_level_keyword_emits_e_unknown_keyword() {
    let src = "struct s size=1x1\n  mystery foo=1\n";
    let diags = diagnose(src);
    assert_eq!(diags.len(), 1, "got {diags:#?}");
    assert_eq!(diags[0].code, DiagnosticCode::UnknownKeyword);
    assert_eq!(slice(src, &diags[0]), "mystery foo=1");
    assert!(
        diags[0].primary.contains("mystery"),
        "primary should name the keyword, got: {}",
        diags[0].primary,
    );
    assert_eq!(diags[0].notes.len(), 1, "expected the known-keywords note");
    assert!(
        diags[0].notes[0].message.contains("floor"),
        "note should list the canonical keywords, got: {}",
        diags[0].notes[0].message,
    );
}

#[test]
fn unknown_keyword_inside_nested_level_is_still_flagged() {
    let src = "struct s size=3x3\n  level y=0\n    mystery foo=1\n";
    let diags = diagnose(src);
    assert_eq!(diags.len(), 1, "got {diags:#?}");
    assert_eq!(diags[0].code, DiagnosticCode::UnknownKeyword);
    assert_eq!(slice(src, &diags[0]), "mystery foo=1");
}

#[test]
fn unknown_keyword_note_carries_no_secondary_span() {
    // A note span would make renderers print a second `file:L:C` pointer.
    let src = "struct s size=1x1\n  mystery foo=1\n";
    let diags = diagnose(src);
    assert_eq!(diags.len(), 1);
    assert!(
        diags[0].notes[0].span.is_none(),
        "the known-keywords note should be informational, got span: {:?}",
        diags[0].notes[0].span,
    );
}

#[test]
fn theme_selector_with_unknown_keyword_is_flagged() {
    // Lowering keeps a selector's keyword as a raw string, so this pass re-checks it.
    let src = "theme medieval:\n  windoe[class=small] -> frame=@spruce_wood\n";
    let diags = diagnose(src);
    assert_eq!(diags.len(), 1, "got {diags:#?}");
    assert_eq!(diags[0].code, DiagnosticCode::UnknownKeyword);
    assert!(
        diags[0].primary.contains("windoe"),
        "primary should name the typo, got: {}",
        diags[0].primary,
    );
}

#[test]
fn close_typo_attaches_did_you_mean_note() {
    let src = "struct s size=4x4\n  wals mat_slot=wall height=3\n";
    let diags = diagnose(src);
    let kw = diags
        .iter()
        .find(|d| d.code == DiagnosticCode::UnknownKeyword)
        .unwrap_or_else(|| panic!("no E_UNKNOWN_KEYWORD, got {diags:#?}"));
    assert_eq!(
        kw.notes.len(),
        2,
        "expected a suggestion note plus the candidate list, got: {:#?}",
        kw.notes,
    );
    assert!(
        kw.notes[0].message.contains("did you mean `walls`"),
        "first note should be the targeted suggestion, got: {}",
        kw.notes[0].message,
    );
    assert!(
        kw.notes[1].message.contains("expected one of"),
        "second note should remain the candidate listing, got: {}",
        kw.notes[1].message,
    );
}

#[test]
fn distant_typo_skips_the_suggestion() {
    let src = "struct s size=1x1\n  mystery foo=1\n";
    let diags = diagnose(src);
    let kw = diags
        .iter()
        .find(|d| d.code == DiagnosticCode::UnknownKeyword)
        .unwrap_or_else(|| panic!("no E_UNKNOWN_KEYWORD, got {diags:#?}"));
    assert_eq!(
        kw.notes.len(),
        1,
        "no suggestion expected, got: {:#?}",
        kw.notes
    );
    assert!(kw.notes[0].message.contains("expected one of"));
}

#[test]
fn every_known_keyword_is_silent() {
    let src = "\
struct s size=4x4
  floor
  walls
  door at=center
  window at=center
  roof shape=gable
  stair at=corner
  level y=0
    floor
  pressure_plate at=front
  circuit at=back
site h:
  place use=s
  connect a.entry to b.entry path=@gravel
";
    let diags = diagnose(src);
    let kw_diags: Vec<_> = diags
        .iter()
        .filter(|d| d.code == DiagnosticCode::UnknownKeyword)
        .collect();
    assert!(
        kw_diags.is_empty(),
        "every known keyword should be silent, got: {kw_diags:#?}",
    );
}

#[test]
fn the_payload_names_the_keyword_and_the_suggestion_its_note_offers() {
    let src = "struct s size=5x5\n  wals height=3 mat_slot=m\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(slice(src, &d), "wals height=3 mat_slot=m");
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({"kind": "unknown_keyword", "keyword": "wals", "suggestion": "walls"}),
    );
}

#[test]
fn a_keyword_nothing_resembles_carries_no_suggestion() {
    let d = exactly_one(diagnose("struct s size=1x1\n  mystery foo=1\n"));
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({"kind": "unknown_keyword", "keyword": "mystery"}),
    );
}

#[test]
fn a_word_for_a_part_is_answered_with_the_members_that_build_it() {
    const INNER_WALL: &str = "a wall between two rooms is a `fill` one cell thick, as in `fill id=mid \
                           from=1,1,4 to=7,4,4 mat_slot=wall`, and `door side=mid at=center` cuts \
                           a door in it";
    const WAY_UP: &str = "steps up to the next `level` are a `staircase`, as in `staircase \
                          at=inside.back offset=2 mat_slot=step`, and a `ladder` takes one cell \
                          of the wall; `stair kind=stairs` is a band in the overhang outside one";
    for (word, offered, written) in [
        ("partition", None, INNER_WALL),
        ("room", None, INNER_WALL),
        ("wall", Some("walls"), INNER_WALL),
        ("stairs", Some("staircase"), WAY_UP),
        ("stairway", Some("staircase"), WAY_UP),
        ("stairwell", Some("staircase"), WAY_UP),
        ("steps", Some("staircase"), WAY_UP),
    ] {
        for (head, indent) in [
            ("struct s size=9x9\n", "  "),
            ("struct s size=9x9\n  level y=4\n", "    "),
        ] {
            let src = format!("{head}{indent}{word} id=mid\n");
            let found = exactly_one(diagnose(&src));
            let suggested = offered.map(|keyword| format!("did you mean `{keyword}`?"));
            let answered: Vec<&str> = suggested.as_deref().into_iter().chain([written]).collect();
            let notes = notes(&found);
            let (list, answers) = notes.split_last().expect("the keywords are listed");
            assert_eq!(answers, answered, "{src}");
            assert!(
                list.starts_with("expected one of: floor, walls, "),
                "{list}"
            );
            let mut payload = json!({"kind": "unknown_keyword", "keyword": word});
            if let Some(keyword) = offered {
                payload["suggestion"] = json!(keyword);
            }
            assert_eq!(
                serde_json::to_value(&found.data).expect("serializes"),
                payload
            );
        }
    }
}

#[test]
fn a_part_word_outside_a_building_body_is_answered_as_any_unknown_keyword_is() {
    for src in [
        "theme t:\n  wall[class=outer] -> trim=@spruce_log\n",
        "site s\n  wall id=mid\n",
        "struct s size=9x9\n  @edition java\n    wall id=mid\n",
    ] {
        let found = exactly_one(diagnose(src));
        assert_eq!(found.code, DiagnosticCode::UnknownKeyword, "{src}");
        assert!(
            notes(&found)
                .iter()
                .all(|note| !note.contains("between two rooms")),
            "{src}: {:#?}",
            found.notes,
        );
    }
}
