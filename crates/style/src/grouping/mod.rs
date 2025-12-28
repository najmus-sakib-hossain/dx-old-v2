//! Auto-grouping module for CSS class pattern detection and classname generation
//!
//! This module provides functionality for automatically grouping similar CSS class
//! patterns and generating short, deterministic classnames for them.

pub mod auto;
pub mod classname;

pub use auto::{AutoGroupConfig, AutoGroupInfo, AutoGroupRewrite, AutoGrouper};
pub use classname::ClassnameGenerator;
