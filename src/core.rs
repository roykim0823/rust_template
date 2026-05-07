//! Sample domain code — replace with your real library.
//!
//! Mirrors the `factorial` example used by the C++ and Python sibling
//! templates so the three stay narratively in sync.

use std::error::Error;
use std::fmt;

/// Errors returned by [`factorial`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactorialError {
    /// The input was negative.
    Negative(i64),
    /// The result would overflow [`u128`].
    Overflow(u32),
}

impl fmt::Display for FactorialError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Negative(n) => write!(f, "factorial is undefined for negative integers: {n}"),
            Self::Overflow(n) => write!(f, "factorial({n}) overflows u128"),
        }
    }
}

impl Error for FactorialError {}

/// Returns ``n!`` as a [`u128`].
///
/// # Errors
///
/// - [`FactorialError::Negative`] if `n < 0`.
/// - [`FactorialError::Overflow`] if the result would exceed [`u128::MAX`]
///   (true for `n > 34`).
///
/// # Examples
///
/// ```
/// use myproject::factorial;
///
/// assert_eq!(factorial(0), Ok(1));
/// assert_eq!(factorial(5), Ok(120));
/// assert!(factorial(-1).is_err());
/// ```
pub fn factorial(n: i64) -> Result<u128, FactorialError> {
    if n < 0 {
        return Err(FactorialError::Negative(n));
    }
    let n = u32::try_from(n).map_err(|_| FactorialError::Overflow(u32::MAX))?;
    (1..=u128::from(n))
        .try_fold(1u128, u128::checked_mul)
        .ok_or(FactorialError::Overflow(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_returns_one() {
        assert_eq!(factorial(0), Ok(1));
    }

    #[test]
    fn small_values() {
        assert_eq!(factorial(1), Ok(1));
        assert_eq!(factorial(2), Ok(2));
        assert_eq!(factorial(5), Ok(120));
        assert_eq!(factorial(10), Ok(3_628_800));
    }

    #[test]
    fn negative_returns_error() {
        assert_eq!(factorial(-1), Err(FactorialError::Negative(-1)));
    }

    #[test]
    fn overflow_returns_error() {
        // 35! overflows u128 (u128::MAX = ~3.4e38, 35! ≈ 1.03e40).
        assert!(matches!(factorial(35), Err(FactorialError::Overflow(_))));
    }
}
