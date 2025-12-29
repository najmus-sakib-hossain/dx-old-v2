//! Validation modules for different aspects of crate standards

mod dependency;
mod documentation;
mod license;
mod metadata;
mod naming;
mod structure;

pub use dependency::*;
pub use documentation::*;
pub use license::*;
pub use metadata::*;
pub use naming::*;
pub use structure::*;
