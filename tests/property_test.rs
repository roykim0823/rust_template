//! Property-based tests using [`proptest`] — the Rust equivalent of
//! Python's Hypothesis or `QuickCheck`.
//!
//! Each `proptest!` block generates many random inputs (default: 256) for
//! each test, automatically shrinking any failure to the smallest
//! counter-example.

use proptest::prelude::*;

use myproject::factorial;

proptest! {
    /// `factorial(n) >= 1` for every valid non-negative input.
    #[test]
    fn factorial_is_positive(n in 0i64..=20) {
        let result = factorial(n).unwrap();
        prop_assert!(result >= 1);
    }

    /// The defining recurrence: `n! == n * (n-1)!`.
    #[test]
    fn factorial_recurrence(n in 1i64..=20) {
        let lhs = factorial(n).unwrap();
        let rhs = u128::try_from(n).unwrap() * factorial(n - 1).unwrap();
        prop_assert_eq!(lhs, rhs);
    }

    /// `factorial` is non-decreasing on the non-negative integers.
    #[test]
    fn factorial_is_monotone(n in 0i64..=20) {
        let here = factorial(n).unwrap();
        let next = factorial(n + 1).unwrap();
        prop_assert!(here <= next);
    }

    /// Negative inputs always error — never silently produce a value.
    #[test]
    fn negatives_always_error(n in i64::MIN..0) {
        prop_assert!(factorial(n).is_err());
    }
}
