# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial scaffold of the Rust project template.
- `Cargo.toml` with edition 2024, MSRV 1.85, workspace lints
  (`clippy::pedantic` + `clippy::nursery`).
- `rustfmt.toml`, `clippy.toml`, `deny.toml`, `.cargo/config.toml`,
  `rust-toolchain.toml` for tooling pinning.
- Sample library `src/` (`lib.rs`, `core.rs`) with `factorial(n)` and
  proper error types.
- CLI binary `src/main.rs` using `clap` with derive macros.
- `tests/integration_test.rs` — black-box CLI tests via `assert_cmd`.
- `tests/property_test.rs` — proptest property-based tests.
- `benches/factorial_bench.rs` — criterion microbenchmarks.
- `.pre-commit-config.yaml`: rustfmt, clippy, prettier, shellcheck, hygiene.
- `commitlint.config.js` + `.github/workflows/commitlint.yml` for
  Conventional Commits enforcement.
- `book.toml` + `docs/src/` powered by mdbook (narrative docs);
  `cargo doc` handles API reference.
- GitHub Actions: `ci.yml` (matrix stable+beta+MSRV across linux/macos/windows),
  `audit.yml` (cargo-audit), `docs.yml`, `commitlint.yml`. Dependabot config.
- Dev container with rustup-managed multi-channel Rust + cargo extensions.
- Community files: `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`,
  issue templates, PR template.
- `.editorconfig`, `.gitignore`, `.gitattributes`.
- `dummy_rust_dev.md` step-by-step rebuild tutorial.
- `rename.sh` one-shot project rename script.

[Unreleased]: https://github.com/your-org/myproject/compare/HEAD
