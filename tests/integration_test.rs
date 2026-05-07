//! Integration tests — exercise the library + binary as an external user would.
//!
//! Files in `tests/` are compiled as separate crates that link only against
//! the public API of `myproject`. The `assert_cmd` crate gives us a way to
//! invoke the compiled binary and assert on its stdout / stderr / exit code.

use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn factorial_default_argument_prints_3628800() {
    Command::cargo_bin("myproject")
        .unwrap()
        .assert()
        .success()
        .stdout(predicate::str::contains("10! = 3628800"));
}

#[test]
fn factorial_explicit_argument() {
    Command::cargo_bin("myproject")
        .unwrap()
        .arg("5")
        .assert()
        .success()
        .stdout(predicate::str::contains("5! = 120"));
}

#[test]
fn factorial_negative_returns_exit_code_2() {
    Command::cargo_bin("myproject")
        .unwrap()
        .arg("-3")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("undefined for negative"));
}

#[test]
fn factorial_invalid_argument_fails() {
    Command::cargo_bin("myproject")
        .unwrap()
        .arg("not-a-number")
        .assert()
        .failure();
}

#[test]
fn version_flag_prints_version() {
    Command::cargo_bin("myproject")
        .unwrap()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains(env!("CARGO_PKG_VERSION")));
}
