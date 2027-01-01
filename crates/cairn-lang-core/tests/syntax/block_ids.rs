//! A block id, `mat=minecraft:stone`, is a `key=` value of its own (`spec/syntax` "Literals and
//! separators"), and only the parser refuses a malformed one.

use cairn_lang_core::ast::{Item, Statement, ValueKind};
use cairn_lang_core::check::LineStarts;
use cairn_lang_core::suggest::{NoTokens, TokenVocabulary};
use cairn_lang_core::{Edition, diagnose_parse_failure, parse};

use crate::common::Vocabulary;
use crate::{member_args, member_refusal};

fn block_id(id: &str) -> ValueKind {
    ValueKind::BlockId(id.to_owned())
}

#[test]
fn a_namespace_and_a_path_touching_a_colon_are_one_block_id() {
    assert_eq!(
        member_args("raw_block mat=minecraft:stone at=1,0,1"),
        [
            ("mat".to_owned(), block_id("minecraft:stone")),
            ("at".to_owned(), ValueKind::Coord { x: 1, y: 0, z: 1 }),
        ],
    );
    assert_eq!(
        member_args("raw_block mat=my_mod:copper_lamp"),
        [("mat".to_owned(), block_id("my_mod:copper_lamp"))],
    );
}

#[test]
fn true_and_false_are_halves_like_any_other_word() {
    for id in [
        "minecraft:true",
        "minecraft:false",
        "true:stone",
        "false:true",
        "minecraft:true[level=15]",
    ] {
        assert_eq!(
            member_args(&format!("raw_block mat={id} at=1,0,1")),
            [
                ("mat".to_owned(), block_id(id)),
                ("at".to_owned(), ValueKind::Coord { x: 1, y: 0, z: 1 }),
            ],
            "{id:?}",
        );
    }
}

#[test]
fn a_touching_state_literal_folds_into_the_block_id() {
    for (written, id) in [
        ("minecraft:light[level=15]", "minecraft:light[level=15]"),
        (
            "minecraft:oak_stairs[half=top, facing=north]",
            "minecraft:oak_stairs[half=top,facing=north]",
        ),
    ] {
        assert_eq!(
            member_args(&format!("raw_block mat={written}")),
            [("mat".to_owned(), block_id(id))],
            "{written:?}",
        );
    }
}

#[test]
fn a_block_id_spans_its_namespace_path_and_literal() {
    let source = "struct s size=5x5\n  raw_block mat=minecraft:light[level=15] at=1,0,1\n";
    let module = parse(source).expect("parses");
    let Item::Struct { body, .. } = &module.items[0] else {
        panic!("expected a struct");
    };
    let Statement::Generic { args, .. } = &body[0] else {
        panic!("expected a member line");
    };
    assert_eq!(
        &source[args[0].value.span.clone()],
        "minecraft:light[level=15]"
    );
    assert_eq!(
        &source[args[0].span.clone()],
        "mat=minecraft:light[level=15]"
    );
}

#[test]
fn a_colon_ending_a_header_line_is_no_block_id() {
    let source = "def hut size=3x3 tag=small:\n  floor mat_slot=f\n";
    let module = parse(source).unwrap_or_else(|err| panic!("{err}"));
    let Item::Def { args, .. } = &module.items[0] else {
        panic!("expected a def, got {:?}", module.items[0]);
    };
    assert_eq!(args[1].value.kind, ValueKind::Ident("small".to_owned()));
}

#[test]
fn a_malformed_block_id_is_refused_where_it_goes_wrong() {
    let spaced = "a space parts `minecraft` and `stone` from the `:` between them; a block id is \
                  `namespace:path` with nothing around the `:`, as `minecraft:stone`";
    let spaced_true = "a space parts `true` and `stone` from the `:` between them; a block id is \
                       `namespace:path` with nothing around the `:`, as `true:stone`";
    let spaced_false = "a space parts `minecraft` and `false` from the `:` between them; a block \
                        id is `namespace:path` with nothing around the `:`, as `minecraft:false`";
    let no_path = |got: &str| {
        format!(
            "a block id expected a path after `minecraft:`, got {got}; a block id is \
             `namespace:path`, as `minecraft:stone`"
        )
    };
    for (member, message, col) in [
        ("raw_block mat=minecraft: stone", spaced.to_owned(), 26),
        ("raw_block mat=minecraft :stone", spaced.to_owned(), 27),
        ("raw_block mat=minecraft : stone", spaced.to_owned(), 27),
        ("raw_block mat=true :stone", spaced_true.to_owned(), 22),
        (
            "raw_block mat=minecraft: false",
            spaced_false.to_owned(),
            26,
        ),
        ("raw_block mat=minecraft:1", no_path("integer `1`"), 27),
        ("raw_block mat=minecraft:@stone", no_path("`@`"), 27),
        (
            "raw_block mat=minecraft:light[level=]",
            "the state literal on `minecraft:light` expected a value for `level`, got `]`; a \
             state literal is `[property=value]` pairs separated by `,`, as in `@oak_log[axis=x]`"
                .to_owned(),
            39,
        ),
        // The path is one identifier, so a second `:` or a `.` is whatever comes next.
        (
            "raw_block mat=minecraft:stone:x",
            "unexpected `:` in value position".to_owned(),
            32,
        ),
        (
            "raw_block mat=minecraft:stone.x",
            "unexpected `.` in value position".to_owned(),
            32,
        ),
    ] {
        assert_eq!(member_refusal(member), (message, col), "{member:?}");
    }
}

/// The refusal of a slot row binding `id`, offering `repair`.
fn slot_row_refusal(id: &str, repair: &str) -> String {
    format!(
        "a slot row binds a canonical token, not the block id `{id}`; {repair}, or place the \
         block as written with a `raw_block` or `raw_fill`"
    )
}

const IN_GENERAL: &str = "write a canonical token, as `@stone`";

/// The `E_PARSE` a slot row binding `id` is refused with, as `vocabulary` answers it.
fn slot_row_diagnostic(id: &str, vocabulary: &dyn TokenVocabulary) -> (String, u32) {
    let source = format!("theme t:\n  slot wall -> {id}\n");
    let err = parse(&source).expect_err("a slot row binds no block id");
    let diagnostic = diagnose_parse_failure(&source, &LineStarts::new(&source), &err, vocabulary);
    (diagnostic.primary, err.position().col.get())
}

#[test]
fn a_slot_row_binding_a_block_id_is_offered_the_token_each_edition_reads_it_as() {
    let vocabulary = Vocabulary::of(&["oak_log", "snow", "stone"])
        .reading("minecraft:stone", Edition::Java, "stone")
        .reading(
            "minecraft:oak_log[axis=x]",
            Edition::Java,
            "oak_log[axis=x]",
        )
        .reading("minecraft:brick_block", Edition::Bedrock, "bricks")
        .reading("minecraft:border_block", Edition::Bedrock, "border_block")
        .reading("minecraft:snow", Edition::Java, "snow")
        .reading("minecraft:snow", Edition::Bedrock, "snow_block")
        .reading("my_mod:stone", Edition::Java, "stone");
    for (id, repair) in [
        ("minecraft:stone", "write its canonical token, `@stone`"),
        (
            "minecraft:oak_log[axis=x]",
            "write its canonical token, `@oak_log[axis=x]`",
        ),
        (
            "minecraft:brick_block",
            "write the canonical token of the block it names, `@bricks`",
        ),
        (
            "minecraft:border_block",
            "write its canonical token, `@border_block`",
        ),
        (
            "minecraft:snow",
            "write `@snow` for Java's block of that id or `@snow_block` for Bedrock's",
        ),
        ("minecraft:brick_block[a=b]", IN_GENERAL),
        ("minecraft:darkoak_standing_sign", IN_GENERAL),
        ("my_mod:stone", IN_GENERAL),
        ("true:stone", IN_GENERAL),
        ("minecraft:true", IN_GENERAL),
        ("minecraft:false[a=b]", IN_GENERAL),
    ] {
        assert_eq!(
            slot_row_diagnostic(id, &vocabulary),
            (slot_row_refusal(id, repair), 16),
            "{id:?}",
        );
    }
}

#[test]
fn without_a_vocabulary_a_slot_row_binding_a_block_id_is_offered_a_canonical_token_in_general() {
    for id in ["minecraft:stone", "minecraft:oak_log[axis=x]"] {
        let expected = (slot_row_refusal(id, IN_GENERAL), 16);
        assert_eq!(slot_row_diagnostic(id, &NoTokens), expected, "{id:?}");
        let source = format!("theme t:\n  slot wall -> {id}\n");
        let err = parse(&source).expect_err("a slot row binds no block id");
        assert_eq!(
            (err.user_message(), err.position().col.get()),
            expected,
            "{id:?}"
        );
    }
}

/// The refusal of `id`, a block id written where no key reads it.
fn not_a_key_value(id: &str) -> String {
    format!(
        "`{id}` is a block id, a `key=` value only the `mat=` of a raw member reads: write \
         `mat={id}` on a `raw_block` or `raw_fill`"
    )
}

#[test]
fn a_block_id_outside_a_key_value_is_told_which_key_reads_one() {
    for (member, id, col) in [
        (
            "raw_block mat=[minecraft:stone] at=0,0,0",
            "minecraft:stone",
            27,
        ),
        ("raw_block -> minecraft:stone", "minecraft:stone", 25),
        ("raw_block minecraft:stone", "minecraft:stone", 22),
        (
            "raw_fill mat=[my_mod:copper_lamp]",
            "my_mod:copper_lamp",
            23,
        ),
        ("walls minecraft:stone", "minecraft:stone", 18),
        (
            "raw_block mat=[minecraft:oak_log[axis=x]] at=0,0,0",
            "minecraft:oak_log[axis=x]",
            27,
        ),
    ] {
        assert_eq!(
            member_refusal(member),
            (not_a_key_value(id), col),
            "{member:?}"
        );
    }
}

#[test]
fn a_colon_after_a_joined_name_is_no_block_id() {
    for (member, col) in [
        ("floor mat_slot=@minecraft:stone", 28),
        ("floor mat_slot=@ minecraft:stone", 29),
        ("lever -> sig.a:b", 17),
        ("lever -> sig. a:b", 18),
    ] {
        assert_eq!(
            member_refusal(member),
            ("unexpected `:` in value position".to_owned(), col),
            "{member:?}"
        );
    }
}

#[test]
fn a_colon_that_need_not_join_a_block_id_keeps_the_plain_refusal() {
    for (member, col) in [
        ("door side:front", 12),
        ("connect a.b to c:d", 19),
        ("floor mat_slot=f tags=[a:b]", 27),
        ("raw_block 1:stone", 14),
        ("raw_block minecraft :stone", 23),
        ("raw_block minecraft:1", 22),
        ("raw_block minecraft: stone", 22),
    ] {
        assert_eq!(
            member_refusal(member),
            ("unexpected `:` in value position".to_owned(), col),
            "{member:?}"
        );
    }
    for (header, col) in [
        ("@intended_targets [java:latest]", 24),
        ("@intended_targets [minecraft:stone]", 29),
    ] {
        let err = parse(&format!("@cairn 2026.06\n{header}\n")).expect_err("refused");
        assert_eq!(
            (err.user_message(), err.position().col.get()),
            ("unexpected `:` in value position".to_owned(), col),
            "{header:?}"
        );
    }
}
