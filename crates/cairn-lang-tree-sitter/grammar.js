/// <reference types="tree-sitter-cli/dsl" />

function body($, lineItem, selfTerminating) {
  // A line that ends scores a point: of a member's two readings stopped at one broken token below
  // it, the runtime keeps the one that ended the member's line, as a member with no body.
  const alternatives = [prec.dynamic(1, seq($._line_start, lineItem, repeat1($._newline)))];
  if (selfTerminating) alternatives.push(seq($._line_start, selfTerminating));
  return seq($._indent, repeat(choice(...alternatives)), $._dedent);
}

// Every order of `items`, so a call can name each operand once in any order.
function permutations(items) {
  if (items.length <= 1) return [items];
  return items.flatMap((item, i) =>
    permutations([...items.slice(0, i), ...items.slice(i + 1)]).map(rest => [item, ...rest]));
}

// A call of `primitive` naming each of `operands` once, in any order, with commas between. Each
// order is a rule of its own, n! of them, so a call of four operands or more needs another shape.
function callOf($, primitive, operands) {
  const orders = permutations(operands).map(order => seq(...order.flatMap((name, i) => {
    const operand = alias($[`_${primitive}_${name}`], $.named_operand);
    return i === 0 ? [operand] : [',', operand];
  })));
  return seq(primitive, '(', choice(...orders), ')');
}

// One rule per operand of `primitive`, as `name = value`. Below an identifier's precedence, a
// name is no keyword, so error recovery still reads the same word elsewhere as an identifier.
function namedOperands(primitive, operands) {
  return Object.fromEntries(operands.map(name => [`_${primitive}_${name}`, $ => seq(
    field('name', alias(token(prec(-1, name)), $.operand_name)),
    '=',
    field('value', $._bool_expr),
  )]));
}

// A run of a raw value, where quotes pair left to right as core's strings do, so a tab or `#`
// inside a pair is text, and any other whitespace but a space ends the run.
const RAW_RUN = String.raw`([^#"\p{White_Space}]|"[^"\r\n]*")+`;

// A last unpaired quote, which takes the rest of the line, a `#` included, as core's open string does.
const RAW_OPEN_QUOTE = String.raw`"[^"\p{White_Space}]*( +[^"\p{White_Space}]+)*`;

// An `[X; ...]` array, whose every element is the one number `element` matches.
function nbtArray(open, element, $) {
  const number = alias(token(element), $.nbt_number);
  return seq(open, optional(seq(number, repeat(seq(',', number)))), ']');
}

function declOf(keyword, bodyRule) {
  return $ => seq(
    keyword,
    field('name', $.identifier),
    optional(field('args', $.attribute_list)),
    optional(':'),
    $._newline,
    optional(field('body', $[bodyRule])),
  );
}

module.exports = grammar({
  name: 'cairn',

  extras: $ => [/ +/, $.comment],

  externals: $ => [
    $._indent, $._dedent, $._newline, $._file_start, $._size_x, $._line_start,
    $._file_end, $.bit_pattern, $.bit, $._table_start, $._table_end, $._row_break,
    $._table_cut, $._no_brace, $._error_sentinel,
  ],

  word: $ => $.identifier,

  // A named set replaces `global`, so `operand` lists `true` and `false` again. `not` and the
  // called and applied primitives need no reserving: wherever an operand can start, the lexer
  // already takes each as a keyword.
  reserved: {
    global: _ => ['true', 'false'],
    operand: _ => ['true', 'false', 'and', 'or', 'xor', 'nand', 'nor'],
    // An `edit` line is a top-level line, so the word opens no line of a body or row of a theme.
    member: _ => ['true', 'false', 'edit'],
  },

  conflicts: $ => [
    [$.member_stmt, $.member_stmt_with_body],
  ],

  rules: {
    // `_file_end` takes the layout a file trails off in. A `repeat($._newline)` here would be
    // ambiguous with the one this rule opens with.
    source_file: $ => seq(
      $._file_start,
      repeat($._newline),
      repeat(seq($._line_start, $.directive, repeat1($._newline))),
      repeat(seq($._line_start, $._top_level_decl)),
      optional($._file_end),
    ),

    _top_level_decl: $ => choice(
      $.theme_decl,
      $.struct_decl,
      $.def_decl,
      $.site_decl,
      // A line of its own with no body, so the blank lines after it are its to take.
      seq($.edit_stmt, repeat1($._newline)),
    ),

    // Core's check alone says whether the target selects a member and the keys are its keyword's.
    edit_stmt: $ => seq(
      'edit',
      field('target', choice($.selector, $.member_address)),
      'set',
      field('set', alias($.edit_set, $.attribute_list)),
    ),

    // Core refuses a bare value among an edit's keys, so unlike a header's list this holds none.
    edit_set: $ => repeat1($.attribute),

    member_address: $ => seq($.address_step, repeat(seq('.', $.address_step))),

    address_step: $ => seq(
      field('role', $.identifier),
      optional(seq('@', field('side', $.address_side))),
      '[',
      field('index', $.integer),
      ']',
    ),

    address_side: $ => seq($.identifier, repeat(seq('.', $.identifier))),

    struct_decl: declOf('struct', 'struct_body'),
    def_decl:    declOf('def', 'def_body'),

    site_decl: $ => seq(
      'site',
      field('name', $.identifier),
      optional(':'),
      $._newline,
      optional(field('body', $.struct_body)),
    ),

    struct_body: $ => body(
      $,
      choice($.member_stmt, $.logic_decl, $.assert_stmt),
      choice($.member_stmt_with_body, $.edition_guard),
    ),

    def_body: $ => body(
      $,
      choice($.requires_stmt, $.member_stmt, $.logic_decl, $.assert_stmt),
      choice($.member_stmt_with_body, $.edition_guard),
    ),

    // The grammar takes any line here; core's check refuses one other than a raw member.
    edition_guard: $ => seq(
      '@',
      'edition',
      field('edition', $.edition_name),
      $._newline,
      field('body', $.edition_guard_body),
    ),

    edition_name: _ => choice('java', 'bedrock'),

    // A guard does not nest, so its own lines leave out `edition_guard`.
    edition_guard_body: $ => body(
      $,
      choice($.member_stmt, $.logic_decl, $.assert_stmt),
      $.member_stmt_with_body,
    ),

    requires_stmt: $ => seq('requires', field('arg', $.directive_literal)),

    assert_stmt: $ => seq(
      'assert',
      choice($.truth_form, $.temporal_form, $.latency_form),
      optional(field('positional', $.positional_list)),
    ),

    // A line break may stand between rows; the scanner measures no indent inside the braces. It is
    // a token of its own, so error recovery at the end of a body line never lands in a table.
    truth_form: $ => seq(
      'truth', '(',
      field('inputs', $.signal_list),
      '->',
      field('output', $._dotted_ref),
      ')',
      '{', $._table_start,
      repeat(choice($._row_break, seq($.truth_row, optional(';')))),
      choice(
        // Two tokens, so recovery, which puts in one, cannot close the table at a word it refuses.
        seq('}', $._table_end),
        // `_table_cut` stands at the line break an unclosed table ends at. The scanner never gives
        // the `_no_brace` behind it: recovery puts that one token in, so the error ends with the line.
        seq(optional(alias($._unfinished_row, $.truth_row)), $._table_cut, alias($._no_brace, '}')),
      ),
    ),

    _unfinished_row: $ => seq(field('inputs', $.bit_pattern), optional('->')),

    signal_list: $ => seq($._dotted_ref, repeat(seq(',', $._dotted_ref))),

    _dotted_ref: $ => choice($.signal_ref, $.identifier),

    // `bit_pattern` and `bit` are external: a regex would read `11--` out of `11--> 0`, and take
    // the `1` of `101` as a whole output.
    truth_row: $ => seq(
      field('inputs', $.bit_pattern),
      '->',
      field('output', choice($.bit, $.dont_care)),
    ),
    // Unlike an input's `-`, an output's comes after the arrow and shares no character with it.
    dont_care: $ => token('-'),

    temporal_form: $ => seq('always', '(', $.temporal_expr, ')'),

    temporal_expr: $ => seq(
      field('trigger', $._dotted_ref),
      '->',
      'eventually',
      field('target', $._dotted_ref),
      'within',
      field('bound', $.integer),
    ),

    latency_form: $ => seq(
      'latency', '(',
      field('from', $._dotted_ref),
      '->',
      field('to', $._dotted_ref),
      ')',
      '<=',
      field('bound', $.integer),
    ),

    // Without its `=` the line still parses, and core reports it as binding nothing.
    logic_decl: $ => seq(
      'logic',
      field('name', $._dotted_ref),
      optional('='),
      field('value', $._bool_expr),
    ),

    _bool_expr: $ => choice(
      $.binary_expression,
      $.unary_expression,
      $.call_expression,
      $.apply_expression,
      $.parenthesized_expression,
      reserved('operand', $.signal_ref),
      reserved('operand', $.identifier),
    ),

    // Each precedence is one above the library's rank.
    binary_expression: $ => {
      const infix = (precedence, word) => prec.left(precedence, seq(
        field('lhs', $._bool_expr), word, field('rhs', $._bool_expr),
      ));
      return choice(
        infix(1, 'or'), infix(1, 'nor'),
        infix(2, 'xor'),
        infix(3, 'and'), infix(3, 'nand'),
      );
    },

    unary_expression: $ => prec(4, seq('not', field('operand', $._bool_expr))),

    call_expression: $ => choice(
      callOf($, 'mux', ['sel', 'a', 'b']),
      callOf($, 'latch', ['set', 'reset']),
    ),

    ...namedOperands('mux', ['sel', 'a', 'b']),
    ...namedOperands('latch', ['set', 'reset']),

    // One operand by position, and a stage count after it for a primitive that counts stages.
    apply_expression: $ => choice(
      seq(choice('edge_rising', 'edge_falling'), '(', field('operand', $._bool_expr), ')'),
      seq(
        choice('delay', 'pulse', 'counter'),
        '(',
        field('operand', $._bool_expr),
        ',',
        field('stages', $.integer),
        ')',
      ),
    ),

    parenthesized_expression: $ => seq('(', $._bool_expr, ')'),

    member_stmt: $ => $._member_stmt_head,

    member_stmt_with_body: $ => seq(
      $._member_stmt_head,
      $._newline,
      field('body', $.struct_body),
    ),

    _member_stmt_head: $ => seq(
      field('keyword', alias(reserved('member', $.identifier), $.member_keyword)),
      choice(
        // A `[` after the keyword or a selector's `]` opens a selector bracket, so no argument
        // opens with one.
        seq(
          repeat1(field('selector', alias($.selector_filter, $.selector))),
          optional(field('args', alias($._command_arg_list_no_leading_list, $.command_arg_list))),
        ),
        field('args', alias($._command_arg_list_no_leading_list, $.command_arg_list)),
        blank(),
      ),
      optional(seq(
        '->',
        field('output', $._value),
        optional(field('args', $.command_arg_list)),
      )),
    ),

    command_arg_list: $ => repeat1($.command_arg),
    command_arg: $ => choice($.attribute, $._value),

    _command_arg_list_no_leading_list: $ => seq(
      alias($._command_arg_no_list, $.command_arg),
      repeat($.command_arg),
    ),

    _command_arg_no_list: $ => choice(
      $.attribute,
      $.size_literal,
      $.material_ref,
      prec(2, $.signal_ref),
      $.integer,
      $.decimal,
      $.boolean,
      $.string,
      $.identifier,
    ),

    signal_ref: $ => prec.left(seq(
      $.identifier,
      repeat1(seq('.', $.identifier)),
    )),

    theme_decl: $ => seq(
      'theme',
      field('name', $.identifier),
      optional(':'),
      $._newline,
      optional(field('body', $.theme_body)),
    ),

    theme_body: $ => body($, choice($.requires_stmt, $.slot_binding, $.selector_rule)),

    // Only a bare word, which may name a member form, takes `key=value` arguments after it.
    slot_binding: $ => seq(
      'slot',
      field('name', $.identifier),
      '->',
      choice(
        prec(1, seq(
          field('target', $.identifier),
          optional(field('arguments', $.attribute_list)),
        )),
        seq(
          field('target', $._value),
          optional(field('positional', $.positional_list)),
        ),
      ),
    ),

    selector_rule: $ => seq(
      field('selector', alias($._row_selector, $.selector)),
      '->',
      optional(field('bindings', $.attribute_list)),
    ),

    _row_selector: $ => seq(
      field('keyword', reserved('member', $.identifier)),
      repeat1(field('filter', $.selector_filter)),
    ),

    // Several brackets read as one holding all their attributes.
    selector: $ => seq(
      field('keyword', $.identifier),
      repeat1(field('filter', $.selector_filter)),
    ),

    selector_filter: $ => seq('[', optional($.filter_list), ']'),

    filter_list: $ => repeat1(choice($.attribute, ',')),

    // A header's or a selector rule's arguments, among them the bare values core reports.
    attribute_list: $ => repeat1(choice($.attribute, $._value)),

    // The bare values on a line that takes no `key=value`, which core reports.
    positional_list: $ => repeat1($._value),

    attribute: $ => seq(
      field('key', $.identifier),
      '=',
      field('value', choice($.coordinate, $.block_id, $.nbt_compound, $._value)),
    ),

    // One token, so a selector's `y=2,side=front` still reads `2` and then a separator.
    coordinate: _ => token(/[0-9]+,[0-9]+,[0-9]+/),

    // One token, so a space on either side of the `:` leaves a name and a stray `:`.
    block_id: $ => seq(
      token(/[A-Za-z_][A-Za-z0-9_]*:[A-Za-z_][A-Za-z0-9_]*/),
      optional($.state_literal),
    ),

    // Only an undotted token takes a state literal; a `[` after a space starts a nested list.
    material_ref: $ => choice(
      seq('@', $.identifier, repeat1(seq('.', $.identifier))),
      seq('@', $.identifier, optional($.state_literal)),
    ),

    // Minecraft's block-state syntax, so pairs need commas. Core alone refuses a repeated property.
    state_literal: $ => seq(
      token.immediate('['),
      $.state_property,
      repeat(seq(',', $.state_property)),
      ']',
    ),

    state_property: $ => seq(
      field('key', $.identifier),
      '=',
      field('value', choice($.identifier, $.integer, $.boolean)),
    ),

    // Minecraft's SNBT, so entries need commas and a string its quotes. Core alone refuses a
    // repeated key, a list of mixed types, a number past its type's range, and nesting past 64.
    nbt_compound: $ => seq(
      '{',
      optional(seq($.nbt_entry, repeat(seq(',', $.nbt_entry)))),
      '}',
    ),

    nbt_entry: $ => seq(
      field('key', choice($.nbt_key, $.nbt_string)),
      ':',
      field('value', $._nbt_value),
    ),

    _nbt_value: $ => choice(
      $.nbt_compound,
      $.nbt_list,
      $.nbt_array,
      $.nbt_number,
      $.nbt_string,
      $.boolean,
    ),

    nbt_list: $ => seq(
      '[',
      optional(seq($._nbt_value, repeat(seq(',', $._nbt_value)))),
      ']',
    ),

    nbt_array: $ => choice(
      nbtArray('[B;', /[+-]?(0|[1-9][0-9]*)[bB]/, $),
      nbtArray('[I;', /[+-]?(0|[1-9][0-9]*)/, $),
      nbtArray('[L;', /[+-]?(0|[1-9][0-9]*)[lL]/, $),
    ),

    // A whole number keeps no leading zero, and a fraction takes a float or double suffix or none.
    nbt_number: _ => token(choice(
      /[+-]?[0-9]+\.[0-9]+[fFdD]?/,
      /[+-]?[0-9]+[fFdD]/,
      /[+-]?(0|[1-9][0-9]*)[bBsSlL]?/,
    )),

    nbt_key: _ => /[A-Za-z0-9_.+-]+/,

    nbt_string: _ => token(choice(
      /"([^"\\\r\n]|\\["\\])*"/,
      /'([^'\\\r\n]|\\['\\])*'/,
    )),

    size_literal: $ => seq(
      alias(token(/[0-9]+/), $.integer),
      $._size_x,
      alias(token.immediate(/[0-9]+/), $.integer),
    ),

    directive: $ => choice(
      seq(field('name', alias($._cairn_name, $.directive_name)),
          field('arg', $.directive_literal)),
      seq(field('name', alias($._requires_name, $.directive_name)),
          field('arg', $.directive_literal)),
      seq(field('name', alias($._intended_targets_name, $.directive_name)),
          field('arg', $.string_list)),
    ),

    _cairn_name: _ => seq('@', 'cairn'),
    _requires_name: _ => seq('@', 'requires'),
    _intended_targets_name: _ => seq('@', 'intended_targets'),

    directive_literal: _ => token(new RegExp(
      `${RAW_RUN}( +${RAW_RUN})*( *${RAW_OPEN_QUOTE})?|${RAW_OPEN_QUOTE}`,
    )),

    string_list: $ => seq('[', repeat(seq($.string, optional(','))), ']'),

    value_list: $ => seq('[', repeat(seq($._value, optional(','))), ']'),

    _value: $ => choice(
      $.size_literal,
      $.material_ref,
      prec(2, $.signal_ref),
      $.integer,
      $.decimal,
      $.boolean,
      $.string,
      $.identifier,
      $.value_list,
    ),

    integer: $ => /[0-9]+/,
    decimal: $ => /[0-9]+\.[0-9]+/,
    boolean: $ => choice('true', 'false'),

    string:  $ => /"[^"\r\n]*"/,

    identifier: $ => /[A-Za-z_][A-Za-z0-9_]*/,

    comment: $ => /#[^\r\n]*/,
  },
});
