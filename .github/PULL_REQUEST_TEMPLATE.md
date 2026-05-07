<!--
PR title must follow Conventional Commits (commitlint enforces this).
Examples: `feat(core): add streaming Iterator`, `fix(cli): handle negative numbers`.
-->

## Summary

<!-- 1–3 bullets: what changes, and why. -->

-
-

## Test plan

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo doc --no-deps`
- [ ]

## Checklist

- [ ] Title follows [Conventional Commits](https://www.conventionalcommits.org/).
- [ ] Tests added or updated, where applicable.
- [ ] Public-API docstrings updated (`cargo doc` reads them).
- [ ] If user-visible, `CHANGELOG.md` (Unreleased) has an entry.
