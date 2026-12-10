use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use open_lecturer_api_types::{
    ZoteroAttachmentResponse, ZoteroCollectionResponse, ZoteroCreateCreator, ZoteroCreateItemRequest,
    ZoteroCreateItemResponse, ZoteroFulltextResponse, ZoteroReferencePageResponse, ZoteroReferenceResponse,
    ZoteroStatusResponse,
};
use reqwest::{Client, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::ZoteroError;

const ZOTERO_API_BASE: &str = "http://localhost:23119/api/";
const ZOTERO_CONNECTOR_BASE: &str = "http://localhost:23119/connector/";
/// Upper bound on cached pages so repeated searches cannot grow without limit.
const MAX_CACHED_PAGES: usize = 128;
/// Pages kept on disk so the library stays readable after a restart.
const DISK_CACHE_PAGES: usize = 8;

struct CachedPage {
    page: ZoteroReferencePageResponse,
    built_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedPage {
    key: String,
    built_at: i64,
    page: ZoteroReferencePageResponse,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedCollections {
    items: Vec<ZoteroCollectionResponse>,
    built_at: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct PersistedCache {
    #[serde(default)]
    pages: Vec<PersistedPage>,
    #[serde(default)]
    collections: Option<PersistedCollections>,
}

pub struct ZoteroService {
    client: Client,
    pages: Mutex<HashMap<String, CachedPage>>,
    collections: Mutex<Option<(Vec<ZoteroCollectionResponse>, i64)>>,
    cache_path: PathBuf,
}

impl ZoteroService {
    /// `cache_path` is where the most recent pages are persisted so the library
    /// remains readable after a restart with Zotero closed.
    pub fn new(cache_path: PathBuf) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(4))
            .build()
            .expect("the Zotero HTTP client configuration is valid");
        let persisted = load_cache(&cache_path);
        let pages = persisted
            .pages
            .into_iter()
            .map(|entry| {
                (
                    entry.key,
                    CachedPage {
                        page: entry.page,
                        built_at: entry.built_at,
                    },
                )
            })
            .collect();
        let collections = persisted.collections.map(|entry| (entry.items, entry.built_at));
        Self {
            client,
            pages: Mutex::new(pages),
            collections: Mutex::new(collections),
            cache_path,
        }
    }

    pub async fn status(&self) -> ZoteroStatusResponse {
        let response = self
            .client
            .get(format!("{ZOTERO_API_BASE}users/0/items/top"))
            .header("Zotero-API-Version", "3")
            .query(&[("format", "json"), ("limit", "1")])
            .send()
            .await;

        match response {
            Ok(response) if response.status().is_success() => ZoteroStatusResponse {
                connected: true,
                api_version: response
                    .headers()
                    .get("Zotero-API-Version")
                    .and_then(|value| value.to_str().ok())
                    .map(str::to_owned),
            },
            _ => ZoteroStatusResponse {
                connected: false,
                api_version: None,
            },
        }
    }

    /// Create one item through the Zotero connector after checking for an
    /// existing DOI. The local read API cannot write; the connector can.
    pub async fn create_item(&self, request: ZoteroCreateItemRequest) -> Result<ZoteroCreateItemResponse, ZoteroError> {
        let title = request.title.trim();
        if title.is_empty() {
            return Err(ZoteroError::BadRequest("Title is required".into()));
        }

        let doi = request
            .doi
            .as_deref()
            .map(normalize_doi)
            .filter(|value| !value.is_empty());
        if let Some(doi) = doi.as_deref()
            && let Some(key) = self.find_item_by_doi(doi).await?
        {
            return Ok(ZoteroCreateItemResponse {
                key: Some(key),
                duplicate: true,
            });
        }

        let item = build_create_item(&request);
        let uri = request
            .url
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| doi.as_ref().map(|value| format!("https://doi.org/{value}")))
            .unwrap_or_else(|| "https://open-lecturer.local".to_owned());
        let session_id = format!("open-lecturer-{}-{}", now_ms(), std::process::id());
        let payload = serde_json::json!({
            "items": [item],
            "uri": uri,
            "sessionID": session_id,
        });

        let response = self
            .client
            .post(format!("{ZOTERO_CONNECTOR_BASE}saveItems"))
            .json(&payload)
            .send()
            .await
            .map_err(|_| ZoteroError::Unavailable)?;
        map_status(response.status())?;

        Ok(ZoteroCreateItemResponse {
            key: None,
            duplicate: false,
        })
    }

    async fn find_item_by_doi(&self, doi: &str) -> Result<Option<String>, ZoteroError> {
        let params = vec![
            ("format", "json".to_owned()),
            ("q", doi.to_owned()),
            ("qmode", "everything".to_owned()),
            ("limit", "10".to_owned()),
        ];
        let values = self.get_json("users/0/items", &params).await?;
        let Some(items) = values.as_array() else {
            return Ok(None);
        };
        for item in items {
            let Some(data) = item.get("data") else { continue };
            let Some(existing) = optional_string(data, "DOI") else {
                continue;
            };
            if normalize_doi(&existing) == doi {
                return Ok(string_field(item, "key"));
            }
        }
        Ok(None)
    }

    pub async fn collections(&self) -> Result<Vec<ZoteroCollectionResponse>, ZoteroError> {
        match self.fetch_collections().await {
            Ok(collections) => {
                let built_at = now_ms();
                if let Ok(mut cache) = self.collections.lock() {
                    *cache = Some((collections.clone(), built_at));
                }
                self.persist_cache();
                Ok(collections)
            }
            Err(ZoteroError::Unavailable) => {
                if let Ok(cache) = self.collections.lock() {
                    if let Some((collections, _)) = cache.as_ref() {
                        return Ok(collections.clone());
                    }
                }
                Err(ZoteroError::Unavailable)
            }
            Err(error) => Err(error),
        }
    }

    async fn fetch_collections(&self) -> Result<Vec<ZoteroCollectionResponse>, ZoteroError> {
        let values = self
            .get_json("users/0/collections", &[("format", "json".into())])
            .await?;
        let Some(items) = values.as_array() else {
            return Err(ZoteroError::InvalidResponse);
        };

        Ok(items
            .iter()
            .filter_map(|item| {
                let data = item.get("data")?;
                Some(ZoteroCollectionResponse {
                    key: string_field(item, "key")?,
                    name: string_field(data, "name")?,
                    parent_collection: optional_string(data, "parentCollection"),
                })
            })
            .collect())
    }

    pub async fn references(
        &self,
        collection_key: Option<&str>,
        query: Option<&str>,
        start: u32,
        limit: u32,
    ) -> Result<ZoteroReferencePageResponse, ZoteroError> {
        let cache_key = format!(
            "{}|{}|{}|{}",
            collection_key.unwrap_or_default(),
            query.unwrap_or_default(),
            start,
            limit
        );

        match self.fetch_references(collection_key, query, start, limit).await {
            Ok(mut page) => {
                let built_at = now_ms();
                page.source = Some("zotero".to_owned());
                page.built_at = Some(built_at);
                if let Ok(mut pages) = self.pages.lock() {
                    if pages.len() >= MAX_CACHED_PAGES {
                        pages.clear();
                    }
                    pages.insert(
                        cache_key,
                        CachedPage {
                            page: page.clone(),
                            built_at,
                        },
                    );
                }
                self.persist_cache();
                Ok(page)
            }
            Err(ZoteroError::Unavailable) => {
                if let Ok(pages) = self.pages.lock() {
                    if let Some(cached) = pages.get(&cache_key) {
                        let mut page = cached.page.clone();
                        page.source = Some("cache".to_owned());
                        page.built_at = Some(cached.built_at);
                        return Ok(page);
                    }
                }
                Err(ZoteroError::Unavailable)
            }
            Err(error) => Err(error),
        }
    }

    async fn fetch_references(
        &self,
        collection_key: Option<&str>,
        query: Option<&str>,
        start: u32,
        limit: u32,
    ) -> Result<ZoteroReferencePageResponse, ZoteroError> {
        let path = match collection_key {
            Some(key) if is_zotero_key(key) => format!("users/0/collections/{key}/items"),
            Some(_) => return Err(ZoteroError::BadRequest("Invalid collection key".into())),
            None => "users/0/items/top".into(),
        };
        let mut params = vec![
            ("format", "json".to_owned()),
            // Collection item endpoints also include child PDFs. Keep the
            // reference list focused on bibliographic items; PDFs are shown
            // through the parent item's Source action instead.
            ("itemType", "-attachment".to_owned()),
            ("start", start.to_string()),
            ("limit", limit.to_string()),
        ];
        if let Some(query) = query.map(str::trim).filter(|value| !value.is_empty()) {
            if query.len() > 200 {
                return Err(ZoteroError::BadRequest("Search query is too long".into()));
            }
            params.push(("q", query.to_owned()));
        }

        let response = self.get_response(&path, &params).await?;
        let total = response
            .headers()
            .get("Total-Results")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| parse_total_header(Some(value)));
        let last_page_start = response
            .headers()
            .get("Link")
            .and_then(|value| value.to_str().ok())
            .and_then(parse_last_page_start);
        let values: Value = response.json().await.map_err(|_| ZoteroError::InvalidResponse)?;
        let Some(items) = values.as_array() else {
            return Err(ZoteroError::InvalidResponse);
        };
        let mut mapped_items: Vec<_> = items.iter().filter_map(map_reference).collect();
        let mut used_complete_fallback = false;
        let total = match (total, last_page_start) {
            (Some(total), _) => Some(total),
            (None, Some(last_start)) if last_start == start => {
                Some(last_start.saturating_add(mapped_items.len() as u32))
            }
            (None, Some(last_start)) => {
                let mut last_page_params = params.clone();
                if let Some((_, value)) = last_page_params.iter_mut().find(|(key, _)| *key == "start") {
                    *value = last_start.to_string();
                }
                match self.get_response(&path, &last_page_params).await {
                    Ok(response) => match response
                        .json::<Value>()
                        .await
                        .ok()
                        .and_then(|value| value.as_array().cloned())
                    {
                        Some(last_items) => {
                            Some(last_start.saturating_add(last_items.iter().filter_map(map_reference).count() as u32))
                        }
                        None => None,
                    },
                    Err(_) => None,
                }
            }
            (None, None) => {
                // Some Zotero Local API builds omit pagination headers. The
                // Local API returns every matching item when `start` and
                // `limit` are omitted, so use that behavior as a bounded
                // correctness fallback and paginate the complete local result
                // here instead of treating a short response as the end.
                let complete_params = params
                    .iter()
                    .filter(|(key, _)| *key != "start" && *key != "limit")
                    .cloned()
                    .collect::<Vec<_>>();
                match self.get_response(&path, &complete_params).await {
                    Ok(response) => match response
                        .json::<Value>()
                        .await
                        .ok()
                        .and_then(|value| value.as_array().cloned())
                    {
                        Some(all_items) => {
                            used_complete_fallback = true;
                            mapped_items = all_items.iter().filter_map(map_reference).collect();
                            Some(mapped_items.len().min(u32::MAX as usize) as u32)
                        }
                        None => None,
                    },
                    Err(_) => None,
                }
            }
        };

        let page_items = if used_complete_fallback {
            mapped_items
                .into_iter()
                .skip(start as usize)
                .take(limit as usize)
                .collect()
        } else {
            mapped_items
        };

        Ok(ZoteroReferencePageResponse {
            items: page_items,
            total,
            start,
            limit,
            source: None,
            built_at: None,
        })
    }

    pub async fn bibtex(&self, item_key: &str) -> Result<String, ZoteroError> {
        if !is_zotero_key(item_key) {
            return Err(ZoteroError::BadRequest("Invalid Zotero item key".into()));
        }
        let response = self
            .client
            .get(format!("{ZOTERO_API_BASE}users/0/items/{item_key}"))
            .header("Zotero-API-Version", "3")
            .query(&[("format", "bibtex")])
            .send()
            .await
            .map_err(|_| ZoteroError::Unavailable)?;
        map_status(response.status())?;
        let value = response.text().await.map_err(|_| ZoteroError::InvalidResponse)?;
        if !value.trim_start().starts_with('@') {
            return Err(ZoteroError::InvalidResponse);
        }
        Ok(value)
    }

    /// Attachment children of an item. Notes and other child types are filtered
    /// out; the caller decides which content types it can read.
    pub async fn attachments(&self, item_key: &str) -> Result<Vec<ZoteroAttachmentResponse>, ZoteroError> {
        if !is_zotero_key(item_key) {
            return Err(ZoteroError::BadRequest("Invalid Zotero item key".into()));
        }
        let values = self
            .get_json(
                &format!("users/0/items/{item_key}/children"),
                &[("format", "json".into())],
            )
            .await?;
        let Some(items) = values.as_array() else {
            return Err(ZoteroError::InvalidResponse);
        };
        Ok(items.iter().filter_map(map_attachment).collect())
    }

    /// Zotero's own extracted full text for an attachment. `Ok(None)` means the
    /// attachment exists but has no indexed text (for example a scanned PDF).
    pub async fn fulltext(&self, attachment_key: &str) -> Result<Option<ZoteroFulltextResponse>, ZoteroError> {
        if !is_zotero_key(attachment_key) {
            return Err(ZoteroError::BadRequest("Invalid Zotero attachment key".into()));
        }
        match self
            .get_json(
                &format!("users/0/items/{attachment_key}/fulltext"),
                &[("format", "json".into())],
            )
            .await
        {
            Ok(value) => map_fulltext(&value).map(Some),
            Err(ZoteroError::NotFound) => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Read a Zotero-local PDF through the attachment-key endpoint. The local
    /// Zotero API resolves the key to its stored file; callers never supply a
    /// filesystem path.
    pub async fn pdf_file(&self, attachment_key: &str) -> Result<Vec<u8>, ZoteroError> {
        const MAX_PDF_BYTES: u64 = 100 * 1024 * 1024;
        if !is_zotero_key(attachment_key) {
            return Err(ZoteroError::BadRequest("Invalid Zotero attachment key".into()));
        }

        let response = self
            .get_response(
                &format!("users/0/items/{attachment_key}/file/view/url"),
                &[("format", "json".into())],
            )
            .await?;
        let file_url = response.text().await.map_err(|_| ZoteroError::InvalidResponse)?;
        let parsed_url = url::Url::parse(file_url.trim()).map_err(|_| ZoteroError::InvalidResponse)?;
        if parsed_url.scheme() != "file" {
            return Err(ZoteroError::InvalidResponse);
        }
        let path = parsed_url.to_file_path().map_err(|_| ZoteroError::InvalidResponse)?;
        if path
            .extension()
            .and_then(|value| value.to_str())
            .is_none_or(|value| !value.eq_ignore_ascii_case("pdf"))
        {
            return Err(ZoteroError::BadRequest(
                "The selected Zotero attachment is not a PDF".into(),
            ));
        }
        let metadata = tokio::fs::metadata(&path).await.map_err(|_| ZoteroError::NotFound)?;
        if metadata.len() > MAX_PDF_BYTES {
            return Err(ZoteroError::BadRequest("PDF preview is limited to 100 MiB".into()));
        }
        tokio::fs::read(path).await.map_err(|_| ZoteroError::RequestFailed)
    }

    async fn get_response(&self, path: &str, params: &[(&str, String)]) -> Result<reqwest::Response, ZoteroError> {
        let response = self
            .client
            .get(format!("{ZOTERO_API_BASE}{path}"))
            .header("Zotero-API-Version", "3")
            .query(params)
            .send()
            .await
            .map_err(|_| ZoteroError::Unavailable)?;
        map_status(response.status())?;
        Ok(response)
    }

    async fn get_json(&self, path: &str, params: &[(&str, String)]) -> Result<Value, ZoteroError> {
        let response = self.get_response(path, params).await?;
        response.json().await.map_err(|_| ZoteroError::InvalidResponse)
    }

    /// Persist the most recent pages and the collection list. Best effort: a
    /// failed write must never fail a successful Zotero request.
    fn persist_cache(&self) {
        let (mut pages, collections) = {
            let Ok(map) = self.pages.lock() else { return };
            let entries: Vec<PersistedPage> = map
                .iter()
                .map(|(key, cached)| PersistedPage {
                    key: key.clone(),
                    built_at: cached.built_at,
                    page: cached.page.clone(),
                })
                .collect();
            let collections = self.collections.lock().ok().and_then(|guard| {
                guard.as_ref().map(|(items, built_at)| PersistedCollections {
                    items: items.clone(),
                    built_at: *built_at,
                })
            });
            (entries, collections)
        };
        pages.sort_by_key(|entry| std::cmp::Reverse(entry.built_at));
        pages.truncate(DISK_CACHE_PAGES);

        let payload = PersistedCache { pages, collections };
        let Ok(bytes) = serde_json::to_vec(&payload) else {
            return;
        };
        if let Some(parent) = self.cache_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        // Bounded by DISK_CACHE_PAGES, so this stays a small, fast write.
        let _ = std::fs::write(&self.cache_path, bytes);
    }
}

fn normalize_doi(value: &str) -> String {
    value
        .trim()
        .trim_start_matches("https://doi.org/")
        .trim_start_matches("http://doi.org/")
        .trim_start_matches("doi:")
        .trim()
        .to_ascii_lowercase()
}

const ALLOWED_CREATE_ITEM_TYPES: &[&str] = &[
    "journalArticle",
    "conferencePaper",
    "book",
    "bookSection",
    "preprint",
    "report",
    "thesis",
    "manuscript",
    "document",
    "webpage",
];

fn build_creators(creators: &[ZoteroCreateCreator]) -> Vec<Value> {
    creators
        .iter()
        .filter_map(|creator| {
            let name = creator.name.as_deref().map(str::trim).filter(|value| !value.is_empty());
            if let Some(name) = name {
                return Some(serde_json::json!({
                    "name": name,
                    "creatorType": "author",
                }));
            }
            let first = creator
                .first_name
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty());
            let last = creator
                .last_name
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty());
            if first.is_none() && last.is_none() {
                return None;
            }
            Some(serde_json::json!({
                "firstName": first.unwrap_or_default(),
                "lastName": last.unwrap_or_default(),
                "creatorType": "author",
            }))
        })
        .collect()
}

fn build_create_item(request: &ZoteroCreateItemRequest) -> Value {
    let item_type = request
        .item_type
        .as_deref()
        .filter(|value| ALLOWED_CREATE_ITEM_TYPES.contains(value))
        .unwrap_or("journalArticle");
    let mut item = serde_json::json!({
        "itemType": item_type,
        "title": request.title.trim(),
        "creators": build_creators(&request.creators),
    });
    if let Some(date) = request.date.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        item["date"] = serde_json::json!(date);
    }
    if let Some(title) = request
        .publication_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        item["publicationTitle"] = serde_json::json!(title);
    }
    if let Some(doi) = request.doi.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        item["DOI"] = serde_json::json!(doi);
    }
    if let Some(url) = request.url.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        item["url"] = serde_json::json!(url);
    }
    if let Some(abstract_note) = request
        .abstract_note
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        item["abstractNote"] = serde_json::json!(abstract_note);
    }
    item
}

fn map_status(status: StatusCode) -> Result<(), ZoteroError> {
    match status {
        status if status.is_success() => Ok(()),
        StatusCode::NOT_FOUND => Err(ZoteroError::NotFound),
        StatusCode::BAD_REQUEST => Err(ZoteroError::BadRequest("Zotero rejected the request".into())),
        StatusCode::FORBIDDEN | StatusCode::SERVICE_UNAVAILABLE => Err(ZoteroError::Unavailable),
        _ => Err(ZoteroError::RequestFailed),
    }
}

fn is_zotero_key(value: &str) -> bool {
    (6..=10).contains(&value.len()) && value.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

fn string_field(value: &Value, key: &str) -> Option<String> {
    value.get(key)?.as_str().map(str::to_owned)
}

fn optional_string(value: &Value, key: &str) -> Option<String> {
    string_field(value, key).filter(|value| !value.trim().is_empty())
}

fn map_reference(item: &Value) -> Option<ZoteroReferenceResponse> {
    let data = item.get("data")?;
    let creators = data
        .get("creators")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|creator| {
            let name = optional_string(creator, "name");
            let first = optional_string(creator, "firstName");
            let last = optional_string(creator, "lastName");
            name.or_else(|| match (first, last) {
                (Some(first), Some(last)) => Some(format!("{first} {last}")),
                (Some(value), None) | (None, Some(value)) => Some(value),
                (None, None) => None,
            })
        })
        .collect();

    Some(ZoteroReferenceResponse {
        key: string_field(item, "key")?,
        item_type: string_field(data, "itemType").unwrap_or_else(|| "item".into()),
        title: string_field(data, "title").unwrap_or_else(|| "Untitled".into()),
        creators,
        year: optional_string(data, "date"),
        publication_title: optional_string(data, "publicationTitle"),
        doi: optional_string(data, "DOI"),
        url: optional_string(data, "url"),
        abstract_note: optional_string(data, "abstractNote"),
    })
}

/// Child item → attachment metadata. Notes, annotations, and other child types
/// are not attachments and return `None`.
fn map_attachment(item: &Value) -> Option<ZoteroAttachmentResponse> {
    let data = item.get("data")?;
    if data.get("itemType")?.as_str()? != "attachment" {
        return None;
    }
    Some(ZoteroAttachmentResponse {
        key: string_field(item, "key")?,
        title: string_field(data, "title").unwrap_or_else(|| "Attachment".into()),
        content_type: optional_string(data, "contentType"),
        filename: optional_string(data, "filename"),
        version: item.get("version").and_then(Value::as_i64),
    })
}

/// Full-text response → typed value. `content` is required; page and character
/// counts are advisory and may be absent.
fn map_fulltext(value: &Value) -> Result<ZoteroFulltextResponse, ZoteroError> {
    let content = value
        .get("content")
        .and_then(Value::as_str)
        .ok_or(ZoteroError::InvalidResponse)?;
    Ok(ZoteroFulltextResponse {
        content: content.to_owned(),
        indexed_pages: count_field(value, "indexedPages"),
        total_pages: count_field(value, "totalPages"),
        indexed_chars: count_field(value, "indexedChars"),
        total_chars: count_field(value, "totalChars"),
    })
}

fn count_field(value: &Value, key: &str) -> Option<u32> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .map(|count| count.min(u64::from(u32::MAX)) as u32)
}

/// Load the persisted page cache. A missing or malformed file is an ordinary
/// cold start, never an error.
fn load_cache(path: &Path) -> PersistedCache {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

/// Current wall-clock time in epoch milliseconds, used to stamp cached pages.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

/// Zotero reports the size of an item list in a `Total-Results` header. The
/// header is absent for some endpoints, so callers must treat `None` as
/// "unknown", never as zero.
fn parse_total_header(value: Option<&str>) -> Option<u32> {
    let raw = value?.trim();
    if raw.is_empty() {
        return None;
    }
    raw.parse::<u32>().ok()
}

/// Fallback for Zotero local API versions that provide pagination links but
/// omit `Total-Results`. This estimates the count from the last page range.
fn parse_last_page_start(value: &str) -> Option<u32> {
    value
        .split(',')
        .find(|part| part.contains("rel=\"last\"") || part.contains("rel=last"))
        .and_then(|part| part.split_once('<').map(|(_, rest)| rest))
        .and_then(|part| part.split_once('>').map(|(url, _)| url))
        .and_then(|url| url::Url::parse(url).ok())
        .and_then(|url| {
            url.query_pairs()
                .find(|(key, _)| key == "start")
                .and_then(|(_, start)| start.parse::<u32>().ok())
        })
}

#[cfg(test)]
mod tests {
    use super::{map_attachment, map_fulltext, map_reference, parse_total_header};
    use serde_json::json;

    #[test]
    fn total_header_parsing_handles_absent_and_malformed_values() {
        assert_eq!(parse_total_header(None), None);
        assert_eq!(parse_total_header(Some("")), None);
        assert_eq!(parse_total_header(Some("   ")), None);
        assert_eq!(parse_total_header(Some("abc")), None);
        assert_eq!(parse_total_header(Some("1842")), Some(1842));
        assert_eq!(parse_total_header(Some(" 1842 ")), Some(1842));
    }

    #[test]
    fn reference_mapping_survives_missing_optional_fields() {
        let item = json!({
            "key": "ABCD1234",
            "data": {
                "itemType": "journalArticle",
                "title": "A title",
                "creators": [{ "lastName": "Saputra" }]
            }
        });

        let reference = map_reference(&item).expect("item with key and data maps");
        assert_eq!(reference.key, "ABCD1234");
        assert_eq!(reference.creators, vec!["Saputra"]);
        assert_eq!(reference.year, None);
        assert_eq!(reference.doi, None);
    }

    #[test]
    fn reference_mapping_rejects_items_without_key() {
        let item = json!({ "data": { "title": "No key" } });
        assert!(map_reference(&item).is_none());
    }

    #[test]
    fn attachment_mapping_skips_notes_and_keeps_pdfs() {
        let note = json!({
            "key": "NOTE0001",
            "data": { "itemType": "note", "note": "hello" }
        });
        assert!(map_attachment(&note).is_none());

        let pdf = json!({
            "key": "PDF00001",
            "version": 12,
            "data": {
                "itemType": "attachment",
                "title": "Full Text PDF",
                "contentType": "application/pdf",
                "filename": "paper.pdf"
            }
        });
        let attachment = map_attachment(&pdf).expect("pdf attachment maps");
        assert_eq!(attachment.key, "PDF00001");
        assert_eq!(attachment.content_type.as_deref(), Some("application/pdf"));
        assert_eq!(attachment.version, Some(12));
    }

    #[test]
    fn fulltext_mapping_reads_pdf_pages_and_text_chars() {
        let pdf = json!({ "content": "abc", "indexedPages": 42, "totalPages": 50 });
        let report = map_fulltext(&pdf).expect("pdf fulltext maps");
        assert_eq!(report.content, "abc");
        assert_eq!(report.indexed_pages, Some(42));
        assert_eq!(report.total_pages, Some(50));
        assert_eq!(report.indexed_chars, None);

        let text = json!({ "content": "xyz", "indexedChars": 3, "totalChars": 4 });
        let report = map_fulltext(&text).expect("text fulltext maps");
        assert_eq!(report.indexed_chars, Some(3));
        assert_eq!(report.total_chars, Some(4));

        assert!(map_fulltext(&json!({ "indexedPages": 1 })).is_err());
    }
}

#[cfg(test)]
mod cache_tests {
    use super::{PersistedCache, PersistedCollections, PersistedPage, load_cache};
    use open_lecturer_api_types::ZoteroReferencePageResponse;
    use std::path::PathBuf;

    #[test]
    fn persisted_cache_round_trips() {
        let dir = temp_dir("roundtrip");
        let path = dir.join("cache.json");
        let payload = PersistedCache {
            pages: vec![PersistedPage {
                key: "collection|query|0|100".to_owned(),
                built_at: 42,
                page: reference_page(42),
            }],
            collections: Some(PersistedCollections {
                items: Vec::new(),
                built_at: 42,
            }),
        };
        std::fs::write(&path, serde_json::to_vec(&payload).unwrap()).unwrap();

        let loaded = load_cache(&path);
        assert_eq!(loaded.pages.len(), 1);
        assert_eq!(loaded.pages[0].built_at, 42);
        assert_eq!(loaded.collections.expect("collections persist").built_at, 42);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn missing_or_corrupt_cache_is_a_cold_start() {
        let missing = temp_dir("missing").join("absent.json");
        assert!(load_cache(&missing).pages.is_empty());

        let dir = temp_dir("corrupt");
        let corrupt = dir.join("cache.json");
        std::fs::write(&corrupt, b"{not json").unwrap();
        assert!(load_cache(&corrupt).pages.is_empty());
        std::fs::remove_dir_all(&dir).ok();
    }

    fn reference_page(built_at: i64) -> ZoteroReferencePageResponse {
        ZoteroReferencePageResponse {
            items: Vec::new(),
            total: Some(0),
            start: 0,
            limit: 100,
            source: Some("cache".to_owned()),
            built_at: Some(built_at),
        }
    }

    fn temp_dir(prefix: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "ol-zotero-cache-{prefix}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or_default()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }
}

#[cfg(test)]
mod create_item_tests {
    use super::*;

    fn request() -> ZoteroCreateItemRequest {
        ZoteroCreateItemRequest {
            item_type: Some("journalArticle".into()),
            title: "  A useful paper  ".into(),
            creators: vec![
                ZoteroCreateCreator {
                    first_name: Some("Jane".into()),
                    last_name: Some("Smith".into()),
                    name: None,
                },
                ZoteroCreateCreator {
                    first_name: None,
                    last_name: None,
                    name: Some("Consortium".into()),
                },
            ],
            date: Some("2024".into()),
            publication_title: Some("Journal of Tests".into()),
            doi: Some("10.1000/ABC".into()),
            url: Some("https://example.test/paper".into()),
            abstract_note: Some("An abstract.".into()),
        }
    }

    #[test]
    fn normalizes_doi_prefixes_and_case() {
        assert_eq!(normalize_doi("https://doi.org/10.1000/ABC"), "10.1000/abc");
        assert_eq!(normalize_doi("doi:10.1000/ABC"), "10.1000/abc");
        assert_eq!(normalize_doi(" 10.1000/ABC "), "10.1000/abc");
    }

    #[test]
    fn builds_a_connector_item_with_structured_creators() {
        let item = build_create_item(&request());
        assert_eq!(item["itemType"], "journalArticle");
        assert_eq!(item["title"], "A useful paper");
        assert_eq!(item["creators"][0]["firstName"], "Jane");
        assert_eq!(item["creators"][0]["lastName"], "Smith");
        assert_eq!(item["creators"][1]["name"], "Consortium");
        assert_eq!(item["publicationTitle"], "Journal of Tests");
        assert_eq!(item["DOI"], "10.1000/ABC");
        assert_eq!(item["abstractNote"], "An abstract.");
    }

    #[test]
    fn falls_back_to_journal_article_for_unknown_types() {
        let mut request = request();
        request.item_type = Some("not-a-zotero-type".into());
        assert_eq!(build_create_item(&request)["itemType"], "journalArticle");
    }
}
