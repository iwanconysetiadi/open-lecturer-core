#[derive(Debug, thiserror::Error)]
pub enum ZoteroError {
    #[error("Zotero local API is unavailable or disabled")]
    Unavailable,
    #[error("Invalid Zotero request: {0}")]
    BadRequest(String),
    #[error("Zotero item was not found")]
    NotFound,
    #[error("Zotero local API returned an unexpected response")]
    InvalidResponse,
    #[error("Zotero local API request failed")]
    RequestFailed,
}
