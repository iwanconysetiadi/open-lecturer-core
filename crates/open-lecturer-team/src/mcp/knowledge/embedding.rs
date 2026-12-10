use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use open_lecturer_db::models::Provider;
use reqwest::Url;
use serde::Deserialize;
use serde_json::json;

const EMBEDDING_BATCH_SIZE: usize = 32;

#[derive(Clone)]
pub(crate) struct EmbeddingConfig {
    pub endpoint: String,
    pub model: String,
    pub provider_id: String,
    pub api_key: String,
}

impl EmbeddingConfig {
    pub fn model_key(&self) -> String {
        format!("{}:{}", self.provider_id, self.model)
    }
}

pub(super) struct EmbeddingClient {
    config: EmbeddingConfig,
    client: reqwest::blocking::Client,
}

#[derive(Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingItem>,
}

#[derive(Deserialize)]
struct EmbeddingItem {
    index: usize,
    embedding: Vec<f32>,
}

impl EmbeddingClient {
    pub fn new(config: EmbeddingConfig) -> Result<Self, String> {
        let client = reqwest::blocking::Client::builder()
            .timeout(Duration::from_secs(45))
            .build()
            .map_err(|_| "Unable to initialize embedding client".to_owned())?;
        Ok(Self { config, client })
    }

    pub fn model_key(&self) -> String {
        self.config.model_key()
    }

    pub fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, String> {
        let mut output = Vec::with_capacity(texts.len());
        for batch in texts.chunks(EMBEDDING_BATCH_SIZE) {
            let response = self
                .client
                .post(&self.config.endpoint)
                .bearer_auth(&self.config.api_key)
                .json(&json!({"model": self.config.model, "input": batch}))
                .send()
                .map_err(|_| "Embedding request failed".to_owned())?;
            if !response.status().is_success() {
                return Err(format!("Embedding provider returned HTTP {}", response.status()));
            }
            let mut data = response
                .json::<EmbeddingResponse>()
                .map_err(|_| "Embedding provider returned an invalid response".to_owned())?
                .data;
            data.sort_by_key(|item| item.index);
            if data.len() != batch.len()
                || data.iter().enumerate().any(|(index, item)| {
                    item.index != index
                        || item.embedding.is_empty()
                        || item.embedding.iter().any(|value| !value.is_finite())
                })
            {
                return Err("Embedding provider returned incomplete or invalid vectors".into());
            }
            output.extend(data.into_iter().map(|item| item.embedding));
        }
        Ok(output)
    }
}

pub(crate) fn select_config(providers: &[Provider], encryption_key: &[u8; 32]) -> Option<EmbeddingConfig> {
    for provider in providers.iter().filter(|provider| provider.enabled) {
        if !matches!(provider.platform.as_str(), "openai" | "custom" | "new-api") {
            continue;
        }
        let Ok(models): Result<Vec<String>, _> = serde_json::from_str(&provider.models) else {
            continue;
        };
        let enabled: std::collections::HashMap<String, bool> = provider
            .model_enabled
            .as_deref()
            .and_then(|value| serde_json::from_str(value).ok())
            .unwrap_or_default();
        let protocols: std::collections::HashMap<String, String> = provider
            .model_protocols
            .as_deref()
            .and_then(|value| serde_json::from_str(value).ok())
            .unwrap_or_default();

        for model in models {
            let normalized = model.to_ascii_lowercase();
            if enabled.get(&model) == Some(&false)
                || !looks_like_embedding_model(&normalized)
                || protocols.get(&model).is_some_and(|protocol| protocol != "openai")
            {
                continue;
            }
            let Ok(decrypted_key) = open_lecturer_common::decrypt_string(&provider.api_key_encrypted, encryption_key)
            else {
                continue;
            };
            let Some(api_key) = decrypted_key
                .split([',', '\n', '\r'])
                .map(str::trim)
                .find(|key| !key.is_empty())
            else {
                continue;
            };
            let Some(endpoint) = embedding_endpoint(&provider.base_url, provider.is_full_url) else {
                continue;
            };
            return Some(EmbeddingConfig {
                endpoint,
                model,
                provider_id: provider.id.clone(),
                api_key: api_key.to_owned(),
            });
        }
    }
    None
}

fn looks_like_embedding_model(model: &str) -> bool {
    !model.contains("rerank")
        && [
            "embedding",
            "embed",
            "bge-",
            "e5-",
            "gte-",
            "jina-embeddings",
            "voyage-",
        ]
        .iter()
        .any(|marker| model.contains(marker))
}

fn embedding_endpoint(base_url: &str, is_full_url: bool) -> Option<String> {
    let mut url = Url::parse(base_url.trim()).ok()?;
    let path = url.path().trim_end_matches('/');
    if path.ends_with("/embeddings") {
        return Some(url.to_string());
    }
    if is_full_url {
        if path.ends_with("/chat/completions") {
            let endpoint = path.strip_suffix("/chat/completions")?;
            url.set_path(&format!("{endpoint}/embeddings"));
            return Some(url.to_string());
        }
        return None;
    }
    let next_path = if path.split('/').any(|segment| segment == "v1") {
        format!("{path}/embeddings")
    } else {
        format!("{path}/v1/embeddings")
    };
    url.set_path(&next_path);
    Some(url.to_string())
}

pub(super) fn encode_vector(vector: &[f32]) -> String {
    let bytes: Vec<u8> = vector.iter().flat_map(|value| value.to_le_bytes()).collect();
    BASE64.encode(bytes)
}

pub(super) fn decode_vector(encoded: &str) -> Option<Vec<f32>> {
    let bytes = BASE64.decode(encoded).ok()?;
    if bytes.len() % 4 != 0 {
        return None;
    }
    Some(
        bytes
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect(),
    )
}

pub(super) fn cosine_similarity(left: &[f32], right: &[f32]) -> Option<f32> {
    if left.len() != right.len() || left.is_empty() {
        return None;
    }
    let (mut dot, mut left_norm, mut right_norm) = (0.0, 0.0, 0.0);
    for (a, b) in left.iter().zip(right) {
        dot += a * b;
        left_norm += a * a;
        right_norm += b * b;
    }
    if left_norm == 0.0 || right_norm == 0.0 {
        return None;
    }
    Some(dot / (left_norm.sqrt() * right_norm.sqrt()))
}
