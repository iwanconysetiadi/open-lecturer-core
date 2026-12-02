#![warn(clippy::disallowed_types)]

//! LaTeX authoring: engine discovery and compilation.
pub mod error;
pub mod routes;
pub mod service;
pub mod state;

pub use error::AuthoringError;
pub use routes::authoring_routes;
pub use state::AuthoringRouterState;
