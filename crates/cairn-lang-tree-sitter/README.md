# cairn-lang-tree-sitter

This crate's Rust API is in the [Internal tier](https://cairn.kage1020.com/spec/compatibility/#internal) and carries no promise: any release may change it.

tree-sitter grammar for the Cairn build description language. It gives editors syntax highlighting and structural selection without running the language server; diagnostics and completion come from [`cairn-lang-lsp`](../cairn-lang-lsp/README.md) instead.

- Rust: `use cairn_lang_tree_sitter::LANGUAGE;` — also exports `HIGHLIGHTS_QUERY`, `LOCALS_QUERY`, `INJECTIONS_QUERY`.
- Node: `require('tree-sitter-cairn')`.
- WASM: attached to each [GitHub Release](https://github.com/kage1020/Cairn/releases) as `tree-sitter-cairn.wasm`.

## Development

```bash
cd crates/cairn-lang-tree-sitter
pnpm install
pnpm run generate  # regenerate src/parser.c after grammar.js edits
pnpm test          # run the corpus and the highlight tests
cargo test -p cairn-lang-tree-sitter  # run Rust integration tests
```

Grammar edits without a matching `pnpm run generate` fail the `generate-check` job in [`.github/workflows/tree-sitter.yml`](../../.github/workflows/tree-sitter.yml).

## Corpus conventions

`tree-sitter test` strips field labels from the parsed tree whenever the expected S-expression has none, so most cases in `test/corpus/` stay terse and pin node shape only. Dropping a `field(...)` from `grammar.js` leaves that shape intact — which is why every rule that declares fields also has a case whose expected tree spells the labels out. Those cases carry `(field labels)` in their name, for example `def declaration (field labels)`:

```
(source_file
  (def_decl
    name: (identifier)
    args: (attribute_list
      (attribute key: (identifier) value: (size_literal (integer) (integer))))
    body: (struct_body
      ...)))
```

Labelling is all-or-nothing per case: one label anywhere in the expected tree makes the whole tree compare with labels, so a partially labelled case fails. When editing a `(field labels)` case, keep every label in place; when adding a `field(...)` to `grammar.js`, label one representative case for the new rule.

One case per rule is the rule of thumb, not the invariant. A rule that declares its fields separately in several `choice` branches needs one per branch, because the branches are indistinguishable once parsed: `directive` declares `name` and `arg` once per directive keyword, and `binary_expression` declares `lhs` and `rhs` once for `or` and once for `and`.

The `grammar-fields` rule of `cargo xtask lint` holds the ledger. It reads the `(node, field)` pairs out of the generated `src/node-types.json` and checks they are exactly the pairs labelled across the corpus. It needs no Node toolchain and names the offending pairs on failure: an unlabelled pair means a rule whose `field(...)` could be deleted unnoticed, a label with no matching declaration means that deletion already happened. Branch-level gaps are outside what it can see, which is why the paragraph above has to be followed by hand.

## License

Apache-2.0. See [LICENSE](../../LICENSE).
