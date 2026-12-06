use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroStatusResponse {
    pub connected: bool,
    pub api_version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroCollectionResponse {
    pub key: String,
    pub name: String,
    pub parent_collection: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroReferenceResponse {
    pub key: String,
    pub item_type: String,
    pub title: String,
    pub creators: Vec<String>,
    pub year: Option<String>,
    pub publication_title: Option<String>,
    pub doi: Option<String>,
    pub url: Option<String>,
    pub abstract_note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZoteroReferencePageResponse {
    pub items: Vec<ZoteroReferenceResponse>,
    /// Total matching items reported by Zotero, when the response carries it.
    pub total: Option<u32>,
    pub start: u32,
    pub limit: u32,
    /// `"zotero"` when fetched live, `"cache"` when served from the last
    /// successful page because Zotero is unreachable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Epoch milliseconds when the served page was fetched.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub built_at: Option<i64>,
}
