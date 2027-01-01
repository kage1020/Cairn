---
name: syntax-change
description: Change Cairn's surface syntax (a keyword, member, directive, statement or literal) across the spec, core's parser, the tree-sitter grammar and the editors.
---

# Change the syntax

The language has two parsers: core's, which is the reference, and the tree-sitter grammar editors
use. A syntax change lands in both, in one pull request, after the spec says what the syntax is.

1. **Spec.** Write the syntax in `spec/syntax`, and any new refusal in `spec/lint` (see the
   `diagnostic-code` skill). Syntax a section already specifies may sit under a
   **Subject to change.** paragraph (`spec/compatibility` "Subject to change"): take it off what
   the change builds, in both languages, and, if the `.crn` syntax row is already Stable
   (`spec/compatibility` "Tier of each surface, by milestone"), say in the `added` changelog
   fragment that this syntax now is too. `cargo xtask lint subject-to-change` holds the two
   languages to the same flags.
2. **Core.** The lexer, parser and AST are `crates/cairn-lang-core/src/{lex,parse,ast}.rs`.
   Member keywords and their roles are `KNOWN_KEYWORDS` and `role_of` in
   `crates/cairn-lang-core/src/intent/keyword_table.rs`; the other words that open a body line
   (`logic`, `assert`, a part's `requires`), and the bodies and levels each stands in, are
   `NonMemberKeyword` in `ast.rs`, and the words after `assert` are `AssertKind` there. Add
   parser tests for both the accepted and the refused forms.
3. **tree-sitter.** In `crates/cairn-lang-tree-sitter`:
   - Edit `grammar.js` (indentation tokens live in `src/scanner.c`), then run `pnpm install` once
     and `pnpm run generate`. Commit the regenerated `src/parser.c`, `src/grammar.json` and
     `src/node-types.json`; never edit them by hand.
   - Add corpus cases under `test/corpus/` and run `pnpm test`. A new `field(...)` also needs a
     `(field labels)` case that spells the label out, or `cargo xtask lint grammar-fields` fails.
   - Add the new forms, accepted and refused, to the fixtures in `tests/parser_parity.rs`, which
     feeds each one to both parsers.
   - Update `queries/highlights.scm` when the new token should be highlighted, and the
     `tests/data/cottage.ansi` golden with it (the `verify` skill has the command);
     `cargo xtask lint logic-highlights` holds its logic primitives to core's library.
4. **Editors.** Add new keywords to `editors/vscode/syntaxes/cairn.tmLanguage.json`;
   `cargo xtask lint editor-keywords` holds its top-level and member keywords, the other words
   that open a body line, its `assert` words and its logic primitives to core's. The site's playground highlights with the
   same grammar, and `website/src/playground/highlight.test.ts` pins what it gives each kind of
   line. The LSP's completions read core's lists, so check
   `crates/cairn-lang-lsp/src/completion.rs` only for a new kind of line.
5. **Examples.** A new file under `examples/` changes the `SHIPPED_EXAMPLES` count that the
   example sweeps in core, formats, cli and tree-sitter assert; bump all four.
6. Run the `verify` skill, the tree-sitter steps included.
