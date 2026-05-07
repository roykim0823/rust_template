# rust_template

[![CI](https://github.com/your-org/myproject/actions/workflows/ci.yml/badge.svg)](https://github.com/your-org/myproject/actions/workflows/ci.yml)
[![Docs](https://github.com/your-org/myproject/actions/workflows/docs.yml/badge.svg)](https://your-org.github.io/myproject/)
[![Audit](https://github.com/your-org/myproject/actions/workflows/audit.yml/badge.svg)](https://github.com/your-org/myproject/actions/workflows/audit.yml)
[![codecov](https://codecov.io/gh/your-org/myproject/branch/main/graph/badge.svg)](https://codecov.io/gh/your-org/myproject)
[![Rust](https://img.shields.io/badge/rust-1.85%2B-orange)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

A modern Rust project template — fork it, replace `myproject` with your
real crate name, and start coding.

## At a glance

By default:

- 🦀 **Cargo** + **rustup**-pinned toolchain (`rust-toolchain.toml`)
- 🧹 **clippy** (pedantic + nursery groups) + **rustfmt** as CI gates
- 🧪 **cargo test** (unit + integration + doctest) + **proptest** (property)
- 📊 **criterion** for microbenchmarks (HTML reports)
- 📈 **cargo-llvm-cov** for branch coverage
- 🛡️ **cargo-audit** + **cargo-deny** for supply-chain checks
- 📚 **rustdoc** for API docs + **mdbook** for narrative docs (combined site)
- 🪝 **pre-commit** hooks for local hygiene
- ✍️ **Conventional Commits** enforced by commitlint
- ⚙️ GitHub Actions matrix: stable × beta × MSRV across Linux × macOS × Windows

> **Looking for a dev container?** This repo no longer ships its own.
> Use the shared
> [polyglot_devcontainer](https://github.com/your-org/polyglot_devcontainer)
> — drop its `Dockerfile` + `devcontainer.json` into a local
> `.devcontainer/` directory and you get every tool listed in
> [Prerequisites](#prerequisites) pre-installed.

## Prerequisites

Cargo + rustup is the only hard dependency. The cargo extensions are
optional but referenced by the CI workflows and the `cargo` aliases in
`.cargo/config.toml`.

### Required

| Tool | Minimum | Used for |
| --- | --- | --- |
| **rustup** | any recent | toolchain management |
| **Rust** | 1.85 (edition 2024) | compiler — `rust-toolchain.toml` auto-installs the right channel on first `cargo` invocation |

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

### Optional cargo extensions

Each is a single `cargo install <name> --locked` away.

| Tool | Used by |
| --- | --- |
| `cargo-nextest` | faster test runner (`cargo nextest run`) |
| `cargo-llvm-cov` | coverage (`cargo coverage` alias in `.cargo/config.toml`) |
| `cargo-audit` | RustSec CVE check (CI: `audit.yml`) |
| `cargo-deny` | license/source/advisory policy (CI: `ci.yml`'s `deny` job) |
| `cargo-machete` | find unused dependencies |
| `cargo-msrv` | verify Minimum Supported Rust Version |
| `cargo-watch`, `cargo-edit`, `cargo-outdated` | dev ergonomics |
| `mdbook` | build the narrative docs (`docs.yml` workflow) |

If you'd rather not install all this on the host, see the
[polyglot_devcontainer](https://github.com/your-org/polyglot_devcontainer)
repo — its image ships rustup + every cargo extension above
pre-installed, and works for the C++ and Python sibling templates too.

## Getting started

### Use the GitHub template

Click the green **Use this template** button at the top of the repo
to generate your own copy on GitHub. Then clone it and run the rename
script:

```bash
git clone https://github.com/<user>/<your_new_repo>.git
cd <your_new_repo>
./rename.sh my-cool-project       # rewrites Cargo.toml + use myproject:: → use my_cool_project::
```

### Or rename locally

```bash
./rename.sh my-cool-project
```

The script accepts kebab-case and snake_case names. It updates the
package name (`Cargo.toml`'s `[package].name`, kebab-case OK) and the
crate name (`[lib].name` / `[[bin]].name` / source code, always
underscored).

### Quick start

```bash
cargo build
cargo test                  # unit + integration + doc + property tests
cargo run -- 12             # → 12! = 479001600
cargo bench                 # → target/criterion/report/index.html
```

## Project layout

| Path | What it is |
| --- | --- |
| `Cargo.toml` | The single source of truth — package metadata, deps, workspace lints. |
| `Cargo.lock` | Committed for reproducibility. Remove if shipping as a library to crates.io. |
| `rust-toolchain.toml` | Pin the channel (default: `stable` + rustfmt/clippy/rust-src/rust-analyzer). |
| `rustfmt.toml` | Formatter configuration. |
| `clippy.toml` | Lint thresholds. The lint *selection* lives in `Cargo.toml`'s `[lints]` table. |
| `deny.toml` | cargo-deny: license allowlist + RustSec advisory checks + source policy. |
| `.cargo/config.toml` | Cargo aliases (`cargo lint`, `cargo coverage`, etc). |
| `src/lib.rs` | Library root — public API re-exports. |
| `src/main.rs` | Binary — CLI built with `clap`. |
| `src/core.rs` | The actual domain code. |
| `tests/` | Integration tests (`assert_cmd`) and proptest property tests. |
| `benches/` | Criterion microbenchmarks. |
| `docs/src/` | mdbook narrative docs (built + deployed by `docs.yml` workflow). |
| `book.toml` | mdbook config. |
| `.github/` | GitHub Actions (CI matrix, audit, docs, commitlint), dependabot, issue/PR templates. |
| `.editorconfig` | Cross-editor whitespace + encoding baseline. |
| `.pre-commit-config.yaml` | Pre-commit hooks — rustfmt, clippy, prettier, shellcheck, conventional-commits check. |
| `commitlint.config.js` | Conventional Commits rule set, enforced by `.github/workflows/commitlint.yml`. |
| `CHANGELOG.md` | [Keep a Changelog](https://keepachangelog.com/) format. |
| `CONTRIBUTING.md` / `CODE_OF_CONDUCT.md` / `SECURITY.md` | Community files. |
| `rename.sh` | One-shot rename — delete after first use. |
| `dummy_rust_dev.md` | Step-by-step tutorial: rebuild this template from an empty directory. |

## Daily commands

| Task | Command |
| --- | --- |
| Build | `cargo build` |
| Run all tests | `cargo test --workspace --all-features` |
| Faster runner | `cargo nextest run` |
| Lint | `cargo clippy --all-targets --all-features -- -D warnings` (or `cargo lint`) |
| Format | `cargo fmt --all` |
| Format check (CI) | `cargo fmt --all -- --check` |
| Coverage HTML | `cargo coverage` (alias → `cargo llvm-cov --html`) |
| Coverage LCOV (CI) | `cargo coverage-ci` |
| Bench | `cargo bench` |
| Bench (quick) | `cargo bench-quick` (alias) |
| Build API docs | `cargo doc --no-deps --open` |
| Build narrative docs | `mdbook serve` |
| CVE check | `cargo audit` |
| Policy check | `cargo deny check` |
| Find unused deps | `cargo machete` |
| Verify MSRV | `cargo msrv verify` |
| Run CLI | `cargo run -- 12` |

## Local hygiene with pre-commit

```bash
uv tool install pre-commit       # or: brew install pre-commit
pre-commit install
pre-commit install --hook-type commit-msg
```

After that, every `git commit` runs rustfmt, clippy, file-hygiene
hooks, prettier on Markdown/YAML/JSON, shellcheck on shell scripts,
and a Conventional Commits check on the commit message itself.

Force a full sweep with `pre-commit run --all-files`.

## Commit messages

This repo uses [Conventional Commits](https://www.conventionalcommits.org/):

```
feat(core): add streaming Iterator implementation for factorial
fix(cli): handle negative numbers without clap parse error
docs: explain workspace lints in Cargo.toml
```

The rule set is `commitlint.config.js`; CI enforces it via
`.github/workflows/commitlint.yml`.

## Configuration

Each tool has its own dedicated file (Rust unfortunately has more of
them than Python or C++):

| File | Configures |
| --- | --- |
| `Cargo.toml` `[package]` | Crate metadata, MSRV, edition. |
| `Cargo.toml` `[lints]` | Rust + clippy lint *selection* (warn/deny/allow). |
| `clippy.toml` | Clippy *thresholds* (e.g. `cognitive-complexity-threshold`). |
| `rustfmt.toml` | Formatter style. |
| `deny.toml` | cargo-deny advisories / licenses / bans / sources. |
| `rust-toolchain.toml` | Pinned rustup channel + components. |
| `.cargo/config.toml` | Build aliases + per-target rustflags. |
| `book.toml` | mdbook narrative docs. |

## More

- 📖 [Build the template from scratch (tutorial)](dummy_rust_dev.md)
- 📦 [Polyglot dev container (separate repo)](https://github.com/your-org/polyglot_devcontainer)
- 🤝 [Contributing guide](CONTRIBUTING.md)
- 🔐 [Security policy](SECURITY.md)
- 📜 [Changelog](CHANGELOG.md)

## License

[MIT](LICENSE) — replace the copyright holder with your name.
