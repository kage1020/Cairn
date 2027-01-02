//! Accept/reject parity with the reference parser, which is by design the one that is right.
//! The divergences that remain live in [`KNOWN_DIVERGENCES`] and [`DEPTH_DIVERGENCES`], asserted
//! rather than skipped.

use std::fmt::Write as _;

use cairn_lang_core::lex::MAX_NBT_DEPTH;
use cairn_lang_core::logic_library::{CallSignature, LogicPrimitive, Notation};
use cairn_lang_core::{MAX_EXPR_DEPTH, MAX_NESTING_DEPTH};
use tree_sitter::Parser;

/// What both parsers should say about a fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Accept,
    Reject,
}

use Verdict::{Accept, Reject};

/// `(name, source, verdict)`, in `\n` escapes: a raw string would add the file's own indentation.
const FIXTURES: &[(&str, &str, Verdict)] = &[
    // -- directives --------------------------------------------------
    ("cairn_version", "@cairn 2026.06\n", Accept),
    // The value is kept as an opaque slice, so anything non-empty parses.
    ("cairn_word_value", "@cairn draft\n", Accept),
    ("cairn_trailing_words", "@cairn 2026.06 extra\n", Accept),
    ("cairn_no_value", "@cairn\n", Reject),
    (
        "requires_version_prefix",
        "@requires version>=1.20\n",
        Accept,
    ),
    ("requires_other_prefix", "@requires mc>=1.20\n", Accept),
    ("requires_bare", "@requires 1.20\n", Accept),
    (
        "requires_prerelease",
        "@requires version>=1.21.4-rc1\n",
        Accept,
    ),
    // The reference parser keeps what it cannot lex, an unterminated `"` included, in the value.
    ("cairn_unlexable_value", "@cairn 2026.6+build\n", Accept),
    (
        "cairn_unterminated_quote",
        "@cairn 2026.6 \"draft\n",
        Accept,
    ),
    // A tab is no part of a value, even inside an unterminated quote.
    (
        "cairn_tab_in_unterminated_quote",
        "@cairn 2026.6 \"dr\taft\n",
        Reject,
    ),
    // A closed quote is a string, which holds a tab like any other character.
    (
        "cairn_tab_in_closed_quote",
        "@cairn 2026.6 \"dr\taft\"\n",
        Accept,
    ),
    (
        "requires_tab_in_closed_quote",
        "@requires version>=1.21 \"a\tb\"\n",
        Accept,
    ),
    (
        "cairn_tab_after_closed_quote",
        "@cairn 2026.6 \"draft\"\tx\n",
        Reject,
    ),
    // Quotes pair left to right, so a quote after the tab opens no string around it.
    (
        "cairn_tab_between_closed_quotes",
        "@cairn 2026.6 \"a\"\t\"b\"\n",
        Reject,
    ),
    (
        "requires_tab_between_closed_quotes",
        "@requires version>=1.21 \"a\"\t\"b\"\n",
        Reject,
    ),
    // And a quote inside a comment opens none either.
    (
        "cairn_tab_in_a_comment_after_a_closed_quote",
        "@cairn 2026.6 \"draft\" # see \"notes\"\tlater\n",
        Accept,
    ),
    // An unterminated quote takes the `#`, so the tab after it is in the value.
    (
        "cairn_tab_after_a_comment_sign_in_unterminated_quote",
        "@cairn 2026.6 \"draft # see\tlater\n",
        Reject,
    ),
    // An open brace does not take the `#`, so the tab after it is in the comment.
    (
        "cairn_tab_in_a_comment_behind_an_open_brace",
        "@cairn 2026.6 a={ # see\tnotes\n",
        Accept,
    ),
    (
        "requires_tab_in_a_comment_behind_an_open_brace",
        "@requires version>=1.21 x={a: # \tnote\n",
        Accept,
    ),
    // Nor does the `'` of a word, or any `'` behind a compound's closing brace.
    (
        "requires_tab_in_a_comment_behind_an_apostrophe_in_a_brace",
        "@requires x={it's # \tnote\n",
        Accept,
    ),
    (
        "requires_tab_in_a_comment_behind_an_apostrophe_past_a_refused_compound",
        "@requires x={a:01} 'b # \tnote\n",
        Accept,
    ),
    // Whitespace but a space is refused in a value like a tab; a byte-order mark is no whitespace.
    (
        "cairn_no_break_space_in_value",
        "@cairn 2026.6 a\u{a0}b\n",
        Reject,
    ),
    (
        "cairn_ideographic_space_in_value",
        "@cairn 2026.6 a\u{3000}b\n",
        Reject,
    ),
    (
        "cairn_form_feed_in_value",
        "@cairn 2026.6 a\u{c}b\n",
        Reject,
    ),
    (
        "cairn_byte_order_mark_in_value",
        "@cairn 2026.6 a\u{feff}b\n",
        Accept,
    ),
    (
        "requires_unlexable_operator",
        "@requires version~=1.21\n",
        Accept,
    ),
    (
        "requires_edition_scope",
        "@requires java version>=1.21.4\n",
        Accept,
    ),
    (
        "intended_targets",
        "@intended_targets [\"1.20.4\",\"1.21.4\"]\n",
        Accept,
    ),
    ("intended_targets_empty", "@intended_targets []\n", Accept),
    (
        "intended_targets_trailing_comma",
        "@intended_targets [\"a\",]\n",
        Accept,
    ),
    // Re-lexed and required to be strings, unlike every other directive.
    (
        "intended_targets_idents",
        "@intended_targets [oak]\n",
        Reject,
    ),
    ("unknown_directive", "@nope 1\n", Reject),
    (
        "directive_after_decl",
        "theme t:\n  slot a -> @b\n@cairn 2026.06\n",
        Reject,
    ),
    // -- theme bodies ------------------------------------------------
    ("slot_material", "theme t:\n  slot floor -> @oak\n", Accept),
    ("slot_ident", "theme t:\n  slot floor -> oak\n", Accept),
    (
        "slot_state_literal",
        "theme t:\n  slot floor -> @oak_log[axis=x]\n",
        Accept,
    ),
    (
        "slot_state_literal_pairs",
        "theme t:\n  slot s -> @oak_stairs[half=top, facing=north]\n",
        Accept,
    ),
    (
        "slot_state_literal_number_and_bool",
        "theme t:\n  slot c -> @cake[bites=3,lit=true]\n",
        Accept,
    ),
    (
        "slot_state_literal_interior_spaces",
        "theme t:\n  slot s -> @oak_stairs[ half = top , facing = north ]\n",
        Accept,
    ),
    (
        "arg_state_literal",
        "struct s size=3x3\n  floor mat_slot=f\n  thing mat=@oak_log[axis=x]\n",
        Accept,
    ),
    // After a space the `[` is not the token's, and a slot takes one value.
    (
        "slot_state_literal_after_a_space",
        "theme t:\n  slot floor -> @oak_log [axis=x]\n",
        Reject,
    ),
    // A dotted token is abstract and takes no state literal: a touching `[` is whatever follows.
    (
        "abstract_state_literal",
        "theme t:\n  slot floor -> @floor.wood[axis=x]\n",
        Reject,
    ),
    (
        "abstract_token_then_positional_touching",
        "struct s size=3x3\n  thing mat=@a.b[1]\n",
        Accept,
    ),
    (
        "abstract_token_positional_then_list_touching",
        "struct s size=3x3\n  thing @a.b[1]\n",
        Accept,
    ),
    (
        "value_list_abstract_token_then_list_touching",
        "struct s size=3x3\n  thing mat=[@a.b[c]]\n",
        Accept,
    ),
    (
        "place_abstract_theme_then_positional_touching",
        "site s:\n  place id=p use=d theme=@a.b[1]\n",
        Accept,
    ),
    (
        "deep_abstract_token_then_positional_touching",
        "struct s size=3x3\n  thing mat=@a.b.c[1]\n",
        Accept,
    ),
    (
        "state_literal_empty",
        "theme t:\n  slot f -> @oak_log[]\n",
        Reject,
    ),
    (
        "state_literal_unterminated",
        "theme t:\n  slot f -> @oak_log[axis=x\n",
        Reject,
    ),
    (
        "state_literal_no_value",
        "theme t:\n  slot f -> @oak_log[axis=]\n",
        Reject,
    ),
    (
        "state_literal_trailing_comma",
        "theme t:\n  slot f -> @oak_log[axis=x,]\n",
        Reject,
    ),
    (
        "state_literal_double_comma",
        "theme t:\n  slot f -> @oak_stairs[half=top,,facing=north]\n",
        Reject,
    ),
    // Minecraft's syntax, not a Cairn list: the comma is not optional.
    (
        "state_literal_no_comma",
        "theme t:\n  slot f -> @oak_stairs[half=top facing=north]\n",
        Reject,
    ),
    (
        "state_literal_string_value",
        "theme t:\n  slot f -> @oak_log[axis=\"x\"]\n",
        Reject,
    ),
    // Touching, the `[` opens `@a`'s state literal, where `b` is no `key=value`.
    (
        "value_list_token_then_list_touching",
        "struct s size=3x3\n  thing mat=[@a[b]]\n",
        Reject,
    ),
    (
        "value_list_token_then_list_apart",
        "struct s size=3x3\n  thing mat=[@a [b]]\n",
        Accept,
    ),
    ("slot_string", "theme t:\n  slot floor -> \"oak\"\n", Accept),
    ("slot_int", "theme t:\n  slot floor -> 3\n", Accept),
    ("slot_dotted", "theme t:\n  slot a -> b.c\n", Accept),
    ("slot_no_arrow", "theme t:\n  slot a\n", Reject),
    (
        "selector_filtered",
        "theme t:\n  window[class=small] -> frame=@spruce\n",
        Accept,
    ),
    (
        "selector_empty_filter",
        "theme t:\n  window[] -> f=@oak\n",
        Accept,
    ),
    (
        "selector_no_bindings",
        "theme t:\n  window[class=a] ->\n",
        Accept,
    ),
    (
        "selector_comma_filter",
        "theme t:\n  window[a=1, b=2] -> c=1\n",
        Accept,
    ),
    // A theme row is `slot` or `<keyword>[..] ->`, with nothing between.
    (
        "selector_no_bracket",
        "theme t:\n  front -> mat=@oak\n",
        Reject,
    ),
    (
        "selector_chained_filters",
        "theme t:\n  window[class=a][level=b] -> f=@oak\n",
        Accept,
    ),
    ("selector_no_arrow", "theme t:\n  front[side=x]\n", Reject),
    (
        "selector_dotted_tail",
        "theme t:\n  window[side=front].inside -> mat=@oak\n",
        Reject,
    ),
    ("theme_no_body", "theme empty:\n", Accept),
    // -- edit lines ----------------------------------------------------
    (
        "edit_selector",
        "edit window[class=vent] set shape=arch\n",
        Accept,
    ),
    (
        "edit_chained_selector",
        "edit window[class=vent][level=floor2] set shape=arch\n",
        Accept,
    ),
    (
        "edit_empty_selector",
        "edit window[] set shape=arch\n",
        Accept,
    ),
    (
        "edit_address",
        "edit window@front[0] set mat_slot=accent\n",
        Accept,
    ),
    (
        "edit_address_no_side",
        "edit roof[0] set overhang=2\n",
        Accept,
    ),
    (
        "edit_nested_address",
        "edit level[1].door@inside.back[0] set side=front at=center\n",
        Accept,
    ),
    (
        "edit_between_items",
        "struct s size=3x3\n  window side=front\n\nedit window@front[0] set y=2\n\nstruct t size=3x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "edit_before_a_header",
        "edit window[0] set y=2\n@cairn 2026.06\n",
        Reject,
    ),
    // An `edit` line is a top-level line, so no body reads one, whatever follows the word.
    (
        "edit_indented",
        "struct s size=3x3\n  edit window side=front\n",
        Reject,
    ),
    (
        "edit_indented_selector",
        "struct s size=3x3\n  edit floor[class=a] set mat_slot=g\n",
        Reject,
    ),
    (
        "edit_indented_address",
        "def d size=3x3\n  edit window@front[0] set y=2\n",
        Reject,
    ),
    (
        "edit_under_a_guard",
        "struct s size=3x3\n  @edition java\n    edit raw_block[0] set at=1,1,1\n",
        Reject,
    ),
    ("edit_bare_in_a_body", "struct s size=3x3\n  edit\n", Reject),
    (
        "edit_as_a_member_keyword",
        "struct s size=3x3\n  edit[class=a] mat_slot=g\n",
        Reject,
    ),
    ("edit_in_a_site_body", "site s\n  edit x=1\n", Reject),
    (
        "edit_as_a_theme_row_keyword",
        "theme t:\n  edit[class=a] -> mat_slot=g\n",
        Reject,
    ),
    // Only the whole word is reserved.
    (
        "editor_as_a_member_keyword",
        "struct s size=3x3\n  editor x=1\n",
        Accept,
    ),
    (
        "editor_as_a_theme_row_keyword",
        "theme t:\n  editor[class=a] -> mat_slot=g\n",
        Accept,
    ),
    (
        "edit_as_a_name",
        "struct s size=3x3\n  floor mat_slot=edit class=edit\n  lever id=l -> sig.edit\n",
        Accept,
    ),
    ("edit_no_set", "edit window[0] shape=arch\n", Reject),
    ("edit_sets_nothing", "edit window[0] set\n", Reject),
    ("edit_set_positional", "edit window[0] set arch\n", Reject),
    ("edit_bare_keyword", "edit window set shape=arch\n", Reject),
    (
        "edit_address_no_index",
        "edit window@front set shape=arch\n",
        Reject,
    ),
    (
        "edit_address_word_index",
        "edit window@front[x] set shape=arch\n",
        Reject,
    ),
    (
        "edit_address_trailing_dot",
        "edit window[0]. set y=1\n",
        Reject,
    ),
    (
        "edit_side_trailing_dot",
        "edit window@inside.[0] set y=1\n",
        Reject,
    ),
    (
        "edit_address_then_selector",
        "edit level[0].window[class=a] set y=1\n",
        Reject,
    ),
    ("edit_no_target", "edit set y=1\n", Reject),
    // -- member-level version floors ----------------------------------
    // `spec/versioning-editions` "Fail-loud and minimum-version inference" gives only `def` and
    // `theme` one. Its expression is opaque, so these pin where the line may stand.
    (
        "def_member_requires",
        "def d size=2x2:\n  requires version>=1.21\n",
        Accept,
    ),
    (
        "def_member_requires_scoped",
        "def d size=2x2:\n  requires java version>=1.21.4\n",
        Accept,
    ),
    // An unreadable expression is `E_INVALID_REQUIRES` from `check`, not a syntax error.
    (
        "def_member_requires_nonsense",
        "def d size=2x2:\n  requires a=1\n",
        Accept,
    ),
    (
        "def_member_requires_unlexable",
        "def d size=2x2:\n  requires version~=1.21\n",
        Accept,
    ),
    (
        "def_member_requires_tab_in_closed_quote",
        "def d size=2x2:\n  requires version>=1.21 \"a\tb\"\n",
        Accept,
    ),
    (
        "def_member_requires_tab_between_closed_quotes",
        "def d size=2x2:\n  requires version>=1.21 \"a\"\t\"b\"\n",
        Reject,
    ),
    (
        "def_member_requires_no_value",
        "def d size=2x2:\n  requires\n",
        Reject,
    ),
    (
        "theme_member_requires",
        "theme t:\n  requires version>=1.21\n  slot floor -> @oak\n",
        Accept,
    ),
    // The floor of a `struct` or a `site` is the file's, spelled `@requires`.
    (
        "struct_member_requires",
        "struct s size=3x3\n  requires version>=1.21\n",
        Reject,
    ),
    (
        "site_member_requires",
        "site p:\n  requires version>=1.21\n",
        Reject,
    ),
    (
        "member_child_requires",
        "def d size=2x2:\n  walls height=3\n    requires version>=1.21\n",
        Reject,
    ),
    // Where no floor may stand, `requires` is an ordinary member keyword.
    (
        "struct_member_named_requires",
        "struct s size=3x3\n  requires a=1\n",
        Accept,
    ),
    // -- member commands ---------------------------------------------
    (
        "struct_member",
        "struct s size=3x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "member_unknown_keyword",
        "struct s size=3x3\n  gazebo mat_slot=f\n",
        Accept,
    ),
    ("level_bare", "struct s size=3x3\n  level y=0\n", Accept),
    (
        "level_with_body",
        "struct s size=3x3\n  level y=0\n    floor mat_slot=f\n",
        Accept,
    ),
    (
        "column_series",
        "struct s size=9x3\n  column at=1,0,1 height=3 repeat=3 step=3,0,0\n",
        Accept,
    ),
    (
        "column_height_without_value",
        "struct s size=9x3\n  column at=1,0,1 height=\n",
        Reject,
    ),
    (
        "arch_with_axis",
        "struct s size=9x3\n  arch from=2,1,0 to=4,2,0 axis=x\n",
        Accept,
    ),
    (
        "ways_up_between_levels",
        "struct s size=9x7\n  staircase at=inside.back offset=1 facing=left to_level=up\n  ladder at=inside.left offset=3\n",
        Accept,
    ),
    (
        "window_arched",
        "struct s size=9x3\n  window side=front y=1 offset=2 size=3x2 shape=arch\n",
        Accept,
    ),
    (
        "place_in_a_body",
        "struct s size=9x7\n  place use=fireplace at=inside.back offset=3 y=1\n  place use=chair at=2,1,3 facing=east\n",
        Accept,
    ),
    (
        "place_in_a_body_facing_without_value",
        "struct s size=9x7\n  place use=chair at=2,1,3 facing=\n",
        Reject,
    ),
    // Both accept it either way; only the depth comparison sees where the rows land.
    (
        "blank_line_before_a_grouping_member",
        "struct s size=3x3\n  a x=1\n\n  b y=0\n    c x=1\n    d x=2\n\n  e y=5\n    f x=1\n",
        Accept,
    ),
    (
        "unknown_keyword_with_body",
        "struct s size=3x3\n  gazebo y=0\n    floor mat_slot=f\n",
        Accept,
    ),
    (
        "member_selector_comma",
        "struct s size=3x3\n  door[side=front, y=2]\n",
        Accept,
    ),
    (
        "member_empty_selector",
        "struct s size=3x3\n  door[] mat=@oak\n",
        Accept,
    ),
    // A `[` right after the keyword is the selector, which holds attributes only.
    (
        "member_bracket_non_attr",
        "struct s size=3x3\n  door[a]\n",
        Reject,
    ),
    ("member_leading_list", "site s:\n  place [1,2]\n", Reject),
    // Brackets after the keyword, with a space between or none, read as one selector.
    (
        "member_chained_selector",
        "struct s size=3x3\n  door[id=a][class=b] opened_by=sig.p\n",
        Accept,
    ),
    (
        "member_chained_selector_spaced",
        "struct s size=3x3\n  door[id=a] [class=b]\n",
        Accept,
    ),
    (
        "member_chained_selector_non_attr",
        "struct s size=3x3\n  door[id=a][1]\n",
        Reject,
    ),
    (
        "member_list_after_selector",
        "struct s size=3x3\n  door[side=front] [1,2]\n",
        Reject,
    ),
    (
        "member_list_after_a_selectors_argument",
        "struct s size=3x3\n  door[side=front] at=[1,2]\n",
        Accept,
    ),
    (
        "member_list_trailing_comma",
        "site s:\n  place items=[a,]\n",
        Accept,
    ),
    (
        "member_nested_list",
        "struct s size=3x3\n  floor a=[[1,2],[3]]\n",
        Accept,
    ),
    (
        "member_string_list",
        "struct s size=3x3\n  sign at=1,0,1 text=[\"The Inn\", \"C:\\rooms\"] back=\"x\"\n",
        Accept,
    ),
    // Which kinds a list holds is the member's to judge, so the parsers take any.
    (
        "member_mixed_list",
        "struct s size=3x3\n  sign at=1,0,1 text=[\"a\", 4, b]\n",
        Accept,
    ),
    (
        "member_string_list_unterminated",
        "struct s size=3x3\n  sign at=1,0,1 text=[\"a\", \"b]\n",
        Reject,
    ),
    // The arrow sits inside the argument loop, so arguments may follow it.
    (
        "member_arrow_then_args",
        "site s:\n  place x -> out mat=@oak\n",
        Accept,
    ),
    ("member_arrow_only", "site s:\n  place -> out\n", Accept),
    (
        "member_two_arrows",
        "site s:\n  place x -> a -> b\n",
        Reject,
    ),
    (
        "member_positional",
        "site s:\n  connect a.b to c.d path=@gravel\n",
        Accept,
    ),
    // A `site` header takes no arguments, unlike `struct` and `def`.
    (
        "site_header_args",
        "site s size=3x3\n  place id=a\n",
        Reject,
    ),
    (
        "theme_header_args",
        "theme t dark=1:\n  slot a -> @b\n",
        Reject,
    ),
    // -- bare values on the lines that are not members ---------------
    (
        "struct_header_dropped_equals",
        "struct s size 3x3\n  floor a=1\n",
        Accept,
    ),
    (
        "def_header_dropped_equals",
        "def d size 3x3:\n  floor a=1\n",
        Accept,
    ),
    (
        "header_bare_value_before_an_argument",
        "struct s 9x7 size=3x3 tall:\n  floor a=1\n",
        Accept,
    ),
    (
        "slot_row_bare_value",
        "theme t:\n  slot a -> @b @c\n",
        Accept,
    ),
    (
        "slot_row_bare_string_boolean_and_integer",
        "theme t:\n  slot a -> @b \"s\" true 3\n",
        Accept,
    ),
    ("slot_row_args", "theme t:\n  slot a -> @b c=1\n", Reject),
    // A bare word may name a member form, which takes its keys after it.
    (
        "slot_row_member_form_args",
        "theme t:\n  slot a -> text_display billboard=center scale=2.0\n",
        Accept,
    ),
    (
        "slot_row_member_form_bare_value",
        "theme t:\n  slot a -> sign 2 glowing=true\n",
        Accept,
    ),
    (
        "slot_row_member_form_nbt",
        "theme t:\n  slot a -> sign nbt={a:1}\n",
        Accept,
    ),
    (
        "slot_row_string_args",
        "theme t:\n  slot a -> \"b\" c=1\n",
        Reject,
    ),
    (
        "slot_row_dotted_args",
        "theme t:\n  slot a -> b.c d=1\n",
        Reject,
    ),
    (
        "selector_rule_dropped_equals",
        "theme t:\n  window[side=front] -> mat_slot glass\n",
        Accept,
    ),
    (
        "selector_rule_bare_value_among_bindings",
        "theme t:\n  window[side=front] -> a=1 [b] c=@d\n",
        Accept,
    ),
    (
        "assert_truth_bare_value",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { 0 -> 1 } strict\n",
        Accept,
    ),
    (
        "assert_always_bare_value",
        "struct s size=3x3\n  assert always(a.b -> eventually c.d within 4) twice\n",
        Accept,
    ),
    (
        "assert_latency_bare_values",
        "struct s size=3x3\n  assert latency(a.b -> c.d) <= 4 ticks 2\n",
        Accept,
    ),
    (
        "assert_latency_args",
        "struct s size=3x3\n  assert latency(a.b -> c.d) <= 4 ticks=2\n",
        Reject,
    ),
    (
        "logic_dropped_equals",
        "struct s size=3x3\n  logic s.out a.b and not c.d\n",
        Accept,
    ),
    (
        "logic_dropped_equals_before_a_call",
        "struct s size=3x3\n  logic s.out latch(set=a.b, reset=c.d)\n",
        Accept,
    ),
    (
        "logic_dropped_equals_before_parentheses",
        "struct s size=3x3\n  logic s.out (a.b or c.d)\n",
        Accept,
    ),
    (
        "logic_name_alone",
        "struct s size=3x3\n  logic s.out\n",
        Reject,
    ),
    (
        "logic_dropped_equals_before_an_infix_primitive",
        "struct s size=3x3\n  logic s.out or a.b\n",
        Reject,
    ),
    (
        "logic_dropped_equals_before_an_integer",
        "struct s size=3x3\n  logic s.out 3\n",
        Reject,
    ),
    (
        "top_level_unknown",
        "widget w\n  floor mat_slot=f\n",
        Reject,
    ),
    // -- booleans are never identifiers ------------------------------
    (
        "member_value_bool",
        "struct s size=3x3\n  floor a=true\n",
        Accept,
    ),
    ("bool_as_key", "struct s size=3x3\n  floor true=1\n", Reject),
    (
        "bool_as_member_keyword",
        "struct s size=3x3\n  true a=1\n",
        Reject,
    ),
    (
        "bool_as_decl_name",
        "struct true size=3x3\n  floor a=1\n",
        Reject,
    ),
    ("bool_as_slot_name", "theme t:\n  slot true -> @a\n", Reject),
    // -- logic --------------------------------------------------------
    (
        "logic_expr",
        "struct s size=3x3\n  logic s.out = a.b and not (c.d or e)\n",
        Accept,
    ),
    // Operands resolve through `parse_dotted_ref`, which reads no literal.
    (
        "logic_bool_literal",
        "struct s size=3x3\n  logic s.out = true\n",
        Reject,
    ),
    (
        "logic_not_bool",
        "struct s size=3x3\n  logic s.out = not true\n",
        Reject,
    ),
    (
        "logic_paren_bool",
        "struct s size=3x3\n  logic s.out = (true)\n",
        Reject,
    ),
    (
        "logic_bool_lhs",
        "struct s size=3x3\n  logic true = a.b\n",
        Reject,
    ),
    // An infix primitive is refused where a signal may start, though a dotted name may end in one.
    (
        "logic_infix_as_operand",
        "struct s size=3x3\n  logic s.out = a.b and or\n",
        Reject,
    ),
    (
        "logic_infix_as_whole_value",
        "struct s size=3x3\n  logic s.out = and\n",
        Reject,
    ),
    (
        "logic_infix_after_infix",
        "struct s size=3x3\n  logic s.out = a.b or and and c\n",
        Reject,
    ),
    (
        "logic_infix_after_not",
        "struct s size=3x3\n  logic s.out = not or\n",
        Reject,
    ),
    (
        "logic_infix_heads_a_dotted_name",
        "struct s size=3x3\n  logic s.out = a.b and or.x\n",
        Reject,
    ),
    (
        "logic_infix_ends_a_dotted_name",
        "struct s size=3x3\n  logic s.out = a.b and c.or\n",
        Accept,
    ),
    // `not` is a keyword where an operand may start, though a dotted name may end in it.
    (
        "logic_not_heads_a_dotted_name",
        "struct s size=3x3\n  logic s.out = a.b and not.x\n",
        Reject,
    ),
    (
        "logic_not_ends_a_dotted_name",
        "struct s size=3x3\n  logic s.out = a.b and c.not\n",
        Accept,
    ),
    // `mux` is a keyword where an operand may start, though a dotted name may end in it.
    (
        "logic_call_heads_a_dotted_name",
        "struct s size=3x3\n  logic s.out = a.b and mux.x\n",
        Reject,
    ),
    (
        "logic_call_ends_a_dotted_name",
        "struct s size=3x3\n  logic s.out = a.b and c.mux\n",
        Accept,
    ),
    (
        "logic_call_without_parentheses",
        "struct s size=3x3\n  logic s.out = mux\n",
        Reject,
    ),
    // An operand's name is a word only where a call names one, so a signal may be called it.
    (
        "logic_call_operand_names_as_signals",
        "struct s size=3x3\n  logic s.out = mux(sel=sel.x, a=a, b=b.sel)\n",
        Accept,
    ),
    (
        "logic_call_operand_names_elsewhere",
        "struct s size=3x3\n  walls sel=1 a=2 b=3\n",
        Accept,
    ),
    (
        "logic_call_infix_as_operand",
        "struct s size=3x3\n  logic s.out = mux(sel=xor, a=c.d, b=e.f)\n",
        Reject,
    ),
    (
        "logic_call_spaced",
        "struct s size=3x3\n  logic s.out = mux( sel = a.b ,a=c.d,b=e.f )\n",
        Accept,
    ),
    (
        "logic_call_space_before_parenthesis",
        "struct s size=3x3\n  logic s.out = mux (sel=a.b, a=c.d, b=e.f)\n",
        Accept,
    ),
    (
        "logic_macro_call",
        "struct s size=3x3\n  logic s.out = pulse(sig.ring, 4)\n",
        Accept,
    ),
    // What the library does not hold, and two operands with no infix primitive between them.
    (
        "logic_word_the_library_lacks",
        "struct s size=3x3\n  logic s.out = sig.a xnor sig.b\n",
        Reject,
    ),
    (
        "logic_call",
        "struct s size=3x3\n  logic s.out = toggle(sig.ring)\n",
        Reject,
    ),
    (
        "logic_prefix_between_operands",
        "struct s size=3x3\n  logic s.out = sig.a not sig.b\n",
        Reject,
    ),
    (
        "logic_operands_side_by_side",
        "struct s size=3x3\n  logic s.out = sig.a sig.b\n",
        Reject,
    ),
    // -- assertions ---------------------------------------------------
    (
        "truth_rows",
        "struct s size=3x3\n  assert truth(a.b, c.d -> e.f) { 00 -> 1; 11 -> 0 }\n",
        Accept,
    ),
    (
        "truth_empty",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { }\n",
        Accept,
    ),
    (
        "truth_no_semicolons",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { 0 -> 1 1 -> 0 }\n",
        Accept,
    ),
    (
        "truth_trailing_semicolon",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { 0 -> 1; }\n",
        Accept,
    ),
    (
        "truth_non_bit_input",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { 2 -> 1 }\n",
        Reject,
    ),
    (
        "truth_row_matches_the_input_arity",
        "struct s size=3x3\n  assert truth(a.b, c.d -> e.f) { 01 -> 1 }\n",
        Accept,
    ),
    // Twenty ones, past `i64`, are still a pattern.
    (
        "truth_row_wider_than_i64",
        "struct s size=3x3\n  assert truth(a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p, q, r, s, t -> z) { 11111111111111111111 -> 1 }\n",
        Accept,
    ),
    (
        "truth_multi_digit_output",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { 0 -> 10 }\n",
        Reject,
    ),
    (
        "truth_padded_output",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { 0 -> 01 }\n",
        Reject,
    ),
    // Unspaced, `101` is one integer, which the reference lexer refuses as an output.
    (
        "truth_output_run_into_the_next_row",
        "struct s size=3x3\n  assert truth(sig.a, sig.b -> sig.c) { 00->101->0 }\n",
        Reject,
    ),
    (
        "truth_two_digit_output_run_into_the_next_row",
        "struct s size=3x3\n  assert truth(sig.a, sig.b -> sig.c) { 00->11->0 }\n",
        Reject,
    ),
    (
        "truth_output_ended_by_a_semicolon",
        "struct s size=3x3\n  assert truth(sig.a, sig.b -> sig.c) { 00->1;01->0 }\n",
        Accept,
    ),
    (
        "truth_output_ended_by_the_brace",
        "struct s size=3x3\n  assert truth(sig.a -> sig.c) { 0->1}\n",
        Accept,
    ),
    // Read as the rows `00->1` and `-0->0`.
    (
        "truth_output_followed_by_a_dont_care_row",
        "struct s size=3x3\n  assert truth(sig.a, sig.b -> sig.c) { 00->1-0->0 }\n",
        Accept,
    ),
    (
        "truth_leading_semicolon",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { ; 0 -> 1 }\n",
        Reject,
    ),
    // `bit_pattern` is external because a longest-match `[01-]` token would take the arrow's `-`
    // in `0-->1` and `11--> 1`.
    (
        "truth_dont_care_low",
        "struct s size=3x3\n  assert truth(a.b, c.d -> e.f) { 0-->1 }\n",
        Accept,
    ),
    (
        "truth_dont_care_high",
        "struct s size=3x3\n  assert truth(a.b, c.d -> e.f) { -0->1 }\n",
        Accept,
    ),
    (
        "truth_dont_care_between_bits",
        "struct s size=3x3\n  assert truth(a, b, c -> z) { 0-1->1 }\n",
        Accept,
    ),
    (
        "truth_dont_care_run_together_with_the_arrow",
        "struct s size=3x3\n  assert truth(a, b, c -> z) { 11--> 1 }\n",
        Accept,
    ),
    (
        "truth_dont_care_spaced_from_the_arrow",
        "struct s size=3x3\n  assert truth(a, b, c -> z) { 11- -> 1 }\n",
        Accept,
    ),
    (
        "truth_all_dont_care",
        "struct s size=3x3\n  assert truth(a.b, c.d -> e.f) { --->1 }\n",
        Accept,
    ),
    // Acceptance cannot tell a `-` output from a `0`; `both_parsers_read_the_same_row` can.
    (
        "truth_dash_output",
        "struct s size=3x3\n  assert truth(a, b, c -> z) { 000 -> - }\n",
        Accept,
    ),
    (
        "truth_dash_output_run_together",
        "struct s size=3x3\n  assert truth(a, b, c -> z) { 000->- }\n",
        Accept,
    ),
    (
        "truth_dash_output_under_a_dont_care_pattern",
        "struct s size=3x3\n  assert truth(a, b, c -> z) { 00--> - }\n",
        Accept,
    ),
    // The reference lexer's `skip_spaces` refuses a tab, so the scanner must not skip one.
    (
        "truth_tab_before_pattern",
        "struct s size=3x3\n  assert truth(a -> z) {\t1 -> 0 }\n",
        Reject,
    ),
    (
        "truth_tab_before_a_later_row",
        "struct s size=3x3\n  assert truth(a -> z) { 1 -> 0;\t0 -> 1 }\n",
        Reject,
    ),
    (
        "truth_tab_before_output",
        "struct s size=3x3\n  assert truth(a -> z) { 1 ->\t0 }\n",
        Reject,
    ),
    // A space ends a pattern, leaving the `1` a token the row has no place for.
    (
        "truth_dont_care_split_by_a_space",
        "struct s size=3x3\n  assert truth(a, b, c -> z) { 0- 1->1 }\n",
        Reject,
    ),
    // A line break separates rows, and a line inside the braces carries no indentation.
    (
        "truth_row_per_line",
        "struct s size=3x3\n  assert truth(sig.a, sig.b, sig.enable -> sig.out) {\n    001 -> 0\n    011 -> 1\n    101 -> 1\n    111 -> 1\n  }\n",
        Accept,
    ),
    (
        "truth_row_per_line_crlf",
        "struct s size=3x3\r\n  assert truth(a -> z) {\r\n    0 -> 1\r\n    1 -> 0\r\n  }\r\n  floor mat_slot=f\r\n",
        Accept,
    ),
    (
        "truth_row_per_line_lone_cr",
        "struct s size=3x3\r  assert truth(a -> z) {\r    0 -> 1\r    1 -> 0\r  }\r  floor mat_slot=f\r",
        Accept,
    ),
    (
        "truth_rows_at_any_depth",
        "struct s size=3x3\n  level y=1\n    assert truth(a -> z) {\n0 -> 1\n   1 -> 0\n          }\n  floor mat_slot=f\nstruct t size=3x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "truth_rows_at_column_zero_in_a_struct_body",
        "struct s size=3x3\n  assert truth(a -> z) {\n0 -> 1\n1 -> 0\n}\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "truth_closing_brace_at_column_zero",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 -> 1\n}\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "truth_blank_and_comment_lines_between_rows",
        "struct s size=3x3\n  assert truth(a -> z) {  # rows\n\n    0 -> 1  # low\n   \n# between\n    1 -> 0\n\n  }\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "truth_semicolon_ending_a_line",
        "struct s size=3x3\n  assert truth(a -> z) { 0 -> 1;\n    1 -> 0; }\n",
        Accept,
    ),
    (
        "truth_rows_on_the_brace_lines",
        "struct s size=3x3\n  assert truth(a -> z) { 0 -> 1\n    1 -> 0 }\n",
        Accept,
    ),
    (
        "truth_empty_across_lines",
        "struct s size=3x3\n  assert truth(a -> z) {\n\n  }\n",
        Accept,
    ),
    (
        "truth_table_ending_the_file",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 -> 1\n  }",
        Accept,
    ),
    (
        "truth_row_split_after_the_arrow",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 ->\n    1\n  }\n",
        Reject,
    ),
    (
        "truth_row_split_before_the_arrow",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0\n    -> 1\n  }\n",
        Reject,
    ),
    (
        "truth_semicolon_opening_a_line",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 -> 1\n    ; 1 -> 0\n  }\n",
        Reject,
    ),
    (
        "truth_brace_on_a_line_of_its_own",
        "struct s size=3x3\n  assert truth(a -> z)\n  {\n    0 -> 1\n  }\n",
        Reject,
    ),
    (
        "truth_unclosed_before_a_member",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 -> 1\n  floor mat_slot=f\n",
        Reject,
    ),
    (
        "truth_unclosed_before_a_later_table",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 -> 1\n  level y=1\n    floor mat_slot=f\n      assert truth(b -> z) { 0 -> 1 }\n      floor mat_slot=f\n",
        Reject,
    ),
    (
        "truth_unclosed_at_end_of_input",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 -> 1\n",
        Reject,
    ),
    (
        "truth_tab_opening_a_row_line",
        "struct s size=3x3\n  assert truth(a -> z) {\n\t0 -> 1\n  }\n",
        Reject,
    ),
    (
        "truth_member_after_the_closing_brace",
        "struct s size=3x3\n  assert truth(a -> z) {\n    0 -> 1\n  } floor mat_slot=f\n",
        Reject,
    ),
    // Raw text: a `{` there opens no table, and the lines below it keep their layout.
    (
        "cairn_brace_in_value",
        "@cairn 2026.06 {\nstruct s size=3x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "requires_brace_in_value",
        "def d size=2x2:\n  requires version>={\nstruct s size=3x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "always_within",
        "struct s size=3x3\n  assert always(a.b -> eventually c.d within 5)\n",
        Accept,
    ),
    (
        "always_no_within",
        "struct s size=3x3\n  assert always(a.b -> eventually c.d)\n",
        Reject,
    ),
    (
        "latency_bound",
        "struct s size=3x3\n  assert latency(a.b -> c.d) <= 4\n",
        Accept,
    ),
    (
        "latency_bare_names",
        "struct s size=3x3\n  assert latency(a -> b) <= 0\n",
        Accept,
    ),
    (
        "latency_lower_bound",
        "struct s size=3x3\n  assert latency(a.b -> c.d) >= 4\n",
        Reject,
    ),
    (
        "latency_strict_bound",
        "struct s size=3x3\n  assert latency(a.b -> c.d) < 4\n",
        Reject,
    ),
    (
        "latency_no_bound",
        "struct s size=3x3\n  assert latency(a.b -> c.d)\n",
        Reject,
    ),
    (
        "latency_negative_bound",
        "struct s size=3x3\n  assert latency(a.b -> c.d) <= -1\n",
        Reject,
    ),
    (
        "latency_two_sources",
        "struct s size=3x3\n  assert latency(a.b, e.f -> c.d) <= 4\n",
        Reject,
    ),
    // A macro's name is a keyword only where an operand starts.
    (
        "macro_names_a_signal",
        "struct s size=3x3\n  logic sig.delay = sig.counter or sig.latch\n",
        Accept,
    ),
    // At the head of an operand it is the primitive, which `.` cannot follow.
    (
        "macro_heads_no_signal",
        "struct s size=3x3\n  logic sig.x = latch.pulse\n",
        Reject,
    ),
    (
        "macro_name_as_a_value",
        "struct s size=3x3\n  floor at=counter mat=edge_rising\n",
        Accept,
    ),
    // `latency` is a keyword only after `assert`, so a signal may still be named for it.
    (
        "latency_names_a_signal",
        "struct s size=3x3\n  logic sig.latency = a.b\n  \
         assert latency(latency.in -> sig.latency) <= 1\n",
        Accept,
    ),
    // -- literals ------------------------------------------------------
    (
        "size_leading_zero",
        "struct s size=03x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "a_dash_in_a_value_is_refused",
        "theme t:\n  slot a-b -> @c\n",
        Reject,
    ),
    // A header keeps a bare value after its arguments, as a member line does.
    (
        "a_header_keeps_a_trailing_bare_value",
        "struct s size=2x2 junk\n  floor a=1\n",
        Accept,
    ),
    (
        "size_spaced",
        "struct s size=9 x 7\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "size_space_before_x",
        "struct s size=9 x7\n  floor mat_slot=f\n",
        Accept,
    ),
    // No size at all: an `x` with no digit behind it ends the number in both parsers, so the `x`
    // and the `2` are positional values.
    (
        "size_separator_before_a_space",
        "struct s size=3x3\n  floor size=2x 2\n",
        Accept,
    ),
    (
        "size_separator_before_a_space_crlf",
        "struct s size=3x3\r\n  floor size=2x 2\r\n",
        Accept,
    ),
    (
        "size_separator_at_end_of_line",
        "struct s size=3x3\n  floor size=2x\n",
        Accept,
    ),
    (
        "size_separator_at_end_of_file",
        "struct s size=3x3\n  floor size=2x",
        Accept,
    ),
    (
        "size_separator_before_a_letter",
        "struct s size=3x3\n  floor size=2xx\n",
        Accept,
    ),
    (
        "size_separator_before_a_space_and_a_word",
        "struct s size=3x3\n  floor size=2x f\n",
        Accept,
    ),
    (
        "size_separator_before_a_space_in_a_list",
        "struct s size=3x3\n  floor a=[2x 2]\n",
        Accept,
    ),
    (
        "size_separator_before_a_dash",
        "struct s size=3x3\n  floor size=2x-1\n",
        Reject,
    ),
    (
        "size_separator_before_a_space_in_a_header",
        "struct s size=2x 2\n  floor a=1\n",
        Accept,
    ),
    // A string ends at the first quote and never spans a line.
    (
        "string_escaped_quote",
        "theme t:\n  slot a -> \"x\\\"y\"\n",
        Reject,
    ),
    ("string_unterminated", "theme t:\n  slot a -> \"x\n", Reject),
    (
        "string_backslash_kept",
        "theme t:\n  slot a -> \"C:\\\"\n",
        Accept,
    ),
    (
        "string_holds_a_hash_a_tab_and_non_ascii",
        "theme t:\n  slot a -> \"#1\tcafé\"\n",
        Accept,
    ),
    (
        "string_single_quoted",
        "theme t:\n  slot a -> 'x'\n",
        Reject,
    ),
    // -- identifiers ------------------------------------------------------
    (
        "identifier_underscores_and_digits",
        "struct _a_2 size=3x3\n  floor a=1\n",
        Accept,
    ),
    (
        "identifier_leading_digit",
        "struct 2a size=3x3\n  floor a=1\n",
        Reject,
    ),
    (
        "identifier_non_ascii",
        "struct café size=3x3\n  floor a=1\n",
        Reject,
    ),
    // -- coordinate triples ---------------------------------------------
    (
        "coordinate_triple",
        "struct s size=5x5\n  fill from=1,1,1 to=3,2,3\n",
        Accept,
    ),
    (
        "coordinate_in_a_header",
        "struct s size=5x5 at=0,0,0\n  floor a=1\n",
        Accept,
    ),
    // A selector's `,` after an integer is a separator unless another component follows it.
    (
        "coordinate_in_a_selector_beside_a_separator",
        "struct s size=5x5\n  door[y=2,side=front, at=1,2,3, id=d] opened_by=sig.a\n",
        Accept,
    ),
    (
        "coordinate_in_a_theme_selector",
        "theme t:\n  window[at=1,2,3] -> mat_slot=g\n",
        Accept,
    ),
    // A list's commas separate its items, so three integers in a list stay three.
    (
        "integers_in_a_list_are_no_coordinate",
        "struct s size=5x5\n  floor tags=[1,2,3]\n",
        Accept,
    ),
    (
        "coordinate_spaced",
        "struct s size=5x5\n  fill from=1, 1, 1\n",
        Reject,
    ),
    (
        "coordinate_space_before_a_comma",
        "struct s size=5x5\n  fill from=1 ,1,1\n",
        Reject,
    ),
    (
        "coordinate_two_components",
        "struct s size=5x5\n  fill from=1,1\n",
        Reject,
    ),
    (
        "coordinate_four_components",
        "struct s size=5x5\n  fill from=1,1,1,1\n",
        Reject,
    ),
    (
        "coordinate_negative_component",
        "struct s size=5x5\n  fill from=1,-1,1\n",
        Reject,
    ),
    (
        "coordinate_negative_first_component",
        "struct s size=5x5\n  fill from=-1,2,3\n",
        Reject,
    ),
    (
        "two_selector_integers_before_a_key",
        "struct s size=5x5\n  door[y=1,2,side=front]\n",
        Reject,
    ),
    (
        "integers_in_a_state_literal_are_no_coordinate",
        "theme t:\n  slot a -> @oak_stairs[facing=1,2,3]\n",
        Reject,
    ),
    (
        "coordinate_trailing_comma",
        "struct s size=5x5\n  fill from=1,1,1,\n",
        Reject,
    ),
    (
        "coordinate_as_a_positional",
        "struct s size=5x5\n  fill 1,1,1\n",
        Reject,
    ),
    (
        "coordinate_as_a_binding",
        "struct s size=5x5\n  lever -> 1,1,1\n",
        Reject,
    ),
    (
        "coordinate_beside_a_binding",
        "struct s size=5x5\n  lever -> sig.a at=1,2,3\n",
        Accept,
    ),
    // -- block ids --------------------------------------------------------
    (
        "block_id",
        "struct s size=5x5\n  raw_block mat=minecraft:stone at=1,0,1\n",
        Accept,
    ),
    (
        "block_id_with_a_state_literal",
        "struct s size=5x5\n  raw_block mat=minecraft:light[level=15] at=1,0,1\n",
        Accept,
    ),
    (
        "block_id_in_a_theme_selector",
        "theme t:\n  window[mat=minecraft:glass] -> frame=minecraft:stone\n",
        Accept,
    ),
    // Either half is a word, a boolean's included.
    (
        "block_id_true_path",
        "struct s size=5x5\n  raw_block mat=minecraft:true at=1,0,1\n",
        Accept,
    ),
    (
        "block_id_false_path",
        "struct s size=5x5\n  raw_block mat=minecraft:false at=1,0,1\n",
        Accept,
    ),
    (
        "block_id_true_namespace",
        "struct s size=5x5\n  raw_block mat=true:stone at=1,0,1\n",
        Accept,
    ),
    (
        "block_id_true_path_after_a_space",
        "struct s size=5x5\n  raw_block mat=minecraft: true\n",
        Reject,
    ),
    // A `:` ending a header line opens the body, so the name before it is no namespace.
    (
        "header_colon_after_a_value",
        "def hut size=3x3 tag=small:\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "block_id_space_after_the_colon",
        "struct s size=5x5\n  raw_block mat=minecraft: stone\n",
        Reject,
    ),
    (
        "block_id_space_before_the_colon",
        "struct s size=5x5\n  raw_block mat=minecraft :stone\n",
        Reject,
    ),
    (
        "block_id_integer_path",
        "struct s size=5x5\n  raw_block mat=minecraft:1\n",
        Reject,
    ),
    (
        "block_id_two_colons",
        "struct s size=5x5\n  raw_block mat=minecraft:stone:x\n",
        Reject,
    ),
    (
        "block_id_malformed_state_literal",
        "struct s size=5x5\n  raw_block mat=minecraft:light[level=]\n",
        Reject,
    ),
    (
        "block_id_as_a_positional",
        "struct s size=5x5\n  raw_block minecraft:stone\n",
        Reject,
    ),
    (
        "block_id_in_a_slot_row",
        "theme t:\n  slot wall -> minecraft:stone\n",
        Reject,
    ),
    // -- decimals and NBT compounds ----------------------------------------
    (
        "decimal_value",
        "struct s size=3x3\n  floor scale=1.5\n",
        Accept,
    ),
    (
        "decimal_in_a_list_and_bare",
        "struct s size=3x3\n  floor a=[0.25, 2] 3.75\n",
        Accept,
    ),
    (
        "decimal_in_a_selector",
        "struct s size=3x3\n  door[y=1.5] side=front\n",
        Accept,
    ),
    (
        "decimal_on_a_header",
        "struct s size=3x3 scale=1.5\n  floor a=1\n",
        Accept,
    ),
    (
        "decimal_without_a_whole_part",
        "struct s size=3x3\n  floor scale=.5\n",
        Reject,
    ),
    (
        "decimal_without_a_fraction",
        "struct s size=3x3\n  floor scale=1.\n",
        Reject,
    ),
    (
        "decimal_with_a_second_dot",
        "struct s size=3x3\n  floor scale=1.5.2\n",
        Reject,
    ),
    (
        "decimal_with_a_sign",
        "struct s size=3x3\n  floor scale=-1.5\n",
        Reject,
    ),
    (
        "decimal_stage_count",
        "struct s size=3x3\n  logic s.out = delay(a.b, 1.5)\n",
        Reject,
    ),
    (
        "decimal_latency_bound",
        "struct s size=3x3\n  assert latency(a.b -> c.d) <= 1.5\n",
        Reject,
    ),
    (
        "decimal_coordinate_component",
        "struct s size=3x3\n  fill from=1,2.5,3\n",
        Reject,
    ),
    (
        "size_running_into_a_fraction",
        "struct s size=3x3\n  floor size=9x7.5\n",
        Reject,
    ),
    (
        "dotted_version_in_a_raw_value",
        "@requires version>=1.21.4\nstruct s size=3x3\n",
        Accept,
    ),
    (
        "nbt_compound",
        "struct s size=3x3\n  floor nbt={variant:\"black\", \"a b\":'it\\'s', n:[1, -2, +3]}\n",
        Accept,
    ),
    (
        "nbt_every_value_kind",
        "struct s size=3x3\n  floor nbt={d:[1.5, 2d], f:[0.5f, 1F], b:[true, 0b], w:[B; 1b], i:[I;], l:[L; 1L], c:{}, e:[[1], []]}\n",
        Accept,
    ),
    (
        "nbt_key_of_symbols",
        "struct s size=3x3\n  floor nbt={a-b.c+d_e:1, 0:2}\n",
        Accept,
    ),
    (
        "nbt_key_that_reads_as_a_value",
        "struct s size=3x3\n  floor nbt={true:1, false:2b, 1b:3}\n",
        Accept,
    ),
    (
        "nbt_leading_zero_on_a_fraction",
        "struct s size=3x3\n  floor nbt={a:007.5, b:07f, c:0, d:-0}\n",
        Accept,
    ),
    (
        "nbt_apart_from_its_equals_sign",
        "struct s size=3x3\n  floor nbt= {a:1}\n",
        Accept,
    ),
    (
        "nbt_in_a_selector",
        "struct s size=3x3\n  door[nbt={a:1}] side=front\n",
        Accept,
    ),
    (
        "nbt_in_a_theme_rule",
        "theme t:\n  window[side=front] -> nbt={a:1}\n",
        Accept,
    ),
    (
        "nbt_on_a_header",
        "struct s size=3x3 nbt={a:1}\n  floor a=1\n",
        Accept,
    ),
    (
        "nbt_unquoted_string",
        "struct s size=3x3\n  floor nbt={variant:black}\n",
        Reject,
    ),
    (
        "nbt_trailing_comma",
        "struct s size=3x3\n  floor nbt={a:1,}\n",
        Reject,
    ),
    (
        "nbt_doubled_comma",
        "struct s size=3x3\n  floor nbt={a:1,,b:2}\n",
        Reject,
    ),
    (
        "nbt_entries_without_a_comma",
        "struct s size=3x3\n  floor nbt={a:1 b:2}\n",
        Reject,
    ),
    (
        "nbt_key_without_a_colon",
        "struct s size=3x3\n  floor nbt={a 1}\n",
        Reject,
    ),
    (
        "nbt_key_with_a_namespace",
        "struct s size=3x3\n  floor nbt={minecraft:id:1}\n",
        Reject,
    ),
    (
        "nbt_exponent",
        "struct s size=3x3\n  floor nbt={a:1.5e3}\n",
        Reject,
    ),
    (
        "nbt_hexadecimal",
        "struct s size=3x3\n  floor nbt={a:0x1F}\n",
        Reject,
    ),
    (
        "nbt_underscore_between_digits",
        "struct s size=3x3\n  floor nbt={a:1_000}\n",
        Reject,
    ),
    (
        "nbt_leading_zero",
        "struct s size=3x3\n  floor nbt={a:01}\n",
        Reject,
    ),
    (
        "nbt_fraction_with_a_whole_suffix",
        "struct s size=3x3\n  floor nbt={a:1.5b}\n",
        Reject,
    ),
    (
        "nbt_fraction_without_digits",
        "struct s size=3x3\n  floor nbt={a:1.}\n",
        Reject,
    ),
    (
        "nbt_escape_other_than_a_quote",
        "struct s size=3x3\n  floor nbt={a:\"x\\ny\"}\n",
        Reject,
    ),
    (
        "nbt_unterminated_string",
        "struct s size=3x3\n  floor nbt={a:'x}\n",
        Reject,
    ),
    (
        "nbt_over_two_lines",
        "struct s size=3x3\n  floor nbt={a:1,\n  b:2}\n",
        Reject,
    ),
    (
        "nbt_as_a_bare_value",
        "struct s size=3x3\n  floor {a:1}\n",
        Reject,
    ),
    (
        "nbt_in_a_list",
        "struct s size=3x3\n  floor a=[{a:1}]\n",
        Reject,
    ),
    (
        "nbt_byte_array_of_ints",
        "struct s size=3x3\n  floor nbt={a:[B; 1]}\n",
        Reject,
    ),
    (
        "nbt_long_array_of_ints",
        "struct s size=3x3\n  floor nbt={a:[L; 1]}\n",
        Reject,
    ),
    (
        "nbt_int_array_of_bytes",
        "struct s size=3x3\n  floor nbt={a:[I; 1b]}\n",
        Reject,
    ),
    (
        "nbt_int_array_of_booleans",
        "struct s size=3x3\n  floor nbt={a:[I; true]}\n",
        Reject,
    ),
    (
        "nbt_array_spaced_from_its_type",
        "struct s size=3x3\n  floor nbt={a:[B ; 1b]}\n",
        Reject,
    ),
    (
        "nbt_comment_inside",
        "struct s size=3x3\n  floor nbt={a:1 # note}\n",
        Reject,
    ),
    (
        "block_id_on_a_struct_header",
        "struct s size=3x3 minecraft:stone\n  floor a=1\n",
        Reject,
    ),
    (
        "block_id_on_a_def_header",
        "def d size=3x3 minecraft:stone:\n  floor a=1\n",
        Reject,
    ),
    (
        "block_id_on_a_site_header",
        "site s minecraft:stone\n  place id=a\n",
        Reject,
    ),
    (
        "block_id_on_a_theme_header",
        "theme t minecraft:stone:\n  slot a -> @b\n",
        Reject,
    ),
    (
        "header_bare_value_after_the_colon",
        "struct s size=3x3: tall\n  floor a=1\n",
        Reject,
    ),
    // -- raw_repeat -------------------------------------------------------
    (
        "raw_repeat_with_its_members_under_it",
        "struct s size=9x3\n  raw_repeat count=3 step=3,0,0\n    raw_fill mat=minecraft:glass_pane from=0,1,0 to=1,2,0 origin=imported\n    raw_block mat=minecraft:torch at=2,1,0\n",
        Accept,
    ),
    (
        "raw_repeat_under_an_edition_guard",
        "def d size=5x5\n  @edition java\n    raw_repeat count=2 step=0,1,0\n      raw_block mat=minecraft:light at=1,1,1\n",
        Accept,
    ),
    (
        "raw_repeat_with_its_member_after_a_colon",
        "struct s size=9x3\n  raw_repeat count=3 step=3,0,0: raw_fill mat=minecraft:glass_pane from=0,1,0 to=1,2,0\n",
        Reject,
    ),
    // -- edition guards ---------------------------------------------------
    (
        "edition_guard_in_a_struct_body",
        "struct s size=3x3\n  @edition java\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n  walls mat_slot=w\n",
        Accept,
    ),
    (
        "edition_guard_in_a_def_body",
        "def d size=3x3\n  @edition bedrock\n    raw_fill mat=minecraft:stone from=0,0,0 to=1,1,1\n",
        Accept,
    ),
    (
        "edition_guard_under_a_member",
        "struct s size=3x3\n  level y=1\n    @edition java\n      raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Accept,
    ),
    (
        "edition_guard_in_a_site_body",
        "site s\n  @edition java\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Accept,
    ),
    (
        "edition_guard_with_a_comment",
        "struct s size=3x3\n  @edition java # light\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Accept,
    ),
    (
        "edition_guard_after_a_space",
        "struct s size=3x3\n  @ edition java\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Accept,
    ),
    // The parser takes any member line under a guard; core's check refuses one that is not raw.
    (
        "edition_guard_over_a_semantic_member",
        "struct s size=3x3\n  @edition java\n    walls mat_slot=w\n",
        Accept,
    ),
    (
        "edition_guard_over_logic_and_assert",
        "struct s size=3x3\n  @edition java\n    logic a.b = c\n    assert always(a.b -> eventually c.d within 2)\n",
        Accept,
    ),
    (
        "edition_guard_over_a_member_with_a_body",
        "struct s size=3x3\n  @edition java\n    level y=1\n      raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Accept,
    ),
    (
        "edition_guard_naming_no_edition",
        "struct s size=3x3\n  @edition\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Reject,
    ),
    (
        "edition_guard_naming_an_unknown_edition",
        "struct s size=3x3\n  @edition pocket\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Reject,
    ),
    (
        "edition_guard_with_a_trailing_word",
        "struct s size=3x3\n  @edition java extra\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Reject,
    ),
    (
        "edition_guard_with_a_colon",
        "struct s size=3x3\n  @edition java:\n    raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Reject,
    ),
    (
        "edition_guard_with_nothing_under_it",
        "struct s size=3x3\n  @edition java\n  walls mat_slot=w\n",
        Reject,
    ),
    (
        "edition_guard_in_braces",
        "struct s size=3x3\n  @edition java { raw_block at=1,1,1 mat=minecraft:light[level=15] }\n",
        Reject,
    ),
    (
        "edition_guard_inside_a_guard",
        "struct s size=3x3\n  @edition java\n    @edition bedrock\n      raw_block at=1,1,1 mat=minecraft:light[level=15]\n",
        Reject,
    ),
    // Deeper down, a guard is judged by the line it stands under, as it is outside one.
    (
        "edition_guard_under_a_member_under_a_guard",
        "struct s size=3x3\n  @edition java\n    level y=1\n      @edition bedrock\n        raw_block at=1,1,1 mat=minecraft:stone\n",
        Accept,
    ),
    (
        "edition_guard_under_a_raw_member_under_a_guard",
        "struct s size=3x3\n  @edition java\n    raw_block at=1,1,1 mat=minecraft:stone\n      @edition bedrock\n        raw_block at=1,1,1 mat=minecraft:stone\n",
        Accept,
    ),
    (
        "member_requires_under_a_guard_in_a_def",
        "def d size=2x2:\n  @edition java\n    requires version>=1.21\n",
        Reject,
    ),
    (
        "edition_guard_at_top_level",
        "@edition java\nstruct s size=3x3\n  walls mat_slot=w\n",
        Reject,
    ),
    (
        "edition_guard_in_a_theme_body",
        "theme t:\n  @edition java\n    slot a -> @b\n",
        Reject,
    ),
    (
        "file_directive_in_a_body",
        "struct s size=3x3\n  @cairn 2026.06\n",
        Reject,
    ),
    // -- indentation ----------------------------------------------------
    (
        "dedent_two_levels",
        "struct a size=3x3\n  level y=0\n    room\n      floor mat_slot=f\n  walls mat_slot=w\n  door side=front\n",
        Accept,
    ),
    // An odd count is refused even on a line whose level does not change.
    (
        "odd_indent_same_level",
        "theme t:\n  slot a -> @b\n   slot c -> @d\n",
        Reject,
    ),
    (
        "odd_indent_deeper",
        "struct s size=3x3\n  floor a=1\n     walls b=2\n",
        Reject,
    ),
    (
        "odd_indent_first_body_line",
        "theme t:\n   slot a -> @b\n",
        Reject,
    ),
    (
        "indent_jump",
        "struct s size=3x3\n    floor mat_slot=x\n",
        Reject,
    ),
    ("tab_indent", "theme t:\n\tslot a -> @b\n", Reject),
    // The same refusals on a line the scanner reaches through its blank-line loop.
    (
        "odd_indent_after_a_blank_line",
        "struct s size=3x3\n\n   floor a=1\n",
        Reject,
    ),
    (
        "odd_indent_after_a_comment_line",
        "struct s size=3x3\n# c\n   floor a=1\n",
        Reject,
    ),
    (
        "indent_jump_after_a_blank_line",
        "struct s size=3x3\n\n      floor a=1\n",
        Reject,
    ),
    (
        "tab_indent_after_a_blank_line",
        "struct s size=3x3\n\n\tfloor a=1\n",
        Reject,
    ),
    // A tab is indentation on a blank or comment line too; other whitespace there is stray.
    (
        "tab_before_a_comment_line",
        "struct s size=3x3\n\t# c\n  floor a=1\n",
        Reject,
    ),
    (
        "tab_alone_on_a_line",
        "struct s size=3x3\n\t\n  floor a=1\n",
        Reject,
    ),
    (
        "form_feed_before_a_comment_line",
        "struct s size=3x3\n\u{c}# c\n  floor a=1\n",
        Reject,
    ),
    // A legal level, refused by the grammar: a slot row opens no body.
    (
        "indent_under_a_slot_row",
        "theme t:\n  slot a -> @b\n    slot c -> @d\n",
        Reject,
    ),
    ("indent_after_a_directive", "@cairn 1\n  theme t:\n", Reject),
    (
        "indent_under_a_nested_slot_row",
        "theme t:\n  slot a -> @b\n      slot c -> @d\n",
        Reject,
    ),
    (
        "indent_under_a_member_row_is_a_body",
        "struct s size=3x3\n  floor a=1\n    walls b=2\n",
        Accept,
    ),
    ("first_line_indented", "  theme t:\n", Reject),
    ("first_line_indented_odd", " theme t:\n", Reject),
    ("first_line_indented_after_blank", "\n  theme t:\n", Reject),
    // -- layout ----------------------------------------------------------
    ("empty_source", "", Accept),
    (
        "bodyless_decl_then_blank_line",
        "theme a:\n\nstruct s size=3x3\n  floor a=1\n",
        Accept,
    ),
    (
        "bodyless_decl_then_comment_line",
        "theme a:\n# c\nstruct s size=3x3\n  floor a=1\n",
        Accept,
    ),
    (
        "bodyless_decl_then_decl",
        "theme a:\nstruct s size=3x3\n  floor a=1\n",
        Accept,
    ),
    (
        "bodyless_decl_then_blank_line_at_eof",
        "theme a:\n\n",
        Accept,
    ),
    (
        "bodyless_decl_then_comment_line_at_eof",
        "theme a:\n# c\n",
        Accept,
    ),
    (
        "decl_whose_body_is_only_a_comment",
        "struct s size=3x3\n  # note\n",
        Accept,
    ),
    (
        "bodyless_decl_then_blank_and_comment_lines_at_eof",
        "theme a:\n\n# c\n\n",
        Accept,
    ),
    (
        "decl_with_body_then_comment_line_at_eof",
        "theme a:\n  slot x -> @y\n# c\n",
        Accept,
    ),
    (
        "lone_cr_bodyless_decl_then_blank_line_at_eof",
        "theme a:\r\r",
        Accept,
    ),
    (
        "crlf_decl_whose_body_is_only_a_comment",
        "struct s size=3x3\r\n  # note\r\n",
        Accept,
    ),
    // Non-empty bodies, so the EOF DEDENT loop and the depth comparison have something to see.
    (
        "struct_member_then_comment_at_eof",
        "struct s size=3x3\n  floor a=1\n\n# c\n",
        Accept,
    ),
    (
        "nested_body_then_comment_at_eof",
        "struct s size=3x3\n  level y=1\n    floor a=1\n\n# c\n",
        Accept,
    ),
    (
        "bodyless_decl_then_comment_with_no_final_break",
        "theme a:\n# c",
        Accept,
    ),
    (
        "bodyless_decl_then_spaces_only_line_at_eof",
        "theme a:\n  \n",
        Accept,
    ),
    (
        "decl_with_body_then_blank_line",
        "theme a:\n  slot x -> @y\n\nstruct s size=3x3\n  floor a=1\n",
        Accept,
    ),
    (
        "decl_with_body_then_comment_line",
        "theme a:\n  slot x -> @y\n# c\nstruct s size=3x3\n  floor a=1\n",
        Accept,
    ),
    ("blank_lines_only", "\n\n  \n", Accept),
    ("comment_only", "# hello\n", Accept),
    (
        "comment_between_members",
        "struct s size=3x3\n  # c\n  floor mat_slot=f\n",
        Accept,
    ),
    ("crlf", "theme t:\r\n  slot a -> @b\r\n", Accept),
    ("lone_cr", "theme t:\r  slot a -> @b\r", Accept),
    ("no_trailing_newline", "theme t:\n  slot a -> @b", Accept),
    // `get_column()` restarts only at `\n`, so after a lone `\r` it cannot give a line's indent.
    (
        "lone_cr_body_after_blank_line",
        "struct a size=3x3\r\r  floor m=1\r",
        Accept,
    ),
    (
        "lone_cr_body_after_comment_line",
        "theme t:\r  # c\r  slot a -> @b\r",
        Accept,
    ),
    (
        "lone_cr_nested_body_after_blank_line",
        "struct s size=3x3\r  a x=1\r\r    b x=2\r",
        Accept,
    ),
    (
        "lone_cr_multi_level_dedent",
        "struct a size=3x3\r  level y=0\r    room\r      floor mat_slot=f\r  walls mat_slot=w\r",
        Accept,
    ),
    // -- whitespace before a line break --------------------------------
    // Not corpus cases: a trailing space is invisible in review, and `.gitattributes` turns a
    // fixture's lone `\r` into `\n`.
    (
        "trailing_space_on_a_header",
        "theme t: \n  slot a -> @b\n",
        Accept,
    ),
    (
        "trailing_space_on_a_body_row",
        "theme t:\n  slot a -> @b \n",
        Accept,
    ),
    (
        "trailing_space_before_a_body",
        "struct s size=3x3 \n  floor a=1\n",
        Accept,
    ),
    (
        "trailing_space_at_end_of_file",
        "theme t:\n  slot a -> @b   ",
        Accept,
    ),
    (
        "blank_line_of_only_spaces",
        "theme t:\n  slot a -> @b\n  \n  slot c -> @d\n",
        Accept,
    ),
    // A blank line's spaces are discarded with it, so an odd count is no error.
    (
        "blank_line_of_odd_spaces",
        "theme t:\n  slot a -> @b\n   \n  slot c -> @d\n",
        Accept,
    ),
    (
        "blank_line_of_spaces_before_a_body",
        "struct s size=3x3\n  \n  floor a=1\n",
        Accept,
    ),
    (
        "blank_line_of_spaces_before_a_dedent",
        "struct s size=3x3\n  a x=1\n  \nstruct t size=3x3\n  b x=2\n",
        Accept,
    ),
    (
        "trailing_space_crlf",
        "theme t: \r\n  slot a -> @b\r\n",
        Accept,
    ),
    (
        "trailing_space_lone_cr",
        "theme t: \r  slot a -> @b\r",
        Accept,
    ),
    (
        "lone_cr_blank_line_of_only_spaces",
        "theme t:\r  slot a -> @b\r  \r  slot c -> @d\r",
        Accept,
    ),
    (
        "lone_cr_blank_line_of_spaces_before_a_body",
        "struct s size=3x3\r  \r  floor a=1\r",
        Accept,
    ),
    // A file of nothing but spaces holds no line for them to indent.
    ("spaces_with_no_line_break", "  ", Accept),
    ("blank_line_then_spaces", "\n  ", Accept),
    (
        "dedent_three_levels_to_zero",
        "struct s size=3x3\n  a x=1\n    b x=2\n      c x=3\nstruct t size=3x3\n  e x=5\n",
        Accept,
    ),
    // The scanner withholds `_line_start` here too, or the `/ +/` extra would land the line as a
    // sibling one level short.
    (
        "indent_jump_inside_a_body",
        "struct s size=3x3\n  level y=0\n      room\n",
        Reject,
    ),
    (
        "indent_jump_below_a_nested_body",
        "struct s size=3x3\n  level y=0\n    room\n        f m=1\n",
        Reject,
    ),
    // Any identifier opens a statement except `logic` and `assert`, which have their own shapes.
    (
        "member_logic_needs_its_own_shape",
        "struct s size=3x3\n  logic a=1\n",
        Reject,
    ),
    (
        "member_assert_needs_its_own_shape",
        "struct s size=3x3\n  assert a=1\n",
        Reject,
    ),
    (
        "member_named_theme",
        "struct s size=3x3\n  theme a=1\n",
        Accept,
    ),
    ("member_named_and", "struct s size=3x3\n  and a=1\n", Accept),
    (
        "member_keyword_is_one_word",
        "struct s size=3x3\n  a.b x=1\n",
        Reject,
    ),
    (
        "theme_body_takes_no_member_row",
        "theme t:\n  floor mat_slot=f\n",
        Reject,
    ),
    // A directive name is a whole word, not a prefix with a value glued on.
    ("directive_name_with_a_suffix", "@cairnx 2026.06\n", Reject),
    ("directive_name_glued_to_value", "@cairn2026.06\n", Reject),
    ("directive_name_after_a_space", "@ cairn 2026.06\n", Accept),
    // `parse_arg_list_until` skips a comma wherever it finds one in a bracketed filter.
    (
        "filter_leading_comma",
        "struct s size=3x3\n  door[,a=1]\n",
        Accept,
    ),
    (
        "filter_trailing_comma",
        "struct s size=3x3\n  door[a=1,]\n",
        Accept,
    ),
    (
        "filter_doubled_comma",
        "struct s size=3x3\n  door[a=1,,b=2]\n",
        Accept,
    ),
    (
        "filter_only_a_comma",
        "struct s size=3x3\n  door[,]\n",
        Accept,
    ),
    (
        "theme_filter_leading_comma",
        "theme t:\n  window[,a=1] -> c=1\n",
        Accept,
    ),
];

/// `(name, source, what the grammar says)` where the reference parser says the opposite.
const KNOWN_DIVERGENCES: &[(&str, &str, Verdict)] = &[
    // -- value ranges, which no grammar can express -------------------
    // `parse_value` refuses a zero extent and an integer past `i64`; a grammar could only count
    // digits, and a narrower `size_literal` would collide with `integer`.
    (
        "size_zero_extent",
        "struct s size=0x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "integer_out_of_range",
        "struct s size=3x3\n  floor n=99999999999999999999\n",
        Accept,
    ),
    (
        "coordinate_component_out_of_range",
        "struct s size=3x3\n  fill from=99999999999999999999,1,1\n",
        Accept,
    ),
    // `parse_applied` refuses a stage count of 0 and one past `u32`.
    (
        "stage_count_zero",
        "struct s size=3x3\n  logic s.out = pulse(a.b, 0)\n",
        Accept,
    ),
    (
        "stage_count_out_of_range",
        "struct s size=3x3\n  logic s.out = delay(a.b, 4294967296)\n",
        Accept,
    ),
    // The lexer refuses a size's extent past `u32`.
    (
        "size_width_out_of_range",
        "struct s size=4294967296x3\n  floor mat_slot=f\n",
        Accept,
    ),
    (
        "size_height_out_of_range",
        "struct s size=3x4294967296\n  floor mat_slot=f\n",
        Accept,
    ),
    // An assertion's bound is a `u32`, which the grammar's `integer` does not narrow to.
    (
        "within_bound_out_of_range",
        "struct s size=3x3\n  assert always(a.b -> eventually c.d within 4294967296)\n",
        Accept,
    ),
    (
        "latency_bound_out_of_range",
        "struct s size=3x3\n  assert latency(a.b -> c.d) <= 4294967296\n",
        Accept,
    ),
    // An address step's count is a `u32`.
    (
        "edit_address_index_out_of_range",
        "edit window[4294967296] set y=1\n",
        Accept,
    ),
    // -- a size literal that runs into a word --------------------------
    // Ending the literal before the tail needs negative lookahead, which tree-sitter rejects.
    (
        "size_with_a_third_extent",
        "struct s size=3x3\n  floor mat_slot=f size=2x2x9\n",
        Accept,
    ),
    (
        "size_running_into_a_word",
        "struct s size=3x3\n  floor mat_slot=f size=2x2y\n",
        Accept,
    ),
    // On a header, the grammar reads `x9` as a bare value after the size.
    (
        "size_with_a_third_extent_in_a_header",
        "struct s size=2x2x9\n  floor a=1\n",
        Accept,
    ),
    // The grammar's coordinate ends at `3` and reads `x4` as a positional word.
    (
        "coordinate_running_into_a_size",
        "struct s size=3x3\n  fill from=1,2,3x4\n",
        Accept,
    ),
    // Likewise the bound ends at `4`, and `x4` is a word after the assertion.
    (
        "latency_bound_running_into_a_size",
        "struct s size=3x3\n  assert latency(a.b -> c.d) <= 4x4\n",
        Accept,
    ),
    // -- a decimal that runs into a word ---------------------------------
    // As for a size, ending the literal before the tail needs negative lookahead.
    (
        "decimal_running_into_a_word",
        "struct s size=3x3\n  floor scale=1.5e3\n",
        Accept,
    ),
    // -- a decimal past a double's range --------------------------------
    // Bounding a run of digits by its value is beyond the grammar, as it is for an integer.
    (
        "decimal_past_a_double_s_range",
        "struct s size=3x3\n  floor scale=10000000000000000000000000000000000000000000000000\
         00000000000000000000000000000000000000000000000000\
         00000000000000000000000000000000000000000000000000\
         00000000000000000000000000000000000000000000000000\
         00000000000000000000000000000000000000000000000000\
         00000000000000000000000000000000000000000000000000\
         0000000000.5\n",
        Accept,
    ),
    // -- what an NBT compound holds ----------------------------------------
    // Comparing two keys, relating a list's values to each other and bounding a number by its
    // suffix's range are beyond the grammar, which reads each value on its own.
    (
        "nbt_repeated_key",
        "struct s size=3x3\n  floor nbt={a:1, \"a\":2}\n",
        Accept,
    ),
    (
        "nbt_list_of_mixed_types",
        "struct s size=3x3\n  floor nbt={a:[1, 2b]}\n",
        Accept,
    ),
    (
        "nbt_number_past_its_range",
        "struct s size=3x3\n  floor nbt={a:128b}\n",
        Accept,
    ),
    // -- a truth row of the wrong width --------------------------------
    // Relating a row's width to the input count is beyond a context-free grammar.
    (
        "truth_row_wider_than_the_input_list",
        "struct s size=3x3\n  assert truth(a.b -> c.d) { 00 -> 1 }\n",
        Accept,
    ),
    // -- a bare value on a header that takes no argument -----------------
    // Core reports it as `E_UNEXPECTED_POSITIONAL`. Taking it here would let error recovery read an
    // over-indented first body line into the header and lose the header with it.
    (
        "site_header_bare_value",
        "site s extra:\n  place id=a\n",
        Reject,
    ),
    (
        "theme_header_bare_value",
        "theme t dark:\n  slot a -> @b\n",
        Reject,
    ),
    // -- a single-quoted string of a raw value's NBT compound ------------
    // Core keeps the compound as one token. The grammar reads text, where a `'` that opens a string
    // and a stray one look alike, so a tab in it, or in a comment behind its unpaired `"`, is refused.
    (
        "header_nbt_string_holding_a_tab",
        "@requires feature={a:'\t'}\n",
        Reject,
    ),
    (
        "def_member_requires_nbt_string_holding_a_tab",
        "def d size=2x2:\n  requires feature={a:'\t'}\n",
        Reject,
    ),
    (
        "header_tab_in_a_comment_behind_an_nbt_string_holding_a_quote",
        "@requires feature={a:'\"'} # \tnote\n",
        Reject,
    ),
    (
        "header_tab_in_a_comment_behind_an_open_brace_and_a_string_holding_a_quote",
        "@requires feature={'\"' # \tnote\n",
        Reject,
    ),
    // -- a state literal naming one property twice ----------------------
    // Comparing two property names' text is beyond a context-free grammar.
    (
        "state_literal_repeated_property",
        "theme t:\n  slot f -> @oak_log[axis=x,axis=y]\n",
        Accept,
    ),
];

/// A source of the given depth.
type Shape = fn(usize) -> String;

/// `(name, shape, depth)` one step past a core depth bound, where the grammar accepts and core
/// refuses. Core spends one descent counter on bodies, lists, parentheses and `not` alike, which
/// the grammar cannot share: its rules keep no count, and the scanner bounds indentation alone,
/// at [`MAX_INDENT_DEPTH`]. One step shallower, both accept.
const DEPTH_DIVERGENCES: &[(&str, Shape, usize)] = &[
    (
        "blocks_past_the_nesting_bound",
        nested_blocks,
        MAX_NESTING_DEPTH + 1,
    ),
    (
        "list_past_the_nesting_bound",
        nested_list,
        MAX_NESTING_DEPTH + 1,
    ),
    (
        "parens_past_the_nesting_bound",
        nested_parens,
        MAX_NESTING_DEPTH + 1,
    ),
    (
        "not_chain_past_the_nesting_bound",
        chained_not,
        MAX_NESTING_DEPTH + 1,
    ),
    (
        "blocks_and_list_past_the_nesting_bound",
        list_in_blocks,
        MAX_NESTING_DEPTH + 1,
    ),
    (
        "blocks_and_parens_past_the_nesting_bound",
        parens_in_blocks,
        MAX_NESTING_DEPTH + 1,
    ),
    (
        "or_chain_past_the_expression_bound",
        flat_or_chain,
        MAX_EXPR_DEPTH + 1,
    ),
    (
        "and_chain_past_the_expression_bound",
        flat_and_chain,
        MAX_EXPR_DEPTH + 1,
    ),
    (
        "nots_around_an_or_chain_past_the_expression_bound",
        nots_around_an_or_chain,
        MAX_EXPR_DEPTH + 1,
    ),
    (
        "mux_chain_past_the_nesting_bound",
        nested_mux,
        MAX_NESTING_DEPTH + 1,
    ),
    ("nbt_past_its_nesting_bound", nested_nbt, MAX_NBT_DEPTH + 1),
];

/// One indented `level` block per level.
fn nested_blocks(depth: usize) -> String {
    let mut source = String::from("struct a size=1x1\n");
    for level in 1..=depth {
        source.push_str(&"  ".repeat(level));
        source.push_str("level y=0\n");
    }
    source
}

/// `mat=[[[ … x … ]]]`.
fn nested_list(depth: usize) -> String {
    format!("struct a size=1x1\n  {}\n", list_line(depth))
}

/// `nbt={a:{a:{ … }}}`, the compound `depth` deep.
fn nested_nbt(depth: usize) -> String {
    format!(
        "struct a size=1x1\n  floor nbt={}{}\n",
        "{a:".repeat(depth - 1) + "{",
        "}".repeat(depth)
    )
}

/// `window mat=[[[ … x … ]]]`, the list `depth` deep.
fn list_line(depth: usize) -> String {
    format!("window mat={}x{}", "[".repeat(depth), "]".repeat(depth))
}

/// `logic sig.out = ((( … sig.a … )))`.
fn nested_parens(depth: usize) -> String {
    format!("struct a size=1x1\n  {}\n", parens_line(depth))
}

/// `logic sig.out = ((( … sig.a … )))`, the parentheses `depth` deep.
fn parens_line(depth: usize) -> String {
    format!(
        "logic sig.out = {}sig.a{}",
        "(".repeat(depth),
        ")".repeat(depth),
    )
}

/// `logic sig.out = not not … sig.a`.
fn chained_not(depth: usize) -> String {
    format!(
        "struct a size=1x1\n  logic sig.out = {}sig.a\n",
        "not ".repeat(depth),
    )
}

/// `logic sig.out = mux(sel=sig.s, b=sig.b, a=mux(… sig.a …))`.
fn nested_mux(depth: usize) -> String {
    format!(
        "struct a size=1x1\n  logic sig.out = {}sig.a{}\n",
        "mux(sel=sig.s, b=sig.b, a=".repeat(depth),
        ")".repeat(depth),
    )
}

/// Half of `depth` in `level` blocks, the rest in a list inside the deepest one.
fn list_in_blocks(depth: usize) -> String {
    in_blocks(depth, list_line)
}

/// Half of `depth` in `level` blocks, the rest in parentheses inside the deepest one.
fn parens_in_blocks(depth: usize) -> String {
    in_blocks(depth, parens_line)
}

/// Half of `depth` in `level` blocks, and the line `inner` makes of the rest inside the deepest.
fn in_blocks(depth: usize, inner: fn(usize) -> String) -> String {
    let blocks = depth / 2;
    let mut source = nested_blocks(blocks);
    let indent = "  ".repeat(blocks + 1);
    writeln!(source, "{indent}{}", inner(depth - blocks))
        .expect("a String never fails to take a write");
    source
}

/// `sig.a0 or sig.a1 or …`, which deepens core's boolean tree without descent.
fn flat_or_chain(terms: usize) -> String {
    format!(
        "struct a size=1x1\n  logic sig.out = {}\n",
        chain("or", terms)
    )
}

/// `sig.a0 and sig.a1 and …`, which deepens core's boolean tree without descent.
fn flat_and_chain(terms: usize) -> String {
    format!(
        "struct a size=1x1\n  logic sig.out = {}\n",
        chain("and", terms)
    )
}

/// The `not`s around the chain in [`nots_around_an_or_chain`], short of the descent bound.
const NOTS: usize = 60;

/// `not not … (sig.a0 or sig.a1 or …)`: `NOTS` levels of `not` over an `or` chain, `depth` deep
/// in all.
fn nots_around_an_or_chain(depth: usize) -> String {
    format!(
        "struct a size=1x1\n  logic sig.out = {}({})\n",
        "not ".repeat(NOTS),
        chain("or", depth - NOTS),
    )
}

/// `terms` distinct signals joined by `op`.
fn chain(op: &str, terms: usize) -> String {
    (0..terms)
        .map(|i| format!("sig.a{i}"))
        .collect::<Vec<_>>()
        .join(&format!(" {op} "))
}

fn grammar_accepts(parser: &mut Parser, source: &str) -> bool {
    let tree = parser.parse(source, None).expect("parse produced no tree");
    !tree.root_node().has_error()
}

fn new_parser() -> Parser {
    let mut parser = Parser::new();
    parser
        .set_language(&cairn_lang_tree_sitter::LANGUAGE.into())
        .expect("load cairn language");
    parser
}

/// Each [`DEPTH_DIVERGENCES`] shape at its bound, where both parsers accept it.
fn generated_at_the_bounds() -> impl Iterator<Item = (String, String)> {
    DEPTH_DIVERGENCES
        .iter()
        .map(|&(name, shape, depth)| (format!("{name}, one step shallower"), shape(depth - 1)))
}

/// The `logic` line whose value is `value`.
fn logic_line(value: &str) -> String {
    format!("struct s size=3x3\n  logic s.out = {value}\n")
}

/// Each primitive of core's built-in logic library in its notation, and each infix one where an
/// operand belongs, so a primitive the library gains fails here until the grammar has it.
fn library_primitives() -> impl Iterator<Item = (String, String, Verdict)> {
    LogicPrimitive::ALL.iter().flat_map(|&primitive| {
        let word = primitive.name();
        match primitive.notation() {
            Notation::Prefix => vec![(
                format!("library prefix `{word}`"),
                logic_line(&format!("{word} a.b")),
                Accept,
            )],
            Notation::Infix { .. } => vec![
                (
                    format!("library infix `{word}`"),
                    logic_line(&format!("a.b {word} c.d")),
                    Accept,
                ),
                (
                    format!("library infix `{word}` as an operand"),
                    logic_line(word),
                    Reject,
                ),
            ],
            Notation::Call(signature) => library_calls(signature),
            Notation::Apply { counted } => applied_primitive(word, counted),
        }
    })
}

/// A call of `signature` naming its operands in each order, and each way of naming them that core
/// refuses: one left out, named twice, named in another's place, given no value, or not named.
fn library_calls(signature: CallSignature) -> Vec<(String, String, Verdict)> {
    let (word, operands) = (signature.callee(), signature.operands());
    let call = |named: &[&str]| {
        let named: Vec<String> = named
            .iter()
            .enumerate()
            .map(|(i, name)| format!("{name}=s.v{i}"))
            .collect();
        logic_line(&format!("{word}({})", named.join(", ")))
    };
    let mut out: Vec<_> = permutations(operands)
        .into_iter()
        .map(|order| {
            (
                format!("library call `{word}` naming {order:?}"),
                call(&order),
                Accept,
            )
        })
        .collect();
    for (i, left_out) in operands.iter().enumerate() {
        let mut named = operands.to_vec();
        named.remove(i);
        out.push((
            format!("library call `{word}` without `{left_out}`"),
            call(&named),
            Reject,
        ));
        named.insert(i, left_out);
        named.push(left_out);
        out.push((
            format!("library call `{word}` naming `{left_out}` twice"),
            call(&named),
            Reject,
        ));
        let mut in_place = operands.to_vec();
        in_place[i] = operands[(i + 1) % operands.len()];
        out.push((
            format!("library call `{word}` naming {in_place:?}"),
            call(&in_place),
            Reject,
        ));
        in_place[i] = "zz";
        out.push((
            format!("library call `{word}` naming `zz` for `{left_out}`"),
            call(&in_place),
            Reject,
        ));
        out.push((
            format!("library call `{word}` with no value for `{left_out}`"),
            call(operands).replace(&format!("{left_out}=s.v{i}"), &format!("{left_out}=")),
            Reject,
        ));
    }
    let positional: Vec<String> = (0..operands.len()).map(|i| format!("s.v{i}")).collect();
    let with_zz = call(&[operands, &["zz"]].concat());
    out.extend([
        (
            format!("library call `{word}` with an operand it does not name"),
            with_zz.clone(),
            Reject,
        ),
        (
            format!("library call `{word}` naming one more without a comma"),
            with_zz.replace(", zz=", " zz="),
            Reject,
        ),
        (
            format!("library call `{word}` with a trailing comma"),
            call(operands).replace(")\n", ",)\n"),
            Reject,
        ),
        (
            format!("library call `{word}` naming no operand"),
            call(&[]),
            Reject,
        ),
        (
            format!("library call `{word}` missing its first comma"),
            call(operands).replacen(", ", " ", 1),
            Reject,
        ),
        (
            format!("library call `{word}` with positional operands"),
            logic_line(&format!("{word}({})", positional.join(", "))),
            Reject,
        ),
        (
            format!("library call `{word}` as an infix operand"),
            call(operands).replace(" = ", " = a.b and "),
            Accept,
        ),
    ]);
    out
}

/// The [`library_primitives`] cases of a primitive applied to one operand, and a stage count when
/// it is `counted`.
fn applied_primitive(word: &str, counted: bool) -> Vec<(String, String, Verdict)> {
    let apply = |args: &str| logic_line(&format!("{word}({args})"));
    let (takes, other) = if counted {
        ("a.b, 2", "a.b")
    } else {
        ("a.b", "a.b, 2")
    };
    vec![
        (
            format!("library application `{word}`"),
            apply(takes),
            Accept,
        ),
        (
            format!("library application `{word}` of an infix expression"),
            apply(&takes.replace("a.b", "a.b or c.d")),
            Accept,
        ),
        (
            format!("library application `{word}` as an infix operand"),
            apply(takes).replace(" = ", " = a.b and "),
            Accept,
        ),
        (
            format!("library application `{word}` with the other stage count"),
            apply(other),
            Reject,
        ),
        (
            format!("library application `{word}` with a named operand"),
            apply(&format!("x={takes}")),
            Reject,
        ),
        (
            format!("library application `{word}` with a trailing comma"),
            apply(&format!("{takes},")),
            Reject,
        ),
        (
            format!("library application `{word}` with no operand"),
            apply(""),
            Reject,
        ),
        (
            format!("library application `{word}` with no parentheses"),
            logic_line(&format!("{word} a.b")),
            Reject,
        ),
        (
            format!("library application `{word}` as an operand"),
            logic_line(word),
            Reject,
        ),
    ]
}

/// Every order of `items`.
fn permutations<'a>(items: &[&'a str]) -> Vec<Vec<&'a str>> {
    if items.len() <= 1 {
        return vec![items.to_vec()];
    }
    (0..items.len())
        .flat_map(|i| {
            let mut rest = items.to_vec();
            let first = rest.remove(i);
            permutations(&rest).into_iter().map(move |mut order| {
                order.insert(0, first);
                order
            })
        })
        .collect()
}

#[test]
fn both_parsers_reach_the_expected_verdict() {
    let mut parser = new_parser();
    let mut wrong = Vec::new();
    let written = FIXTURES
        .iter()
        .map(|&(name, source, verdict)| (name.to_owned(), source.to_owned(), verdict));
    let generated = generated_at_the_bounds().map(|(name, source)| (name, source, Accept));
    for (name, source, expected) in written.chain(generated).chain(library_primitives()) {
        let source = source.as_str();
        let core = if cairn_lang_core::parse::parse(source).is_ok() {
            Accept
        } else {
            Reject
        };
        let grammar = if grammar_accepts(&mut parser, source) {
            Accept
        } else {
            Reject
        };
        if (core, grammar) != (expected, expected) {
            wrong.push(format!(
                "{name}: expected both to {expected:?}, core said {core:?} and the grammar said {grammar:?}\n  source: {source:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Two infix primitives in each order, each prefix one beside each infix one, and parentheses
/// against each rank, so the grammar's precedences are held to the library's ranks.
fn library_groupings() -> Vec<String> {
    let infix: Vec<&str> = LogicPrimitive::ALL
        .iter()
        .copied()
        .filter(|primitive| primitive.infix_rank().is_some())
        .map(LogicPrimitive::name)
        .collect();
    let prefix = LogicPrimitive::ALL
        .iter()
        .copied()
        .filter(|primitive| primitive.notation() == Notation::Prefix)
        .map(LogicPrimitive::name);
    let mut out = Vec::new();
    for p in &infix {
        for q in &infix {
            out.push(format!("a.b {p} c.d {q} e.f"));
            out.push(format!("a.b {p} (c.d {q} e.f)"));
        }
    }
    for r in prefix {
        for p in &infix {
            out.push(format!("{r} a.b {p} c.d"));
            out.push(format!("a.b {p} {r} c.d"));
        }
    }
    let called = LogicPrimitive::ALL
        .iter()
        .filter_map(|primitive| primitive.call_signature())
        .map(|signature| (signature.callee(), signature.operands()));
    for (word, operands) in called {
        for order in permutations(operands) {
            let named: Vec<String> = order
                .iter()
                .zip(&infix)
                .map(|(name, p)| format!("{name}=a.{name} {p} b.{name}"))
                .collect();
            out.push(format!("{word}({}) {} z.z", named.join(", "), infix[0]));
        }
    }
    let applied = LogicPrimitive::ALL
        .iter()
        .filter_map(|primitive| Some((primitive.name(), primitive.applied_counted()?)));
    for (word, counted) in applied {
        let count = if counted { ", 3" } else { "" };
        for p in &infix {
            out.push(format!("{word}(a.b {p} c.d{count}) {p} z.z"));
            out.push(format!("not {word}(a.b{count}) {p} z.z"));
        }
    }
    out
}

#[test]
fn both_parsers_group_an_expression_alike() {
    use cairn_lang_core::ast::{Item, Statement};
    let mut parser = new_parser();
    let mut wrong = Vec::new();
    for expression in library_groupings() {
        let source = format!("struct s size=3x3\n  logic s.out = {expression}\n");
        let module = cairn_lang_core::parse::parse(&source).expect("core parses the grouping");
        let Item::Struct { body, .. } = &module.items[0] else {
            panic!("one struct");
        };
        let Statement::Logic { rhs, .. } = &body[0] else {
            panic!("one logic line");
        };
        let tree = parser.parse(&source, None).expect("parse produced no tree");
        let value = find_kind(tree.root_node(), "logic_decl")
            .and_then(|decl| decl.child_by_field_name("value"))
            .expect("the grammar reads a logic value");
        let (core, grammar) = (core_grouping(rhs), grammar_grouping(value, &source));
        if core != grammar {
            wrong.push(format!(
                "{expression:?}: the reference parser groups {core}, the grammar {grammar}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The expression with every primitive's operands in parentheses.
fn core_grouping(expr: &cairn_lang_core::ast::Expr) -> String {
    use cairn_lang_core::ast::Expr;
    match expr {
        Expr::Ref(name) => name.to_string(),
        Expr::Infix {
            primitive,
            lhs,
            rhs,
        } => format!(
            "({} {} {})",
            core_grouping(lhs),
            primitive.name(),
            core_grouping(rhs),
        ),
        Expr::Prefix { primitive, operand } => {
            format!("({} {})", primitive.name(), core_grouping(operand))
        }
        Expr::Call {
            primitive,
            operands,
        } => {
            let named: Vec<String> = operands
                .iter()
                .map(|operand| format!("{}={}", operand.name, core_grouping(&operand.value)))
                .collect();
            format!("({} {})", primitive.name(), named.join(" "))
        }
        Expr::Apply {
            primitive,
            operand,
            stages,
        } => {
            let count = stages.map(|n| format!(" {n}")).unwrap_or_default();
            format!("({} {}{count})", primitive.name(), core_grouping(operand))
        }
        other => panic!("no grouping for {other:?}"),
    }
}

/// The same string read off the tree-sitter tree.
fn grammar_grouping(node: tree_sitter::Node<'_>, source: &str) -> String {
    let field = |name: &str| {
        node.child_by_field_name(name)
            .unwrap_or_else(|| panic!("a `{}` has a `{name}` field", node.kind()))
    };
    let word = |at: u32| {
        node.child(at)
            .expect("a primitive's word")
            .kind()
            .to_owned()
    };
    match node.kind() {
        "binary_expression" => format!(
            "({} {} {})",
            grammar_grouping(field("lhs"), source),
            word(1),
            grammar_grouping(field("rhs"), source),
        ),
        "unary_expression" => format!(
            "({} {})",
            word(0),
            grammar_grouping(field("operand"), source)
        ),
        "parenthesized_expression" => grammar_grouping(
            node.named_child(0).expect("a parenthesised operand"),
            source,
        ),
        // In the order the library lists the operands, which is core's.
        "call_expression" => {
            let word = word(0);
            let operands = LogicPrimitive::from_name(&word)
                .and_then(LogicPrimitive::call_signature)
                .expect("a called primitive of the library")
                .operands();
            let mut cursor = node.walk();
            let mut named: Vec<(usize, String)> = node
                .named_children(&mut cursor)
                .map(|operand| {
                    let part = |name: &str| {
                        operand
                            .child_by_field_name(name)
                            .unwrap_or_else(|| panic!("a named operand has a `{name}` field"))
                    };
                    let name = part("name").utf8_text(source.as_bytes()).expect("utf-8");
                    let rank = operands
                        .iter()
                        .position(|known| *known == name)
                        .expect("a name the library lists");
                    (
                        rank,
                        format!("{name}={}", grammar_grouping(part("value"), source)),
                    )
                })
                .collect();
            named.sort();
            let named: Vec<String> = named.into_iter().map(|(_, text)| text).collect();
            format!("({word} {})", named.join(" "))
        }
        "apply_expression" => {
            let count = node
                .child_by_field_name("stages")
                .map(|stages| format!(" {}", stages.utf8_text(source.as_bytes()).expect("utf-8")))
                .unwrap_or_default();
            format!(
                "({} {}{count})",
                word(0),
                grammar_grouping(field("operand"), source)
            )
        }
        _ => node.utf8_text(source.as_bytes()).expect("utf-8").to_owned(),
    }
}

/// The first node of `kind` in the tree, depth first.
fn find_kind<'tree>(
    node: tree_sitter::Node<'tree>,
    kind: &str,
) -> Option<tree_sitter::Node<'tree>> {
    if node.kind() == kind {
        return Some(node);
    }
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find_map(|child| find_kind(child, kind))
}

/// 131072 spaces is level 65536, which 16 bits would wrap to level 0; 131074, to level 1.
#[test]
fn an_indent_past_sixteen_bits_of_levels_is_refused() {
    let mut parser = new_parser();
    for (spaces, line) in [(131_072, "struct t size=3x3"), (131_074, "floor a=1")] {
        let source = format!("struct s size=3x3\n{}{line}\n", " ".repeat(spaces));
        assert!(
            cairn_lang_core::parse::parse(&source).is_err(),
            "core accepted {spaces} spaces",
        );
        assert!(
            !grammar_accepts(&mut parser, &source),
            "the grammar accepted {spaces} spaces before `{line}`",
        );
    }
}

/// `MAX_INDENT_DEPTH` in `src/scanner.c`: the most levels its stack holds, level 0 among them.
const MAX_INDENT_DEPTH: usize = 507;

/// A declaration with a body, so the scanner must indent again from level 0 after the deep block.
const AFTER_THE_DEEP_BLOCK: &str = "struct t size=3x3\n  floor a=1\n";

#[test]
fn the_deepest_indent_the_scanner_stack_holds_parses() {
    let mut parser = new_parser();
    let sibling = format!("{}level y=1\n", "  ".repeat(MAX_INDENT_DEPTH - 1));
    let source = nested_blocks(MAX_INDENT_DEPTH - 1) + &sibling + AFTER_THE_DEEP_BLOCK;
    let tree = parser.parse(&source, None).expect("parse produced no tree");
    let mut errors = Vec::new();
    error_rows(tree.root_node(), &mut errors);
    assert!(
        errors.is_empty(),
        "the grammar refused a file nested {} levels deep, at rows {errors:?}",
        MAX_INDENT_DEPTH - 1,
    );
    let mut placed = Vec::new();
    grammar_members(tree.root_node(), &source, 0, &mut placed);
    let expected: Vec<_> = (1..MAX_INDENT_DEPTH)
        .map(|level| (level, "level".to_owned()))
        .chain([
            (MAX_INDENT_DEPTH - 1, "level".to_owned()),
            (1, "floor".to_owned()),
        ])
        .collect();
    assert_eq!(placed, expected, "a member left the level it is written at");
}

/// Without the `MAX_INDENT_DEPTH` guard, the scanner refuses this file as one `ERROR` from row 0.
#[test]
fn an_indent_past_the_scanner_stack_spares_the_declarations_around_it() {
    let mut parser = new_parser();
    let source = nested_blocks(MAX_INDENT_DEPTH) + AFTER_THE_DEEP_BLOCK;
    let tree = parser.parse(&source, None).expect("parse produced no tree");
    let root = tree.root_node();
    let mut errors = Vec::new();
    error_rows(root, &mut errors);
    // Row `n` holds level `n`: the deepest line the stack holds, then the refused line.
    assert_eq!(
        errors,
        [(MAX_INDENT_DEPTH - 1, MAX_INDENT_DEPTH)],
        "the refusal of the line at level {MAX_INDENT_DEPTH} did not cover exactly it and its parent",
    );
    let mut cursor = root.walk();
    let declarations: Vec<_> = root.children(&mut cursor).map(|node| node.kind()).collect();
    assert_eq!(
        declarations,
        ["struct_decl", "struct_decl"],
        "a declaration went down with the deep block",
    );
    let alone = parser
        .parse(AFTER_THE_DEEP_BLOCK, None)
        .expect("parse produced no tree");
    let after = root.child(1).expect("source_file has a second child");
    let on_its_own = alone.root_node().child(0).expect("source_file has a child");
    assert_eq!(
        after.to_sexp(),
        on_its_own.to_sexp(),
        "the declaration after the deep block changed shape",
    );
}

#[test]
fn a_comment_or_blank_line_past_the_scanner_stack_is_not_refused() {
    let mut parser = new_parser();
    let past = "  ".repeat(MAX_INDENT_DEPTH);
    let source = nested_blocks(MAX_INDENT_DEPTH - 1)
        + &format!("{past}# a note\n{past}\n")
        + AFTER_THE_DEEP_BLOCK;
    let tree = parser.parse(&source, None).expect("parse produced no tree");
    let mut errors = Vec::new();
    error_rows(tree.root_node(), &mut errors);
    assert!(
        errors.is_empty(),
        "the grammar refused a comment or blank line at level {MAX_INDENT_DEPTH}, at rows {errors:?}",
    );
    let mut placed = Vec::new();
    grammar_members(tree.root_node(), &source, 0, &mut placed);
    let expected: Vec<_> = (1..MAX_INDENT_DEPTH)
        .map(|level| (level, "level".to_owned()))
        .chain([(1, "floor".to_owned())])
        .collect();
    assert_eq!(placed, expected, "a member left the level it is written at");
}

/// `(start row, end row)` of every `ERROR` and `MISSING` node in the tree.
fn error_rows(node: tree_sitter::Node<'_>, out: &mut Vec<(usize, usize)>) {
    if node.is_error() || node.is_missing() {
        out.push((node.start_position().row, node.end_position().row));
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        error_rows(child, out);
    }
}

/// The line `byte` of `source` is on, from 0, each of `\r\n`, `\r` and `\n` ending one, since the
/// runtime's rows count `\n` alone.
fn line_at(source: &str, byte: usize) -> usize {
    let before = &source.as_bytes()[..byte];
    before
        .iter()
        .enumerate()
        .filter(|&(at, byte)| {
            *byte == b'\r' || (*byte == b'\n' && before.get(at.wrapping_sub(1)) != Some(&b'\r'))
        })
        .count()
}

/// What a parse of `source` recovers: each top-level node's kind with its first and last line,
/// the first and last line of every `ERROR` and `MISSING` node, and every member at its depth.
fn recovered(parser: &mut Parser, source: &str) -> Recovered {
    let tree = parser.parse(source, None).expect("parse produced no tree");
    let root = tree.root_node();
    let lines = |node: tree_sitter::Node<'_>| {
        (
            line_at(source, node.start_byte()),
            line_at(source, node.end_byte()),
        )
    };
    let mut cursor = root.walk();
    let outline = root
        .children(&mut cursor)
        .map(|node| {
            let (first, last) = lines(node);
            (node.kind().to_owned(), first, last)
        })
        .collect();
    let mut errors = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        if node.is_error() || node.is_missing() {
            errors.push(lines(node));
        }
        let mut cursor = node.walk();
        pending.extend(node.children(&mut cursor));
    }
    errors.sort_unstable();
    let mut members = Vec::new();
    grammar_members(root, source, 0, &mut members);
    Recovered {
        outline,
        errors,
        members,
    }
}

/// The parts of a recovered tree [`recovered`] reads, by line.
#[derive(Debug, PartialEq, Eq)]
struct Recovered {
    outline: Vec<(String, usize, usize)>,
    errors: Vec<(usize, usize)>,
    members: Vec<(usize, String)>,
}

/// A source written with `\n`, then the outline, errors and members of its [`Recovered`].
type Case<'a> = (
    &'a str,
    &'a [(&'a str, usize, usize)],
    &'a [(usize, usize)],
    &'a [(usize, &'a str)],
);

/// Each of `cases` recovered as its [`Recovered`] under every line ending.
fn assert_recovered(cases: &[Case<'_>]) {
    let mut parser = new_parser();
    for &(lf, outline, errors, members) in cases {
        let expected = Recovered {
            outline: outline
                .iter()
                .map(|&(kind, first, last)| (kind.to_owned(), first, last))
                .collect(),
            errors: errors.to_vec(),
            members: members
                .iter()
                .map(|&(depth, keyword)| (depth, keyword.to_owned()))
                .collect(),
        };
        for ending in ["\n", "\r\n", "\r"] {
            let source = lf.replace('\n', ending);
            assert_eq!(recovered(&mut parser, &source), expected, "{source:?}");
        }
    }
}

/// Inside a body, the error a broken line opens ends at that line's break, so the next line parses
/// as its own.
#[test]
fn a_broken_body_line_keeps_its_error_to_itself() {
    assert_recovered(&[
        (
            "struct s size=3x3\n  floor a=[1,\nstruct t size=3x3\n  d x=2\n",
            &[("struct_decl", 0, 2), ("struct_decl", 2, 4)],
            &[(1, 1)],
            &[(1, "floor"), (1, "d")],
        ),
        // Its break behind trailing spaces.
        (
            "struct s size=5x5\n  window@front[0] y=2   \n  door side=front\n",
            &[("struct_decl", 0, 3)],
            &[(1, 1), (1, 1)],
            &[(1, "window"), (1, "door")],
        ),
        (
            "struct s size=5x5\n  floor mat_slot=a\n  window@front[0] y=2\n  door side=front\n",
            &[("struct_decl", 0, 4)],
            &[(2, 2), (2, 2)],
            &[(1, "floor"), (1, "window"), (1, "door")],
        ),
        // Back from a deeper line.
        (
            "struct s size=5x5\n  level y=0\n    floor a=1\n  window@front[0] \
             y=2\n  door side=front\n",
            &[("struct_decl", 0, 5)],
            &[(3, 3), (3, 3)],
            &[(1, "level"), (2, "floor"), (1, "window"), (1, "door")],
        ),
        (
            "struct s size=5x5\n  floor mat_slot=a\n  edit window@front[0] set y=2\n  door \
             side=front\n",
            &[("struct_decl", 0, 4)],
            &[(2, 2), (2, 2), (2, 2)],
            &[(1, "floor"), (1, "window"), (1, "door")],
        ),
        // A refused indentation, whose error lands on the line above.
        (
            "struct s size=5x5\n  floor a=1\n   walls b=[1,\n  door x=1\n",
            &[("struct_decl", 0, 4)],
            &[(1, 2), (2, 2)],
            &[(1, "floor"), (1, "walls"), (1, "door")],
        ),
        (
            "struct s size=5x5\n  floor a=1\n\twalls b=[1,\n  door x=1\n",
            &[("struct_decl", 0, 4)],
            &[(1, 2), (2, 2), (2, 2)],
            &[(1, "floor"), (1, "walls"), (1, "door")],
        ),
        (
            "struct s size=5x5\n  level y=0\n    floor a=1\n   walls b=[1,\n  door x=1\n",
            &[("struct_decl", 0, 5)],
            &[(2, 3), (3, 3)],
            &[(1, "level"), (2, "floor"), (2, "walls"), (1, "door")],
        ),
    ]);
}

/// A truth table cut short on its last line, at each point a row can stop, and the errors that
/// leaves.
const UNFINISHED_TABLES: [(&str, usize); 22] = [
    ("{", 1),
    ("{ 0", 1),
    ("{ 0 ->", 1),
    ("{ 0 -> 1", 1),
    ("{ 0 -> 1;", 1),
    ("{ 0 -> 1; 1 ->", 1),
    // What no row takes there, and the missing `}`.
    ("{ 0 -", 2),
    ("{ 0 - 1", 2),
    ("{ 0 -> 1; 1- -", 2),
    ("{ 0 -> 1;;", 2),
    ("{ ; # c", 2),
    ("{ 2 -> 1", 2),
    ("{ x", 2),
    // What the header before the table would take.
    ("{ c.d )", 2),
    // A second word, and a third.
    ("{ x c.d )", 2),
    ("{ ; c.d )", 2),
    ("{ c.d 01 truth", 3),
    // A row behind a word.
    ("{ x 01", 2),
    ("{ [ 1 01", 2),
    ("{ 0 { 01", 2),
    // A quoted word, closed or not.
    ("{ \"a c.d )\"", 2),
    ("{ \"a c.d )", 2),
];

#[test]
fn an_unfinished_truth_table_keeps_its_error_to_its_line() {
    for (table, errors) in UNFINISHED_TABLES {
        let source = format!(
            "struct s size=5x5\n  floor mat_slot=a\n  assert truth(a.b -> c.d) {table}\n\n  \
             # note\n  door side=front at=center\n  lamp id=m y=1\n"
        );
        assert_recovered(&[(
            &source,
            &[("struct_decl", 0, 7)],
            &vec![(2, 2); errors],
            &[(1, "floor"), (1, "door"), (1, "lamp")],
        )]);
    }
}

#[test]
fn an_unfinished_truth_table_ending_the_file_keeps_its_error_to_its_line() {
    for (table, errors) in UNFINISHED_TABLES {
        let source =
            format!("struct s size=5x5\n  floor mat_slot=a\n  assert truth(a.b -> c.d) {table}");
        assert_recovered(&[(
            &source,
            &[("struct_decl", 0, 2)],
            &vec![(2, 2); errors],
            &[(1, "floor")],
        )]);
    }
}

/// A line indented past the `assert` stays in the table, whatever it starts with, closed or not.
#[test]
fn a_broken_line_in_a_truth_table_keeps_its_error_to_itself() {
    let no_rows = [
        ("    x", 1),
        ("    x -> 1", 1),
        ("    2", 1),
        ("    floor c=d", 1),
        ("    c.d )", 1),
        ("    c.d ) x", 1),
        ("    \"x }\" -> 1", 1),
        ("    ;", 1),
        ("   x", 1),
        // The tab has an error of its own inside the line's.
        ("\tx", 2),
    ];
    // A row around a brace pair, and one whose arrow is doubled.
    let broken_rows = [("    {0} -> 1", 2), ("    0 -> -> 1", 1)];
    let refused = || no_rows.iter().chain(&broken_rows);
    for &(row, errors) in [("    101", 1), ("    101 ->", 1)].iter().chain(refused()) {
        let source = format!(
            "struct s size=5x5\n  assert truth(a.b, a.c, a.d -> e.f) {{\n{row}\n\n    \
             # note\n    111 -> 1\n  }}\n  door side=front at=center\n"
        );
        assert_recovered(&[(
            &source,
            &[("struct_decl", 0, 8)],
            &vec![(2, 2); errors],
            &[(1, "door")],
        )]);
    }
    for &(row, errors) in refused() {
        for above in ["", " 0 -> 1"] {
            let source = format!(
                "struct s size=5x5\n  floor mat_slot=a\n  assert truth(a.b -> c.d) {{{above}\n\
                 {row}\n\n  # note\n  door side=front at=center\n  lamp id=m y=1\n"
            );
            // The line's, and the missing `}`.
            assert_recovered(&[(
                &source,
                &[("struct_decl", 0, 8)],
                &vec![(3, 3); errors + 1],
                &[(1, "floor"), (1, "door"), (1, "lamp")],
            )]);
        }
    }
}

/// A broken top-level line's error starts at that line, past every declaration before it.
#[test]
fn a_broken_top_level_line_spares_the_declarations_before_it() {
    assert_recovered(&[
        (
            "struct s size=3x3\n  floor a=b\nwindow@front[0] y=2\nstruct t size=3x3\n  d x=2\n",
            &[
                ("struct_decl", 0, 2),
                ("ERROR", 2, 3),
                ("struct_decl", 3, 5),
            ],
            &[(2, 3), (2, 3)],
            &[(1, "floor"), (1, "d")],
        ),
        (
            "struct s size=3x3\nfoo bar\nstruct t size=3x3\n  d x=2\n",
            &[
                ("struct_decl", 0, 1),
                ("ERROR", 1, 2),
                ("struct_decl", 2, 4),
            ],
            &[(1, 2), (1, 2)],
            &[(1, "d")],
        ),
        (
            "@cairn 2026.06\nstruct s size=3x3\n  floor a=b\nwindow@front[0] y=2\n",
            &[("directive", 0, 0), ("struct_decl", 1, 3), ("ERROR", 3, 4)],
            &[(3, 4), (3, 4)],
            &[(1, "floor")],
        ),
        (
            "struct s size=3x3\n  door x=2\nstruc t size=3x3\n  d x=2\n",
            &[("struct_decl", 0, 2), ("ERROR", 2, 4)],
            &[(2, 3), (2, 4), (3, 4)],
            &[(1, "door")],
        ),
    ]);
}

/// A tab counts as zero leading spaces, so a scanner that answered would close bodies the author
/// never closed. The second source reaches the tab through the blank-line loop, which a comment
/// line enters and a blank line does not.
#[test]
fn a_tab_indented_line_does_not_close_the_body_around_it() {
    let mut parser = new_parser();
    let cases = [
        (
            "struct s size=3x3\n  a x=1\n\tb x=2\n  c x=3\n",
            vec![
                (1usize, "a".to_owned()),
                (1usize, "b".to_owned()),
                (1usize, "c".to_owned()),
            ],
        ),
        (
            "struct s size=3x3\n  a x=1\n    b x=2\n# c\n\td x=4\n    e x=5\n",
            vec![
                (1usize, "a".to_owned()),
                (2usize, "b".to_owned()),
                (2usize, "d".to_owned()),
                (2usize, "e".to_owned()),
            ],
        ),
    ];
    for (source, expected) in cases {
        let tree = parser.parse(source, None).expect("parse produced no tree");
        assert!(
            tree.root_node().has_error(),
            "the fixture is supposed to be malformed; it no longer is: {source:?}",
        );
        let mut placed = Vec::new();
        grammar_members(tree.root_node(), source, 0, &mut placed);
        assert_eq!(
            placed, expected,
            "a tab closed the body the rows after it are written in: {source:?}",
        );
    }
}

/// The scanner must not withhold the NEWLINE in front of an illegally indented line.
#[test]
fn a_bad_indent_errors_on_its_own_row() {
    let mut parser = new_parser();
    for ending in ["\n", "\r\n", "\r"] {
        // With the break withheld, the whole file would be one `ERROR`.
        let source = "theme t:\n    walls b=2\n".replace('\n', ending);
        let tree = parser.parse(&source, None).expect("parse produced no tree");
        let root = tree.root_node();
        assert!(
            root.has_error(),
            "the fixture is supposed to be malformed; it no longer is: {source:?}",
        );
        let header = root.child(0).expect("source_file has a first child");
        assert_eq!(
            header.kind(),
            "theme_decl",
            "the header in front of an over-indented line went down with it: {source:?} {}",
            root.to_sexp(),
        );
        assert!(
            !header.has_error(),
            "the header kept its node but took the error inside it: {source:?} {}",
            root.to_sexp(),
        );

        // Keywords only: the depth recovery gives an illegally indented row is not pinned.
        let source =
            "struct s size=3x3\n  floor a=1\n      walls b=2\n  door x=1\n".replace('\n', ending);
        let tree = parser.parse(&source, None).expect("parse produced no tree");
        assert!(
            tree.root_node().has_error(),
            "the fixture is supposed to be malformed; it no longer is: {source:?}",
        );
        let mut placed = Vec::new();
        grammar_members(tree.root_node(), &source, 0, &mut placed);
        let keywords: Vec<_> = placed.into_iter().map(|(_, keyword)| keyword).collect();
        assert_eq!(
            keywords,
            ["floor", "walls", "door"],
            "an over-indented row was folded into the row in front of it: {source:?}",
        );

        let source = "struct s size=3x3\n  floor a=1\n\n   walls b=2\n".replace('\n', ending);
        let tree = parser.parse(&source, None).expect("parse produced no tree");
        assert!(
            tree.root_node().has_error(),
            "the fixture is supposed to be malformed; it no longer is: {source:?}",
        );
        let mut statements = 0usize;
        count_member_statements(tree.root_node(), &mut statements);
        assert_eq!(
            statements,
            2,
            "a row next to an odd-indented one lost its statement: {source:?} {}",
            tree.root_node().to_sexp(),
        );
    }
}

/// The line above holds only a comment, or nothing.
#[test]
fn a_refused_line_right_below_no_construct_recovers_the_same_under_every_line_ending() {
    assert_recovered(&[
        (
            "site p:\n# c\n floor mat_slot=f\n",
            &[("site_decl", 0, 1), ("comment", 1, 1), ("ERROR", 1, 3)],
            &[(1, 2), (1, 3), (2, 3)],
            &[],
        ),
        (
            "struct s size=3x3\n  # c\n    theme t:\n",
            &[
                ("struct_decl", 0, 1),
                ("comment", 1, 1),
                ("ERROR", 1, 2),
                ("theme_decl", 2, 3),
            ],
            &[(1, 2), (1, 2)],
            &[],
        ),
        (
            "\n\tfloor a=1\nsite p:\n",
            &[("ERROR", 1, 3)],
            &[(1, 1), (1, 2), (1, 3), (2, 3)],
            &[],
        ),
    ]);
}

/// Every `member_stmt` in the tree, inside an `ERROR` or not.
fn count_member_statements(node: tree_sitter::Node<'_>, count: &mut usize) {
    if node.kind() == "member_stmt" {
        *count += 1;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        count_member_statements(child, count);
    }
}

#[test]
fn listed_divergences_still_diverge() {
    let mut parser = new_parser();
    let mut wrong = Vec::new();
    let written = KNOWN_DIVERGENCES
        .iter()
        .map(|&(name, source, verdict)| (name, source.to_owned(), verdict));
    let generated = DEPTH_DIVERGENCES
        .iter()
        .map(|&(name, shape, depth)| (name, shape(depth), Accept));
    for (name, source, grammar_says) in written.chain(generated) {
        let source = source.as_str();
        let core = if cairn_lang_core::parse::parse(source).is_ok() {
            Accept
        } else {
            Reject
        };
        let grammar = if grammar_accepts(&mut parser, source) {
            Accept
        } else {
            Reject
        };
        if grammar != grammar_says || core == grammar {
            wrong.push(format!(
                "{name}: listed as grammar={grammar_says:?} against the reference parser, but core said {core:?} and the grammar said {grammar:?}\n  source: {source:?}"
            ));
        }
    }
    assert!(
        wrong.is_empty(),
        "a listed divergence changed. If you fixed one, delete its entry: a written source moves to \
         FIXTURES, and a generated shape needs both verdicts asserted at its bound and one step \
         past it:\n{}",
        wrong.join("\n"),
    );
}

/// Compared per member: a sibling left a level too deep leaves the deepest nesting unchanged.
#[test]
fn accepted_sources_place_every_member_at_the_same_depth() {
    let mut parser = new_parser();
    let mut wrong = Vec::new();
    let written = FIXTURES
        .iter()
        .filter(|&&(_, _, verdict)| verdict == Accept)
        .map(|&(name, source, _)| (name.to_owned(), source.to_owned()));
    for (name, source) in written.chain(generated_at_the_bounds()) {
        let source = source.as_str();
        let Ok(module) = cairn_lang_core::parse::parse(source) else {
            continue;
        };
        let tree = parser.parse(source, None).expect("parse produced no tree");
        // A tree salvaged by recovery could match by accident.
        assert!(
            !tree.root_node().has_error(),
            "{name}: the grammar rejected an Accept fixture",
        );
        let mut core = Vec::new();
        core_members(&module, &mut core);
        let mut grammar = Vec::new();
        grammar_members(tree.root_node(), source, 0, &mut grammar);
        if core != grammar {
            wrong.push(format!(
                "{name}: the reference parser places {core:?}, the grammar {grammar:?}\n  source: {source:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The corpus writes `(bit_pattern)` with no text, so a grammar reading `11--` for `11-`, or `0`
/// for a `-` output, would pass every other check.
#[test]
fn both_parsers_read_the_same_row() {
    let mut parser = new_parser();
    let mut wrong = Vec::new();
    let mut compared = 0;
    for (name, source, expected) in FIXTURES {
        if *expected != Accept {
            continue;
        }
        let Ok(module) = cairn_lang_core::parse::parse(source) else {
            continue;
        };
        let tree = parser.parse(source, None).expect("parse produced no tree");
        let core = core_rows(&module);
        if core.is_empty() {
            continue;
        }
        let grammar = grammar_rows(tree.root_node(), source);
        compared += 1;
        if core != grammar {
            wrong.push(format!(
                "{name}: the reference parser reads {core:?}, the grammar {grammar:?}\n  source: {source:?}"
            ));
        }
    }
    assert!(compared > 0, "no fixture has a truth row to compare");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Every truth row in a module as `PATTERN OUTPUT`, in source order.
fn core_rows(module: &cairn_lang_core::ast::Module) -> Vec<String> {
    use cairn_lang_core::ast::{Item, Statement};
    let mut out = Vec::new();
    for item in &module.items {
        let Item::Struct { body, .. } = item else {
            continue;
        };
        for statement in body {
            if let Statement::AssertTruth { rows, .. } = statement {
                out.extend(rows.iter().map(|row| {
                    let output = match row.output {
                        Some(bit) => u8::from(bit).to_string(),
                        None => "-".to_owned(),
                    };
                    format!("{} {output}", row.inputs)
                }));
            }
        }
    }
    out
}

/// The same list read off the tree-sitter tree.
fn grammar_rows(node: tree_sitter::Node<'_>, source: &str) -> Vec<String> {
    let mut out = Vec::new();
    if node.kind() == "truth_row" {
        let text = |field: &str| {
            node.child_by_field_name(field)
                .unwrap_or_else(|| panic!("a `truth_row` has a `{field}` field"))
                .utf8_text(source.as_bytes())
                .expect("utf-8")
                .to_owned()
        };
        out.push(format!("{} {}", text("inputs"), text("output")));
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        out.extend(grammar_rows(child, source));
    }
    out
}

/// Over generated layouts, the grammar accepts nothing the reference parser refuses and places
/// every member where it does.
#[test]
fn generated_layouts_agree_in_the_direction_that_must_hold() {
    let mut parser = new_parser();
    let mut generator = Layouts::seeded();
    let mut accepted_wrongly = Vec::new();
    let mut misplaced = Vec::new();
    let mut both_accept = 0usize;
    for _ in 0..SWEPT_LAYOUTS {
        let source = generator.next_source();
        let core = cairn_lang_core::parse::parse(&source);
        let tree = parser.parse(&source, None).expect("parse produced no tree");
        let grammar_accepts = !tree.root_node().has_error();
        let Ok(module) = core else {
            if grammar_accepts {
                accepted_wrongly.push(format!("{source:?}"));
            }
            continue;
        };
        if !grammar_accepts {
            continue;
        }
        both_accept += 1;
        let mut core_side = Vec::new();
        core_members(&module, &mut core_side);
        let mut grammar_side = Vec::new();
        grammar_members(tree.root_node(), &source, 0, &mut grammar_side);
        if core_side != grammar_side {
            misplaced.push(format!(
                "{source:?}\n  reference parser {core_side:?}\n  grammar          {grammar_side:?}"
            ));
        }
    }
    assert!(
        both_accept > SWEPT_LAYOUTS / 100,
        "only {both_accept} of {SWEPT_LAYOUTS} generated layouts were accepted by both parsers; \
         the generator is no longer producing a corpus worth sweeping",
    );
    let mut report = String::new();
    if !accepted_wrongly.is_empty() {
        writeln!(
            report,
            "the grammar accepted {} sources the reference parser refuses:\n{}",
            accepted_wrongly.len(),
            accepted_wrongly.join("\n"),
        )
        .expect("a String never fails to take a write");
    }
    if !misplaced.is_empty() {
        writeln!(
            report,
            "{} sources both parsers accept place their members differently:\n{}",
            misplaced.len(),
            misplaced.join("\n"),
        )
        .expect("a String never fails to take a write");
    }
    assert!(report.is_empty(), "of {SWEPT_LAYOUTS} layouts, {report}");
}

/// Enough for a lone `\r` under an indent, and the other rare shapes, to appear many times over.
const SWEPT_LAYOUTS: usize = 20_000;

/// A deterministic generator of layouts, the three line endings mixed within one file.
struct Layouts(u64);

impl Layouts {
    /// Changing the seed changes the corpus, and any divergence it turns up is new work.
    fn seeded() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }

    /// xorshift64*: the sweep needs repeatability, not statistical quality.
    fn bits(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.bits() % n as u64).expect("modulus fits")
    }

    fn next_source(&mut self) -> String {
        const LINES: &[&str] = &[
            "@cairn 1",
            "theme t:",
            "slot a -> @b",
            "struct s size=3x3",
            "def d size=2x2:",
            "site p:",
            "floor mat_slot=f",
            "level y=0",
            "walls b=2",
            "logic s.out = a.b and c",
        ];
        const ENDINGS: &[&str] = &["\n", "\r\n", "\r"];

        let rows = 1 + self.below(9);
        let mut out = String::new();
        // The indent walks: independent draws almost never form a legal nesting.
        let mut level = 0usize;
        for _ in 0..rows {
            level = match self.below(4) {
                0 => level + 1,
                1 => level.saturating_sub(1),
                _ => level,
            };
            for _ in 0..level * 2 {
                out.push(' ');
            }
            match self.below(8) {
                0 => {}
                1 => out.push_str("# c"),
                _ => out.push_str(LINES[self.below(LINES.len())]),
            }
            if self.below(8) == 0 {
                out.push(' ');
            }
            out.push_str(ENDINGS[self.below(ENDINGS.len())]);
        }
        if self.below(4) == 0 {
            while out.ends_with('\n') || out.ends_with('\r') {
                out.pop();
            }
        }
        out
    }
}

/// `(depth, keyword)` of each member command in the reference AST, an item's own at depth 1.
fn core_members(module: &cairn_lang_core::ast::Module, out: &mut Vec<(usize, String)>) {
    use cairn_lang_core::ast::Item;
    for item in &module.items {
        // A theme body holds rules, not member commands; `grammar_members` skips it too.
        if let Item::Def { body, .. } | Item::Site { body, .. } | Item::Struct { body, .. } = item {
            core_statements(body, 1, out);
        }
    }
}

fn core_statements(
    body: &[cairn_lang_core::ast::Statement],
    depth: usize,
    out: &mut Vec<(usize, String)>,
) {
    use cairn_lang_core::ast::Statement;
    for statement in body {
        match statement {
            Statement::Generic {
                keyword, children, ..
            } => {
                out.push((depth, keyword.clone()));
                core_statements(children, depth + 1, out);
            }
            // A guard's lines stand in the body around it, as `edition_guard_body` adds no depth.
            Statement::EditionGuard { children, .. } => core_statements(children, depth, out),
            _ => {}
        }
    }
}

/// The same list read off the tree-sitter tree.
fn grammar_members(
    node: tree_sitter::Node<'_>,
    source: &str,
    depth: usize,
    out: &mut Vec<(usize, String)>,
) {
    let inner = if node.kind() == "member_keyword" {
        let keyword = node.utf8_text(source.as_bytes()).expect("utf-8");
        out.push((depth, keyword.to_owned()));
        depth
    } else if node.kind() == "struct_body" || node.kind() == "def_body" {
        // `def_body` differs from `struct_body` only in taking `requires`. A theme body holds no
        // members, as in `core_members`.
        depth + 1
    } else {
        depth
    };
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        grammar_members(child, source, inner, out);
    }
}
