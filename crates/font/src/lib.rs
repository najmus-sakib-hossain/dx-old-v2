//! dx-font - A comprehensive font search and download tool
//!
//! Access 50k+ commercial-free fonts from 100+ sources including:
//! - Google Fonts (1,562 fonts)
//! - Bunny Fonts (1,478 fonts)
//! - Fontsource (1,562 fonts)
//! - Font Squirrel (1,082 fonts)
//! - And many more!
//!
//! ## Features
//! - Blazing fast parallel search across all providers
//! - Concurrent downloads with progress indication
//! - CDN URL generation for font preview and usage
//! - Support for multiple font formats (TTF, OTF, WOFF, WOFF2)

pub mod cache;
pub mod cdn;
pub mod cli;
pub mod config;
pub mod download;
pub mod error;
pub mod http;
pub mod models;
pub mod providers;
pub mod rate_limit;
pub mod search;
pub mod verify;

pub use cache::CacheManager;
pub use cdn::{CdnProvider, CdnUrlGenerator, FontCdnUrls};
pub use config::{Config, ConfigBuilder};
pub use download::FontDownloader;
pub use error::{FontError, FontResult};
pub use http::RetryClient;
pub use models::{Font, FontFamily, FontProvider, FontStyle, FontWeight};
pub use rate_limit::RateLimiter;
pub use search::FontSearch;
pub use verify::FileVerifier;
