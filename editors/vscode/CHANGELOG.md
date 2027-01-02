# Changelog — Cairn VS Code extension

Extension versions track the Cairn CLI CalVer tag (`YYYY.M.PATCH`). From 2026.12.0, every Cairn release ships one: the `.vsix` is attached to the GitHub release, and the same file is published to the Visual Studio Marketplace and Open VSX.

## 2027.1.0 — 2027-01-02

### Fixed

- The grammar highlights `logic`, `assert` and `requires` lines, the logic primitives and `assert` words on them, and the braces and keys of the `nbt={...}` compound an `edit` line sets.
- The grammar highlights both sides of a truth row alike, a don't-care `-` with the bits: `1- -> -` in full, where only the `1` was.
- Enter indents the line after one that opens a body (a `theme`, `def`, `site` or `struct` header, with or without a trailing `:` or comment, a `level`, `raw_repeat` or `@edition` line, and an `assert truth(...) {` line with a comment after its `{`) by two spaces, and a truth table's `}` outdents. `.crn` files indent with two spaces by default, as Cairn reads them.
- The grammar highlights the floor after `@requires` as it does on a part's `requires` line, and reads a `#` inside quotes on either as text.

## 2026.12.0 — 2026-12-02

### Added

- Initial release. Spawns `cairn-lsp` over stdio, wires up the LSP client for `.crn` documents, resolves the server binary from `cairn.serverPath` or `PATH`, and ships a minimal TextMate grammar (comments, directives, `@edition` guards, top-level and member keywords, material tokens, block ids, attribute keys, arrows, strings, coordinate triples, numbers and decimals, `nbt={...}` compounds). Requires VS Code 1.91 or newer. See the workspace root `CHANGELOG.md` for the full entry alongside the corresponding LSP-side changes.
- `cairn.edition` and `cairn.target` settings, which `cairn-lsp` reads as the edition and target to check diagnostics against, and the `cairn.setTarget` command, which the quick-fix for `E_VERSION_CAP` runs to set `cairn.target` to the lowest target a file's floors admit. The extension declares the command to the server under `experimental.commands` at `initialize`.
- **Cairn: Show Info** (`cairn.showInfo`) opens the active `.crn` file's `cairn info` report beside it, as `cairn-lsp`'s `cairn.info` command returns it.
- **Cairn: Diff Blocks** (`cairn.showDiffBlocks`) asks for a structure file and opens the `cairn diff-blocks` report comparing it with the active `.crn` file beside it, as `cairn-lsp`'s `cairn.diffBlocks` command returns it.
