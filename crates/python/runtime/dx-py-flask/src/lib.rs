//! DX-Py Flask Compatibility Layer
//!
//! This crate provides compatibility implementations for Flask-required
//! components, including:
//! - Werkzeug C extension compatibility (URL routing, request/response handling)
//! - Jinja2 template compatibility
//! - WSGI protocol support

pub mod werkzeug;
pub mod jinja;
pub mod wsgi;

pub use werkzeug::{
    UrlRouter, Route, RouteMatch, RoutingError,
    Request, Response, RequestError, ResponseBuilder,
};
pub use jinja::{JinjaEngine, JinjaTemplate, JinjaContext, JinjaError};
pub use wsgi::{WsgiApp, WsgiEnviron, WsgiResponse, WsgiError};
