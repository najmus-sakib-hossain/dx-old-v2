//! DX-Py FastAPI Compatibility Layer
//!
//! This crate provides compatibility implementations for FastAPI-required
//! components, including:
//! - Pydantic model validation (Rust core compatibility)
//! - Async/await runtime integration
//! - ASGI protocol support (Starlette compatibility)
//! - Type hint validation for endpoints

pub mod pydantic;
pub mod asgi;
pub mod starlette;
pub mod validation;
pub mod async_runtime;

pub use pydantic::{
    PydanticModel, PydanticField, FieldType, ValidationError,
    ModelValidator, SchemaGenerator, JsonSchema,
};
pub use asgi::{AsgiApp, AsgiScope, AsgiMessage, AsgiError};
pub use starlette::{StarletteApp, Route as StarletteRoute, Request as StarletteRequest, Response as StarletteResponse};
pub use validation::{TypeValidator, EndpointValidator, ValidationResult};
pub use async_runtime::{
    EventLoop, EventLoopRegistry, Coroutine, Task, CoroutineState, CoroutineResult,
    AsyncContextManager, AsyncIterator, AsyncGenerator, AsyncError,
};
