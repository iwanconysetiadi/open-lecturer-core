#![warn(clippy::disallowed_types)]

mod error;
mod routes;
mod service;
mod state;

pub use routes::zotero_routes;
pub use service::ZoteroService;
pub use state::ZoteroRouterState;
