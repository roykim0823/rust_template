# Project layout

```
myproject/
├── .cargo/config.toml      cargo aliases (cargo lint, cargo coverage, ...)
├── .devcontainer/          dev container — rust + cargo extensions
├── .editorconfig           cross-editor whitespace baseline
├── .github/
│   ├── ISSUE_TEMPLATE/     bug_report.yml, feature_request.yml, config.yml
│   ├── PULL_REQUEST_TEMPLATE.md
│   ├── dependabot.yml
│   └── workflows/          ci.yml, audit.yml, docs.yml, commitlint.yml
├── .pre-commit-config.yaml hooks: rustfmt, clippy, prettier, shellcheck
├── benches/                criterion benchmarks
├── docs/src/               this mdbook
├── examples/               (add `cargo run --example <name>` examples here)
├── src/
│   ├── lib.rs              library root + public API re-exports
│   ├── main.rs             CLI binary (uses clap)
│   └── core.rs             actual domain code
├── tests/
│   ├── integration_test.rs cargo integration tests (assert_cmd)
│   └── property_test.rs    proptest property tests
├── Cargo.toml              project manifest + workspace lints
├── Cargo.lock              committed for binaries
├── book.toml               mdbook config
├── clippy.toml             clippy thresholds
├── commitlint.config.js    Conventional Commits rule set
├── deny.toml               cargo-deny config (advisories/licenses/bans/sources)
├── rust-toolchain.toml     pin toolchain version
└── rustfmt.toml            formatter style
```

## Why this layout

- **`src/lib.rs` + `src/main.rs`** — most binaries are also useful as
  libraries. Splitting them lets integration tests in `tests/` use the
  library API without spawning a subprocess.
- **`src/core.rs`** — keeps `lib.rs` thin and re-export-only. As your
  crate grows, swap `core.rs` for a `core/` directory with submodules.
- **`tests/`** — Cargo compiles each file in `tests/` as a separate
  crate, exercising your library exactly as a downstream consumer
  would. `#[cfg(test)] mod tests` inside `src/*` is for *unit* tests
  with access to private items.
- **`benches/`** — Cargo's bench-runner runs every file as its own
  crate. The `[[bench]] harness = false` in `Cargo.toml` opts out of
  libtest so criterion can install its custom runner.
