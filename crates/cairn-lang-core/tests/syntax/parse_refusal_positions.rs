//! A parse refusal points at the text that is wrong and names the mistake
//! (`spec/syntax` "Literals and separators").

use cairn_lang_core::parse::parse;

use crate::common::codes;

/// The refusal for `source`, as `line:col: message`.
fn refusal(source: &str) -> String {
    let error = parse(source).expect_err("the source should be refused");
    format!("{}: {}", error.position(), error.user_message())
}

// -- values ---------------------------------------------------------------

/// The refusal of a `-` before `number`, which no value starts with.
fn negative(number: &str) -> String {
    format!("no value starts with `-`; write `{number}`")
}

#[test]
fn a_negative_gap_is_refused_at_its_sign() {
    for (selector, column) in [("east_of", 44), ("north_of", 45)] {
        let source = format!(
            "site s:\n  place id=a use=box theme=t at=origin\n  \
             place id=b use=box theme=t {selector}=a gap=-3\n"
        );
        assert_eq!(refusal(&source), format!("3:{column}: {}", negative("3")));
    }
}

#[test]
fn a_negative_number_is_refused_at_its_sign_wherever_a_value_starts() {
    for (member, expected) in [
        (
            "door side=front offset=-1",
            format!("2:26: {}", negative("1")),
        ),
        ("window scale=-1.5", format!("2:16: {}", negative("1.5"))),
        ("floor mat_slot=f -2", format!("2:20: {}", negative("2"))),
        ("floor tags=[1, -2]", format!("2:18: {}", negative("2"))),
        ("lever -> -1", format!("2:12: {}", negative("1"))),
    ] {
        let source = format!("struct s size=5x5\n  {member}\n");
        assert_eq!(refusal(&source), expected, "{member:?}");
    }
    assert_eq!(
        refusal("@intended_targets [-1]\n"),
        format!("1:20: {}", negative("1"))
    );
}

#[test]
fn a_sign_before_no_number_is_told_to_delete_it() {
    for (member, column) in [
        ("door side=front offset=- 1", 26),
        ("floor mat_slot=-f", 18),
    ] {
        let source = format!("struct s size=5x5\n  {member}\n");
        assert_eq!(
            refusal(&source),
            format!("2:{column}: no value starts with `-`; delete it"),
            "{member:?}"
        );
    }
}

#[test]
fn a_hyphen_a_name_or_number_runs_into_is_no_sign() {
    for (member, column) in [
        ("door side=front id=door-2", 26),
        ("window side=front id=north-door", 29),
        ("lever -> sig-a", 15),
    ] {
        let source = format!("struct s size=5x5\n  {member}\n");
        assert_eq!(
            refusal(&source),
            format!("2:{column}: unexpected `-` in value position"),
            "{member:?}"
        );
    }
}

// -- truth tables ---------------------------------------------------------

#[test]
fn a_bad_truth_output_is_reported_at_the_output() {
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) { 0 -> 7 }\n"),
        "2:31: truth-table output must be `0`, `1`, or `-`, got `7`",
    );
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) { 0 -> 10 1 -> 0 }\n"),
        "2:31: truth-table output must be `0`, `1`, or `-`, got `10`",
    );
    // With no `}` the next token is the end of the line.
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) { 0 -> 7\n"),
        "2:31: truth-table output must be `0`, `1`, or `-`, got `7`",
    );
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) { 0 -> }\n"),
        "2:31: truth-table output must be `0`, `1`, or `-`, got `}`",
    );
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) { 0 -> x }\n"),
        "2:31: truth-table output must be `0`, `1`, or `-`, got identifier `x`",
    );
}

#[test]
fn a_misspelled_assert_form_is_reported_at_the_form() {
    assert_eq!(
        refusal("struct s size=3x3\n  assert truht(a -> b) { 0 -> 1 }\n"),
        "2:10: expected `truth`, `always`, or `latency` after `assert`, got `truht`",
    );
}

// -- latency bounds -------------------------------------------------------

#[test]
fn a_latency_bound_is_written_with_less_or_equal() {
    let takes = "a latency assertion bounds its slowest path from above, as `<= N` ticks";
    for (comparison, got) in [
        (">= 4", "`>=`"),
        ("< 4", "`<`"),
        ("> 4", "`>`"),
        ("= 4", "`=`"),
        ("4", "integer `4`"),
        ("", "end of line"),
    ] {
        let source = format!("struct s size=3x3\n  assert latency(a -> b) {comparison}\n");
        assert_eq!(
            refusal(&source),
            format!("2:26: expected `<=` after `latency(...)`, got {got}: {takes}"),
            "{source:?}",
        );
    }
}

#[test]
fn a_latency_bound_is_a_whole_number_of_ticks() {
    assert_eq!(
        refusal("struct s size=3x3\n  assert latency(a -> b) <= -1\n"),
        "2:29: expected integer literal, got `-`",
    );
    assert_eq!(
        refusal("struct s size=3x3\n  assert latency(a -> b) <=\n"),
        "2:28: expected integer literal, got end of line",
    );
    assert_eq!(
        refusal("struct s size=3x3\n  assert latency(a -> b) <= 1.5\n"),
        "2:29: expected integer literal, got decimal `1.5`",
    );
}

#[test]
fn a_truth_row_is_still_one_line() {
    for (rows, expected) in [
        (
            "    0 ->\n    1\n",
            "3:9: truth-table output must be `0`, `1`, or `-`, got end of line",
        ),
        ("    0\n    -> 1\n", "3:6: expected `->`, got end of line"),
    ] {
        let source = format!("struct s size=3x3\n  assert truth(a -> b) {{\n{rows}  }}\n");
        assert_eq!(refusal(&source), expected, "{source:?}");
    }
}

#[test]
fn a_semicolon_may_not_open_a_line_of_a_truth_table() {
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1\n    ; 1 -> 0\n  }\n"),
        "4:5: expected a truth-table row or the `}` that closes the table, got `;`",
    );
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) {\n   0 -> 1\n   ; 1 -> 0\n  }\n"),
        "4:4: expected a truth-table row or the `}` that closes the table, got `;`",
    );
}

#[test]
fn a_truth_table_brace_stays_on_the_assert_line() {
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b)\n  {\n    0 -> 1\n  }\n"),
        "2:23: expected `{`, got end of line",
    );
}

/// What follows is laid out as usual whatever its depth, so a later table cannot misplace it.
#[test]
fn a_truth_table_without_its_brace_is_refused_at_what_follows_its_rows() {
    let refused_at = |at: &str, got: &str| {
        format!("{at}: expected a truth-table row or the `}}` that closes the table, got {got}")
    };
    let in_a_level = "struct s size=3x3\n  level y=1\n    assert truth(a -> b) {\n      0 -> 1\n";
    for (source, expected) in [
        (
            "struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1\n  level y=1\n    \
             floor mat_slot=f\n      assert truth(c -> d) { 0 -> 1 }\n      floor mat_slot=f\n"
                .to_owned(),
            refused_at("4:3", "identifier `level`"),
        ),
        (
            format!("{in_a_level}      floor mat_slot=f\n"),
            refused_at("5:7", "identifier `floor`"),
        ),
        (
            format!("{in_a_level}  floor mat_slot=f\n"),
            refused_at("5:3", "identifier `floor`"),
        ),
    ] {
        assert_eq!(refusal(&source), expected, "{source:?}");
    }
}

#[test]
fn a_brace_after_an_assert_always_is_refused_where_it_stands() {
    assert_eq!(
        refusal(
            "struct s size=3x3\n  assert always(sig.a -> eventually sig.b within 5) {\n  \
             level y=1\n    floor mat_slot=f\n      assert truth(c -> d) { 0 -> 1 }\n      \
             floor mat_slot=f\n"
        ),
        "2:53: expected end of line, got `{`",
    );
}

/// The end of input is no text to point at, so the refusal stays at the end of the table's last
/// row.
#[test]
fn a_truth_table_without_its_brace_at_the_end_of_input_is_refused_at_its_last_line() {
    for source in [
        "struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1\n",
        "struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1",
        "struct s size=3x3\n  assert truth(a -> b) {\n    0 -> 1\n\n# done\n",
    ] {
        assert_eq!(
            refusal(source),
            "3:11: expected a truth-table row or the `}` that closes the table, got end of input",
            "{source:?}",
        );
    }
    assert_eq!(
        refusal("struct s size=3x3\n  assert truth(a -> b) { 0 -> 1\n"),
        "2:32: expected a truth-table row or the `}` that closes the table, got end of input",
    );
}

// -- directives -----------------------------------------------------------

#[test]
fn an_unknown_directive_is_named_whether_or_not_it_has_a_value() {
    assert_eq!(
        refusal("@crain\nstruct s size=3x3\n"),
        "1:1: unknown directive `@crain`",
    );
    assert_eq!(
        refusal("@crain 2026.6\nstruct s size=3x3\n"),
        "1:1: unknown directive `@crain`",
    );
    assert_eq!(refusal("@cairn\n"), "1:7: @cairn requires a value");
}

#[test]
fn an_intended_targets_refusal_quotes_and_points_at_the_offending_value() {
    for (source, expected) in [
        (
            "@intended_targets [\"1.21\", [x]]\n",
            "1:28: @intended_targets expects a string such as `\"1.21.4\"`, got `[x]`",
        ),
        (
            "@intended_targets \"1.21\"\n",
            "1:19: @intended_targets expects a list of strings such as `[\"1.21.4\"]`, got \
             `\"1.21\"`",
        ),
        (
            "@intended_targets [oak]\n",
            "1:20: @intended_targets expects a string such as `\"1.21.4\"`, got `oak`",
        ),
        (
            "@intended_targets 1\n",
            "1:19: @intended_targets expects a list of strings such as `[\"1.21.4\"]`, got `1`",
        ),
        (
            "@cairn 2026.06\n@intended_targets  [\"1.21\",   1]\n",
            "2:31: @intended_targets expects a string such as `\"1.21.4\"`, got `1`",
        ),
        (
            "@intended_targets [1.21]\n",
            "1:20: @intended_targets expects a string such as `\"1.21.4\"`, got `1.21`",
        ),
        (
            "@intended_targets [1.20.4, 1.21.4]\n",
            "1:20: @intended_targets expects a string such as `\"1.21.4\"`, got `1.20.4`",
        ),
        (
            "@intended_targets [\"1.21\", 1.21.4]\n",
            "1:28: @intended_targets expects a string such as `\"1.21.4\"`, got `1.21.4`",
        ),
        (
            "@intended_targets 1.20.4\n",
            "1:19: @intended_targets expects a list of strings such as `[\"1.21.4\"]`, got \
             `1.20.4`",
        ),
    ] {
        assert_eq!(refusal(source), expected, "{source:?}");
    }
}

#[test]
fn an_intended_targets_trailing_token_is_reported_at_the_token() {
    for (source, expected) in [
        ("@intended_targets [\"1.21\"] junk\n", "1:28"),
        ("@intended_targets      [\"1.21\"]        junk\n", "1:40"),
        (
            "@cairn 2026.06\n@intended_targets [\"1.21\"] junk\n",
            "2:28",
        ),
    ] {
        assert_eq!(
            refusal(source),
            format!("{expected}: @intended_targets has trailing tokens after the list"),
            "{source:?}",
        );
    }
}

// -- `requires` where no floor may stand ------------------------------------

#[test]
fn a_floor_under_a_member_of_the_build_is_sent_to_the_file_directive() {
    for source in [
        "struct s size=3x3\n  level y=0\n    requires version>=1.21\n",
        "site p:\n  place use=d\n    requires version>=1.21\n",
    ] {
        let message = refusal(source);
        assert!(
            message.starts_with("3:5: a member may not declare"),
            "{message}"
        );
        assert!(
            message.contains("written `@requires version>=X` at the top of the file"),
            "{source:?}: {message}",
        );
        assert!(!message.contains("`def`"), "{source:?}: {message}");
    }
}

#[test]
fn a_floor_under_a_member_of_a_part_is_sent_one_level_up() {
    let message = refusal("def d size=3x3\n  level y=0\n    requires version>=1.21\n");
    assert!(
        message.starts_with("3:5: a member may not declare"),
        "{message}"
    );
    assert!(message.contains("the `def` body's own level"), "{message}");
    assert!(!message.contains("@requires"), "{message}");
}

#[test]
fn a_floor_two_members_deep_gets_its_bodys_repair() {
    for (source, to_the_file) in [
        (
            "struct s size=3x3\n  level y=0\n    walls x=1\n      requires version>=1.21\n",
            true,
        ),
        (
            "site p:\n  place use=d\n    walls x=1\n      requires version>=1.21\n",
            true,
        ),
        (
            "def d size=3x3\n  level y=0\n    walls x=1\n      requires version>=1.21\n",
            false,
        ),
    ] {
        let message = refusal(source);
        assert!(
            message.starts_with("4:7: a member may not declare"),
            "{source:?}: {message}",
        );
        assert_eq!(
            message.contains("written `@requires version>=X` at the top of the file"),
            to_the_file,
            "{source:?}: {message}",
        );
        assert_eq!(
            message.contains("the `def` body's own level"),
            !to_the_file,
            "{source:?}: {message}",
        );
    }
}

#[test]
fn a_floor_with_an_indented_line_under_it_is_refused_as_a_floor() {
    let message = refusal("struct s size=3x3\n  requires version>=1.21\n    floor a=1\n");
    assert!(
        message.starts_with("2:3: a `struct` or a `site` may not declare"),
        "{message}",
    );
    let message = refusal("def d size=3x3\n  level y=0\n    requires version>=1.21\n      x a=1\n");
    assert!(
        message.starts_with("3:5: a member may not declare"),
        "{message}"
    );
}

#[test]
fn a_requires_member_with_a_body_still_parses_where_no_floor_may_stand() {
    parse("struct s size=3x3\n  requires a=1\n    floor b=1\n").expect("a member line");
}

// -- lines indented under no body -------------------------------------------

#[test]
fn a_line_indented_under_one_that_opens_no_body_names_the_line_and_the_fix() {
    for (source, line, above) in [
        ("@cairn 2026.6\n  struct s size=3x3\n", 2, "a directive"),
        (
            "theme t\n  slot wall -> @stone\n    floor\n",
            3,
            "a `slot` row",
        ),
        (
            "theme t\n  window[id=a] -> frame=@stone\n    floor\n",
            3,
            "a `theme` selector row",
        ),
        (
            "struct s size=3x3\n  logic a.b = c\n    floor\n",
            3,
            "a `logic` line",
        ),
        (
            "struct s size=3x3\n  assert truth(a.b -> c.d) {\n    0 -> 1\n  }\n    floor\n",
            5,
            "an `assert` line",
        ),
        (
            "struct s size=3x3\n  assert always(a -> eventually b within 4)\n    floor\n",
            3,
            "an `assert` line",
        ),
        (
            "struct s size=3x3\n  assert latency(a -> b) <= 4\n    floor\n",
            3,
            "an `assert` line",
        ),
        (
            "edit window[0] set y=1\n  edit door[0] set y=2\n",
            2,
            "an `edit` line",
        ),
    ] {
        assert_eq!(
            refusal(source),
            format!(
                "{line}:1: this line is indented under {above}, which opens no body: dedent it and \
                 any lines under it by one level"
            ),
            "{source:?}"
        );
    }
    for (source, line) in [
        ("  struct s size=3x3\n    floor\n", 1),
        ("# a house\n\n  struct s size=3x3\n    floor\n", 3),
    ] {
        assert_eq!(
            refusal(source),
            format!(
                "{line}:1: this line is indented, but no line above it opens a body: dedent it and \
                 any lines under it by one level"
            ),
            "{source:?}"
        );
    }
}

// -- size literals ----------------------------------------------------------

/// A selector is the one list whose arguments all need their `=`, so both kinds are listed.
#[test]
fn a_size_with_no_height_is_named_as_one() {
    for (source, at) in [
        ("struct s size=3x3\n  floor[size=9x] mat=f\n", "2:14"),
        ("struct s size=3x3\n  floor[size=9x 7]\n", "2:14"),
        ("theme t:\n  block[size=9x] -> a=1\n", "2:14"),
    ] {
        assert_eq!(
            refusal(source),
            format!("{at}: size literal `9x` has no height; a size is two extents, as in `9x7`"),
            "{source:?}",
        );
    }
}

/// Each extent is refused where its own digits start, and the finding names the ceiling.
#[test]
fn a_size_extent_past_its_ceiling_is_refused_at_that_extent() {
    let refused = |at: &str, extent: &str| {
        format!(
            "{at}: invalid integer literal `{extent}`: value out of range; a size's extent is a \
             whole number from 1 to 4294967295"
        )
    };
    for (source, expected) in [
        (
            "struct s size=4294967296x3\n",
            refused("1:15", "4294967296"),
        ),
        (
            "struct s size=3x4294967296\n",
            refused("1:17", "4294967296"),
        ),
        (
            "struct s size=4294967296x4294967296\n",
            refused("1:15", "4294967296"),
        ),
        (
            "struct s size=3x3\n  window size=2x99999999999\n",
            refused("2:17", "99999999999"),
        ),
    ] {
        assert_eq!(refusal(source), expected, "{source:?}");
    }
}

#[test]
fn an_integer_past_its_ceiling_is_refused_naming_the_ceiling() {
    let refused = |at: &str| {
        format!(
            "{at}: invalid integer literal `9223372036854775808`: value out of range; an integer \
             is a whole number up to 9223372036854775807"
        )
    };
    for (source, expected) in [
        (
            "struct s size=3x3\n  walls height=9223372036854775808\n",
            refused("2:16"),
        ),
        (
            "struct s size=3x3\n  raw_block mat=minecraft:stone at=0,0,9223372036854775808\n",
            refused("2:40"),
        ),
    ] {
        assert_eq!(refusal(source), expected, "{source:?}");
    }
}

#[test]
fn a_size_with_no_height_is_named_under_any_key() {
    assert_eq!(
        refusal("struct s size=3x3\n  floor[a=9x]\n"),
        "2:11: size literal `9x` has no height; a size is two extents, as in `9x7`",
    );
}

/// A bare value on these lines is `E_UNEXPECTED_POSITIONAL`, so only a key has nowhere to go.
#[test]
fn a_key_on_a_line_that_takes_none_is_refused_at_the_key() {
    for (source, expected) in [
        (
            "site s size=3x3\n",
            "1:8: a `site` header takes no `key=value` argument, got `size=`; delete it: a `site` \
             header is its name, with an optional `:` after it",
        ),
        (
            "theme t dark=1:\n",
            "1:9: a `theme` header takes no `key=value` argument, got `dark=`; delete it: a \
             `theme` header is its name, with an optional `:` after it",
        ),
        (
            "theme t:\n  slot a -> @b c=1\n",
            "2:16: a `slot` row binding a material token takes no `key=value` argument, got \
             `c=`; delete it: a `slot` row binding a material token binds that token alone",
        ),
        (
            "struct s size=3x3\n  assert truth(a -> b) { 0 -> 1 } strict=1\n",
            "2:35: an `assert truth` line takes no `key=value` argument, got `strict=`; delete it: \
             an `assert truth` line ends at the `}` of its table",
        ),
        (
            "struct s size=3x3\n  assert always(a -> eventually b within 4) twice=1\n",
            "2:45: an `assert always` line takes no `key=value` argument, got `twice=`; delete \
             it: an `assert always` line ends at its `)`",
        ),
        (
            "struct s size=3x3\n  assert latency(a -> b) <= 4 ticks=2\n",
            "2:31: an `assert latency` line takes no `key=value` argument, got `ticks=`; delete \
             it: an `assert latency` line ends at its bound",
        ),
    ] {
        assert_eq!(refusal(source), expected, "{source:?}");
    }
}

/// `size=9x=2` is `size=9` and `x=2`; `codes` panics if the source does not parse.
#[test]
fn a_glued_x_with_its_own_value_is_an_argument() {
    let found = codes("struct s size=9x=2\n");
    assert!(found.contains(&"E_TYPE_MISMATCH_SIZE"), "{found:?}");
}

#[test]
fn an_x_key_apart_from_a_size_is_an_ordinary_key() {
    assert_eq!(
        refusal("struct s size=3x3\n  floor[size=9 x]\n"),
        "2:17: expected `=`, got `]`",
    );
    assert_eq!(
        refusal("struct s size=3x3\n  floor[size=9y]\n"),
        "2:16: expected `=`, got `]`",
    );
}

#[test]
fn a_block_id_on_a_header_is_refused_at_its_colon() {
    for (source, expected) in [
        (
            "struct s size=3x3 minecraft:stone\n",
            "1:28: this `:` makes `minecraft:stone` a block id, which a `struct` header never \
             reads: delete the block id",
        ),
        (
            "def d size=3x3 minecraft:oak_log[axis=x]:\n",
            "1:25: this `:` makes `minecraft:oak_log` a block id, which a `def` header never \
             reads: delete the block id",
        ),
        (
            "site s minecraft:stone\n",
            "1:17: this `:` makes `minecraft:stone` a block id, which a `site` header never reads: \
             delete the block id",
        ),
        (
            "theme t minecraft:stone:\n",
            "1:18: this `:` makes `minecraft:stone` a block id, which a `theme` header never \
             reads: delete the block id",
        ),
        (
            "struct s size=3x3 true:stone\n",
            "1:23: this `:` makes `true:stone` a block id, which a `struct` header never reads: \
             delete the block id",
        ),
        (
            "struct s size=3x3 minecraft:false\n",
            "1:28: this `:` makes `minecraft:false` a block id, which a `struct` header never \
             reads: delete the block id",
        ),
    ] {
        assert_eq!(refusal(source), expected, "{source:?}");
    }
}

/// A header's bare values stand before its `:`, so a word after the `:` is refused where it stands.
#[test]
fn a_word_after_a_headers_colon_is_refused_at_the_word() {
    for (source, expected) in [
        (
            "struct s:stone\n",
            "1:10: expected end of line, got identifier `stone`",
        ),
        (
            "struct s size=3x3:stone\n",
            "1:19: expected end of line, got identifier `stone`",
        ),
        (
            "struct s size=3x3: tall\n",
            "1:20: expected end of line, got identifier `tall`",
        ),
    ] {
        assert_eq!(refusal(source), expected, "{source:?}");
    }
}

// -- logic expressions ------------------------------------------------------

/// An infix primitive starts no expression, so after the name it is the `=` that is missing.
#[test]
fn a_logic_line_with_no_expression_after_its_name_needs_its_equals_sign() {
    for (line, expected) in [
        ("logic sig.a", "2:14: expected `=`, got end of line"),
        (
            "logic sig.a or sig.b",
            "2:15: expected `=`, got identifier `or`",
        ),
        ("logic sig.a 3", "2:15: expected `=`, got integer `3`"),
    ] {
        assert_eq!(
            refusal(&format!("struct s\n  {line}\n")),
            expected,
            "{line:?}"
        );
    }
}

#[test]
fn an_infix_primitive_is_not_read_as_a_signal() {
    for (expression, expected) in [
        (
            "sig.a and or",
            "2:27: expected a signal after `and`, got the infix primitive `or`",
        ),
        (
            "and",
            "2:17: expected a signal after `=`, got the infix primitive `and`",
        ),
        (
            "sig.a or and and sig.b",
            "2:26: expected a signal after `or`, got the infix primitive `and`",
        ),
        (
            "not or",
            "2:21: expected a signal after `not`, got the infix primitive `or`",
        ),
        (
            "(or)",
            "2:18: expected a signal after `(`, got the infix primitive `or`",
        ),
        (
            "mux(sel=xor, a=sig.x, b=sig.y)",
            "2:25: expected a signal or expression after `sel=`, got the infix primitive `xor`: \
             each operand of `mux` takes a value, as in `mux(sel=…, a=…, b=…)`",
        ),
        (
            "sig.a and or.x",
            "2:27: expected a signal after `and`, got the infix primitive `or`",
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}

#[test]
fn a_missing_operand_is_refused_after_what_it_follows_wherever_the_line_goes_on() {
    for (expression, expected) in [
        (
            "sig.a and",
            "2:26: expected a signal after `and`, got end of line",
        ),
        (
            "not",
            "2:20: expected a signal after `not`, got end of line",
        ),
        ("", "2:17: expected a signal after `=`, got end of line"),
        ("(sig.a or)", "2:26: expected a signal after `or`, got `)`"),
        (
            "sig.a and 3",
            "2:27: expected a signal after `and`, got integer `3`",
        ),
        (
            "delay(sig.a and, 2)",
            "2:32: expected a signal after `and`, got `,`",
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}

#[test]
fn an_infix_primitive_word_may_end_a_dotted_name() {
    parse("struct s size=3x3\n  logic sig.x = sig.a and c.or\n").expect("a dotted name");
}

#[test]
fn what_follows_an_operand_is_refused_with_the_primitives_that_could_stand_there() {
    let infixes = "`and`, `or`, `xor`, `nand`, `nor`";
    let end_of_line = format!("expected {infixes}, or end of line");
    let between = "two operands need an infix primitive between them";
    for (expression, expected) in [
        (
            "sig.a xnor sig.b",
            format!(
                "2:23: {end_of_line}, got identifier `xnor`: the built-in logic library has no \
                 primitive `xnor`"
            ),
        ),
        (
            "(sig.a xnor sig.b)",
            format!(
                "2:24: expected {infixes}, or `)`, got identifier `xnor`: the built-in logic \
                 library has no primitive `xnor`"
            ),
        ),
        (
            "xnor sig.a",
            format!(
                "2:22: {end_of_line}, got identifier `sig`: the built-in logic library has no \
                 primitive `xnor`"
            ),
        ),
        (
            "sig.a b",
            format!(
                "2:23: {end_of_line}, got identifier `b`: the built-in logic library has no \
                 primitive `b`"
            ),
        ),
        (
            "toggle(sig.ring)",
            format!(
                "2:23: {end_of_line}, got `(`: the built-in logic library has no primitive \
                 `toggle` to call or apply; those it calls or applies are `mux`, `latch`, \
                 `delay`, `pulse`, `edge_rising`, `edge_falling`, or `counter`"
            ),
        ),
        (
            "sig.a mux(sel=sig.s, a=sig.x, b=sig.y)",
            format!("2:23: {end_of_line}, got identifier `mux`: {between}"),
        ),
        (
            "sig.a not",
            format!("2:23: {end_of_line}, got identifier `not`: `not` goes before its operand"),
        ),
        (
            "sig.a not sig.b",
            format!("2:23: {end_of_line}, got identifier `not`: {between}"),
        ),
        (
            "sig.a sig.b",
            format!("2:23: {end_of_line}, got identifier `sig`: {between}"),
        ),
        (
            "c.or (sig.a)",
            format!("2:22: {end_of_line}, got `(`: {between}"),
        ),
        (
            "sig.a (sig.b)",
            format!("2:23: {end_of_line}, got `(`: {between}"),
        ),
        (
            "sig.pulse(sig.a)",
            format!("2:26: {end_of_line}, got `(`: {between}"),
        ),
        (
            "(sig.a) (sig.b)",
            format!("2:25: {end_of_line}, got `(`: {between}"),
        ),
        (
            "(sig.a",
            format!("2:23: expected {infixes}, or `)`, got end of line"),
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}

#[test]
fn an_application_is_refused_unless_it_takes_its_operand_by_position_and_counts_as_it_must() {
    let counted = |name: &str| {
        format!("`{name}` is applied to its operand and a stage count, as in `{name}(…, N)`")
    };
    for (expression, expected) in [
        (
            "delay",
            format!(
                "2:22: expected `(` after `delay`, got end of line: {}",
                counted("delay")
            ),
        ),
        (
            "edge_rising sig.a",
            "2:29: expected `(` after `edge_rising`, got identifier `sig`: `edge_rising` is \
             applied to its one operand, as in `edge_rising(…)`"
                .to_owned(),
        ),
        (
            "pulse(in=sig.x, 4)",
            "2:23: `pulse` takes its operand by position, not as `in=`: write it as in \
             `pulse(…, N)`"
                .to_owned(),
        ),
        (
            "delay(sig.x)",
            format!(
                "2:28: expected `,` and a stage count, got `)`: {}",
                counted("delay")
            ),
        ),
        (
            "edge_falling(sig.x, 2)",
            "2:35: expected `)`, got `,`: `edge_falling` counts no stages, so it is applied to \
             its one operand alone, as in `edge_falling(…)`"
                .to_owned(),
        ),
        (
            "edge_rising()",
            "2:29: expected an operand, got `)`: `edge_rising` is applied to its one operand, as \
             in `edge_rising(…)`"
                .to_owned(),
        ),
        (
            "counter()",
            format!("2:25: expected an operand, got `)`: {}", counted("counter")),
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}

#[test]
fn a_stage_count_is_refused_where_it_is_wrong() {
    let counted = |name: &str| {
        format!("`{name}` is applied to its operand and a stage count, as in `{name}(…, N)`")
    };
    for (expression, expected) in [
        (
            "pulse(sig.x, 0)",
            "2:30: expected a stage count of at least 1, got `0`: `pulse` with no stage builds \
             nothing, so write a count of 1 or more, as in `pulse(…, N)`"
                .to_owned(),
        ),
        (
            "delay(sig.x, 00)",
            "2:30: expected a stage count of at least 1, got `00`: `delay` with no stage builds \
             nothing, so write a count of 1 or more, as in `delay(…, N)`"
                .to_owned(),
        ),
        (
            "delay(sig.x 2)",
            format!(
                "2:29: expected `,` before the stage count, got integer `2`: {}",
                counted("delay")
            ),
        ),
        (
            "counter(sig.x, sig.n)",
            format!(
                "2:32: expected a stage count, a whole number of at least 1, got identifier \
                 `sig`: {}",
                counted("counter")
            ),
        ),
        (
            "delay(sig.x, -1)",
            format!(
                "2:30: expected a stage count, a whole number of at least 1, got `-`: {}",
                counted("delay")
            ),
        ),
        (
            "pulse(sig.x sig.y, 2)",
            "2:29: expected `and`, `or`, `xor`, `nand`, `nor`, or `,`, got identifier `sig`: two \
             operands need an infix primitive between them"
                .to_owned(),
        ),
        (
            "delay(sig.x, 2, 3)",
            "2:31: expected `)`, got `,`: `delay` takes one stage count, as in `delay(…, N)`"
                .to_owned(),
        ),
        (
            "delay(sig.x, 2,)",
            "2:31: expected `)`, got `,`: `delay` takes one stage count, as in `delay(…, N)`"
                .to_owned(),
        ),
        (
            "delay(sig.x, 1.5)",
            "2:30: expected a stage count, a whole number of at least 1, got decimal `1.5`: \
             `delay` is applied to its operand and a stage count, as in `delay(…, N)`"
                .to_owned(),
        ),
        (
            "delay(sig.x, 1 .)",
            "2:32: expected `)`, got `.`: a stage count is a whole number of stages, as in \
             `delay(…, N)`"
                .to_owned(),
        ),
        (
            "delay(sig.x, 2",
            format!("2:31: expected `)`, got end of line: {}", counted("delay")),
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}

#[test]
fn an_operand_with_no_value_is_refused_with_its_call() {
    let takes = "each operand of `mux` takes a value, as in `mux(sel=…, a=…, b=…)`";
    for (expression, expected) in [
        (
            "mux(sel=)",
            format!("2:25: expected a signal or expression after `sel=`, got `)`: {takes}"),
        ),
        (
            "mux(sel=sig.s, a=, b=sig.y)",
            format!("2:34: expected a signal or expression after `a=`, got `,`: {takes}"),
        ),
        (
            "mux(sel==sig.s, a=sig.x, b=sig.y)",
            format!("2:25: expected a signal or expression after `sel=`, got `=`: {takes}"),
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}

#[test]
fn a_call_is_refused_unless_it_names_each_of_its_operands_once() {
    let shape = "as in `mux(sel=…, a=…, b=…)`";
    let takes = "it takes `sel`, `a`, and `b`";
    for (expression, expected) in [
        (
            "mux",
            format!(
                "2:20: expected `(` after `mux`, got end of line: `mux` is called with its \
                 operands named, {shape}"
            ),
        ),
        (
            "mux sig.a",
            format!(
                "2:21: expected `(` after `mux`, got identifier `sig`: `mux` is called with its \
                 operands named, {shape}"
            ),
        ),
        (
            "mux(sig.s, sig.x, sig.y)",
            format!(
                "2:21: expected `sel=`, `a=`, or `b=`, got identifier `sig`: `mux` takes each \
                 operand by name, {shape}"
            ),
        ),
        (
            "mux()",
            format!(
                "2:21: expected `sel=`, `a=`, or `b=`, got `)`: `mux` takes each operand by \
                 name, {shape}"
            ),
        ),
        (
            "mux(sel=sig.s, sig.x, sig.y)",
            format!(
                "2:32: expected `a=` or `b=`, got identifier `sig`: `mux` takes each operand by \
                 name, {shape}"
            ),
        ),
        (
            "mux(sel=sig.s, a=sig.x, b=sig.y,)",
            "2:48: expected `)`, got `,`: `mux` takes `sel`, `a`, and `b`, and every one is \
             named, so the call closes here"
                .to_owned(),
        ),
        (
            "mux(sel=sig.s, a=sig.x, b=sig.y c=sig.y)",
            "2:49: expected `)`, got identifier `c`: `mux` takes `sel`, `a`, and `b`, and every \
             one is named, so the call closes here"
                .to_owned(),
        ),
        (
            "mux(sel=sig.s, a=sig.x,)",
            format!("2:40: expected `b=`, got `)`: `mux` takes each operand by name, {shape}"),
        ),
        (
            "mux(sl=sig.s, a=sig.x, b=sig.y)",
            format!("2:21: `mux` has no operand `sl` (did you mean `sel`?): {takes}"),
        ),
        (
            "mux(sel=sig.s, a=sig.x, c=sig.y)",
            format!("2:41: `mux` has no operand `c` (did you mean `b`?): {takes}"),
        ),
        (
            "mux(sel=sig.s, a=sig.x, a=sig.y)",
            format!("2:41: `mux` names `a` twice: {takes}, each named once"),
        ),
        (
            "mux(sel=sig.s, a=sig.x)",
            format!("2:39: `mux` is missing its operand `b`: {takes}, each named once"),
        ),
        (
            "mux(sel=sig.s)",
            format!("2:30: `mux` is missing its operands `a` and `b`: {takes}, each named once"),
        ),
        (
            "mux(sel=sig.s a=sig.x, b=sig.y)",
            format!(
                "2:31: expected `,`, got identifier `a`: the named operands of `mux` are \
                 separated by commas, {shape}"
            ),
        ),
        (
            "mux(sel=sig.s, a=sig.x, b=sig.y",
            "2:48: expected `and`, `or`, `xor`, `nand`, `nor`, or `)`, got end of line".to_owned(),
        ),
        (
            "mux(sel=sig.s, a=sig.x sig.y, b=sig.z)",
            "2:40: expected `and`, `or`, `xor`, `nand`, `nor`, `,`, or `)`, got identifier \
             `sig`: two operands need an infix primitive between them"
                .to_owned(),
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}

#[test]
fn a_latch_is_refused_unless_it_names_set_and_reset_once_each() {
    let shape = "as in `latch(set=…, reset=…)`";
    let takes = "it takes `set` and `reset`";
    for (expression, expected) in [
        (
            "latch(sig.s, sig.r)",
            format!(
                "2:23: expected `set=` or `reset=`, got identifier `sig`: `latch` takes each \
                 operand by name, {shape}"
            ),
        ),
        (
            "latch(set=sig.s, sig.r)",
            format!(
                "2:34: expected `reset=`, got identifier `sig`: `latch` takes each operand by \
                 name, {shape}"
            ),
        ),
        (
            "latch(set=sig.s)",
            format!("2:32: `latch` is missing its operand `reset`: {takes}, each named once"),
        ),
        (
            "latch(set=sig.s, set=sig.r)",
            format!("2:34: `latch` names `set` twice: {takes}, each named once"),
        ),
        (
            "latch(set=sig.s, rest=sig.r)",
            format!("2:34: `latch` has no operand `rest` (did you mean `reset`?): {takes}"),
        ),
    ] {
        let source = format!("struct s size=3x3\n  logic sig.x = {expression}\n");
        assert_eq!(refusal(&source), expected, "{expression:?}");
    }
}
