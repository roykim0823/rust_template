# Dummy Rust Dev — Build `rust_template` from Scratch

A step-by-step tutorial: starting from an empty directory, recreate this
project one file at a time. Each step explains *what* you're adding and
*why*.

You'll end up with the same repository you're reading from — but the
goal is to understand every piece, not to copy it.

## Step index

1. [Dev container](#step-1--the-dev-container)
2. [Cargo + first `Cargo.toml`](#step-2--cargo--first-cargotoml)
3. [Git basics](#step-3--git-basics) — `.gitignore`, `.gitattributes`, `.editorconfig`
4. [Source layout](#step-4--source-layout) — `lib.rs` + `main.rs` + `core.rs`
5. [CLI entry point with `clap`](#step-5--cli-entry-point-with-clap)
6. [Lint + format with `clippy` + `rustfmt`](#step-6--lint--format)
7. [Workspace lints (`[lints]` table)](#step-7--workspace-lints)
8. [Unit tests, integration tests, doctests](#step-8--unit-tests-integration-tests-doctests)
9. [Property-based tests with `proptest`](#step-9--property-based-tests-with-proptest)
10. [Microbenchmarks with `criterion`](#step-10--microbenchmarks-with-criterion)
11. [Coverage with `cargo-llvm-cov`](#step-11--coverage-with-cargo-llvm-cov)
12. [Supply-chain: `cargo-audit` + `cargo-deny`](#step-12--supply-chain-cargo-audit--cargo-deny)
13. [API docs (`cargo doc`) + narrative docs (`mdbook`)](#step-13--api-docs--narrative-docs)
14. [GitHub Actions CI](#step-14--github-actions-ci)
15. [Pre-commit hooks](#step-15--pre-commit-hooks)
16. [Conventional Commits + commitlint](#step-16--conventional-commits--commitlint)
17. [Community files](#step-17--community-files)
18. [Final polish + rename script](#step-18--final-polish--rename-script)

---

## Prerequisites

- **Docker Desktop** (or any Docker engine — Linux native, OrbStack on macOS)
- **VS Code** with the [Dev Containers](https://marketplace.visualstudio.com/items?itemName=ms-vscode-remote.remote-containers) extension installed
- **Git** and a terminal
- Basic familiarity with Rust and the command line

> **Why we start with the container, not Rust code.** The Rust ecosystem
> is unusually unified — `rustup` + `cargo` cover toolchain + build +
> deps + test + bench + doc — but you still benefit from pinning the
> *exact* `rustc` version inside Docker so contributors don't accidentally
> depend on a stable feature their MSRV doesn't have.

---

## Step 1 — The dev container

> **Heads up.** The dev container has been **extracted out of this repo**
> into [polyglot_devcontainer](https://github.com/your-org/polyglot_devcontainer)
> so the same image can be reused by sibling templates (C++, Python)
> without duplication. If you just want to *use* it, drop its `Dockerfile`
> + `devcontainer.json` into your project's `.devcontainer/` directory
> and skip the rest of this step. The walk-through below is preserved
> as educational content — useful if you want to recreate or fork the
> dev container.

**Goal**: a reproducible Linux environment with Rust 1.85+ and all the
common cargo extensions pre-installed.

**Files added**

| File | Purpose |
| --- | --- |
| `.devcontainer/Dockerfile` | Image recipe — based on `mcr.microsoft.com/devcontainers/rust:1-bookworm`. Adds Node.js (commitlint), graphviz, shellcheck, lld + mold (faster linkers), and a curated set of cargo extensions. |
| `.devcontainer/devcontainer.json` | VS Code wiring — extensions (rust-analyzer, even-better-toml, lldb, crates), settings (`rust-analyzer.check.command = "clippy"`), `postCreateCommand: cargo check`. |
| `.devcontainer/.dockerignore` | Excludes `target/`, build artefacts. |

The image installs these cargo extensions out of the box:
`cargo-nextest`, `cargo-llvm-cov`, `cargo-audit`, `cargo-deny`,
`cargo-machete`, `cargo-msrv`, `cargo-watch`, `cargo-edit`,
`cargo-outdated`, `mdbook`. Each maps to a step later in this tutorial.

> **Next**: a working `Cargo.toml`.

---

## Step 2 — Cargo + first `Cargo.toml`

**Goal**: the smallest `Cargo.toml` that compiles, plus
`rust-toolchain.toml` so cargo auto-installs the right rustc.

### 2a. `rust-toolchain.toml`

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy", "rust-src", "rust-analyzer"]
profile = "default"
```

When this file exists, the *first* `cargo` invocation auto-installs the
named channel through rustup. No more "works on my 1.81 but not on
your 1.85". For a library crate with an MSRV, change `channel` to a
specific version like `"1.85"`.

### 2b. `Cargo.toml`

```toml
[package]
name = "myproject"
version = "0.1.0"
edition = "2024"
rust-version = "1.85"
description = "A Rust project template with modern tooling."
license = "MIT"
readme = "README.md"

[lib]
name = "myproject"
path = "src/lib.rs"

[[bin]]
name = "myproject"
path = "src/main.rs"

[dependencies]
clap = { version = "4.5", features = ["derive"] }

[dev-dependencies]
assert_cmd = "2.0"
predicates = "3.1"
proptest = "1.5"
criterion = { version = "0.5", features = ["html_reports"] }

[[bench]]
name = "factorial_bench"
harness = false   # opt out of libtest so criterion can install its runner
```

`edition = "2024"` and `rust-version = "1.85"` together require Rust
1.85+. Edition 2024 turns on a few quality-of-life lints by default
(reserved keywords, lifetime captures); a contributor on older Rust
will get a clear error rather than a silent miscompile.

### 2c. Try it

```bash
mkdir -p src && echo 'fn main() { println!("hello"); }' > src/main.rs
cargo run    # → hello
```

> **Next**: git hygiene baseline.

---

## Step 3 — Git basics

**Goal**: keep `target/` out of git, normalise line endings, share a
basic editor config.

### 3a. `.gitignore`

The interesting non-obvious entries:

```gitignore
/target/                  # cargo's build output (~hundreds of MB; never commit)
*.profraw / *.profdata    # llvm coverage instrumentation
coverage.lcov             # coverage exports
docs/book/                # mdbook output

# Cargo.lock — commit for binaries (deployment reproducibility),
# omit for libraries (downstream resolves their own).
# This template defaults to "binary" — uncomment to flip.
# Cargo.lock
```

### 3b. `.gitattributes`

```
* text=auto eol=lf
*.rs text eol=lf
*.bat text eol=crlf
```

### 3c. `.editorconfig`

```ini
root = true

[*]
charset = utf-8
end_of_line = lf
insert_final_newline = true
trim_trailing_whitespace = true
indent_style = space
indent_size = 4

[*.rs]
max_line_length = 100   # matches rustfmt.toml's max_width

[*.toml]
indent_size = 2
```

`.editorconfig` enforces basic whitespace + indent in every editor;
`rustfmt` handles deep style for `.rs` files only. Both — they're
complementary.

> **Next**: lay out the source tree.

---

## Step 4 — Source layout

**Goal**: `src/lib.rs` (library root) + `src/main.rs` (binary) + `src/core.rs`
(actual code). Why split the binary from the library? Integration tests
in `tests/` link against the **library**, so anything you want to test
needs to live there. The binary just calls into it.

### 4a. `src/core.rs` — the actual code

```rust
//! Sample domain code — replace with your real library.

use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactorialError {
    Negative(i64),
    Overflow(u32),
}

impl fmt::Display for FactorialError { /* ... */ }
impl Error for FactorialError {}

pub fn factorial(n: i64) -> Result<u128, FactorialError> {
    if n < 0 {
        return Err(FactorialError::Negative(n));
    }
    let n = u32::try_from(n).map_err(|_| FactorialError::Overflow(u32::MAX))?;
    (1..=u128::from(n))
        .try_fold(1u128, u128::checked_mul)
        .ok_or(FactorialError::Overflow(n))
}
```

Key Rust idioms here:
- **`Result<u128, FactorialError>`** — errors are values, not exceptions.
- **`#[derive(Debug, Clone, PartialEq, Eq)]`** — auto-implements traits.
- **`try_fold(1u128, u128::checked_mul)`** — pass the method as a
  function pointer; clippy specifically prefers this over a closure.
- **`ok_or`** — convert `Option<T>` to `Result<T, E>`.

### 4b. `src/lib.rs` — re-export the public API

```rust
//! `myproject` — a Rust project template.

pub mod core;

pub use crate::core::{FactorialError, factorial};
```

Keeping `lib.rs` thin and re-export-only is a common convention. As the
crate grows, swap `core.rs` for a `core/` directory with submodules.

### 4c. Try it

```bash
cargo build
cargo test
```

> **Next**: a CLI entry point.

---

## Step 5 — CLI entry point with `clap`

**Goal**: `cargo run -- 12` prints `12! = 479001600`. Use `clap`'s
derive macros so we don't hand-roll arg parsing.

### 5a. `src/main.rs`

```rust
use std::process::ExitCode;
use clap::Parser;
use myproject::factorial;

#[derive(Parser, Debug)]
#[command(version, about, allow_negative_numbers = true)]
struct Args {
    /// Compute factorial of N.
    #[arg(default_value_t = 10)]
    n: i64,
}

fn main() -> ExitCode {
    let args = Args::parse();
    match factorial(args.n) {
        Ok(result) => { println!("{}! = {}", args.n, result); ExitCode::SUCCESS }
        Err(err)   => { eprintln!("error: {err}");           ExitCode::from(2) }
    }
}
```

`allow_negative_numbers = true` is critical — without it, clap
interprets `-3` as an unknown flag rather than a negative number value.

`fn main() -> ExitCode` is the modern way to set the process exit code
without `std::process::exit` (which skips destructors).

### 5b. Try it

```bash
cargo run -- 5     # → 5! = 120
cargo run -- -3    # → error: factorial is undefined for negative integers: -3
                   #   (exit code 2)
cargo run -- --version
```

> **Next**: lint + format.

---

## Step 6 — Lint + format

**Goal**: every push runs `rustfmt` (formatting) and `clippy` (linting)
— both ship with rustup, no extra installs.

### 6a. `rustfmt.toml`

```toml
edition = "2024"
max_width = 100
reorder_imports = true
reorder_modules = true
newline_style = "Unix"
fn_params_layout = "Tall"
hard_tabs = false
tab_spaces = 4
```

Most options are stable. A handful (`brace_style`, `wrap_comments`,
`format_strings`) are nightly-only — leave them commented out so users
on stable don't get warnings.

### 6b. `clippy.toml`

```toml
cognitive-complexity-threshold = 25
too-many-arguments-threshold = 7
type-complexity-threshold = 250
msrv = "1.85"
doc-valid-idents = ["GitHub", "OAuth"]
```

This file holds *threshold values* for individual lints; the
*selection* (warn/deny/allow per lint) lives in `Cargo.toml` (see Step 7).

### 6c. Try it

```bash
cargo fmt           # apply formatting
cargo fmt --check   # CI-mode: fail on diff

cargo clippy --all-targets --all-features -- -D warnings
```

`-D warnings` promotes every clippy warning to an error.

> **Next**: workspace-level lint configuration.

---

## Step 7 — Workspace lints

**Goal**: declare the lint *policy* in `Cargo.toml` so it applies to
every build, every CI run, and every IDE check (rust-analyzer reads it
automatically).

```toml
[lints.rust]
unsafe_code = "forbid"
missing_docs = "warn"
rust_2018_idioms = { level = "warn", priority = -1 }
unreachable_pub = "warn"
unused_must_use = "deny"

[lints.clippy]
pedantic = { level = "warn", priority = -1 }
nursery = { level = "warn", priority = -1 }
# Selectively allow rules that fire often without much value:
module_name_repetitions = "allow"
must_use_candidate = "allow"
missing_errors_doc = "allow"
missing_panics_doc = "allow"
```

`priority = -1` lets the group warning be overridden by individual
allow/deny entries below it.

`pedantic` + `nursery` are *opinionated* lint groups — pedantic
catches "definitely-improvable" patterns; nursery is bleeding-edge
lints still being refined. Together they catch a lot of small wins,
but you'll need a few `#[allow(...)]` pragmas at call sites.

> **Next**: testing.

---

## Step 8 — Unit tests, integration tests, doctests

Cargo recognises **three** kinds of tests; you usually want all three.

### 8a. Unit tests — inside `src/core.rs`

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_values() {
        assert_eq!(factorial(5), Ok(120));
    }

    #[test]
    fn negative_returns_error() {
        assert_eq!(factorial(-1), Err(FactorialError::Negative(-1)));
    }
}
```

`#[cfg(test)]` means the module is only compiled for `cargo test`,
not in `cargo build`. Inside, you have access to private items
(`use super::*` brings them in).

### 8b. Integration tests — `tests/integration_test.rs`

Compiled as a separate crate that links against your **library**:

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn cli_default_argument_prints_3628800() {
    Command::cargo_bin("myproject")
        .unwrap()
        .assert()
        .success()
        .stdout(predicate::str::contains("10! = 3628800"));
}
```

`assert_cmd` finds the binary cargo just built and runs it. This is
the "blackbox" test surface — same code paths a downstream user would
hit.

### 8c. Doctests — examples inside doc comments

```rust
/// Returns ``n!`` as a [`u128`].
///
/// # Examples
///
/// ```
/// use myproject::factorial;
///
/// assert_eq!(factorial(5), Ok(120));
/// ```
pub fn factorial(n: i64) -> Result<u128, FactorialError> { /* ... */ }
```

Cargo extracts these and runs them as tests. Twin benefit: every
example in your docs is *guaranteed* to compile and pass.

### 8d. Try it

```bash
cargo test                     # runs all three
cargo test --doc              # only doctests
cargo nextest run             # faster, parallel runner (if installed)
```

> **Next**: property-based tests.

---

## Step 9 — Property-based tests with `proptest`

Hypothesis (Python) and QuickCheck (Haskell) for Rust:

```rust
use proptest::prelude::*;
use myproject::factorial;

proptest! {
    #[test]
    fn factorial_recurrence(n in 1i64..=20) {
        let lhs = factorial(n).unwrap();
        let rhs = u128::try_from(n).unwrap() * factorial(n - 1).unwrap();
        prop_assert_eq!(lhs, rhs);
    }

    #[test]
    fn negatives_always_error(n in i64::MIN..0) {
        prop_assert!(factorial(n).is_err());
    }
}
```

Each `proptest!` block runs 256 random inputs (default), automatically
shrinking any failure to the smallest counter-example. The `1i64..=20`
strategy is `proptest`'s small-DSL for generating constrained inputs.

> **Next**: benchmarks.

---

## Step 10 — Microbenchmarks with `criterion`

```rust
// benches/factorial_bench.rs
#![allow(missing_docs)]
use criterion::{Criterion, black_box, criterion_group, criterion_main};
use myproject::factorial;

fn bench_factorial(c: &mut Criterion) {
    let mut group = c.benchmark_group("factorial");
    for &n in &[5i64, 10, 15, 20, 30] {
        group.bench_with_input(format!("n={n}"), &n, |b, &n| {
            b.iter(|| factorial(black_box(n)));
        });
    }
    group.finish();
}

criterion_group!(benches, bench_factorial);
criterion_main!(benches);
```

`black_box` prevents the optimiser from constant-folding away the work.

```bash
cargo bench
# HTML report at target/criterion/report/index.html
```

The unstable `#[bench]` attribute (libtest's built-in) is no longer
recommended; criterion has replaced it for ~all Rust projects.

> **Next**: coverage.

---

## Step 11 — Coverage with `cargo-llvm-cov`

```bash
cargo install cargo-llvm-cov
cargo llvm-cov --workspace --html
# → target/llvm-cov/html/index.html
```

LLVM's source-based coverage is more accurate than gcov-style
instrumentation: branch coverage works correctly, generic functions
report per-instantiation coverage, no false negatives on `#[inline]`
callees.

A `cargo coverage` alias is set up in `.cargo/config.toml` so you can
type `cargo coverage` instead of remembering the long form.

> **Next**: supply-chain.

---

## Step 12 — Supply-chain: `cargo-audit` + `cargo-deny`

Two complementary tools:

- **cargo-audit** — checks `Cargo.lock` against the
  [RustSec advisory database](https://rustsec.org/). Fast, focused on
  CVEs.
- **cargo-deny** — broader policy enforcement: licenses, advisories,
  source registries, banned crates, multiple-versions of the same
  crate.

```bash
cargo install cargo-audit cargo-deny
cargo audit                   # CVE check
cargo deny check              # full policy run
cargo deny check licenses     # just one subcheck
```

`deny.toml` declares the allowlist of permitted licenses (MIT,
Apache-2.0, BSD-*, etc.). Anything else fails CI — forces a deliberate
decision when a new dependency lands.

> **Next**: docs.

---

## Step 13 — API docs + narrative docs

Two layers, paired.

### 13a. API docs — `cargo doc`

```bash
cargo doc --no-deps --open
```

`rustdoc` reads every `///` and `//!` comment, generates HTML,
auto-links every type and method via intra-doc links. The
`--no-deps` flag skips third-party crates (otherwise you'd get docs
for every transitive dep).

For docs to ship to docs.rs without warnings:

```bash
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

CI runs this on every PR (`docs` job in `.github/workflows/ci.yml`).

### 13b. Narrative docs — `mdbook`

```bash
cargo install mdbook
mdbook init docs   # creates docs/src/SUMMARY.md + scaffold
mdbook serve       # → http://127.0.0.1:3000
mdbook build       # → docs/book/
```

`book.toml` configures the site title, theme, and edit-on-GitHub link.
The `docs.yml` workflow builds both rustdoc and mdbook and combines
them into a single GitHub Pages site:

- `/` → mdbook (introduction, guides)
- `/api/myproject/` → rustdoc API reference

> **Next**: CI.

---

## Step 14 — GitHub Actions CI

Mirror what you ran locally, across a build matrix:

```yaml
# .github/workflows/ci.yml — abridged
jobs:
  lint:                       # fast — gates the matrix
    steps:
      - uses: dtolnay/rust-toolchain@stable
        with: { components: rustfmt, clippy }
      - uses: Swatinem/rust-cache@v2
      - run: cargo fmt --all -- --check
      - run: cargo clippy --all-targets --all-features -- -D warnings

  test:
    needs: lint
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest, windows-latest]
        toolchain: [stable, beta]
        include:
          - os: ubuntu-latest
            toolchain: "1.85"   # MSRV row
    steps:
      - uses: dtolnay/rust-toolchain@master
        with: { toolchain: ${{ matrix.toolchain }} }
      - uses: Swatinem/rust-cache@v2
      - run: cargo test --workspace --all-features

  doc:
    env: { RUSTDOCFLAGS: "-D warnings" }
    steps:
      - run: cargo doc --no-deps --all-features --workspace

  coverage:
    steps:
      - uses: taiki-e/install-action@cargo-llvm-cov
      - run: cargo llvm-cov --workspace --lcov --output-path coverage.lcov
      - uses: codecov/codecov-action@v5

  deny:
    strategy:
      matrix: { checks: [advisories, licenses, bans, sources] }
    steps:
      - uses: EmbarkStudios/cargo-deny-action@v2
        with: { command: check ${{ matrix.checks }} }
```

`Swatinem/rust-cache@v2` caches `~/.cargo` and `target/` — first run
takes minutes, subsequent runs are seconds.

A separate `audit.yml` workflow runs `cargo-audit` on a weekly cron
(plus on PRs that touch `Cargo.toml`/`Cargo.lock`) — the rustsec
advisory db updates daily and you don't want to wait for the next
push to find out about a new CVE.

> **Next**: pre-commit.

---

## Step 15 — Pre-commit hooks

Catch formatting + lint errors *before* the commit lands so CI is not
the first place a contributor sees a failed format check.

```yaml
# .pre-commit-config.yaml — abridged
repos:
  - repo: https://github.com/doublify/pre-commit-rust
    rev: v1.0
    hooks:
      - id: fmt
        args: ["--all"]
      - id: clippy
        args: ["--all-targets", "--all-features", "--workspace",
               "--", "-D", "warnings"]

  - repo: https://github.com/pre-commit/pre-commit-hooks
    rev: v5.0.0
    hooks:
      - id: trailing-whitespace
      - id: end-of-file-fixer
      - id: check-toml
      - id: check-yaml
      - id: check-merge-conflict
```

```bash
uv tool install pre-commit              # or brew install pre-commit
pre-commit install                      # registers .git/hooks/pre-commit
pre-commit install --hook-type commit-msg
pre-commit run --all-files              # one-time sweep
```

> **Next**: commit conventions.

---

## Step 16 — Conventional Commits + commitlint

Same setup as the C++ and Python sibling templates:
`commitlint.config.js` extending `@commitlint/config-conventional`,
enforced by `.github/workflows/commitlint.yml` on PR titles and pushed
commits. Local enforcement comes from the `conventional-pre-commit`
hook (Step 15).

```js
module.exports = {
  extends: ["@commitlint/config-conventional"],
  rules: {
    "type-enum": [2, "always",
      ["build", "chore", "ci", "docs", "feat", "fix",
       "perf", "refactor", "revert", "style", "test"]],
    "header-max-length": [2, "always", 100],
  },
};
```

> **Next**: community files.

---

## Step 17 — Community files

GitHub picks these up by convention — no workflow wiring needed:

| File | What GitHub does with it |
| --- | --- |
| `CONTRIBUTING.md` | Linked from "New issue" / "New PR" screens. |
| `CODE_OF_CONDUCT.md` | Shown on the Community Standards tab. |
| `SECURITY.md` | Adds a **Security** tab CTA. |
| `.github/ISSUE_TEMPLATE/*.yml` | Form-style issue creation. |
| `.github/PULL_REQUEST_TEMPLATE.md` | PR description scaffold. |
| `CHANGELOG.md` | [Keep a Changelog](https://keepachangelog.com/) format. |

> **Next**: final polish.

---

## Step 18 — Final polish + rename script

**README.md** — the project landing page. Cover: what it is, install,
quick start, link to the docs site.

**`rename.sh`** — one-shot rename from `myproject` to whatever the user
picks. The Rust twist: a package name like `my-cool-project` is valid
in Cargo.toml's `[package].name` but the *crate* name (used in `use`
statements and the `[lib].name` field) replaces hyphens with
underscores. The rename script computes both and updates each file
appropriately.

```bash
./rename.sh my-cool-project
# Renames Cargo.toml's [package].name to "my-cool-project"
# Renames [lib].name and [[bin]].name to "my_cool_project"
# Rewrites all `use myproject::...` to `use my_cool_project::...`
```

### Try it (full repo verification)

```bash
cargo build
cargo test --workspace                 # unit + integration + doc + property
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo doc --no-deps                    # no warnings
mdbook build                           # narrative docs
cargo bench --bench factorial_bench    # criterion runs
cargo audit                            # CVE check
cargo deny check                       # full policy run
```

All green → you have a complete Rust project template:

```
.
├── .cargo/config.toml      ← cargo aliases (Step 11)
├── (no .devcontainer/ — see polyglot_devcontainer repo)
├── .editorconfig           ← Step 3
├── .github/                ← Steps 14, 16, 17
├── .pre-commit-config.yaml ← Step 15
├── benches/                ← Step 10
├── docs/src/               ← Step 13
├── src/                    ← Steps 4, 5
├── tests/                  ← Steps 8, 9
├── Cargo.toml              ← Steps 2, 7
├── book.toml               ← Step 13
├── clippy.toml             ← Step 6
├── deny.toml               ← Step 12
├── rust-toolchain.toml     ← Step 2
├── rustfmt.toml            ← Step 6
└── ... (LICENSE, README, CHANGELOG, CONTRIBUTING, CODE_OF_CONDUCT, SECURITY, commitlint.config.js, rename.sh)
```

### What you can do with it

| Task | Command |
| --- | --- |
| Fresh build | `cargo build` |
| Run all tests | `cargo test --workspace` |
| Faster runner | `cargo nextest run` |
| Lint | `cargo clippy --all-targets -- -D warnings` |
| Format | `cargo fmt --all` |
| Coverage | `cargo coverage` (alias) → HTML |
| Bench | `cargo bench` |
| Build docs | `cargo doc --no-deps --open` + `mdbook serve` |
| CVE check | `cargo audit` |
| Policy check | `cargo deny check` |
| Use the template | Click "Use this template" on GitHub, or `./rename.sh my_new_name` |
