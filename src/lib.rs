//! `myproject` — a Rust project template.
//!
//! Replace this top-level docstring with a one-paragraph description of
//! what your crate does. The template ships a sample [`factorial`]
//! function under [`core`] so the project compiles and tests pass out
//! of the box.
//!
//! # Examples
//!
//! ```
//! use myproject::factorial;
//!
//! assert_eq!(factorial(5), Ok(120));
//! ```

#![cfg_attr(docsrs, feature(doc_auto_cfg))]

pub mod core;

pub use crate::core::{FactorialError, factorial};
