---
name: verify
description: Run the checks Cairn's CI runs, before pushing a branch or opening a pull request.
---

# Verify a change

CI treats every warning as an error. Run the steps in order, fix the first one that fails, and
rerun from there.

```sh
export RUSTFLAGS="-D warnings"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked --no-fail-fast --all-targets -- --include-ignored
cargo test --workspace --locked --no-fail-fast --doc
cargo xtask lint
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked --all-features --document-private-items
git fetch origin canary
python3 .github/scripts/changelog.py check
python3 .github/scripts/changelog.py pr --base canary \
  --head-ref "$(git branch --show-current)" --author "$(git config user.name)" \
  --title "<the PR title>"
python3 -m unittest discover -s .github/scripts
```

While iterating on one crate, `-p <crate>` on clippy and test is enough. Run the whole list once
before pushing: most crates depend on `cairn-lang-core`, so a core change can break any of them.
`--all-targets` adds the benches, each run once as an untimed test, and leaves out the doctests,
which `--doc` runs. `-- --include-ignored` adds the tests marked `#[ignore]` as too slow for a plain
`cargo test`, such as the walk over every entry of the built-in Bedrock pack. `--no-fail-fast` runs
every test target after one fails, so a failure you know to be unrelated cannot hide one in a crate
that runs later.

`changelog.py pr` is the `Changelog` workflow's check. It reads what the branch has committed
since `origin/canary`, so run it once the change is committed, with the PR's own title, and `main`
for `canary` in a hotfix. `check` reads every fragment in the tree, as the release PR's fold does.

Add these when the change reaches them:

- `grammar.js`, `src/scanner.c`, the corpus or `queries/` in `crates/cairn-lang-tree-sitter/`, or
  `examples/cottage.crn`: in that crate's directory, `pnpm install`, `pnpm run generate` (the
  generated files must come out unchanged after you commit them), `pnpm test`, and
  `CAIRN_REQUIRE_TREE_SITTER_CLI=1 cargo test -p cairn-lang-tree-sitter`. Without that variable a
  missing `tree-sitter` CLI skips the comparison of `cottage.crn`'s highlighting with
  `tests/data/cottage.ansi`. When the highlighting changes on purpose, regenerate that file with
  `node_modules/.bin/tree-sitter highlight ../../examples/cottage.crn > tests/data/cottage.ansi`.
- `website/`: `pnpm install`, `pnpm run build:wasm`, `pnpm run check`, `pnpm test`,
  `pnpm run build` and `pnpm --dir worker run deploy --dry-run` in `website/`, then
  `cargo xtask lint --site website/dist site-parity` from the root.
- `cairn-lang-wasm`, or `cairn-lang-core`, `cairn-lang-nbt`, `cairn-lang-formats` or
  `cairn-lang-redstone`, which it is built from: CI's `WebAssembly` job. With the
  `wasm32-unknown-unknown` target and `wasm-pack` installed, run
  `sh website/scripts/build-wasm.sh`, which fails when the module outgrows its size budget,
  `cargo clippy -p cairn-lang-wasm --target wasm32-unknown-unknown --all-targets -- -D warnings`
  and `wasm-pack test --node crates/cairn-lang-wasm`.
- `editors/vscode/`: `pnpm install`, `pnpm run package` and `pnpm test` in `editors/vscode/`.
  `pnpm test` opens VS Code and skips on Windows. CI runs it on Linux only, as
  `xvfb-run -a pnpm test`, which is also how to run it without a display.
- `examples/`, `cairn-lang-core`, `cairn-lang-nbt`, `cairn-lang-formats` and its registry packs,
  `cairn-lang-redstone`, `cairn-lang-cli` or `Cargo.lock`: the `Minecraft` workflow's
  `Examples load in Minecraft Java` check loads every example's `.nbt` in the game at each shipped
  Java target. To run it, with Java 25 (or `--java <path>`) and network access to Mojang:
  `cargo build -p cairn-lang-cli`, then
  `python3 .github/scripts/minecraft_load.py --cairn ./target/debug/cairn`.
- `crates/cairn-lang-formats/registry-data/` or `.github/scripts/extract_registry.py`: the same
  workflow's `Registry tables match the game` check reruns the extraction. Run
  `python3 .github/scripts/extract_registry.py java --check --java <JDK 25>`, a JDK since it runs
  the conductor probe from its source, and
  `python3 .github/scripts/extract_registry.py bedrock --check --java <Java 25>`.
- A new dependency or a recently stabilised API: CI's `MSRV` job runs
  `cargo +<floor> check --workspace --locked --all-features`, where the floor is the `rust-version`
  in `Cargo.toml` with `.0` appended (`1.95` → `1.95.0`), since rustup reads `1.95` as the newest
  `1.95.x`.

## When a step fails

- **clippy**: change the code. Never add `#[allow]`; when a lint is wrong for one item, use
  `#[expect(lint, reason = "...")]` on that item.
- **insta snapshot**: read the `.snap.new` next to the old snapshot. Accept it (`cargo insta
  accept`, or rename it over the `.snap`) only when the new output is the behaviour you meant.
- **`cargo xtask lint`**: each finding names the file, line and rule, and
  `cargo xtask lint --list` says what each rule holds. Fix the file it names. Run a single rule
  with `cargo xtask lint <rule>`.
- **rustdoc**: usually a public doc linking to a private item, or an intra-doc path that no longer
  resolves.
- **No space left on device**: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0` roughly
  halves `target/`.
