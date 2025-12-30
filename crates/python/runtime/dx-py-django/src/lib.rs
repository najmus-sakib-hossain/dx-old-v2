//! DX-Py Django Compatibility Layer
//!
//! This crate provides compatibility implementations for Django-required
//! C extensions, including:
//! - JSON parsing (cjson/ujson compatibility)
//! - Password hashing (bcrypt, argon2)
//! - Database adapters (SQLite3, psycopg2)
//! - Template engines (Jinja2/MarkupSafe, Django templates)

pub mod json;
pub mod password;
pub mod database;
pub mod template;

pub use json::{JsonParser, JsonError};
pub use password::{PasswordHasher, HashAlgorithm, PasswordError};
pub use database::{DatabaseAdapter, SqliteAdapter, PostgresAdapter, DatabaseError};
pub use template::{
    TemplateCompiler, TemplateRenderer, CompiledTemplate, 
    Context, ContextValue, Markup, TemplateError, escape_html
};
