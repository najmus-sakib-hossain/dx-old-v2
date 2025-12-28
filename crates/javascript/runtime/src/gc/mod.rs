//! Garbage Collection Module
//!
//! This module provides memory management for JavaScript heap objects.
//! It implements a generational mark-and-sweep garbage collector with:
//! - Young generation (nursery) for short-lived objects
//! - Old generation for long-lived objects
//! - Write barriers for tracking old-to-young pointers
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────┐
//! │                     GcHeap                               │
//! ├─────────────────────────────────────────────────────────┤
//! │  Young Generation (Nursery)    │  Old Generation        │
//! │  - Fast allocation             │  - Promoted objects    │
//! │  - Frequent collection         │  - Infrequent GC       │
//! │  - Copy collection             │  - Mark-sweep          │
//! └─────────────────────────────────────────────────────────┘
//! ```

mod gc_ref;
mod heap;
mod header;

pub use gc_ref::{GcRef, GcObject};
pub use heap::{GcHeap, GcConfig};
pub use header::GcHeader;
