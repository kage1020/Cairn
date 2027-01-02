use std::collections::BTreeSet;

use cairn_lang_core::ast::ItemKind;
use cairn_lang_core::intent::{UNIVERSAL_ARGUMENTS, known_keywords, role_of};

use super::*;

const KEEP: &str = "\
theme stone:
  slot floor -> @floor.stone.smooth
  slot wall -> @cherry_planks
  slot trim -> @stonebrick
  walls[class=outer] -> trim=@spruce_log

struct keep size=5x5
  floor mat_slot=floor
  walls id=shell class=outer mat_slot=wall height=3
  door id=entry side=front at=center hinge=left
  window side=back y=2 offset=1 size=1x1 mat_slot=wall
  roof kind=gable
";

const VILLAGE: &str = "\
theme oak:
  slot wall -> @oak_planks
theme birch:
  slot wall -> @birch_planks

def hut size=3x3:
  walls mat_slot=wall height=3
  door id=entry side=front at=center

site village:
  place id=a use=hut theme=oak at=origin
  place id=b use=hut theme=birch east_of=a gap=2
  connect a.entry to b.entry path=@gravel

struct lamp size=3x3
  @edition bedrock
    raw_block mat=minecraft:stone at=1,0,1
";

/// The Markdown and range of the hover at the first byte of `needle`'s `nth` occurrence.
fn shown_at(source: &str, needle: &str, nth: usize) -> Option<(String, lsp_types::Range)> {
    let (offset, _) = source
        .match_indices(needle)
        .nth(nth)
        .expect("needle in source");
    shown_at_offset(source, offset)
}

/// The hover `past` bytes into `needle`'s first occurrence.
fn shown_inside(source: &str, needle: &str, past: usize) -> Option<(String, lsp_types::Range)> {
    let offset = source.find(needle).expect("needle in source");
    assert!(past < needle.len(), "{past} bytes reach past `{needle}`");
    shown_at_offset(source, offset + past)
}

fn shown_at_offset(source: &str, offset: usize) -> Option<(String, lsp_types::Range)> {
    let index = LineIndex::new(source);
    let found = hover(source, index.position(source, offset))?;
    let lsp_types::HoverContents::Markup(markup) = found.contents else {
        panic!("hover answers Markdown, got {:?}", found.contents);
    };
    Some((markup.value, found.range.expect("hover names its range")))
}

fn shown(source: &str, needle: &str) -> Option<(String, lsp_types::Range)> {
    shown_at(source, needle, 0)
}

fn range(line: u32, from: u32, to: u32) -> lsp_types::Range {
    lsp_types::Range {
        start: lsp_types::Position::new(line, from),
        end: lsp_types::Position::new(line, to),
    }
}

/// The page's top-level entry for `name`, as a hover quotes it.
fn quoted(name: &str) -> String {
    own_text(entry(name, None).unwrap_or_else(|| panic!("an entry for `{name}`")))
}

/// A `resolved_state` line for each edition, each saying `cairn lower` refuses the document for
/// `reason`.
fn refused(reason: &str) -> String {
    format!(
        "**`resolved_state`** on java: `cairn lower --edition java` refuses this document \
         {reason}\n\n\
         **`resolved_state`** on bedrock: `cairn lower --edition bedrock` refuses this document \
         {reason}"
    )
}

#[test]
fn an_entry_is_quoted_without_the_entries_under_it_and_with_links_that_reach_the_site() {
    let entry = "- **`roof`.** A roof, in the shape its `kind=` names. See [Compilation\n  \
                 Model](/spec/compilation/#43-gable-roof-voxel-rules) and [nesting](#52-nesting).\n  \
                 - **`kind=`.** Its shape.\n";
    assert_eq!(
        own_text(entry),
        "**`roof`.** A roof, in the shape its `kind=` names. See [Compilation \
         Model](https://cairn.kage1020.com/spec/compilation/#43-gable-roof-voxel-rules) and \
         [nesting](https://cairn.kage1020.com/spec/syntax/#52-nesting).",
    );
}

#[test]
fn an_item_keyword_shows_its_entry() {
    assert_eq!(
        shown(KEEP, "struct"),
        Some((quoted("struct"), range(6, 0, 6)))
    );
    assert_eq!(
        shown(KEEP, "theme"),
        Some((quoted("theme"), range(0, 0, 5)))
    );
}

#[test]
fn a_member_keyword_shows_its_entry_over_its_id_intent_state_and_resolved_state() {
    let state = "`id=entry`\n\n\
                 **`intent_state`**: `hinge=left`\n\n\
                 **`resolved_state`** on java, with no version pinned:\n\
                 - `struct::keep`: \
                 `minecraft:oak_door[facing=north,half=lower,hinge=left,open=false]` in 1 cell, \
                 `minecraft:oak_door[facing=north,half=upper,hinge=left,open=false]` in 1 cell\n\n\
                 **`resolved_state`** on bedrock, with no version pinned:\n\
                 - `struct::keep`: \
                 `minecraft:wooden_door[facing=north,half=lower,hinge=left,open=false]` in 1 cell, \
                 `minecraft:wooden_door[facing=north,half=upper,hinge=left,open=false]` in 1 cell";
    let door = format!("{}\n\n---\n\n{state}", quoted("door"));
    assert_eq!(shown(KEEP, "door"), Some((door.clone(), range(9, 2, 6))));
    assert_eq!(
        shown(KEEP, "entry"),
        Some((door, range(9, 2, 47))),
        "anywhere on the line a key or a token does not cover",
    );
}

#[test]
fn a_member_that_writes_no_blockstate_says_so() {
    assert_eq!(
        shown(KEEP, "walls id"),
        Some((
            format!(
                "{}\n\n---\n\n`id=shell`\n\n\
                 **`intent_state`**: nothing written\n\n\
                 **`resolved_state`** on java, with no version pinned:\n\
                 - `struct::keep`: `minecraft:spruce_log` in 12 cells, \
                 `minecraft:cherry_planks` in 33 cells\n\n\
                 **`resolved_state`** on bedrock, with no version pinned:\n\
                 - `struct::keep`: `minecraft:spruce_log` in 12 cells, \
                 `minecraft:cherry_planks` in 33 cells",
                quoted("walls"),
            ),
            range(8, 2, 7),
        )),
    );
}

#[test]
fn a_key_shows_the_entry_its_own_keyword_gives_it_above_that_keywords_entry() {
    assert_eq!(
        shown(KEEP, "side=front"),
        Some((
            format!(
                "**`side=`.** The wall it is cut in: `front`, `back`, `left` or `right`, or the \
                 `id=` of an inner wall, a `fill` one cell thick.\n\n{}",
                quoted("door"),
            ),
            range(9, 16, 20),
        )),
    );
    assert_eq!(
        shown(KEEP, "y=2"),
        Some((
            format!(
                "**`y=`.** The row of the cell its `anchor=` names, counted from the floor: its \
                 lowest row without one.\n\n{}",
                quoted("window"),
            ),
            range(10, 19, 20),
        )),
    );
    assert_eq!(
        shown(KEEP, "kind=gable"),
        Some((
            format!(
                "**`kind=`.** Its shape: `gable`, `shed`, `hip` or `flat`.\n\n{}",
                quoted("roof"),
            ),
            range(11, 7, 11),
        )),
        "a key an earlier keyword's entry holds too",
    );
}

#[test]
fn a_key_its_own_keyword_holds_no_entry_for_shows_nothing_though_another_keyword_does() {
    let source = "struct s size=3x3\n  door side=front y=1 kind=gable\n";
    assert_eq!(shown(source, "y="), None, "`window` and others hold a `y=`");
    assert_eq!(
        shown(source, "kind="),
        None,
        "`fill` and `roof` hold a `kind=`"
    );
}

#[test]
fn a_key_every_member_accepts_shows_the_one_entry_they_share() {
    assert_eq!(
        shown(KEEP, "id=entry"),
        Some((quoted("id="), range(9, 7, 9)))
    );
    assert_eq!(
        shown(KEEP, "id=shell"),
        Some((quoted("id="), range(8, 8, 10)))
    );
}

#[test]
fn a_material_token_shows_the_block_each_edition_names_and_what_binds_it() {
    assert_eq!(
        shown(KEEP, "@floor"),
        Some((
            "`@floor.stone.smooth`, bound to slot `floor` by theme `stone`\n\n\
             - java: `minecraft:stone_bricks`\n\
             - bedrock: `minecraft:stone_bricks`, written `minecraft:stonebrick` at 1.21.0"
                .to_owned(),
            range(1, 16, 35),
        )),
        "an abstract token, with the version that writes its block under another id",
    );
    assert_eq!(
        shown(KEEP, "@cherry").map(|(text, _)| text),
        Some(
            "`@cherry_planks`, bound to slot `wall` by theme `stone`\n\n\
             - java: `minecraft:cherry_planks`\n\
             - bedrock: `minecraft:cherry_planks`"
                .to_owned()
        ),
        "a canonical token every version writes under its own id",
    );
    assert_eq!(
        shown(KEEP, "@stonebrick").map(|(text, _)| text),
        Some(
            "`@stonebrick`, bound to slot `trim` by theme `stone`\n\n\
             - java: `minecraft:stonebrick`, which no java version builds\n\
             - bedrock: `minecraft:stonebrick`, built only at 1.21.0"
                .to_owned()
        ),
        "a canonical token only some versions build",
    );
    assert_eq!(
        shown(VILLAGE, "@gravel"),
        Some((
            "`@gravel`, the `path=` of this `connect` row\n\n\
             - java: `minecraft:gravel`\n\
             - bedrock: `minecraft:gravel`"
                .to_owned(),
            range(12, 34, 41),
        )),
    );
}

const TOKENS: &str = "\
theme t:
  slot stairs -> @oak_stairs[facing=east]
  slot floor -> @floor.nonexistent.thing
  window[class=\"a->b\"] -> frame=@spruce_wood
  window[class=small] -> trim=@spruce_log
";

#[test]
fn a_canonical_token_keeps_its_state_literal_and_an_unknown_abstract_token_says_so() {
    assert_eq!(
        shown(TOKENS, "@oak_stairs"),
        Some((
            "`@oak_stairs[facing=east]`, bound to slot `stairs` by theme `t`\n\n\
             - java: `minecraft:oak_stairs[facing=east]`\n\
             - bedrock: `minecraft:oak_stairs[facing=east]`"
                .to_owned(),
            range(1, 17, 41),
        )),
    );
    assert_eq!(
        shown(TOKENS, "@floor"),
        Some((
            "`@floor.nonexistent.thing`, bound to slot `floor` by theme `t`\n\n\
             - java: the materials catalog has no `@floor.nonexistent.thing`\n\
             - bedrock: the materials catalog has no `@floor.nonexistent.thing`"
                .to_owned(),
            range(2, 16, 40),
        )),
    );
}

#[test]
fn a_selector_binding_names_its_block_on_each_edition_and_its_row_keyword_shows_its_entry() {
    assert_eq!(
        shown(KEEP, "@spruce_log"),
        Some((
            "`@spruce_log`, bound to `trim=` by the `walls[class=outer]` row of theme `stone`\n\n\
             - java: `minecraft:spruce_log`\n\
             - bedrock: `minecraft:spruce_log`"
                .to_owned(),
            range(4, 29, 40),
        )),
    );
    assert_eq!(
        shown(TOKENS, "@spruce_wood"),
        Some((
            "`@spruce_wood`, bound to `frame=` by the `window[class=\"a->b\"]` row of theme \
             `t`\n\n\
             - java: `minecraft:spruce_wood`\n\
             - bedrock: `minecraft:spruce_wood`"
                .to_owned(),
            range(3, 32, 44),
        )),
        "a `->` quoted in the selector",
    );
    assert_eq!(
        shown(KEEP, "walls["),
        Some((quoted("walls"), range(4, 2, 7)))
    );
}

#[test]
fn a_key_the_rows_keyword_does_not_bind_shows_that_it_lays_nothing() {
    assert_eq!(
        shown(TOKENS, "@spruce_log"),
        Some((
            "`@spruce_log`, bound to `trim=` by the `window[class=small]` row of theme `t`\n\n\
             `trim=` is not a key a theme binds on `window`, so this value lays nothing"
                .to_owned(),
            range(4, 30, 41),
        )),
    );
}

#[test]
fn a_def_member_shows_what_it_resolved_to_in_each_place() {
    assert_eq!(
        shown(VILLAGE, "walls").map(|(text, _)| text),
        Some(format!(
            "{}\n\n---\n\n\
             **`intent_state`**: nothing written\n\n\
             **`resolved_state`** on java, with no version pinned:\n\
             - `site::village::a`: `minecraft:oak_planks` in 22 cells\n\
             - `site::village::b`: `minecraft:birch_planks` in 22 cells\n\n\
             **`resolved_state`** on bedrock, with no version pinned:\n\
             - `site::village::a`: `minecraft:oak_planks` in 22 cells\n\
             - `site::village::b`: `minecraft:birch_planks` in 22 cells",
            quoted("walls"),
        )),
    );
}

#[test]
fn a_member_has_no_cell_on_an_edition_its_guard_leaves_out() {
    assert_eq!(
        shown(VILLAGE, "raw_block").map(|(text, _)| text),
        Some(format!(
            "{}\n\n---\n\n\
             **`intent_state`**: nothing written\n\n\
             **`resolved_state`** on java, with no version pinned: no cell\n\n\
             **`resolved_state`** on bedrock, with no version pinned:\n\
             - `struct::lamp`: `minecraft:stone` in 1 cell",
            quoted("raw_block"),
        )),
    );
}

#[test]
fn an_entity_has_no_cell_in_a_struct_or_in_any_place_of_its_def() {
    let source = "\
theme oak:
  slot wall -> @oak_planks

struct room size=5x5
  walls mat_slot=wall height=3
  painting id=q at=inside.back offset=2 y=1 variant=kebab
  item_frame at=inside.front offset=2 y=1

def cell size=5x5:
  walls mat_slot=wall height=3
  villager id=v at=2,1,2

site yard:
  place id=a use=cell theme=oak at=origin
  place id=b use=cell theme=oak east_of=a gap=2
";
    for (keyword, id) in [
        ("painting", "`id=q`\n\n"),
        ("item_frame", ""),
        ("villager", "`id=v`\n\n"),
    ] {
        assert_eq!(
            shown(source, keyword).map(|(text, _)| text),
            Some(format!(
                "{}\n\n---\n\n{id}**`intent_state`**: nothing written\n\n\
                 **`resolved_state`** on java, with no version pinned: no cell\n\n\
                 **`resolved_state`** on bedrock, with no version pinned: no cell",
                quoted(keyword),
            )),
        );
    }
}

const LANE: &str = "\
theme oak:
  slot wall -> @oak_planks

def hut size=3x3:
  walls mat_slot=wall height=3
  door id=entry side=front at=center

def shed size=3x3:
  walls mat_slot=wall height=3
  door id=entry side=left at=center

site lane:
  place id=a use=hut theme=oak at=origin
  place id=b use=shed theme=oak east_of=a gap=3
  place id=c use=hut theme=oak east_of=b gap=3
  connect a.entry to b.entry path=@gravel
  connect a.entry to b.entry path=@gravel
  connect b.entry to c.entry path=@gravel
";

#[test]
fn a_connect_row_shows_the_cells_of_the_walkway_it_lays_and_a_row_that_lays_none_no_cell() {
    let walkway = |line: &str| {
        format!(
            "{}\n\n---\n\n\
             **`intent_state`**: nothing written\n\n\
             **`resolved_state`** on java, with no version pinned:{line}\n\n\
             **`resolved_state`** on bedrock, with no version pinned:{line}",
            quoted("connect"),
        )
    };
    assert_eq!(
        shown(LANE, "connect"),
        Some((
            walkway("\n- `walkway::lane::a.entry__b.entry`: `minecraft:gravel` in 7 cells"),
            range(15, 2, 9),
        )),
        "an L-shaped walkway, its array's other cells structure voids",
    );
    assert_eq!(
        shown_at(LANE, "connect", 1).map(|(text, _)| text),
        Some(walkway(" no cell")),
        "a row repeating the walkway an earlier row laid",
    );
    assert_eq!(
        shown_at(LANE, "connect", 2).map(|(text, _)| text),
        Some(walkway(
            "\n- `walkway::lane::b.entry__c.entry`: `minecraft:gravel` in 11 cells"
        )),
    );
}

const LEVELS: &str = "\
theme t:
  slot w -> @stone

struct s size=5x5
  floor mat_slot=w
  level y=1
    walls mat_slot=w height=2
  circuit region=logic void=2
";

#[test]
fn a_member_under_a_level_shows_its_own_resolved_state() {
    assert_eq!(
        shown(LEVELS, "walls"),
        Some((
            format!(
                "{}\n\n---\n\n\
                 **`intent_state`**: nothing written\n\n\
                 **`resolved_state`** on java, with no version pinned:\n\
                 - `struct::s`: `minecraft:stone` in 32 cells\n\n\
                 **`resolved_state`** on bedrock, with no version pinned:\n\
                 - `struct::s`: `minecraft:stone` in 32 cells",
                quoted("walls"),
            ),
            range(6, 4, 9),
        )),
    );
}

const DESK: &str = "\
theme t:
  slot f -> @oak_planks
  slot w -> @cobblestone
  slot top -> @oak_slab
  slot low -> @stone
def desk size=1x1:
  fill id=low mat_slot=low from=0,0,0 to=0,0,0
  fill id=top mat_slot=top from=0,0,0 to=0,0,0
struct s size=5x5
  floor mat_slot=f
  walls mat_slot=w height=3
  place use=desk at=2,1,2 facing=north
site town:
  place id=d1 use=desk theme=t at=origin
";

/// The hover on `needle`'s member line, whose `resolved_state` is `built` on both editions.
fn built_on_both(source: &str, needle: &str, keyword: &str, id: &str, built: &str) -> String {
    let (text, _) = shown(source, needle).expect("a member's line has a hover");
    assert_eq!(
        text,
        format!(
            "{}\n\n---\n\n\
             {id}**`intent_state`**: nothing written\n\n\
             **`resolved_state`** on java, with no version pinned:{built}\n\n\
             **`resolved_state`** on bedrock, with no version pinned:{built}",
            quoted(keyword),
        ),
        "`{needle}`",
    );
    text
}

#[test]
fn a_place_in_a_struct_body_shows_the_cells_it_builds_there() {
    built_on_both(
        DESK,
        "place use",
        "place",
        "",
        "\n- `struct::s`: `minecraft:oak_slab` in 1 cell",
    );
}

#[test]
fn a_line_of_a_def_names_the_place_in_a_body_that_builds_it_whatever_of_it_is_left() {
    built_on_both(
        DESK,
        "fill id=low",
        "fill",
        "`id=low`\n\n",
        "\n- `struct::s`: built by the `place` on line 12",
    );
    built_on_both(
        DESK,
        "fill id=top",
        "fill",
        "`id=top`\n\n",
        "\n- `struct::s`: built by the `place` on line 12\n\
         - `site::town::d1`: `minecraft:oak_slab` in 1 cell",
    );
}

const TABLE: &str = "\
theme t:
  slot w -> @cobblestone
  slot post -> @oak_fence
def leg size=1x1:
  fill id=post mat_slot=post from=0,0,0 to=0,1,0
def table size=5x5:
  walls mat_slot=w height=3
  place use=leg at=1,0,1
  place use=leg at=3,0,3
site town:
  place id=t1 use=table theme=t at=origin
";

#[test]
fn a_place_in_a_def_body_shows_its_cells_and_the_placed_defs_line_names_each_such_place() {
    let fence = |sides: &str| format!("`minecraft:oak_fence[{sides}]` in 1 cell");
    let alone = fence("east=false,north=false,south=false,west=false");
    built_on_both(
        TABLE,
        "place use=leg at=1",
        "place",
        "",
        &format!(
            "\n- `site::town::t1`: {alone}, {}",
            fence("east=false,north=true,south=false,west=true"),
        ),
    );
    built_on_both(
        TABLE,
        "place use=leg at=3",
        "place",
        "",
        &format!(
            "\n- `site::town::t1`: {alone}, {}",
            fence("east=true,north=false,south=true,west=false"),
        ),
    );
    built_on_both(
        TABLE,
        "fill",
        "fill",
        "`id=post`\n\n",
        "\n- `site::town::t1`: built by the `place` on line 8\n\
         - `site::town::t1`: built by the `place` on line 9",
    );
}

/// `desk` placed in `a`'s body twice, the one written last building the first cell, and once in
/// `b`'s.
const DESKS: &str = "\
theme t:
  slot f -> @oak_planks
  slot w -> @cobblestone
  slot top -> @oak_slab
def desk size=1x1:
  fill id=top mat_slot=top from=0,0,0 to=0,0,0
struct a size=5x5
  floor mat_slot=f
  walls mat_slot=w height=3
  place use=desk at=3,2,3
  level y=1
    place use=desk at=1,0,1
struct b size=3x3
  floor mat_slot=f
  walls mat_slot=w height=2
  place use=desk at=1,1,1
";

#[test]
fn a_line_of_a_def_names_each_place_that_builds_it_in_line_order_under_its_structure() {
    built_on_both(
        DESKS,
        "fill",
        "fill",
        "`id=top`\n\n",
        "\n- `struct::a`: built by the `place` on line 10\n\
         - `struct::a`: built by the `place` on line 12\n\
         - `struct::b`: built by the `place` on line 16",
    );
}

#[test]
fn a_document_is_lowered_on_the_first_hover_that_reads_a_member_and_kept() {
    let index = LineIndex::new(KEEP);
    let at = |needle: &str| index.position(KEEP, KEEP.find(needle).expect("needle in source"));
    let document = HoverDocument::new(KEEP.to_owned());
    assert_eq!(document.hover(at("struct")), hover(KEEP, at("struct")));
    assert!(!document.is_lowered(), "a keyword reads no lowering");
    for needle in ["floor mat_slot", "walls id"] {
        assert_eq!(
            document.hover(at(needle)),
            hover(KEEP, at(needle)),
            "`{needle}`"
        );
        assert!(document.is_lowered(), "`{needle}` reads the lowering");
    }
}

#[test]
fn a_site_place_level_or_circuit_row_shows_no_resolved_state_of_its_own() {
    assert_eq!(
        shown(VILLAGE, "place").map(|(text, _)| text),
        Some(format!(
            "{}\n\n---\n\n`id=a`\n\n**`intent_state`**: nothing written",
            quoted("place"),
        )),
    );
    assert_eq!(
        shown(LEVELS, "level").map(|(text, _)| text),
        Some(format!(
            "{}\n\n---\n\n**`intent_state`**: nothing written",
            quoted("level"),
        )),
    );
    assert_eq!(
        shown(LEVELS, "circuit").map(|(text, _)| text),
        Some(format!(
            "{}\n\n---\n\n**`intent_state`**: nothing written",
            quoted("circuit"),
        )),
    );
}

#[test]
fn a_document_with_errors_shows_what_makes_cairn_lower_refuse_it_in_place_of_a_resolved_state() {
    let shown_on = |body: &str, needle: &str| {
        let source = format!("theme t:\n  slot w -> @stone\n\nstruct s size=3x3\n{body}");
        shown(&source, needle).map(|(text, _)| text)
    };
    let walls = |reason: &str| {
        Some(format!(
            "{}\n\n---\n\n**`intent_state`**: nothing written\n\n{}",
            quoted("walls"),
            refused(reason),
        ))
    };
    let floor = |reason: &str| {
        Some(format!(
            "{}\n\n---\n\n**`intent_state`**: nothing written\n\n{}",
            quoted("floor"),
            refused(reason),
        ))
    };
    assert_eq!(
        shown_on("  walls mat_slot=nope height=3\n", "walls"),
        walls("for `E_UNRESOLVED_SLOT` on this line"),
    );
    assert_eq!(
        shown_on("  walls mat_slot=w height=3 height=4\n", "walls"),
        walls("for `E_DUPLICATE_ARG` on this line"),
    );
    let elsewhere = "  walls mat_slot=w height=3 bogus=1\n  floor mat_slot=w\n";
    assert_eq!(
        shown_on(elsewhere, "walls"),
        walls("for `E_UNKNOWN_ARGUMENT` on this line"),
    );
    assert_eq!(
        shown_on(elsewhere, "floor"),
        floor("for `E_UNKNOWN_ARGUMENT` on line 5"),
    );
    let many =
        "  floor mat_slot=w\n  walls mat_slot=nope height=3 height=4\n  roof kind=hip bogus=1\n";
    assert_eq!(
        shown_on(many, "walls"),
        walls("for `E_UNRESOLVED_SLOT` and `E_DUPLICATE_ARG` on this line, and 1 more error"),
    );
    assert_eq!(
        shown_on(many, "floor"),
        floor("for `E_UNRESOLVED_SLOT` on line 6, and 2 more errors"),
    );
    let lowering_first =
        "  floor mat_slot=w\n  door side=up\n  walls mat_slot=w height=3 bogus=1\n";
    assert_eq!(
        shown_on(lowering_first, "floor"),
        floor("for `E_INVALID_MEMBER` on line 6, and 1 more error"),
        "a lowering error above a check's",
    );
}

#[test]
fn a_document_synthesis_refuses_names_its_errors_only_when_the_passes_before_it_find_none() {
    let shown_with = |walls: &str, needle: &str| {
        let source = format!(
            "theme t:\n  slot a -> @oak_planks\nstruct s size=7x7\n  \
             walls mat_slot={walls} height=3\n  \
             door side=front at=center opened_by=sig.open\n  \
             logic sig.open = sig.missing and sig.other\n"
        );
        shown(&source, needle).map(|(text, _)| text)
    };
    let walls = |reason: &str| {
        Some(format!(
            "{}\n\n---\n\n**`intent_state`**: nothing written\n\n{}",
            quoted("walls"),
            refused(reason),
        ))
    };
    assert_eq!(
        shown_with("a", "walls"),
        walls("for `E_LOGIC_UNBOUND_SIGNAL` on line 6, and 1 more error"),
    );
    assert_eq!(
        shown_with("nope", "walls"),
        walls("for `E_UNRESOLVED_SLOT` on this line"),
    );
}

#[test]
fn a_line_an_edition_guard_refuses_shows_its_entry_and_the_refusal() {
    let source = "struct s size=3x3\n  @edition java\n    walls height=3\n";
    assert_eq!(
        shown(source, "walls"),
        Some((
            format!(
                "{}\n\n---\n\n{}",
                quoted("walls"),
                refused("for `E_SEMANTIC_IN_EDITION_GUARD` on this line"),
            ),
            range(2, 4, 9),
        )),
    );
    assert_eq!(
        shown(source, "height").map(|(text, _)| text),
        Some(format!(
            "**`height=`.** How many rows the walls rise.\n\n{}",
            quoted("walls"),
        )),
    );
}

#[test]
fn a_cursor_inside_a_word_shows_what_its_first_byte_does() {
    let inside = [
        (KEEP, "struct", 3),
        (KEEP, "walls[", 2),
        (KEEP, "door", 2),
        (KEEP, "side=front", 2),
        (KEEP, "@floor", 5),
        (KEEP, "@spruce_log", 4),
        (VILLAGE, "@gravel", 3),
    ];
    for (source, needle, past) in inside {
        let first = shown(source, needle);
        assert!(first.is_some(), "`{needle}` has a hover");
        assert_eq!(
            shown_inside(source, needle, past),
            first,
            "{past} bytes into `{needle}`"
        );
    }
}

#[test]
fn an_edit_line_shows_the_entries_of_its_keywords_and_of_the_keys_it_sets() {
    let source = "\
struct s size=7x7
  walls mat_slot=a height=3
edit door[id=entry] set hinge=right mat_slot=b
edit level[0].window@front[0] set shape=arch
";
    let nested = |name: &str, keyword: &str| {
        let own = own_text(entry(name, Some(keyword)).expect("the keyword's own key"));
        format!("{own}\n\n{}", quoted(keyword))
    };
    for (needle, text, at) in [
        ("edit door", quoted("edit"), range(2, 0, 4)),
        ("door[", quoted("door"), range(2, 5, 9)),
        ("set hinge", nested("set", "edit"), range(2, 20, 23)),
        ("hinge=", nested("hinge=", "door"), range(2, 24, 29)),
        ("mat_slot=b", quoted("mat_slot="), range(2, 36, 44)),
        ("level[0]", quoted("level"), range(3, 5, 10)),
        ("window@", quoted("window"), range(3, 14, 20)),
        ("shape=", nested("shape=", "window"), range(3, 34, 39)),
    ] {
        assert_eq!(shown(source, needle), Some((text, at)), "{needle}");
    }
    for (needle, past) in [
        ("[id=entry]", 1),
        ("right", 0),
        ("@front", 1),
        (" set hinge", 0),
    ] {
        assert_eq!(shown_inside(source, needle, past), None, "{needle}");
    }
}

#[test]
fn a_slot_row_s_member_form_shows_its_entry_and_those_of_the_keys_it_takes() {
    let source = "\
theme t:
  slot a -> sign glowing=true text=lost
  slot b -> text_display billboard=center scale=1.5
  slot c -> level
";
    let nested = |key: &str, keyword: &str| {
        let own = own_text(entry(key, Some(keyword)).expect("the keyword's own key"));
        format!("{own}\n\n{}", quoted(keyword))
    };
    for (needle, text, at) in [
        ("sign", quoted("sign"), range(1, 12, 16)),
        ("glowing=", nested("glowing=", "sign"), range(1, 17, 24)),
        ("text_display", quoted("text_display"), range(2, 12, 24)),
        (
            "billboard=",
            nested("billboard=", "text_display"),
            range(2, 25, 34),
        ),
        ("scale=", nested("scale=", "text_display"), range(2, 42, 47)),
    ] {
        assert_eq!(shown(source, needle), Some((text, at)), "{needle}");
    }
    for (needle, what) in [
        ("text=", "a key the form does not take"),
        ("true", "a key's value"),
        ("level", "a member keyword that is no member form"),
        ("a ->", "a slot's name"),
    ] {
        assert_eq!(shown(source, needle), None, "{what}");
    }
}

#[test]
fn nothing_is_shown_where_no_entry_or_value_describes_what_is_there() {
    let unknown = "struct s size=3x3\n  tower x=1\n";
    let broken = "struct s size=\n  walls height=3\n";
    assert_eq!(shown(KEEP, "slot floor"), None, "a theme's `slot` keyword");
    assert_eq!(shown(KEEP, "floor ->"), None, "a slot's name");
    assert_eq!(shown(KEEP, "keep"), None, "an item's name");
    assert_eq!(shown_at(KEEP, "\n", 4), None, "a blank line");
    assert_eq!(
        shown(unknown, "tower"),
        None,
        "a keyword the reference does not hold"
    );
    assert_eq!(shown(unknown, "x="), None, "a key no member accepts");
    assert_eq!(
        shown(broken, "walls"),
        None,
        "a document that does not parse"
    );
    let past = lsp_types::Position::new(40, 0);
    assert_eq!(hover(KEEP, past), None, "a position past the end");
}

/// How many of the keyword reference's entries named `name` nest in no other entry, or in the
/// entry for the keyword `within`.
fn counted(name: &str, within: Option<&str>) -> usize {
    let within = within.map(|keyword| format!("`{keyword}`"));
    entries(name)
        .into_iter()
        .filter(|(_, owner)| *owner == within.as_deref())
        .count()
}

#[test]
fn every_keyword_and_key_has_one_entry_and_no_entry_names_anything_else() {
    let page = cairn_lang_docs::page(REFERENCE).expect("the reference's page");
    let mut expected = BTreeSet::from(["`edit`".to_owned()]);
    assert_eq!(counted("set", Some("edit")), 1, "`edit`'s `set`");
    for kind in ItemKind::ALL {
        expected.insert(format!("`{}`", kind.keyword()));
    }
    for key in UNIVERSAL_ARGUMENTS {
        expected.insert(format!("`{key}=`"));
    }
    for keyword in known_keywords() {
        expected.insert(format!("`{keyword}`"));
        entry(keyword, None).expect("an entry for every member keyword");
        let own_keys = role_of(keyword).own_keys().expect("a known keyword's keys");
        let nested: BTreeSet<&str> = page
            .titles()
            .into_iter()
            .filter_map(|title| title.strip_prefix('`')?.strip_suffix("=`"))
            .filter(|key| counted(&format!("{key}="), Some(keyword)) > 0)
            .collect();
        assert_eq!(
            nested,
            own_keys.iter().copied().collect(),
            "the keys `{keyword}`'s entry holds",
        );
        for key in own_keys {
            assert_eq!(
                counted(&format!("{key}="), Some(keyword)),
                1,
                "`{keyword} {key}=`"
            );
        }
    }
    let top: BTreeSet<String> = page
        .titles()
        .into_iter()
        .filter(|title| title.starts_with('`'))
        .filter(|title| counted(title.trim_matches('`'), None) > 0)
        .map(str::to_owned)
        .collect();
    assert_eq!(top, expected);
    for name in &expected {
        let name = name.trim_matches('`');
        assert_eq!(counted(name, None), 1, "`{name}`");
        let text = quoted(name);
        assert!(
            !text.contains("](/") && !text.contains("](#"),
            "`{name}` links outside the site: {text}",
        );
    }
}

#[test]
fn a_canonical_token_shows_each_id_a_version_writes_it_under() {
    for (token, java, bedrock) in [
        (
            "oak_sign",
            "`minecraft:oak_sign`",
            "`minecraft:oak_sign`, written `minecraft:standing_sign` at 1.21.0, 1.21.40, 1.21.60, \
             1.26.60, 1.26.70",
        ),
        (
            "chain",
            "`minecraft:chain`, written `minecraft:iron_chain` at 26.3, 26.4.1",
            "`minecraft:chain`, written `minecraft:iron_chain` at 1.26.60, 1.26.70",
        ),
        (
            "cauldron[fluid=water]",
            "`minecraft:cauldron[fluid=water]`, written `minecraft:water_cauldron` at 1.20.4, \
             1.21, 1.21.4, 26.3, 26.4.1",
            "`minecraft:cauldron[fluid=water]`",
        ),
        (
            "cherry_wood",
            "`minecraft:cherry_wood`",
            "`minecraft:cherry_wood`, built only at 1.21.0, 1.21.60, 1.26.60, 1.26.70",
        ),
        // 1.21.4 has the block with `active=`, and later versions with the other state.
        (
            "creaking_heart[active=true]",
            "`minecraft:creaking_heart[active=true]`, built only at 1.21.4",
            "`minecraft:creaking_heart[active=true]`, which no bedrock version builds",
        ),
    ] {
        let source = format!("theme t:\n  slot a -> @{token}\n");
        assert_eq!(
            shown(&source, "@").map(|(text, _)| text),
            Some(format!(
                "`@{token}`, bound to slot `a` by theme `t`\n\n- java: {java}\n- bedrock: {bedrock}"
            )),
        );
    }
}

#[test]
fn a_block_some_versions_refuse_and_others_respell_names_both() {
    let written = [
        ("1.0", Some("minecraft:a".to_owned())),
        ("2.0", Some("minecraft:b".to_owned())),
        ("3.0", Some("minecraft:c".to_owned())),
        ("4.0", Some("minecraft:b".to_owned())),
        ("5.0", None),
    ];
    assert_eq!(
        exceptions("minecraft:a", &written, Edition::Java),
        [
            "built only at 1.0, 2.0, 3.0, 4.0",
            "written `minecraft:b` at 2.0, 4.0",
            "written `minecraft:c` at 3.0",
        ],
    );
}

#[test]
fn an_abstract_token_with_overrides_names_each_version_and_the_block_it_builds() {
    let materials: cairn_lang_formats::registry::MaterialsCatalog = serde_json::from_str(
        r#"{ "schema_version": 1, "namespace": "minecraft", "entries": [
            { "token": "wood.pale", "block": "pale_oak_planks",
              "overrides": [{ "mc_version": "1.20.4", "block": "birch_planks" },
                            { "mc_version": "1.21", "block": "birch_planks" }] }
        ] }"#,
    )
    .expect("the catalog parses");
    let materials = MaterialsIndex::from_catalog(materials).expect("the catalog loads");
    let written = |id: &str| {
        let own = Some(id.to_owned());
        vec![
            ("1.20.4", None),
            ("1.21", None),
            ("1.21.4", own),
            ("26.3", None),
        ]
    };
    assert_eq!(
        abstract_resolved(&materials, written, "wood.pale", Edition::Java),
        "`minecraft:pale_oak_planks`, built only at 1.21.4, `minecraft:birch_planks` at 1.20.4, \
         `minecraft:birch_planks` at 1.21",
    );
    assert_eq!(
        abstract_resolved(&materials, written, "wood.none", Edition::Java),
        "the materials catalog has no `@wood.none`",
    );
}
