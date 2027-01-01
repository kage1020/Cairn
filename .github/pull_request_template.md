<!--
PR title MUST be a Conventional Commits line. The title becomes the squash-merge
commit message on `canary` and is parsed by release-plz to decide patch releases.
A hotfix lands on `main` as a merge commit, so its own commits must be such lines too.

  feat(core): add lexer
  fix(formats): correct big-endian NBT length
  docs(spec): clarify blockstate "`waterlogged`" derivation order
  feat(redstone)!: rewrite tick simulator       (breaking — see compatibility "How a break is communicated")
  build(deps): bump tower to 0.5
  refactor(nbt): split codec into modules
  ci: add windows-11-arm to publish matrix

Types that make a patch release due:   feat, fix, perf, refactor, build
Types that do NOT:                     docs, test, ci, chore, style

See CONTRIBUTING.md for the full convention.
-->

## Summary

<!-- One paragraph: what does this change, and why? -->

## Linked issues / spec sections

<!-- e.g. closes #123, refs spec/blockstate "`waterlogged`", refs roadmap 2026.10.0 -->

## Test plan

<!-- How was this verified? cargo test? manual run? n/a for docs-only? -->

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace --locked --no-fail-fast --all-targets -- --include-ignored`
- [ ] `cargo test --workspace --locked --no-fail-fast --doc`
- [ ] `cargo xtask lint`
- [ ] `cargo doc --workspace --no-deps --locked --all-features`, with and without `--document-private-items`, with `RUSTDOCFLAGS=-D warnings`
- [ ] (if docs) `pnpm build` in `website/`

## Compatibility

<!--
If this touches a Stable surface (see spec/compatibility):
  - Did you add a `W_DEPRECATED` warning for the previous release? (link the PR)
  - Did you add a `changelog.d/<slug>.deprecations.md` / `.breaking.md` fragment accordingly?
If this is `feat!:` / `fix!:` etc., explain the migration path. A `!` title and a
`changelog.d/<slug>.breaking.md` fragment come together: one without the other is
incomplete, and the `Changelog` check reports it (changelog.d/README.md). Do not edit
CHANGELOG.md itself.
Delete this section if the change is purely internal.
-->
