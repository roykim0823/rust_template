# Contributing

Thanks for your interest! This template aims to make new Rust projects
start with safe, modern defaults — every change should move that goal
forward without making the template harder to consume.

## Quick start

```bash
# 1. Install rust via rustup if you don't have it
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Build + test
cargo build
cargo test                              # unit + integration + doc tests
cargo bench                             # microbenchmarks (criterion)

# 3. Run the quality gate
cargo fmt --all -- --check              # formatting
cargo clippy --all-targets --all-features -- -D warnings    # lints
cargo test --workspace --all-features                       # tests
cargo doc --no-deps                     # docs build cleanly?
```

The `rust-toolchain.toml` file pins the toolchain version, so the first
`cargo` invocation auto-installs the right rustc.

Or — easier — install pre-commit and let it run on every commit:

```bash
uv tool install pre-commit         # or: brew install pre-commit
pre-commit install
pre-commit install --hook-type commit-msg
```

See [`.pre-commit-config.yaml`](.pre-commit-config.yaml) for the hooks
that get run.

## Useful cargo subcommands

Each is installed via `cargo install <name>`:

| Tool | Why |
| --- | --- |
| `cargo-nextest` | Faster, parallel test runner (`cargo nextest run`). |
| `cargo-llvm-cov` | Coverage reports (`cargo coverage` alias defined in `.cargo/config.toml`). |
| `cargo-audit` | RustSec CVE check against `Cargo.lock`. |
| `cargo-deny` | License/advisory/source policy enforcement (`cargo deny check`). |
| `cargo-machete` | Find unused dependencies. |
| `cargo-msrv` | Verify Minimum Supported Rust Version. |
| `cargo-watch` | Re-run command on file change. |

## Commit messages

This repo uses [Conventional Commits](https://www.conventionalcommits.org/):

```
<type>[optional scope]: <description>

[optional body]
[optional footer]
```

Common types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`, `ci`,
`build`, `perf`. Examples:

```
feat(core): add streaming Iterator implementation for factorial
fix(cli): handle negative numbers without clap parse error
docs: explain workspace lints in Cargo.toml
```

`commitlint` (run in CI via `.github/workflows/commitlint.yml`) will fail
on non-conforming PR titles.

## Pull request checklist

- [ ] Tests added or updated (`tests/`, `#[cfg(test)]` modules, or doctests).
- [ ] `cargo fmt --check` passes.
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes.
- [ ] `cargo test --workspace` passes.
- [ ] `cargo doc --no-deps` produces no warnings.
- [ ] If your change is user-visible, add a line to the `Unreleased`
  section of `CHANGELOG.md`.

## Reporting bugs

Please use the **Bug report** issue template. Include:

- Output of `rustc --version` and `cargo --version`.
- Your operating system.
- The full error output, in a fenced code block.

## Reporting security issues

See [`SECURITY.md`](SECURITY.md) — please do **not** open a public issue
for security vulnerabilities.

## Code of conduct

Participation in this project is governed by the
[Code of Conduct](CODE_OF_CONDUCT.md).
