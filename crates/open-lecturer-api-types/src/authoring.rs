use serde::{Deserialize, Serialize};

/// One known TeX engine and whether it is installed.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthoringEngineDto {
    /// Stable engine id (`xelatex`, `lualatex`, `tectonic`, `latexmk`, `pdflatex`).
    pub id: String,
    /// Human-facing label.
    pub label: String,
    pub available: bool,
    /// First line of `<engine> --version`, when it could be read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
}

/// `GET /api/authoring/engines` response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AuthoringEnginesResponse {
    pub engines: Vec<AuthoringEngineDto>,
    /// Engine the backend would use when the caller does not pin one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preferred: Option<String>,
}

/// `POST /api/authoring/latex/compile` request.
#[derive(Debug, Clone, Deserialize)]
pub struct LatexCompileRequest {
    /// Full LaTeX source. Bounded server-side.
    pub source: String,
    /// Optional project root containing the source and its referenced assets.
    #[serde(default)]
    pub workspace: Option<String>,
    /// Existing source path relative to `workspace`. Omit for generated documents.
    #[serde(default)]
    pub relative_path: Option<String>,
    /// Engine id; defaults to the server's preferred engine.
    #[serde(default)]
    pub engine: Option<String>,
}

/// One diagnostic parsed from the compiler log.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LatexDiagnosticDto {
    /// `error` or `warning`.
    pub severity: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u32>,
}

/// `POST /api/authoring/latex/compile` response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LatexCompileResponse {
    pub ok: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    /// Base64-encoded PDF bytes; absent when compilation failed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pdf_base64: Option<String>,
    /// Project-relative path where the generated PDF was saved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artifact_path: Option<String>,
    pub diagnostics: Vec<LatexDiagnosticDto>,
    /// Bounded compiler log tail for debugging.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log: Option<String>,
}
