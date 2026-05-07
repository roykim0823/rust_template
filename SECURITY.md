# Security Policy

## Supported versions

Only the `main` branch is actively maintained. Tagged releases are
supported on a best-effort basis. The MSRV (minimum supported Rust
version) is declared in `Cargo.toml`'s `rust-version` field.

## Reporting a vulnerability

**Please do not open public GitHub issues for security vulnerabilities.**

Instead, use GitHub's private vulnerability reporting:

1. Go to the repository's **Security** tab.
2. Click **Report a vulnerability**.
3. Fill in the form — you'll get a private channel with the maintainers.

Direct link:
<https://github.com/your-org/myproject/security/advisories/new>

## What to include

- A clear description of the issue and its impact.
- Steps to reproduce, or a proof-of-concept.
- Affected versions / commits.
- Any suggested mitigation, if you have one.

## Response expectations

- **Acknowledgement** within 7 days.
- **Initial assessment** within 14 days.
- **Fix or mitigation** timeline depends on severity; we aim for 30 days
  on high-severity issues.
- **Disclosure**: coordinated. We'll credit reporters who want credit
  in the release notes (`CHANGELOG.md`).

## Scope

- The Rust source under `src/` and the build configuration in `Cargo.toml`.
- The dev container (`.devcontainer/Dockerfile`) and CI workflows in
  `.github/workflows/`.

Out of scope: vulnerabilities in third-party crates we depend on —
report those upstream and to RustSec. `cargo-audit` runs in CI to
surface them automatically.
