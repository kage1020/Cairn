//! Argument vocabularies: `E_UNKNOWN_ARGUMENT` for a key the role does not take, and
//! `W_IGNORED_ARGUMENT` for one it takes and nothing reads.

use cairn_lang_core::intent::{
    MemberRole, UNIVERSAL_ARGUMENTS, Unread, UnreadArgument, known_keywords, role_of,
};
use cairn_lang_core::{Diagnostic, DiagnosticCode, Edition, check, lower, parse};
use serde_json::json;

use crate::common::{codes, diagnose, exactly_one, of_code};

/// The one finding `source` raises with `code`, among exactly `total` findings in all.
fn only_with_code(source: &str, code: &str, total: usize) -> Diagnostic {
    let diags = diagnose(source);
    assert_eq!(
        diags.len(),
        total,
        "expected {total} findings in all, got {diags:#?}"
    );
    let mut found = diags.iter().filter(|d| d.code.as_str() == code);
    match (found.next(), found.next()) {
        (Some(d), None) => d.clone(),
        _ => panic!("expected exactly one {code}, got {diags:#?}"),
    }
}

/// The source text each `W_IGNORED_ARGUMENT` in `source` points at.
fn ignored_at(source: &str) -> Vec<&str> {
    diagnose(source)
        .iter()
        .filter(|d| d.code == DiagnosticCode::IgnoredArgument)
        .map(|d| &source[d.span.clone()])
        .collect()
}

fn notes(d: &Diagnostic) -> String {
    d.notes
        .iter()
        .map(|n| n.message.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn a_key_the_role_does_not_read_is_refused() {
    let d = exactly_one(diagnose(
        "struct s size=5x5\n  walls class=outer mat_slot=wall hieght=3\n",
    ));
    assert_eq!(d.code.as_str(), "E_UNKNOWN_ARGUMENT");
    assert!(d.primary.contains("`hieght=`"), "got: {}", d.primary);
    assert!(d.primary.contains("`walls`"), "got: {}", d.primary);
}

#[test]
fn a_misspelt_to_roof_is_refused_with_the_key_one_edit_away() {
    let src = "struct s size=5x5\n  walls mat_slot=wall height=3 to_rof=true\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(
        (d.code.as_str(), d.primary.as_str(), &src[d.span.clone()]),
        (
            "E_UNKNOWN_ARGUMENT",
            "`to_rof=` is not an argument `walls` reads",
            "true",
        ),
    );
    assert_eq!(
        notes(&d),
        "did you mean `to_roof`?\nexpected one of: height, to_roof, id, class, mat_slot",
    );
}

/// A keyword that does not read `nbt=` refuses it like any other key it does not take.
#[test]
fn a_compound_on_a_key_no_role_reads_is_refused_as_that_key() {
    let src = "struct s size=5x5\n  walls mat_slot=wall height=3 nbt={CustomName:\"x\"}\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(
        (d.code.as_str(), d.primary.as_str(), &src[d.span.clone()]),
        (
            "E_UNKNOWN_ARGUMENT",
            "`nbt=` is not an argument `walls` reads",
            "{CustomName:\"x\"}",
        ),
    );
}

#[test]
fn a_compound_on_a_header_or_on_a_key_a_selector_row_does_not_bind_is_refused() {
    let header = "struct s size=5x5 nbt={a:1}\n  floor mat_slot=wall\n\ntheme t:\n  \
                  slot wall -> @stone\n";
    let d = exactly_one(diagnose(header));
    assert_eq!(
        (d.code.as_str(), d.primary.as_str(), &header[d.span.clone()]),
        (
            "E_UNKNOWN_ARGUMENT",
            "`nbt=` is not an argument a `struct` header reads",
            "{a:1}",
        ),
    );
    let binding = "theme t:\n  slot wall -> @stone\n  walls[class=outer] -> nbt={a:1}\n\n\
                   struct s size=5x5\n  walls class=outer mat_slot=wall\n";
    let d = exactly_one(diagnose(binding));
    assert_eq!(
        (
            d.code.as_str(),
            d.primary.as_str(),
            &binding[d.span.clone()]
        ),
        (
            "E_UNKNOWN_ARGUMENT",
            "`nbt=` is not a key a theme binds on `walls`",
            "{a:1}",
        ),
    );
}

#[test]
fn the_finding_points_at_the_argument_and_not_at_the_line() {
    // The IR carries no span for the key, so the anchor is the value.
    let src = "struct s size=5x5\n  walls class=outer mat_slot=wall hieght=3\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(&src[d.span.clone()], "3");
    assert!(d.primary.contains("`hieght=`"), "got: {}", d.primary);
}

#[test]
fn the_suggestion_is_drawn_from_the_role_and_from_the_universal_keys() {
    // `class` is a universal key, not one of `walls`' own.
    let role_key = exactly_one(diagnose(
        "struct s size=5x5\n  walls mat_slot=wall hieght=3\n",
    ));
    assert!(
        notes(&role_key).contains("did you mean `height`?"),
        "got: {}",
        notes(&role_key),
    );
    let universal = exactly_one(diagnose(
        "struct s size=5x5\n  walls height=3 clas=outer mat_slot=m\n",
    ));
    assert!(
        notes(&universal).contains("did you mean `class`?"),
        "got: {}",
        notes(&universal),
    );
}

#[test]
fn a_key_nothing_resembles_is_named_with_the_closed_set_and_no_suggestion() {
    let d = exactly_one(diagnose(
        "struct s size=5x5\n  floor totally_unrelated=1 mat_slot=m\n",
    ));
    let notes = notes(&d);
    assert!(!notes.contains("did you mean"), "got: {notes}");
    assert!(
        notes.contains(&format!(
            "expected one of: {}",
            UNIVERSAL_ARGUMENTS.join(", ")
        )),
        "got: {notes}",
    );
}

#[test]
fn the_payload_names_the_key_and_the_suggestion_its_note_offers() {
    for (src, key, suggestion) in [
        (
            "struct s size=5x5\n  walls mat_slot=wall hieght=3\n",
            "hieght",
            "height",
        ),
        ("struct s siz=7x7\n  floor mat_slot=m\n", "siz", "size"),
        (
            "struct s size=9x7\n  window[clas=outer] side=front offset=2 y=2 size=2x2\n",
            "clas",
            "class",
        ),
    ] {
        let d = exactly_one(diagnose(src));
        assert_eq!(
            serde_json::to_value(&d.data).expect("serialises"),
            json!({"kind": "unknown_argument", "key": key, "suggestion": suggestion}),
            "source:\n{src}",
        );
    }
}

#[test]
fn a_key_nothing_resembles_carries_no_suggestion() {
    let d = exactly_one(diagnose(
        "struct s size=5x5\n  floor totally_unrelated=1 mat_slot=m\n",
    ));
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({"kind": "unknown_argument", "key": "totally_unrelated"}),
    );
}

#[test]
fn a_typo_written_twice_carries_the_suggestion_its_note_offers() {
    let src = "theme t:\n  slot wall -> @wall.stone.cobble\n  \
               walls[hieght=3] -> trim=@spruce_wood\n\n\
               struct s size=5x5\n  floor mat_slot=wall\n  walls hieght=3 mat_slot=wall\n";
    let d = only_with_code(src, "E_UNKNOWN_ARGUMENT", 1);
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({"kind": "unknown_argument", "key": "hieght", "suggestion": "height"}),
    );
}

#[test]
fn an_unknown_keyword_answers_for_its_own_arguments() {
    assert_eq!(
        codes("struct s size=5x5\n  torch brightness=15\n"),
        ["E_UNKNOWN_KEYWORD"],
    );
}

#[test]
fn a_nested_member_is_checked_at_any_depth() {
    let d = exactly_one(diagnose(
        "struct s size=5x5\n  level y=0\n    walls hieght=3 mat_slot=m\n",
    ));
    assert_eq!(d.code.as_str(), "E_UNKNOWN_ARGUMENT");
}

#[test]
fn a_member_inside_a_def_is_checked_like_any_other() {
    let src = "def hut size=3x3:\n  walls hieght=3 mat_slot=m\n\n\
               theme t:\n  slot m -> @oak_planks\n\n\
               site v:\n  place id=a use=hut theme=t at=origin\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(d.code.as_str(), "E_UNKNOWN_ARGUMENT");
    assert!(d.primary.contains("`hieght=`"), "got: {}", d.primary);
}

#[test]
fn a_struct_header_key_outside_its_vocabulary_is_refused_with_the_closed_set() {
    // None of these is near `size`, and none is a key every member takes, so the closed set is
    // the only note; `use=1` is a label key and still draws no `E_TYPE_MISMATCH_LABEL`.
    for (src, key, value) in [
        (
            "struct s size=5x5 hieght=3\n  floor mat_slot=m\n",
            "hieght",
            "3",
        ),
        (
            "struct s size=5x5 clas=house\n  floor mat_slot=m\n",
            "clas",
            "house",
        ),
        ("struct s size=5x5 use=1\n  floor mat_slot=m\n", "use", "1"),
    ] {
        let d = exactly_one(diagnose(src));
        assert_eq!(d.code.as_str(), "E_UNKNOWN_ARGUMENT", "source:\n{src}");
        assert_eq!(&src[d.span.clone()], value, "source:\n{src}");
        assert_eq!(
            d.primary,
            format!("`{key}=` is not an argument a `struct` header reads"),
        );
        assert_eq!(
            d.notes
                .iter()
                .map(|note| note.message.as_str())
                .collect::<Vec<_>>(),
            ["expected one of: size"],
            "source:\n{src}",
        );
    }
}

#[test]
fn a_misspelled_size_on_a_header_is_told_it_is_misspelled() {
    // The unplaced `def` also earns `W_UNUSED_DEF`.
    for (src, keyword, total) in [
        ("struct s siz=7x7\n  floor mat_slot=m\n", "struct", 1),
        ("def hut siz=7x7:\n  floor mat_slot=m\n", "def", 2),
    ] {
        let d = only_with_code(src, "E_UNKNOWN_ARGUMENT", total);
        assert_eq!(&src[d.span.clone()], "7x7", "source:\n{src}");
        assert_eq!(
            d.primary,
            format!("`siz=` is not an argument a `{keyword}` header reads"),
        );
        assert_eq!(
            d.notes
                .iter()
                .map(|note| note.message.as_str())
                .collect::<Vec<_>>(),
            ["did you mean `size`?", "expected one of: size"],
            "source:\n{src}",
        );
    }
}

#[test]
fn a_member_key_on_a_header_is_refused_and_sent_to_the_body() {
    // The unplaced `def` also earns `W_UNUSED_DEF`.
    for (src, keyword, key, value, total) in [
        (
            "def cottage class=house size=9x7:\n  floor mat_slot=m\n",
            "def",
            "class",
            "house",
            2,
        ),
        (
            "struct cottage class=house size=9x7\n  floor mat_slot=m\n",
            "struct",
            "class",
            "house",
            1,
        ),
        (
            "struct cottage size=9x7 id=main\n  floor mat_slot=m\n",
            "struct",
            "id",
            "main",
            1,
        ),
        (
            "struct cottage size=9x7 class=1\n  floor mat_slot=m\n",
            "struct",
            "class",
            "1",
            1,
        ),
        (
            "def cottage size=9x7 id=1:\n  floor mat_slot=m\n",
            "def",
            "id",
            "1",
            2,
        ),
        (
            "struct cottage size=9x7 mat_slot=m\n  floor mat_slot=m\n",
            "struct",
            "mat_slot",
            "m",
            1,
        ),
    ] {
        let d = only_with_code(src, "E_UNKNOWN_ARGUMENT", total);
        assert_eq!(&src[d.span.clone()], value, "source:\n{src}");
        assert_eq!(
            d.primary,
            format!("`{key}=` is not an argument a `{keyword}` header reads"),
        );
        assert_eq!(
            d.notes
                .iter()
                .map(|note| note.message.as_str())
                .collect::<Vec<_>>(),
            [
                "expected one of: size".to_owned(),
                format!(
                    "`{key}=` is a member's key, written on a line in the body; remove it from \
                     the `{keyword}` header"
                ),
            ],
            "source:\n{src}",
        );
    }
}

#[test]
fn a_header_size_of_the_wrong_shape_is_the_type_check_s_alone() {
    assert_eq!(
        codes("struct s size=5\n  floor mat_slot=m\n"),
        ["E_TYPE_MISMATCH_SIZE"],
    );
}

#[test]
fn a_theme_selector_widens_the_vocabulary_of_the_keyword_it_names() {
    let selected = "theme t:\n  slot glass -> @glass_pane\n  \
                    window[tags=[a,b]] -> frame=@spruce_wood\n\n\
                    struct s size=9x7\n  \
                    window tags=[a,b] side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    assert_eq!(codes(selected), Vec::<&str>::new());

    let unselected = "theme t:\n  slot glass -> @glass_pane\n\n\
                      struct s size=9x7\n  \
                      window tags=[a,b] side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    assert_eq!(codes(unselected), ["E_UNKNOWN_ARGUMENT"]);
}

#[test]
fn a_level_attribute_names_a_level_and_widens_no_vocabulary() {
    let src = "theme t:\n  slot glass -> @glass_pane\n  \
               window[level=floor2] -> frame=@spruce_wood\n\n\
               struct s size=9x7\n  level id=floor2 y=0\n    \
               window level=floor2 side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    let d = only_with_code(src, "E_UNKNOWN_ARGUMENT", 1);
    let value = src.find("window level=").expect("the window line") + "window level=".len();
    assert_eq!(
        d.span,
        value..value + "floor2".len(),
        "anchored at the window line's value"
    );
    assert_eq!(
        codes(src),
        ["E_UNKNOWN_ARGUMENT"],
        "the row's `frame=` is read"
    );
}

#[test]
fn a_selector_widens_one_keyword_and_not_the_others() {
    // The window is there so the row matches and raises no `E_THEME_SELECTOR_UNMATCHED`.
    let src = "theme t:\n  slot glass -> @glass_pane\n  \
               window[tags=[a,b]] -> frame=@spruce_wood\n\n\
               struct s size=9x7\n  \
               window tags=[a,b] side=front offset=2 y=2 size=2x2 mat_slot=glass\n  \
               door side=front at=center tags=[a,b]\n";
    let d = only_with_code(src, "E_UNKNOWN_ARGUMENT", 1);
    assert!(d.primary.contains("`door`"), "got: {}", d.primary);
}

#[test]
fn a_key_a_sibling_argument_routed_past_is_reported_as_ignored() {
    // A roof reads `slope_to=` only for `kind=shed`.
    let d = exactly_one(diagnose(
        "struct s size=9x9\n  roof kind=gable slope_to=front\n",
    ));
    assert_eq!(d.code.as_str(), "W_IGNORED_ARGUMENT");
    assert!(d.primary.contains("`slope_to=`"), "got: {}", d.primary);
    assert!(d.primary.contains("`kind=shed`"), "got: {}", d.primary);
    assert!(d.primary.contains("`kind=gable`"), "got: {}", d.primary);
}

#[test]
fn the_conditional_finding_names_both_repair_sites() {
    let d = exactly_one(diagnose(
        "struct s size=9x9\n  roof kind=flat slope_to=front\n",
    ));
    let notes = notes(&d);
    assert!(notes.contains("write `kind=shed`"), "got: {notes}");
    assert!(notes.contains("drop `slope_to=`"), "got: {notes}");
}

#[test]
fn the_conditional_finding_points_at_the_value_it_is_about() {
    let src = "struct s size=9x9\n  roof kind=hip slope_to=left\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(&src[d.span.clone()], "left");
}

#[test]
fn the_rule_that_reads_the_argument_lints_clean() {
    let src = "theme t:\n  slot roof -> @spruce_stairs\n\nstruct s size=9x9\n  roof kind=shed slope_to=front mat_slot=roof\n";
    assert_eq!(codes(src), Vec::<&str>::new(), "source:\n{src}");
}

/// The lowering's `W_DEFERRED_MEMBER` is the one finding, and `check` does not raise it.
#[test]
fn a_selector_that_names_no_rule_is_not_billed_twice() {
    // Absent.
    assert_eq!(
        codes("struct s size=9x9\n  roof slope_to=front\n"),
        Vec::<&str>::new(),
    );
    // Outside the dispatch table, spelled so no future roof kind can take it.
    assert_eq!(
        codes("struct s size=9x9\n  roof kind=not_a_roof_kind slope_to=front\n"),
        Vec::<&str>::new(),
    );
    // Not a word; `check::type_mismatch` does not cover `kind=`.
    assert_eq!(
        codes("struct s size=9x9\n  roof kind=2 slope_to=front\n"),
        Vec::<&str>::new(),
    );
}

#[test]
fn a_selector_matched_conditional_key_is_still_reported() {
    // A theme binds no key on `roof`, so the row's binding is refused beside it.
    let src = "theme t:\n  slot roof -> @spruce_stairs\n  roof[slope_to=front] -> frame=@spruce_wood\n\nstruct s size=9x9\n  roof kind=gable slope_to=front mat_slot=roof\n";
    assert_eq!(
        codes(src),
        ["E_UNKNOWN_ARGUMENT", "W_IGNORED_ARGUMENT"],
        "source:\n{src}"
    );
    assert_eq!(ignored_at(src), ["front"], "source:\n{src}");
    let found = diagnose(src);
    assert!(
        found.iter().any(|d| d
            .primary
            .contains("`slope_to=` is an argument `roof` reads only with")),
        "the argument's finding is the routed-past one, got {found:#?}",
    );
}

#[test]
fn place_takes_the_closed_set_the_spec_fixes_and_nothing_else() {
    // The set `spec/components-editing-sites` "Origin selectors" and "Cross-scope references" fix.
    let src = "def hut size=3x3:\n  floor mat_slot=floor\n\n\
               theme t:\n  slot floor -> @oak_planks\n\n\
               site v:\n  place id=a use=hut theme=t at=origin size=3x3\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(d.code.as_str(), "E_UNKNOWN_ARGUMENT");
    assert!(d.primary.contains("`size=`"), "got: {}", d.primary);
}

/// One line per role, with every argument its vocabulary lists except its `unread_arguments`.
/// No `\` continuations: rustfmt would reindent them into the literal.
const SWEEP: &[(&str, &str)] = &[
    ("floor", "  floor id=f class=c mat_slot=m\n"),
    (
        "walls",
        "  walls id=w class=outer mat_slot=m height=3 to_roof=true\n",
    ),
    (
        "fill",
        "  fill id=f class=c mat_slot=m from=1,1,1 to=2,1,2\n  fill id=g fluid=water kind=source from=1,1,1 to=2,2,2\n",
    ),
    (
        "door",
        "  door id=d class=c mat_slot=m side=front at=center opened_by=sig.a facing=north hinge=left open=false\n  door id=e side=back offset=1\n",
    ),
    (
        "window",
        "  window id=n class=c mat_slot=m side=front y=2 offset=1 size=1x1 sym=false repeat=1 step=1 anchor=bottom_left shape=rect\n",
    ),
    (
        "roof",
        "  roof id=r class=c mat_slot=m kind=shed overhang=1 slope_to=front footprint=struct bounds=expand\n",
    ),
    (
        "stair",
        "  stair id=s class=c mat_slot=m kind=stairs side=front half=top facing=out shape=straight y=0 waterlogged=false\n",
    ),
    (
        "beam",
        "  beam id=b class=c mat_slot=m kind=pillar at=front.top axis=x\n",
    ),
    (
        "column",
        "  column id=cl class=c mat_slot=m at=1,0,1 height=3 repeat=2 step=2,0,0\n",
    ),
    (
        "arch",
        "  arch id=ar class=c mat_slot=m from=0,1,0 to=2,2,0 axis=x repeat=2 step=0,0,2\n",
    ),
    (
        "staircase",
        "  staircase id=st class=c mat_slot=m at=inside.back offset=1 facing=left to_level=l\n",
    ),
    (
        "ladder",
        "  ladder id=la class=c at=inside.back offset=1 to_level=l\n",
    ),
    ("level", "  level id=l class=c y=0 at=0,0,0 size=3x3\n"),
    (
        "pressure_plate",
        "  pressure_plate id=p class=c mat_slot=m at=front.outside offset=0 y=0\n",
    ),
    (
        "lever",
        "  lever id=v class=c at=inside.front offset=1 y=1 facing=up\n",
    ),
    (
        "button",
        "  button id=b class=c mat_slot=m at=inside.front offset=2 y=1 facing=up\n",
    ),
    (
        "daylight",
        "  daylight id=dl class=c at=inside.back offset=1 y=1\n",
    ),
    (
        "observer",
        "  observer id=o class=c at=inside.back offset=2 y=1 facing=up\n",
    ),
    (
        "lamp",
        "  lamp id=lp class=c at=inside.left offset=1 y=1 lit_by=sig.a\n",
    ),
    (
        "piston",
        "  piston id=pi class=c at=inside.left offset=2 y=1 powered_by=sig.a facing=in sticky=true\n",
    ),
    (
        "dispenser",
        "  dispenser id=ds class=c at=inside.right offset=1 y=1 fired_by=sig.a facing=out\n",
    ),
    (
        "chest",
        "  chest id=k class=c mat_slot=m at=inside.front offset=1 y=0 facing=left size=single waterlogged=false\n",
    ),
    (
        "trapdoor",
        "  trapdoor id=td class=c mat_slot=m at=inside.front offset=2 y=1 facing=in half=top open=true waterlogged=false\n",
    ),
    (
        "note_block",
        "  note_block id=nb class=c at=1,0,1 note=12 instrument=bit\n",
    ),
    (
        "sign",
        "  sign id=sg class=c mat_slot=m at=inside.front offset=1 y=1 text=\"A\" back=[\"B\"] glowing=true\n  sign at=1,0,1 facing=east\n",
    ),
    (
        "bed",
        "  bed id=bd class=c mat_slot=m at=inside.front offset=1 y=0\n  bed at=1,0,1 facing=east\n",
    ),
    (
        "painting",
        "  painting id=pt class=c at=inside.front offset=1 y=1 variant=kebab\n  @edition java\n    painting at=1,1,1 facing=north variant=kebab nbt={}\n",
    ),
    (
        "item_frame",
        "  item_frame id=if class=c at=inside.front offset=2 y=1 item=diamond glowing=true\n  @edition java\n    item_frame at=1,1,1 facing=up nbt={}\n",
    ),
    (
        "armor_stand",
        "  armor_stand id=as class=c at=inside.front offset=3 y=0\n  @edition java\n    armor_stand at=1,0,1 facing=east nbt={}\n",
    ),
    (
        "villager",
        "  villager id=vg class=c at=inside.back offset=1 y=0 profession=librarian level=master\n  @edition java\n    villager at=1,0,1 facing=east nbt={}\n",
    ),
    (
        "trade",
        "  trade id=tr class=c villager=vg buy=emerald count=2 sell=iron_sword sell_count=1 enchant=sharpness enchant_level=2\n",
    ),
    (
        "text_display",
        "  text_display id=tx class=c at=inside.back offset=2 y=2 text=\"Inn\" billboard=center scale=1.5\n  @edition java\n    text_display at=1,1,1 facing=east text=\"Inn\" nbt={}\n",
    ),
    (
        "block_display",
        "  block_display id=bk class=c mat_slot=m at=inside.left offset=1 y=1 scale=0.5\n  @edition java\n    block_display at=1,1,1 facing=east mat_slot=m nbt={}\n",
    ),
    (
        "item_display",
        "  item_display id=it class=c at=inside.left offset=2 y=1 item=diamond scale=2\n  @edition java\n    item_display at=1,1,1 facing=east item=diamond nbt={}\n",
    ),
    (
        "hologram",
        "  hologram id=hg class=c mat_slot=m at=inside.right offset=1 y=2 text=\"Inn\"\n  hologram at=1,1,1 facing=east text=\"Inn\" mat_slot=m\n",
    ),
    (
        "spawn",
        "  spawn id=sp class=c type=cat at=inside.right offset=2 y=0\n  spawn type=cat at=2,0,2 facing=east\n  @edition java\n    spawn type=cat at=1,0,1 nbt={}\n",
    ),
    (
        "repeater",
        "  repeater id=rp class=c at=inside.front offset=1 y=1 facing=in delay=2\n",
    ),
    (
        "comparator",
        "  comparator id=cp class=c at=inside.back offset=1 y=1 facing=left mode=subtract\n",
    ),
    (
        "redstone_torch",
        "  redstone_torch id=t class=c at=inside.left offset=1 y=1\n  redstone_torch at=1,0,1 facing=east\n",
    ),
    (
        "redstone_dust",
        "  redstone_dust id=rd class=c at=inside.right offset=1 y=1\n  redstone_dust at=2,0,2 connect=none\n",
    ),
    ("circuit", "  circuit id=c class=c region=r void=2\n"),
    (
        "place",
        "  place id=a class=c use=hut theme=t at=origin\n  place id=b use=hut theme=t east_of=a gap=1\n  place id=c use=hut theme=t north_of=a gap=1\n  place use=table at=inside.back offset=1 y=0\n  place use=chair at=1,0,1 facing=west\n",
    ),
    (
        "connect",
        "  connect id=e class=c a.entry to b.entry path=@gravel\n",
    ),
    (
        "raw_block",
        "  raw_block id=r class=c mat=minecraft:stone at=1,0,1 origin=imported\n  @edition java\n    raw_block mat=minecraft:chest at=2,0,2 nbt={}\n",
    ),
    (
        "raw_fill",
        "  raw_fill id=q class=c mat=minecraft:stone from=0,0,0 to=1,0,1 origin=imported\n",
    ),
    (
        "raw_repeat",
        "  raw_repeat id=rr class=c count=2 step=1,0,0\n",
    ),
];

fn sweep_line(keyword: &str) -> &'static str {
    SWEEP
        .iter()
        .find(|(swept, _)| *swept == keyword)
        .unwrap_or_else(|| panic!("the sweep covers every keyword, and not `{keyword}`"))
        .1
}

fn keys_written(line: &str) -> Vec<&str> {
    line.split_whitespace()
        .filter_map(|word| word.split_once('='))
        .map(|(key, _)| key)
        .collect()
}

#[test]
fn the_table_and_the_sweep_agree_key_for_key() {
    for (keyword, line) in SWEEP {
        let role = role_of(keyword);
        let vocabulary = role
            .own_keys()
            .unwrap_or_else(|| panic!("`{keyword}` is in the table, so it has a vocabulary"));
        let mut expected: Vec<&str> = vocabulary
            .iter()
            .chain(UNIVERSAL_ARGUMENTS)
            .copied()
            .filter(|key| role.unread_argument(key).is_none())
            .collect();
        expected.sort_unstable();

        let mut written = keys_written(line);
        written.sort_unstable();
        written.dedup();

        assert_eq!(
            written, expected,
            "`{keyword}`: the sweep line and `own_keys()` disagree",
        );
    }
    // So a new role cannot land without a line.
    let mut swept: Vec<&str> = SWEEP.iter().map(|(keyword, _)| *keyword).collect();
    swept.sort_unstable();
    let mut known: Vec<&str> = known_keywords().to_vec();
    known.sort_unstable();
    assert_eq!(swept, known);
}

#[test]
fn a_selector_does_not_coin_a_word_one_edit_from_a_real_one() {
    let src = "theme t:\n  slot wall -> @wall.stone.cobble\n  walls[hieght=3] -> trim=@spruce_log\n\nstruct s size=5x5\n  floor mat_slot=wall\n  walls hieght=3 mat_slot=wall\n";
    let d = only_with_code(src, "E_UNKNOWN_ARGUMENT", 1);
    assert!(
        notes(&d).contains("did you mean `height`?"),
        "got: {}",
        notes(&d),
    );
    assert!(
        notes(&d).contains("typo written twice"),
        "got: {}",
        notes(&d),
    );
}

#[test]
fn a_selector_coins_a_word_two_edits_from_a_real_one() {
    let theme =
        "theme t:\n  slot wall -> @wall.stone.cobble\n  walls[hiegt=3] -> trim=@spruce_log\n\n";
    // The member's own selector filters on a value it does not carry, so the row matches nothing.
    for (member, found) in [
        ("walls hiegt=3 height=3", &[][..]),
        (
            "walls[hiegt=3] height=3",
            &["E_THEME_SELECTOR_UNMATCHED"][..],
        ),
    ] {
        let src =
            format!("{theme}struct s size=5x5\n  floor mat_slot=wall\n  {member} mat_slot=wall\n");
        assert_eq!(codes(&src), found, "source:\n{src}");
    }
}

#[test]
fn a_widened_key_appears_once_in_the_closed_set() {
    // `shape` is both in the role's vocabulary and selected on.
    let src = "theme t:\n  slot glass -> @glass_pane\n  window[shape=arch] -> frame=@spruce_wood\n\nstruct s size=9x7\n  window side=front y=1 size=3x2 shape=arch mat_slot=glass zzz=1\n";
    let d = only_with_code(src, "E_UNKNOWN_ARGUMENT", 1);
    let listed = notes(&d);
    let line = listed
        .lines()
        .find(|l| l.starts_with("expected one of: "))
        .expect("the closed set is printed");
    let mut words: Vec<&str> = line["expected one of: ".len()..].split(", ").collect();
    let before = words.len();
    words.sort_unstable();
    words.dedup();
    assert_eq!(words.len(), before, "got: {line}");
}

#[test]
fn a_stair_reads_the_height_it_is_written_at() {
    let src = "theme t:\n  slot m -> @spruce_stairs\n\nstruct s size=9x9\n  stair kind=stairs mat_slot=m side=front half=top facing=out y=2\n";
    assert_eq!(codes(src), Vec::<&str>::new(), "source:\n{src}");
}

/// `spec/lint` "Error vs warning" names no key a pass has yet to read.
#[test]
fn no_argument_the_spec_writes_is_left_unreached() {
    // `mat_slot` has tests of its own in `tests/lower/unread_mat_slot.rs`.
    let unreached: Vec<(&str, &str)> = known_keywords()
        .iter()
        .flat_map(|keyword| {
            role_of(keyword)
                .unread_arguments()
                .iter()
                .filter(|entry| entry.why == Unread::Unreached && entry.key != "mat_slot")
                .map(move |entry| (*keyword, entry.key))
        })
        .collect();
    assert_eq!(unreached, Vec::<(&str, &str)>::new());
}

#[test]
fn waterlogged_on_a_member_with_no_one_block_to_hold_water_is_refused() {
    // `spec/blockstate` "`waterlogged`" takes the key only on a line naming one block that holds it.
    for line in [
        "door side=front at=center waterlogged=false",
        "pressure_plate at=front.outside offset=0 y=0 waterlogged=false",
        "roof kind=gable waterlogged=false",
        "window side=front y=2 offset=4 size=3x3 waterlogged=false",
        "fill fluid=water from=0,0,0 to=1,0,1 waterlogged=false",
    ] {
        let src = format!("struct s size=9x9\n  {line}\n");
        let d = exactly_one(diagnose(&src));
        assert_eq!(d.code.as_str(), "E_UNKNOWN_ARGUMENT", "source:\n{src}");
        assert_eq!(
            d.primary,
            format!(
                "`waterlogged=` is not an argument `{}` reads",
                keyword_of(line)
            ),
        );
        assert_eq!(&src[d.span.clone()], "false", "source:\n{src}");
    }
}

/// The keyword a member line opens with.
fn keyword_of(line: &str) -> &str {
    line.split(' ')
        .next()
        .expect("a member line opens with its keyword")
}

#[test]
fn every_argument_in_every_role_vocabulary_is_written_by_some_clean_source() {
    const PROLOGUE: &str = "theme t:\n  slot m -> @oak_planks\n\n";
    for (keyword, line) in SWEEP
        .iter()
        .filter(|(keyword, _)| !matches!(*keyword, "place" | "connect"))
    {
        let src = format!("{PROLOGUE}struct s size=9x9\n{line}");
        assert_eq!(
            codes(&src),
            Vec::<&str>::new(),
            "`{keyword}`'s own vocabulary must lint clean, source:\n{src}",
        );
    }

    // A site's `place` writes a `theme=`, and a body's does not.
    let (site_places, body_places): (Vec<&str>, Vec<&str>) = sweep_line("place")
        .lines()
        .partition(|line| line.contains("theme="));
    let site = format!(
        "def hut size=3x3:\n  floor mat_slot=m\n  door id=entry side=front at=center\n\ntheme t:\n  slot m -> @oak_planks\n\nsite v:\n{}\n{}",
        site_places.join("\n"),
        sweep_line("connect"),
    );
    assert_eq!(codes(&site), Vec::<&str>::new(), "source:\n{site}");
    let body = format!(
        "{PROLOGUE}struct s size=9x9\n  walls mat_slot=m height=3\n{}\n",
        body_places.join("\n"),
    );
    assert_eq!(codes(&body), Vec::<&str>::new(), "source:\n{body}");
}

#[test]
fn the_vocabulary_tables_are_consistent_with_each_other() {
    for keyword in known_keywords() {
        let role = role_of(keyword);
        let vocabulary = role
            .own_keys()
            .unwrap_or_else(|| panic!("`{keyword}` is in the table, so it has a vocabulary"));
        for UnreadArgument { key, why } in role.unread_arguments() {
            assert!(
                vocabulary.contains(key) || UNIVERSAL_ARGUMENTS.contains(key),
                "`{keyword}` calls `{key}` unread but does not accept it",
            );
            // A role's own key is spec-written, so its being unread is a gap, not `Inapplicable`.
            assert!(
                *why != Unread::Inapplicable || UNIVERSAL_ARGUMENTS.contains(key),
                "`{keyword}` calls its own `{key}` inapplicable",
            );
        }
        // `accepted_arguments` adds the universal keys, so a role restating one prints it twice.
        for key in vocabulary {
            assert!(
                !UNIVERSAL_ARGUMENTS.contains(key),
                "`{keyword}` lists the universal key `{key}` a second time",
            );
        }
        for key in role.state_arguments() {
            assert!(
                vocabulary.contains(key) && !UNIVERSAL_ARGUMENTS.contains(key),
                "`{keyword}` names `{key}` a blockstate key without taking it as its own",
            );
        }
    }
    // Otherwise the finding would quote a word the keyword does not take.
    for keyword in known_keywords() {
        let role = role_of(keyword);
        let vocabulary = role
            .own_keys()
            .unwrap_or_else(|| panic!("`{keyword}` is in the table, so it has a vocabulary"));
        for axis in role.conditional_arguments() {
            assert!(
                vocabulary.contains(&axis.selector),
                "`{keyword}` dispatches on `{}`, which is not one of its arguments",
                axis.selector,
            );
            let mut seen: Vec<Option<&str>> = Vec::new();
            for arm in axis.arms {
                // Two `Absent` arms would be two rules for one line.
                let written = arm.value.ident();
                let spelled = written.map_or_else(
                    || format!("no `{}=`", axis.selector),
                    |value| format!("`{}={value}`", axis.selector),
                );
                assert!(
                    !seen.contains(&written),
                    "`{keyword}` lists {spelled} twice",
                );
                seen.push(written);
                for key in arm.reads {
                    assert!(
                        vocabulary.contains(key),
                        "`{keyword}` says {spelled} reads `{key}`, which is not one of its \
                         arguments",
                    );
                    // An arm consults the key, so `unread_arguments` must not list it.
                    assert!(
                        role.unread_argument(key).is_none(),
                        "`{keyword}` calls `{key}` unread and has {spelled} read it",
                    );
                }
            }
            assert!(
                !axis.is_conditional(axis.selector),
                "`{keyword}`'s `{}` selects the rule, so no arm reads it as a conditional key",
                axis.selector,
            );
        }
    }
    assert_eq!(
        MemberRole::Other("torch".to_owned()).own_keys(),
        None,
        "an unknown keyword has no vocabulary rather than an empty one",
    );
}

// -- a member's own `[key=value]` -----------------------------------------
// Few passes read a selector's keys, so a typo there would lose the value silently.

#[test]
fn a_selector_key_no_member_of_the_role_carries_is_refused() {
    let d = exactly_one(diagnose(
        "struct s size=9x7\n  walls id=shell mat_slot=wall height=5\n  \
         window[clas=outer] side=front offset=2 y=2 size=2x2 mat_slot=glass\n",
    ));
    assert_eq!(d.code.as_str(), "E_UNKNOWN_ARGUMENT");
    assert!(d.primary.contains("`clas=`"), "got: {}", d.primary);
    assert!(
        d.primary.contains("`window`"),
        "the role is the vocabulary it answers to: {}",
        d.primary,
    );
    assert!(
        notes(&d).contains("did you mean `class`?"),
        "got: {}",
        notes(&d),
    );
}

#[test]
fn the_finding_lands_on_the_selector_attribute_that_carries_it() {
    for selector in ["[clas=outer]", "[side=front][clas=outer]"] {
        let src =
            format!("struct s size=9x7\n  window{selector} side=front offset=2 y=2 size=2x2\n");
        let d = exactly_one(diagnose(&src));
        assert_eq!(
            &src[d.span.clone()],
            "outer",
            "the span should be the value the key was written against: {selector}",
        );
    }
}

#[test]
fn a_selector_key_the_role_does_carry_is_accepted() {
    // A universal key.
    assert_eq!(
        codes("struct s size=9x7\n  door[id=front] side=front at=center opened_by=sig.f\n"),
        Vec::<&str>::new(),
    );
    // A key of the role's own vocabulary.
    assert_eq!(
        codes("struct s size=9x7\n  window[side=front] side=front offset=2 y=2 size=2x2\n"),
        Vec::<&str>::new(),
    );
}

#[test]
fn a_theme_selector_widens_the_bracket_as_well_as_the_line() {
    // The member carries `tags=` on its line too, or the theme row would match nothing.
    let selected = "theme t:\n  slot glass -> @glass_pane\n  \
                    window[tags=[a,b]] -> frame=@spruce_wood\n\n\
                    struct s size=9x7\n  \
                    window[tags=[a,b]] tags=[a,b] side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    assert_eq!(codes(selected), Vec::<&str>::new());

    // A near-miss of the role's own vocabulary is still a typo, in the bracket as on the line.
    let near_miss = "theme t:\n  slot glass -> @glass_pane\n  \
                     window[sied=front] -> frame=@spruce_wood\n\n\
                     struct s size=9x7\n  \
                     window[sied=front] sied=front side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    let found = diagnose(near_miss);
    assert_eq!(
        codes(near_miss),
        ["E_UNKNOWN_ARGUMENT", "E_UNKNOWN_ARGUMENT"],
        "once on the line and once in the bracket",
    );
    for d in found
        .iter()
        .filter(|d| d.code == DiagnosticCode::UnknownArgument)
    {
        assert!(
            notes(d).contains("did you mean `side`?"),
            "got: {}",
            notes(d),
        );
    }
}

#[test]
fn an_unknown_keyword_answers_for_its_own_bracket() {
    assert_eq!(
        codes("struct s size=9x7\n  windwo[clas=outer] side=front\n"),
        ["E_UNKNOWN_KEYWORD"],
    );
}

/// A cottage whose two theme selector rows each bind the key their keyword binds.
const COTTAGE_WITH_SELECTOR_ROWS: &str = "theme medieval:\n  \
    slot floor -> @oak_planks\n  slot wall  -> @cobblestone\n  \
    slot roof  -> @spruce_stairs\n  slot glass -> @glass_pane\n  \
    walls[class=outer]  -> trim=@spruce_log\n  \
    window[class=small] -> frame=@spruce_wood\n\n\
    struct cottage size=9x7\n  floor  mat_slot=floor\n  \
    walls  class=outer mat_slot=wall height=4\n  door   side=front at=center\n  \
    window class=small side=front offset=2 y=2 size=2x2 sym=true mat_slot=glass\n  \
    roof   kind=gable mat_slot=roof overhang=1\n";

/// A theme whose one row, on a `window` of class `small`, holds `bindings`, and a struct with
/// such a window.
fn window_row(bindings: &str) -> String {
    format!(
        "theme t:\n  slot glass -> @glass_pane\n  window[class=small] -> {bindings}\n\n\
         struct s size=9x7\n  \
         window class=small side=front offset=2 y=2 size=2x2 mat_slot=glass\n"
    )
}

/// Each finding of `source` as its code and the source text it points at, in report order.
fn found_at(source: &str) -> Vec<(&'static str, &str)> {
    diagnose(source)
        .iter()
        .map(|d| (d.code.as_str(), &source[d.span.clone()]))
        .collect()
}

#[test]
fn a_key_its_keyword_binds_raises_nothing() {
    assert_eq!(codes(COTTAGE_WITH_SELECTOR_ROWS), Vec::<&str>::new());
}

#[test]
fn a_key_its_keyword_does_not_bind_is_refused_with_the_keys_it_does() {
    let src = window_row("sill=@spruce_slab");
    let d = exactly_one(diagnose(&src));
    assert_eq!(d.code, DiagnosticCode::UnknownArgument);
    assert_eq!(&src[d.span.clone()], "@spruce_slab");
    assert_eq!(d.primary, "`sill=` is not a key a theme binds on `window`");
    assert_eq!(notes(&d), "expected one of: frame");
}

#[test]
fn a_near_miss_of_a_bound_key_is_named() {
    let d = exactly_one(diagnose(&window_row("fram=@spruce_wood")));
    assert_eq!(notes(&d), "did you mean `frame`?\nexpected one of: frame");
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({"kind": "unknown_argument", "key": "fram", "suggestion": "frame"}),
    );
    let d = exactly_one(diagnose(&window_row("mat_slot=glass")));
    assert_eq!(
        serde_json::to_value(&d.data).expect("serialises"),
        json!({"kind": "unknown_argument", "key": "mat_slot"}),
        "a key no bound key resembles carries no suggestion",
    );
}

#[test]
fn a_key_another_keyword_binds_names_the_row_it_belongs_on() {
    let d = exactly_one(diagnose(&window_row("trim=@spruce_log")));
    assert_eq!(
        notes(&d),
        "expected one of: frame\n\
         `trim=` lays the corner posts of a `walls`, so it belongs on a `walls` row",
    );
    let src = "theme t:\n  slot wall -> @cobblestone\n  walls[class=outer] -> frame=@spruce_wood\n\n\
               struct s size=5x5\n  walls class=outer mat_slot=wall height=3\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(
        notes(&d),
        "expected one of: trim\n\
         `frame=` lays the frame of a `door` or `window`, so it belongs on a `door` or `window` \
         row",
    );
}

#[test]
fn an_argument_of_the_member_line_written_on_a_row_is_sent_back_to_the_line() {
    let d = exactly_one(diagnose(&window_row("mat_slot=glass")));
    assert_eq!(
        d.primary,
        "`mat_slot=` is not a key a theme binds on `window`"
    );
    assert_eq!(
        notes(&d),
        "expected one of: frame\n\
         `mat_slot=` is an argument of the `window` line itself, and a theme binds only the \
         block of a part; write it on the member",
    );
}

#[test]
fn a_row_on_a_keyword_that_binds_nothing_is_told_to_go() {
    let src = "theme t:\n  slot roof -> @spruce_stairs\n  roof[kind=gable] -> trim=@spruce_log\n\n\
               struct s size=9x9\n  roof kind=gable mat_slot=roof\n";
    let d = exactly_one(diagnose(src));
    assert_eq!(d.primary, "`trim=` is not a key a theme binds on `roof`");
    assert_eq!(
        notes(&d),
        "a theme binds no key on a `roof`, so no row on it builds anything; delete the row\n\
         `trim=` lays the corner posts of a `walls`, so it belongs on a `walls` row",
    );
}

#[test]
fn every_binding_is_judged_on_its_own() {
    let src = window_row("frame=@spruce_wood fram=42");
    assert_eq!(found_at(&src), [("E_UNKNOWN_ARGUMENT", "42")]);
}

#[test]
fn the_first_value_of_a_key_repeated_in_one_row_is_judged_as_it_would_be_alone() {
    let src = window_row("sill=@spruce_slab sill=@oak_slab");
    assert_eq!(
        found_at(&src),
        [
            ("E_UNKNOWN_ARGUMENT", "@spruce_slab"),
            ("E_DUPLICATE_ARG", "sill=@oak_slab"),
            ("E_UNKNOWN_ARGUMENT", "@oak_slab"),
        ],
    );
    assert_eq!(
        diagnose(&src)[0],
        exactly_one(diagnose(&window_row("sill=@spruce_slab")))
    );
}

#[test]
fn a_row_that_matches_nothing_is_judged_for_its_bindings_too() {
    let src = "theme t:\n  slot glass -> @glass_pane\n  \
               window[class=big] -> sill=@spruce_slab\n\n\
               struct s size=9x7\n  \
               window class=small side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    assert_eq!(
        found_at(src),
        [
            (
                "E_THEME_SELECTOR_UNMATCHED",
                "window[class=big] -> sill=@spruce_slab"
            ),
            ("E_UNKNOWN_ARGUMENT", "@spruce_slab"),
        ],
    );
}

#[test]
fn a_binding_in_a_theme_no_scope_applies_is_judged_too() {
    // Two themes and no `theme=`, so neither is applied.
    let src = "theme a:\n  slot glass -> @glass_pane\n  \
               window[class=small] -> sill=@spruce_slab\n\n\
               theme b:\n  slot glass -> @glass_pane\n\n\
               struct s size=9x7\n  \
               window class=small side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    assert_eq!(
        of_code(src, DiagnosticCode::UnknownArgument)
            .iter()
            .map(|d| &src[d.span.clone()])
            .collect::<Vec<_>>(),
        ["@spruce_slab"],
        "got {:#?}",
        diagnose(src)
    );
}

#[test]
fn a_binding_in_a_theme_whose_name_an_earlier_theme_took_is_judged_too() {
    let src = "theme t:\n  slot glass -> @glass_pane\n\n\
               theme t:\n  slot glass -> @glass_pane\n  \
               window[class=small] -> sill=@spruce_slab sill=@oak_slab\n\n\
               struct s size=9x7\n  \
               window class=small side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    assert_eq!(
        found_at(src),
        [
            ("E_DUPLICATE_ITEM", "t"),
            ("E_UNKNOWN_ARGUMENT", "@spruce_slab"),
            ("E_DUPLICATE_ARG", "sill=@oak_slab"),
            ("E_UNKNOWN_ARGUMENT", "@oak_slab"),
        ],
    );
}

#[test]
fn a_selector_row_with_an_unknown_keyword_answers_only_for_the_keyword() {
    let src = "theme t:\n  slot glass -> @glass_pane\n  \
               windw[class=small] -> sill=@spruce_slab\n\n\
               struct s size=9x7\n  \
               window class=small side=front offset=2 y=2 size=2x2 mat_slot=glass\n";
    assert_eq!(codes(src), ["E_UNKNOWN_KEYWORD"]);
}

/// A theme declaring `wall` and `door`; `door` lets a fixture name a declared slot.
const SLOTS: &str = "theme t:\n  slot wall -> @oak_planks\n  slot door -> @iron_door\n\n";

/// Where a fixture's `mat_slot=` value goes.
const SLOT: &str = "%SLOT%";

/// One role whose `mat_slot=` nothing reads; the [`SLOT`] line is all its source reports.
struct UnreadSlot {
    keyword: &'static str,
    /// Everything after [`SLOTS`].
    body: &'static str,
    /// The kind of unread key the note is worded for, written by hand so a table change fails
    /// [`every_role_whose_mat_slot_is_unread_has_a_fixture`].
    why: Unread,
}

impl UnreadSlot {
    fn source(&self, value: &str) -> String {
        format!("{SLOTS}{}", self.body.replace(SLOT, value))
    }
}

const UNREAD_SLOTS: &[UnreadSlot] = &[
    UnreadSlot {
        keyword: "note_block",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  note_block at=2,1,2 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "ladder",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  ladder at=inside.front offset=1 mat_slot=%SLOT%\n  level y=2\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "lever",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  lever at=inside.front offset=1 y=1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "daylight",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  daylight at=inside.front offset=1 y=1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "observer",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  observer at=inside.front offset=1 y=1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "lamp",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  lamp at=inside.front offset=1 y=1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "piston",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  piston at=inside.front offset=1 y=1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "dispenser",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  dispenser at=inside.front offset=1 y=1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "repeater",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  repeater at=1,1,1 facing=east mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "comparator",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  comparator at=1,1,1 facing=east mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "redstone_torch",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  redstone_torch at=1,1,1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "redstone_dust",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  redstone_dust at=1,1,1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "level",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  level y=0 mat_slot=%SLOT%\n    walls mat_slot=wall height=3\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "circuit",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  circuit region=floor void=2 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "place",
        body: "def d size=5x5:\n  floor mat_slot=wall\n\nsite v:\n  place id=a use=d theme=t at=origin mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "connect",
        body: "def hut size=3x3:\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  door id=entry side=front at=center\n\nsite v:\n  place id=a use=hut theme=t at=origin\n  place id=b use=hut theme=t east_of=a gap=4\n  connect a.entry to b.entry path=@gravel mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "painting",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  painting at=inside.front offset=1 y=1 variant=kebab mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "item_frame",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  item_frame at=inside.front offset=1 y=1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "armor_stand",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  armor_stand at=1,1,1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "villager",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  villager at=1,1,1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "trade",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  villager id=v at=1,1,1\n  trade villager=v buy=emerald sell=bread mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "text_display",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  text_display at=1,1,1 text=\"Inn\" mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "item_display",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  item_display at=1,1,1 item=diamond mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "spawn",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  spawn type=cat at=1,1,1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "raw_block",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  raw_block mat=minecraft:stone at=1,1,1 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "raw_fill",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  raw_fill mat=minecraft:stone from=1,1,1 to=2,1,2 mat_slot=%SLOT%\n",
        why: Unread::Inapplicable,
    },
    UnreadSlot {
        keyword: "raw_repeat",
        body: "struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  raw_repeat count=2 step=2,0,0 mat_slot=%SLOT%\n    raw_block mat=minecraft:stone at=1,1,1\n",
        why: Unread::Inapplicable,
    },
];

/// The sentence and repair note the finding should carry for `why`, spelled out in full.
fn expected_wording(keyword: &str, why: Unread) -> (String, String) {
    match why {
        Unread::Unreached => (
            format!(
                "`mat_slot=` is an argument `{keyword}` takes and no pass reads yet; the value \
                 was ignored"
            ),
            "the member is built without it — remove the argument, or keep it and expect no \
             effect until the lowering rule lands"
                .to_owned(),
        ),
        Unread::Inapplicable => (
            format!(
                "`mat_slot=` is accepted on every member, and nothing a `{keyword}` builds reads \
                 it; the value was ignored"
            ),
            format!(
                "the `{keyword}` is built the same with it or without it — remove the argument"
            ),
        ),
    }
}

/// The note every one of these carries, whichever kind it is.
const NOT_LOOKED_UP: &str =
    "the slot name is not looked up in the theme, so a misspelling of it is not caught";

#[test]
fn a_slot_name_on_a_role_that_reads_none_is_ignored_and_not_looked_up() {
    // `spec/lint` "Error vs warning": the key is carried but never consulted.
    for fixture in UNREAD_SLOTS {
        for name in ["nosuch", "door"] {
            let src = fixture.source(name);
            let keyword = fixture.keyword;
            let found = diagnose(&src);
            assert_eq!(
                found.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(),
                ["W_IGNORED_ARGUMENT"],
                "{keyword} mat_slot={name}: {found:#?}",
            );
            let finding = &found[0];
            assert_eq!(&src[finding.span.clone()], name, "{keyword}: on the value");
            let (primary, note) = expected_wording(keyword, fixture.why);
            assert_eq!(finding.primary, primary, "{keyword}");
            assert_eq!(
                finding
                    .notes
                    .iter()
                    .map(|n| n.message.as_str())
                    .collect::<Vec<_>>(),
                [note.as_str(), NOT_LOOKED_UP],
                "{keyword}",
            );
        }
    }
}

#[test]
fn a_slot_value_that_is_no_label_is_the_type_mismatch_alone() {
    for fixture in UNREAD_SLOTS {
        let src = fixture.source("3");
        assert_eq!(
            codes(&src),
            ["E_TYPE_MISMATCH_LABEL"],
            "{}: {:#?}",
            fixture.keyword,
            diagnose(&src),
        );
    }
}

#[test]
fn a_repeated_slot_is_ignored_once_beside_the_duplicate() {
    for fixture in UNREAD_SLOTS {
        let src = fixture.source("a mat_slot=b");
        let found = diagnose(&src);
        assert_eq!(
            found.iter().map(|d| d.code.as_str()).collect::<Vec<_>>(),
            ["W_IGNORED_ARGUMENT", "E_DUPLICATE_ARG"],
            "{}: {found:#?}",
            fixture.keyword,
        );
        assert_eq!(&src[found[0].span.clone()], "a", "{}", fixture.keyword);
    }
}

#[test]
fn every_role_whose_mat_slot_is_unread_has_a_fixture() {
    let mut from_table: Vec<(&str, Unread)> = known_keywords()
        .iter()
        .filter_map(|keyword| {
            role_of(keyword)
                .unread_argument("mat_slot")
                .map(|why| (*keyword, why))
        })
        .collect();
    from_table.sort_unstable_by_key(|(keyword, _)| *keyword);
    let mut from_fixtures: Vec<(&str, Unread)> = UNREAD_SLOTS
        .iter()
        .map(|fixture| (fixture.keyword, fixture.why))
        .collect();
    from_fixtures.sort_unstable_by_key(|(keyword, _)| *keyword);
    assert_eq!(from_fixtures, from_table);
}

#[test]
fn a_slot_name_the_theme_lacks_on_a_role_that_reads_it_is_still_refused() {
    for member in [
        "window side=front y=2 offset=2 size=2x1",
        "door side=front at=center",
    ] {
        let src = format!(
            "{SLOTS}struct s size=7x5\n  floor mat_slot=wall\n  walls mat_slot=wall height=3\n  {member} mat_slot=nosuch\n"
        );
        assert_eq!(
            codes(&src),
            ["E_UNRESOLVED_SLOT"],
            "{member}: {:#?}",
            diagnose(&src)
        );
    }
}

#[test]
fn an_unknown_keyword_still_has_its_slot_looked_up() {
    let src = format!("{SLOTS}struct s size=7x5\n  floor mat_slot=wall\n  torch mat_slot=nosuch\n");
    assert_eq!(
        codes(&src),
        ["E_UNKNOWN_KEYWORD", "E_UNRESOLVED_SLOT"],
        "{:#?}",
        diagnose(&src),
    );
}

fn codes_under_java(source: &str) -> Vec<&'static str> {
    let module = parse(source).expect("parse");
    check(&module, &lower(&module), Some(Edition::Java))
        .iter()
        .map(|d| d.code.as_str())
        .collect()
}

#[test]
fn a_slot_nothing_reads_does_not_starve_a_struct_of_a_theme_but_a_place_still_binds_one() {
    // A Bedrock-only theme under a Java pin, read only by a `mat_slot=` nothing consults.
    let theme = "theme t_bedrock:\n  slot wall -> @oak_planks\n\n";
    let in_a_struct = format!(
        "{theme}struct s size=5x5\n  pressure_plate at=front.outside offset=0 y=0\n  circuit region=floor void=2 mat_slot=wall\n"
    );
    assert_eq!(
        codes_under_java(&in_a_struct),
        ["W_IGNORED_ARGUMENT"],
        "source:\n{in_a_struct}",
    );
    // A theme a `place` binds is recorded in the lockfile whatever its def reads.
    let def = "def d size=5x5:\n  pressure_plate at=front.outside offset=0 y=0\n\n";
    let with_slot =
        format!("{theme}{def}site v:\n  place id=a use=d theme=t at=origin mat_slot=wall\n");
    assert_eq!(
        codes_under_java(&with_slot),
        ["E_THEME_VARIANT_MISSING", "W_IGNORED_ARGUMENT"],
        "source:\n{with_slot}",
    );
    let without_slot = format!("{theme}{def}site v:\n  place id=a use=d theme=t at=origin\n");
    assert_eq!(
        codes_under_java(&without_slot),
        ["E_THEME_VARIANT_MISSING"],
        "source:\n{without_slot}",
    );
}

#[test]
fn an_actuator_key_on_a_member_that_does_not_read_it_names_its_component() {
    let expected_window = "expected one of: side, y, offset, size, sym, repeat, step, shape, \
                           anchor, id, class, mat_slot";
    for (line, host_note) in [
        (
            "window side=front y=1 offset=1 size=1x1 opened_by=sig.a",
            "`opened_by=` binds a signal to a `door`, so it belongs on a `door` line",
        ),
        (
            "window side=front y=1 offset=1 size=1x1 powered_by=sig.a",
            "`powered_by=` binds a signal to a `piston`, so it belongs on a `piston` line",
        ),
    ] {
        let src = format!("struct s size=5x5\n  {line}\n");
        let found = exactly_one(of_code(&src, DiagnosticCode::UnknownArgument));
        let found: Vec<&str> = found.notes.iter().map(|n| n.message.as_str()).collect();
        assert_eq!(found, [expected_window, host_note], "for `{line}`");
    }
}
