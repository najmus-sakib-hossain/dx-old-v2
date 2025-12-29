//! Comparative benchmarking framework for DX-Py components
//!
//! This crate provides a comprehensive benchmarking framework for comparing
//! DX-Py components against industry-standard tools (CPython, UV, pytest/unittest).

pub mod core;
pub mod suites;
pub mod analysis;
pub mod report;
pub mod data;

pub use core::*;
pub use analysis::*;
pub use report::*;
pub use data::*;
