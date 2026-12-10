use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::embedding::{EmbeddingClient, encode_vector};

pub(super) const MAX_FILE_BYTES: usize = 1_048_576;
const MAX_DOCUMENTS: usize = 256;

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Chunk {
    pub start_line: usize,
    pub end_line: usize,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedding: Option<String>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Artifact {
    pub id: String,
    pub path: String,
    pub version: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedding_model: Option<String>,
    pub chunks: Vec<Chunk>,
}

pub(super) struct Store {
    pub root: PathBuf,
    directory: PathBuf,
}

pub(super) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub(super) fn prefix(text: &str, bytes: usize) -> &str {
    &text[..text.floor_char_boundary(bytes.min(text.len()))]
}

fn read_limited(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|_| "Unable to read artifact".to_owned())?;
    let mut bytes = Vec::new();
    file.take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > limit {
        return Err(format!("Artifact exceeds the {limit}-byte limit"));
    }
    Ok(bytes)
}

impl Store {
    pub fn open(workspace: &str, team_id: &str) -> Result<Self, String> {
        if workspace.trim().is_empty() {
            return Err("Team has no workspace".into());
        }
        let root = fs::canonicalize(workspace).map_err(|_| "Team workspace is unavailable")?;
        if !root.is_dir() {
            return Err("Team workspace is not a directory".into());
        }
        let namespace = digest(team_id.as_bytes());
        let mut directory = root.clone();
        for component in [".open-lecturer", "team-knowledge", &namespace[..24]] {
            directory.push(component);
            fs::create_dir_all(&directory).map_err(|e| e.to_string())?;
            directory = fs::canonicalize(&directory).map_err(|e| e.to_string())?;
            if !directory.starts_with(&root) {
                return Err("Knowledge directory escapes the team workspace".into());
            }
        }
        let ignore = directory.join(".gitignore");
        if let Ok(mut file) = fs::OpenOptions::new().write(true).create_new(true).open(ignore) {
            // Keep internal indexes out of Git and the project's artifact browser.
            std::io::Write::write_all(&mut file, b"*\n").map_err(|e| e.to_string())?;
        }
        Ok(Self { root, directory })
    }

    pub fn source(&self, path: &str) -> Result<PathBuf, String> {
        let candidate = Path::new(path);
        let candidate = if candidate.is_absolute() {
            candidate.to_owned()
        } else {
            self.root.join(candidate)
        };
        let resolved = fs::canonicalize(candidate).map_err(|_| "Artifact source is unavailable")?;
        if !resolved.starts_with(&self.root) || !resolved.is_file() {
            return Err("Artifact must be a file inside the team workspace".into());
        }
        let relative = resolved.strip_prefix(&self.root).map_err(|e| e.to_string())?;
        if relative.components().any(|part| {
            let part = part.as_os_str().to_string_lossy();
            part.starts_with('.') && part != ".open-lecturer"
        }) {
            return Err("Hidden files are not eligible for knowledge ingestion".into());
        }
        let extension = resolved
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !matches!(
            extension.as_str(),
            "md" | "txt" | "csv" | "tsv" | "json" | "tex" | "rs" | "py" | "ts" | "tsx" | "js" | "yaml" | "yml"
        ) {
            return Err("Unsupported artifact format; ingest a UTF-8 text export instead".into());
        }
        Ok(resolved)
    }

    pub fn ingest(&self, path: &str, embedder: Option<&EmbeddingClient>) -> Result<Artifact, String> {
        let source = self.source(path)?;
        let bytes = read_limited(&source, MAX_FILE_BYTES)?;
        let text = std::str::from_utf8(&bytes).map_err(|_| "Artifact must contain UTF-8 text")?;
        if text.contains('\0') {
            return Err("Binary artifacts are not supported".into());
        }
        let relative = source
            .strip_prefix(&self.root)
            .map_err(|e| e.to_string())?
            .to_string_lossy()
            .replace('\\', "/");
        let id = digest(relative.as_bytes())[..24].to_owned();
        let version = digest(&bytes);
        let index_path = self.directory.join(format!("{id}.json"));
        if index_path.exists() {
            let current = self.load(&id)?;
            if current.version == version
                && embedder.is_none_or(|client| {
                    current.embedding_model.as_deref() == Some(client.model_key().as_str())
                        && current.chunks.iter().all(|chunk| chunk.embedding.is_some())
                })
            {
                return Ok(current);
            }
        } else if self.ids()?.len() >= MAX_DOCUMENTS {
            return Err("Team knowledge index is full (256 artifacts)".into());
        }
        let mut chunks = Vec::new();
        let mut start = 0;
        let mut start_line = 1;
        while start < text.len() {
            let cap = (start + 2048).min(text.len());
            let mut end = text.floor_char_boundary(cap);
            if end < text.len()
                && let Some(offset) = text[start..end].rfind('\n').filter(|offset| *offset >= 1024)
            {
                end = start + offset + 1;
            }
            let part = &text[start..end];
            let newlines = part.bytes().filter(|byte| *byte == b'\n').count();
            chunks.push(Chunk {
                start_line,
                end_line: start_line + newlines - usize::from(part.ends_with('\n')),
                text: part.to_owned(),
                embedding: None,
            });
            start_line += newlines;
            start = end;
        }
        let mut embedding_model = None;
        if let Some(embedder) = embedder {
            let texts: Vec<_> = chunks.iter().map(|chunk| chunk.text.clone()).collect();
            match embedder.embed(&texts) {
                Ok(vectors) if vectors.len() == chunks.len() => {
                    for (chunk, vector) in chunks.iter_mut().zip(vectors) {
                        chunk.embedding = Some(encode_vector(&vector));
                    }
                    embedding_model = Some(embedder.model_key());
                }
                Ok(_) => tracing::warn!(path = %relative, "embedding count mismatch; retaining keyword index"),
                Err(error) => tracing::warn!(path = %relative, %error, "embedding failed; retaining keyword index"),
            }
        }
        let artifact = Artifact {
            id,
            path: relative,
            version,
            embedding_model,
            chunks,
        };
        let temporary = self
            .directory
            .join(format!("{}.tmp", open_lecturer_common::generate_id()));
        let encoded = serde_json::to_vec(&artifact).map_err(|e| e.to_string())?;
        fs::write(&temporary, encoded).map_err(|e| e.to_string())?;
        if let Err(error) = fs::rename(&temporary, &index_path) {
            let _ = fs::remove_file(&temporary);
            return Err(error.to_string());
        }
        Ok(artifact)
    }

    pub fn load(&self, id: &str) -> Result<Artifact, String> {
        if id.len() != 24 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("Invalid artifact_id".into());
        }
        let path = self.directory.join(format!("{id}.json"));
        let path = fs::canonicalize(path).map_err(|_| "Unknown artifact_id")?;
        if !path.starts_with(&self.directory) {
            return Err("Invalid artifact index path".into());
        }
        let bytes = read_limited(&path, MAX_FILE_BYTES * 8)?;
        let artifact: Artifact = serde_json::from_slice(&bytes).map_err(|_| "Invalid artifact index")?;
        if artifact.id != id {
            return Err("Artifact index identity mismatch".into());
        }
        Ok(artifact)
    }

    pub fn ids(&self) -> Result<Vec<String>, String> {
        let mut paths: Vec<_> = fs::read_dir(&self.directory)
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|extension| extension == "json"))
            .take(MAX_DOCUMENTS + 1)
            .collect();
        if paths.len() > MAX_DOCUMENTS {
            return Err("Knowledge index exceeds its document limit".into());
        }
        paths.sort();
        Ok(paths
            .iter()
            .filter_map(|path| path.file_stem().and_then(|id| id.to_str()).map(str::to_owned))
            .collect())
    }

    pub fn is_current(&self, artifact: &Artifact) -> bool {
        self.source(&artifact.path)
            .and_then(|path| read_limited(&path, MAX_FILE_BYTES))
            .is_ok_and(|bytes| digest(&bytes) == artifact.version)
    }

    pub fn archive(&self, text: &str, embedder: Option<&EmbeddingClient>) -> Result<Artifact, String> {
        if text.len() > MAX_FILE_BYTES {
            return Err("Message archive exceeds its size limit".into());
        }
        let name = format!("message-{}.md", digest(text.as_bytes()));
        let path = self.directory.join(name);
        if path.exists() {
            let canonical = fs::canonicalize(&path).map_err(|e| e.to_string())?;
            if !canonical.starts_with(&self.directory) {
                return Err("Invalid message archive path".into());
            }
            if read_limited(&canonical, MAX_FILE_BYTES)? != text.as_bytes() {
                return Err("Message archive content mismatch".into());
            }
        } else {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map_err(|e| e.to_string())?;
            std::io::Write::write_all(&mut file, text.as_bytes()).map_err(|e| e.to_string())?;
        }
        self.ingest(path.to_str().ok_or("Artifact path is not UTF-8")?, embedder)
    }
}
