# Getting started

## Prerequisites

- [`rustup`](https://rustup.rs) — install with:

  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  ```

The repo's `rust-toolchain.toml` pins the toolchain version, so the
first `cargo` invocation auto-installs the right `rustc`.

## Build and test

```bash
cargo build
cargo test            # unit + integration + doc tests
cargo bench           # microbenchmarks (criterion)
```

## Run the quality gate

```bash
cargo fmt --all -- --check                                  # formatting
cargo clippy --all-targets --all-features -- -D warnings    # lints
cargo test --workspace --all-features                       # tests
cargo doc --no-deps                                         # docs build cleanly
```

## Run the CLI

```bash
cargo run -- 12
# → 12! = 479001600
```

## Useful cargo extensions

```bash
cargo install cargo-nextest    # cargo nextest run — faster test runner
cargo install cargo-llvm-cov   # cargo coverage    — local HTML coverage
cargo install cargo-audit      # cargo audit       — RustSec CVE check
cargo install cargo-deny       # cargo deny check  — license/source policy
cargo install cargo-machete    # cargo machete     — find unused deps
cargo install mdbook           # mdbook serve      — build/serve this site
```

## Local hygiene with pre-commit

```bash
uv tool install pre-commit       # or: brew install pre-commit
pre-commit install
pre-commit install --hook-type commit-msg
```

After that, every `git commit` runs rustfmt, clippy, file-hygiene
hooks, prettier on Markdown/YAML/JSON, shellcheck on shell scripts,
and a Conventional Commits check on the message itself.
