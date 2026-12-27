#include "tree_sitter/parser.h"
#include "tree_sitter/array.h"

enum TokenType {
  INDENT,
  DEDENT,
  NEWLINE,
  FILE_START,
  SIZE_X,
  LINE_START,
  FILE_END,
  BIT_PATTERN,
  BIT,
  TABLE_START,
  TABLE_END,
  ROW_BREAK,
  TABLE_CUT,
  NO_BRACE,
  ERROR_SENTINEL,
};

// How to tell whether the scan stands at the start of a line. `get_column()` walks the row up to
// the scan, and a lone `\r` ends a line and no row, so a file of them is one row to walk.
enum LinePosition {
  // The line starts its row: column 0 is its start.
  ASK_COLUMN,
  // The line follows a lone `\r`, and no external token has been read on it.
  AT_LINE_START,
  // The same on a line that holds only a comment. The grammar's lexer reads the comment and leaves
  // no other trace here, so the scan is past the start once it stands at the line's end.
  AT_COMMENT_LINE_START,
  // The line follows a lone `\r`, and one has.
  PAST_LINE_START,
};

// The deepest `indent_stack` that `serialize()` fits in its buffer beside the other fields. An
// INDENT past it is refused, since a short `serialize()` would read back as no state at all.
#define MAX_INDENT_DEPTH                                            \
  ((TREE_SITTER_SERIALIZATION_BUFFER_SIZE - sizeof(uint16_t) * 2 -  \
    sizeof(uint8_t) * 4 - sizeof(uint16_t)) /                       \
   sizeof(uint16_t))

typedef struct {
  Array(uint16_t) indent_stack;
  // Dedents still owed by the current line, whose leading spaces are already behind the lexer.
  uint16_t pending_dedents;
  // A `LinePosition`.
  uint8_t line_position;
  // Caps a `repeat1($._newline)` at EOF to one zero-width NEWLINE; an EOF-path DEDENT resets it,
  // so each enclosing body gets its own.
  bool eof_newline_used;
  // Whether the statement has opened a truth table. Error recovery is offered every token anywhere,
  // so `valid_symbols` does not tell it.
  bool in_table;
  // The line breaks left before the table's next line, counted by one look ahead: a look at each
  // would take time quadratic in the blank and comment lines.
  uint16_t row_breaks;
  // The `{` inside the table that no `}` has closed yet.
  uint8_t stray_braces;
} Scanner;

static inline void advance(TSLexer *lexer) { lexer->advance(lexer, false); }
static inline void skip(TSLexer *lexer)    { lexer->advance(lexer, true); }

void *tree_sitter_cairn_external_scanner_create(void) {
  Scanner *s = ts_calloc(1, sizeof(Scanner));
  array_init(&s->indent_stack);
  array_push(&s->indent_stack, 0);
  s->pending_dedents = 0;
  s->line_position = ASK_COLUMN;
  s->eof_newline_used = false;
  s->in_table = false;
  s->row_breaks = 0;
  s->stray_braces = 0;
  return s;
}

void tree_sitter_cairn_external_scanner_destroy(void *payload) {
  Scanner *s = (Scanner *)payload;
  array_delete(&s->indent_stack);
  ts_free(s);
}

unsigned tree_sitter_cairn_external_scanner_serialize(void *payload, char *buffer) {
  Scanner *s = (Scanner *)payload;
  unsigned size = 0;
  uint16_t len = (uint16_t)s->indent_stack.size;
  if (size + sizeof(len) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
  memcpy(buffer + size, &len, sizeof(len));
  size += sizeof(len);
  for (uint32_t i = 0; i < s->indent_stack.size; i++) {
    uint16_t v = *array_get(&s->indent_stack, i);
    if (size + sizeof(v) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
    memcpy(buffer + size, &v, sizeof(v));
    size += sizeof(v);
  }
  if (size + sizeof(s->pending_dedents) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
  memcpy(buffer + size, &s->pending_dedents, sizeof(s->pending_dedents));
  size += sizeof(s->pending_dedents);
  if (size + sizeof(uint8_t) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
  memcpy(buffer + size, &s->line_position, sizeof(s->line_position));
  size += sizeof(s->line_position);
  if (size + sizeof(uint8_t) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
  uint8_t eof_flag = s->eof_newline_used ? 1 : 0;
  memcpy(buffer + size, &eof_flag, sizeof(eof_flag));
  size += sizeof(eof_flag);
  if (size + sizeof(uint8_t) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
  uint8_t in_table = s->in_table ? 1 : 0;
  memcpy(buffer + size, &in_table, sizeof(in_table));
  size += sizeof(in_table);
  if (size + sizeof(s->row_breaks) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
  memcpy(buffer + size, &s->row_breaks, sizeof(s->row_breaks));
  size += sizeof(s->row_breaks);
  if (size + sizeof(s->stray_braces) > TREE_SITTER_SERIALIZATION_BUFFER_SIZE) return 0;
  memcpy(buffer + size, &s->stray_braces, sizeof(s->stray_braces));
  size += sizeof(s->stray_braces);
  return size;
}

// The state `create()` starts in, for an empty or truncated buffer.
static void reset_to_sentinel(Scanner *s) {
  array_clear(&s->indent_stack);
  array_push(&s->indent_stack, 0);
  s->pending_dedents = 0;
  s->line_position = ASK_COLUMN;
  s->eof_newline_used = false;
  s->in_table = false;
  s->row_breaks = 0;
  s->stray_braces = 0;
}

void tree_sitter_cairn_external_scanner_deserialize(void *payload, const char *buffer, unsigned length) {
  Scanner *s = (Scanner *)payload;
  if (length == 0) {
    reset_to_sentinel(s);
    return;
  }
  array_clear(&s->indent_stack);
  s->pending_dedents = 0;
  s->line_position = ASK_COLUMN;
  s->eof_newline_used = false;
  s->in_table = false;
  s->row_breaks = 0;
  s->stray_braces = 0;
  unsigned offset = 0;
  uint16_t len;
  if (offset + sizeof(len) > length) {
    reset_to_sentinel(s);
    return;
  }
  memcpy(&len, buffer + offset, sizeof(len));
  offset += sizeof(len);
  for (uint16_t i = 0; i < len; i++) {
    uint16_t v;
    if (offset + sizeof(v) > length) {
      reset_to_sentinel(s);
      return;
    }
    memcpy(&v, buffer + offset, sizeof(v));
    offset += sizeof(v);
    array_push(&s->indent_stack, v);
  }
  // A corrupt `len == 0` would leave the stack empty, and every other function reads `array_back`.
  if (s->indent_stack.size == 0) {
    array_push(&s->indent_stack, 0);
  }
  if (offset + sizeof(s->pending_dedents) <= length) {
    memcpy(&s->pending_dedents, buffer + offset, sizeof(s->pending_dedents));
    offset += sizeof(s->pending_dedents);
  }
  if (offset + sizeof(s->line_position) <= length) {
    memcpy(&s->line_position, buffer + offset, sizeof(s->line_position));
    offset += sizeof(s->line_position);
  }
  if (offset + sizeof(uint8_t) <= length) {
    uint8_t eof_flag;
    memcpy(&eof_flag, buffer + offset, sizeof(eof_flag));
    offset += sizeof(eof_flag);
    s->eof_newline_used = eof_flag != 0;
  }
  if (offset + sizeof(uint8_t) <= length) {
    uint8_t in_table;
    memcpy(&in_table, buffer + offset, sizeof(in_table));
    offset += sizeof(in_table);
    s->in_table = in_table != 0;
  }
  if (offset + sizeof(s->row_breaks) <= length) {
    memcpy(&s->row_breaks, buffer + offset, sizeof(s->row_breaks));
    offset += sizeof(s->row_breaks);
  }
  if (offset + sizeof(s->stray_braces) <= length) {
    memcpy(&s->stray_braces, buffer + offset, sizeof(s->stray_braces));
    offset += sizeof(s->stray_braces);
  }
}

static bool at_line_break(TSLexer *lexer) {
  return lexer->lookahead == '\n' || lexer->lookahead == '\r' || lexer->eof(lexer);
}

static bool at_digit(TSLexer *lexer) {
  return lexer->lookahead >= '0' && lexer->lookahead <= '9';
}

static bool at_line_start(const Scanner *s, TSLexer *lexer) {
  switch (s->line_position) {
    case ASK_COLUMN: return lexer->get_column(lexer) == 0;
    case AT_LINE_START: return true;
    case AT_COMMENT_LINE_START: return !at_line_break(lexer);
    default: return false;
  }
}

// Closes one open level. Callers reach here only above the bottom `0` sentinel.
static bool emit_dedent(Scanner *s, TSLexer *lexer) {
  (void)array_pop(&s->indent_stack);
  if (s->pending_dedents > 0) s->pending_dedents--;
  lexer->result_symbol = DEDENT;
  return true;
}

// Consumes the line break at the lookahead, `\r\n` as one, and tells whether it is a lone `\r`.
static bool advance_line_break(TSLexer *lexer) {
  bool after_cr = lexer->lookahead == '\r';
  advance(lexer);
  if (!after_cr) return false;
  if (lexer->lookahead != '\n') return true;
  advance(lexer);
  return false;
}

// Consumes the line break at the lookahead and starts the next line there.
static void start_next_line(Scanner *s, TSLexer *lexer) {
  s->line_position = ASK_COLUMN;
  if (!advance_line_break(lexer)) return;
  lexer->mark_end(lexer);
  while (lexer->lookahead == ' ') advance(lexer);
  s->line_position = lexer->lookahead == '#' ? AT_COMMENT_LINE_START : AT_LINE_START;
}

static bool emit_newline(Scanner *s, TSLexer *lexer) {
  start_next_line(s, lexer);
  lexer->result_symbol = NEWLINE;
  return true;
}

// The NEWLINE of the line break at the lookahead, or of a last line that has none.
static bool emit_line_end(Scanner *s, TSLexer *lexer) {
  if (!lexer->eof(lexer)) return emit_newline(s, lexer);
  if (s->eof_newline_used) return false;
  s->eof_newline_used = true;
  lexer->result_symbol = NEWLINE;
  return true;
}

// The line breaks before the table's next line, past blank and comment lines, or 0 when the table
// has none. A line is the table's when core's `continues_a_truth_table` says so, and when spaces
// past the `assert` or a tab indent it, as no member line is.
static uint16_t breaks_to_the_next_row(const Scanner *s, TSLexer *lexer) {
  uint32_t breaks = 0;
  uint32_t spaces = 0;
  while (lexer->lookahead == '\n' || lexer->lookahead == '\r') {
    (void)advance_line_break(lexer);
    breaks++;
    spaces = 0;
    while (lexer->lookahead == ' ') {
      advance(lexer);
      spaces++;
    }
    if (lexer->lookahead == '#') {
      while (!at_line_break(lexer)) advance(lexer);
    }
  }
  if (lexer->eof(lexer)) return 0;
  switch (lexer->lookahead) {
    case '0': case '1': case '-': case ';': case '}': case '\t': break;
    default: if (spaces <= 2u * *array_back(&s->indent_stack)) return 0;
  }
  return breaks < UINT16_MAX ? (uint16_t)breaks : UINT16_MAX;
}

// At a line break inside a table, or the end of the file. An empty token comes first, a ROW_BREAK
// when the table goes on below and a TABLE_CUT when it does not, then a ROW_BREAK for each break.
static bool scan_table_break(Scanner *s, TSLexer *lexer) {
  if (s->row_breaks > 0) {
    start_next_line(s, lexer);
    s->row_breaks--;
    lexer->result_symbol = ROW_BREAK;
    return true;
  }
  lexer->mark_end(lexer);
  s->row_breaks = breaks_to_the_next_row(s, lexer);
  s->in_table = s->row_breaks > 0;
  if (!s->in_table) s->stray_braces = 0;
  lexer->result_symbol = s->in_table ? ROW_BREAK : TABLE_CUT;
  return true;
}

// A `{` inside the table, or the `}` that closes one, as a stray word of its own: as the grammar's
// own tokens, the `{` would open a table for a version and the `}` close this one.
static bool scan_stray_brace(Scanner *s, TSLexer *lexer) {
  if (lexer->lookahead == '{') {
    if (s->stray_braces < UINT8_MAX) s->stray_braces++;
  } else if (lexer->lookahead == '}' && s->stray_braces > 0) {
    s->stray_braces--;
  } else {
    return false;
  }
  advance(lexer);
  lexer->mark_end(lexer);
  lexer->result_symbol = ERROR_SENTINEL;
  return true;
}

// A word no row holds, as the one token no state takes: as the grammar's own token, a state
// before the table could take it, and a version would leave the table through it. It ends before
// a `-`, so a row can go on at its arrow. `begun` says the word starts behind the lookahead.
static bool scan_stray_word(Scanner *s, TSLexer *lexer, bool begun) {
  if (!begun && scan_stray_brace(s, lexer)) return true;
  while (!at_line_break(lexer)) {
    int32_t c = lexer->lookahead;
    if (c == ' ' || c == '\t' || c == ';' || c == '{' || c == '}' || c == '#' || c == '-') break;
    advance(lexer);
    begun = true;
    if (c != '"') continue;
    // A string holds any of those, up to its closing quote or the line's end.
    while (!at_line_break(lexer) && lexer->lookahead != '"') advance(lexer);
    if (!at_line_break(lexer)) advance(lexer);
  }
  if (!begun) return false;
  lexer->mark_end(lexer);
  lexer->result_symbol = ERROR_SENTINEL;
  return true;
}

// Consumes the run of `0`, `1` and `-` at the lookahead, marks its end and returns its length. An
// arrow's `-` is not of the run: it is left behind the lookahead, and `*arrow` says so.
static uint32_t scan_bits(TSLexer *lexer, bool *arrow) {
  uint32_t bits = 0;
  *arrow = false;
  for (;;) {
    if (lexer->lookahead == '-') {
      advance(lexer);
      if (lexer->lookahead == '>') {
        *arrow = true;
        return bits;
      }
    } else if (lexer->lookahead == '0' || lexer->lookahead == '1') {
      advance(lexer);
    } else {
      return bits;
    }
    bits++;
    lexer->mark_end(lexer);
  }
}

// Whether the one bit before the lookahead is a row's output: its row ends here, or the next
// row's inputs start. Before an arrow or a stray word it is a row's inputs. A `-` is read past
// to tell an arrow, so the bit's end is marked before this is asked.
static bool at_output_end(const Scanner *s, TSLexer *lexer) {
  switch (lexer->lookahead) {
    case ';': case '#': case '0': case '1': return true;
    case '}': return s->stray_braces == 0;
    case '-': advance(lexer); return lexer->lookahead != '>';
    default: return at_line_break(lexer);
  }
}

// A table's token for error recovery, which offers every token at once and so does not say where
// in a row the scan stands. Bits are a row's inputs, or its output when `at_output_end`. An
// arrow, an output's `-`, a `;` and the table's `}` are the grammar's own, and the rest is stray.
static bool scan_table_recovery(Scanner *s, TSLexer *lexer) {
  bool dont_care = lexer->lookahead == '-';
  bool arrow;
  uint32_t bits = scan_bits(lexer, &arrow);
  if (bits == 0) return !arrow && scan_stray_word(s, lexer, false);
  if (bits == 1 && !arrow) {
    // Core's `scan_number` reads `12` as one integer.
    if (at_digit(lexer)) return scan_stray_word(s, lexer, true);
    while (lexer->lookahead == ' ') advance(lexer);
    if (at_output_end(s, lexer)) {
      if (dont_care) return false;
      lexer->result_symbol = BIT;
      return true;
    }
  }
  lexer->result_symbol = BIT_PATTERN;
  return true;
}

static bool scan_token(Scanner *s, TSLexer *lexer, const bool *valid_symbols) {
  // Error recovery offers every external token at once, `_error_sentinel` among them. A table's
  // tokens and a body line's break are answered, so the line's error ends there; at the top level
  // the break would fold every declaration above into the error.
  if (valid_symbols[ERROR_SENTINEL]) {
    if (s->indent_stack.size <= 1) return false;
    while (lexer->lookahead == ' ') skip(lexer);
    if (s->in_table) {
      return at_line_break(lexer) ? scan_table_break(s, lexer) : scan_table_recovery(s, lexer);
    }
    if (lexer->lookahead != '\n' && lexer->lookahead != '\r') return false;
    return emit_newline(s, lexer);
  }

  // The `x` of `9x7`: `word` would lex `x7` as an identifier. Taken before any space is skipped,
  // and only with a digit behind it, as core's `scan_number` reads a size; returning false after
  // the `advance()` rewinds it.
  if (valid_symbols[SIZE_X] && lexer->lookahead == 'x') {
    advance(lexer);
    if (lexer->lookahead < '0' || lexer->lookahead > '9') return false;
    lexer->result_symbol = SIZE_X;
    return true;
  }

  if (valid_symbols[TABLE_START] || valid_symbols[TABLE_END]) {
    s->in_table = valid_symbols[TABLE_START];
    s->row_breaks = 0;
    s->stray_braces = 0;
    lexer->result_symbol = s->in_table ? TABLE_START : TABLE_END;
    return true;
  }

  // Behind a TABLE_CUT. The line's end is no token this state takes, and recovery puts the missing `}`
  // in front of it.
  if (valid_symbols[NO_BRACE]) return emit_line_end(s, lexer);

  // Between rows a break leaves no indentation behind: the next line's spaces are skipped below
  // like any others, so no INDENT or DEDENT is measured inside a table.
  if (valid_symbols[TABLE_CUT]) {
    while (lexer->lookahead == ' ') skip(lexer);
    if (at_line_break(lexer)) {
      return s->in_table && scan_table_break(s, lexer) && valid_symbols[lexer->result_symbol];
    }
  }

  // A truth row's inputs, external so `mark_end` can stop before a `-` that is the arrow's. Spaces
  // are skipped and tabs are not, as core refuses a tab.
  if (valid_symbols[BIT_PATTERN]) {
    while (lexer->lookahead == ' ') skip(lexer);
    bool arrow;
    if (scan_bits(lexer, &arrow) > 0) {
      lexer->result_symbol = BIT_PATTERN;
      return true;
    }
    // An arrow with no inputs before it has its `-` behind the lookahead.
    return scan_stray_word(s, lexer, arrow);
  }

  // A truth row's output: one `0` or `1` with no digit of any kind behind it, since core's
  // `scan_number` reads `12` as one integer. A `-` is the grammar's own token, an arrow's too.
  if (valid_symbols[BIT]) {
    while (lexer->lookahead == ' ') skip(lexer);
    if (lexer->lookahead == '0' || lexer->lookahead == '1') {
      advance(lexer);
      if (at_digit(lexer)) return scan_stray_word(s, lexer, true);
      lexer->result_symbol = BIT;
      return true;
    }
    return lexer->lookahead != '-' && scan_stray_word(s, lexer, false);
  }

  // Behind a row's inputs, where the arrow is the grammar's own token.
  if (valid_symbols[TABLE_CUT]) {
    if (lexer->lookahead != '-') return scan_stray_word(s, lexer, false);
    advance(lexer);
    return lexer->lookahead != '>' && scan_stray_word(s, lexer, true);
  }

  // The blank and comment lines a file opens with, which no line break precedes. An indented first
  // content line is refused, as core refuses it.
  if (valid_symbols[FILE_START]) {
    for (;;) {
      uint32_t spaces = 0;
      while (lexer->lookahead == ' ') {
        spaces++;
        skip(lexer);
      }
      if (lexer->lookahead == '#') {
        while (!at_line_break(lexer)) skip(lexer);
      }
      if (lexer->lookahead == '\n' || lexer->lookahead == '\r') {
        if (lexer->lookahead == '\r') { skip(lexer); if (lexer->lookahead == '\n') skip(lexer); }
        else { skip(lexer); }
        continue;
      }
      // A file of nothing but spaces holds no line to indent.
      if (lexer->eof(lexer)) break;
      if (spaces > 0) return false;
      break;
    }
    s->line_position = lexer->get_column(lexer) == 0 ? ASK_COLUMN : AT_LINE_START;
    lexer->result_symbol = FILE_START;
    return true;
  }

  // Drained first: these are zero-width, and no later branch can recover the count.
  if (s->pending_dedents > 0 && valid_symbols[DEDENT]) {
    if (s->indent_stack.size > 1) return emit_dedent(s, lexer);
    s->pending_dedents = 0;
  }

  // At a line start the run below is indentation, elsewhere a separator. Asked before `skip()` moves
  // the column, and only where a layout token could stand, so a long line is not walked per token.
  bool layout = valid_symbols[INDENT] || valid_symbols[DEDENT] || valid_symbols[LINE_START];
  bool line_start = layout && at_line_start(s, lexer);

  // Read here so a line ending in spaces still reaches the EOF and NEWLINE branches.
  uint32_t spaces = 0;
  while (lexer->lookahead == ' ') {
    skip(lexer);
    spaces++;
  }

  // At EOF: the last line's missing NEWLINE, as core's `scan_line_body` emits one, then the
  // DEDENTs, then FILE_END.
  if (lexer->eof(lexer)) {
    if (valid_symbols[NEWLINE] && !s->eof_newline_used) {
      s->eof_newline_used = true;
      lexer->result_symbol = NEWLINE;
      return true;
    }
    if (valid_symbols[DEDENT] && s->indent_stack.size > 1) {
      s->eof_newline_used = false;
      return emit_dedent(s, lexer);
    }
    if (valid_symbols[FILE_END]) {
      lexer->result_symbol = FILE_END;
      return true;
    }
    return false;
  }

  // Consumes the break and nothing else: the layout section below refuses a bad indent on the
  // next line, so the error lands on that row.
  if (valid_symbols[NEWLINE] && (lexer->lookahead == '\n' || lexer->lookahead == '\r')) {
    return emit_newline(s, lexer);
  }

  // Mid-line, a construct follows the INDENT or DEDENT that measured its line. Sound only while
  // `grammar.js` writes `_line_start` directly in front of a construct and nowhere else.
  if (valid_symbols[LINE_START] && !line_start) {
    lexer->result_symbol = LINE_START;
    return true;
  }

  if (!line_start) return false;

  // A comment crossed below becomes no node, so it is left alone wherever a NEWLINE can follow it.
  if (lexer->lookahead == '#' && valid_symbols[NEWLINE]) return false;

  // Crosses blank and comment-only lines to the next line's level. `spaces` is counted, not read
  // off `get_column()`, which a lone `\r` does not restart.
  for (;;) {
    if (lexer->lookahead == '#') {
      while (!at_line_break(lexer)) skip(lexer);
    }
    if (lexer->lookahead == '\n' || lexer->lookahead == '\r') {
      if (lexer->lookahead == '\r') { skip(lexer); if (lexer->lookahead == '\n') skip(lexer); }
      else { skip(lexer); }
      spaces = 0;
      while (lexer->lookahead == ' ') { skip(lexer); spaces++; }
      continue;
    }
    break;
  }

  // EOF behind crossed layout. A comment crossed on the way is lost from the tree, since declining
  // would refuse files core accepts; `test/corpus/comments.txt` pins those trees.
  if (lexer->eof(lexer)) {
    if (valid_symbols[DEDENT] && s->indent_stack.size > 1) {
      s->eof_newline_used = false;
      return emit_dedent(s, lexer);
    }
    if (valid_symbols[FILE_END]) {
      lexer->result_symbol = FILE_END;
      return true;
    }
    return false;
  }

  // A comment-only line carries no indentation verdict.
  if (lexer->lookahead == '#') return false;

  // A tab is refused, not read as level 0, which would close bodies the file never closed.
  if (lexer->lookahead == '\t') return false;

  if (spaces & 1u) return false; // odd indent, let LR surface an ERROR
  uint16_t current = *array_back(&s->indent_stack);
  // Compared before narrowing: 131072 spaces would wrap to level 0.
  if (spaces / 2 > (uint32_t)current + 1) return false;
  uint16_t level = (uint16_t)(spaces / 2);

  if (level > current) {
    if (!valid_symbols[INDENT]) return false;
    if (s->indent_stack.size >= MAX_INDENT_DEPTH) return false;
    array_push(&s->indent_stack, level);
    lexer->result_symbol = INDENT;
    return true;
  }

  if (level < current) {
    if (!valid_symbols[DEDENT]) return false;
    // Levels rise one at a time, so the stack holds every level in between.
    s->pending_dedents = (uint16_t)(current - level);
    return emit_dedent(s, lexer);
  }

  if (valid_symbols[LINE_START]) {
    lexer->result_symbol = LINE_START;
    return true;
  }

  return false;
}

bool tree_sitter_cairn_external_scanner_scan(void *payload, TSLexer *lexer, const bool *valid_symbols) {
  Scanner *s = (Scanner *)payload;
  if (!scan_token(s, lexer, valid_symbols)) return false;
  bool starts_a_line = lexer->result_symbol == NEWLINE || lexer->result_symbol == ROW_BREAK ||
                       lexer->result_symbol == FILE_START;
  if (!starts_a_line && s->line_position != ASK_COLUMN) s->line_position = PAST_LINE_START;
  return true;
}
