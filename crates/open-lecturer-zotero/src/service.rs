use std::time::Duration;

use open_lecturer_api_types::{ZoteroCollectionResponse, ZoteroReferenceResponse, ZoteroStatusResponse};
use reqwest::{Client, StatusCode};
use serde_json::Value;

use crate::error::ZoteroError;

const ZOTERO_API_BASE: &str = "http://localhost:23119/api/";

pub struct ZoteroService {
    client: Client,
}

impl ZoteroService {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(4))
            .build()
            .expect("the Zotero HTTP client configuration is valid");
        Self { client }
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

    pub async fn collections(&self) -> Result<Vec<ZoteroCollectionResponse>, ZoteroError> {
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
    ) -> Result<Vec<ZoteroReferenceResponse>, ZoteroError> {
        let path = match collection_key {
            Some(key) if is_zotero_key(key) => format!("users/0/collections/{key}/items"),
            Some(_) => return Err(ZoteroError::BadRequest("Invalid collection key".into())),
            None => "users/0/items/top".into(),
        };
        let mut params = vec![
            ("format", "json".to_owned()),
            ("start", start.to_string()),
            ("limit", limit.to_string()),
        ];
        if let Some(query) = query.map(str::trim).filter(|value| !value.is_empty()) {
            if query.len() > 200 {
                return Err(ZoteroError::BadRequest("Search query is too long".into()));
            }
            params.push(("q", query.to_owned()));
        }

        let values = self.get_json(&path, &params).await?;
        let Some(items) = values.as_array() else {
            return Err(ZoteroError::InvalidResponse);
        };

        Ok(items.iter().filter_map(map_reference).collect())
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

    async fn get_json(&self, path: &str, params: &[(&str, String)]) -> Result<Value, ZoteroError> {
        let response = self
            .client
            .get(format!("{ZOTERO_API_BASE}{path}"))
            .header("Zotero-API-Version", "3")
            .query(params)
            .send()
            .await
            .map_err(|_| ZoteroError::Unavailable)?;
        map_status(response.status())?;
        response.json().await.map_err(|_| ZoteroError::InvalidResponse)
    }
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
