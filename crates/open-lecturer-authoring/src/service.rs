use std::path::{Path, PathBuf};
use std::time::Duration;

use base64::Engine as _;
use open_lecturer_api_types::{
    AuthoringEngineDto, AuthoringEnginesResponse, LatexCompileRequest, LatexCompileResponse, LatexDiagnosticDto,
};
use open_lecturer_runtime::{Builder, resolve_command_path};

use crate::error::AuthoringError;

/// Known engines, in preference order. XeLaTeX and LuaLaTeX come first because
/// the bundled Beamer theme expects a Unicode-capable engine.
const ENGINE_ORDER: &[&str] = &["xelatex", "lualatex", "tectonic", "latexmk", "pdflatex"];
const MAX_SOURCE_BYTES: usize = 2 * 1024 * 1024;
const MAX_LOG_BYTES: usize = 8 * 1024;
const MAX_DIAGNOSTICS: usize = 50;
const COMPILE_TIMEOUT_SECS: u64 = 120;
const VERSION_TIMEOUT_SECS: u64 = 5;

fn label_for(id: &str) -> &'static str {
    match id {
        "xelatex" => "XeLaTeX",
        "lualatex" => "LuaLaTeX",
        "tectonic" => "Tectonic",
        "latexmk" => "latexmk",
        "pdflatex" => "pdfLaTeX",
        _ => "LaTeX",
    }
}

async fn read_version(path: &Path) -> Option<String> {
    let mut builder = Builder::clean_cli(path);
    builder.arg("--version");
    let output = tokio::time::timeout(Duration::from_secs(VERSION_TIMEOUT_SECS), builder.output())
        .await
        .ok()?
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let first = text.lines().next()?.trim();
    if first.is_empty() {
        None
    } else {
        Some(first.to_string())
    }
}

/// Discover known engines and their versions.
pub async fn detect_engines() -> AuthoringEnginesResponse {
    let mut engines = Vec::with_capacity(ENGINE_ORDER.len());
    for id in ENGINE_ORDER {
        let path = resolve_command_path(id);
        let available = path.is_some();
        let version = match path.as_deref() {
            Some(path) if available => read_version(path).await,
            _ => None,
        };
        engines.push(AuthoringEngineDto {
            id: (*id).to_string(),
            label: label_for(id).to_string(),
            available,
            version,
        });
    }
    let preferred = preferred_engine(&engines);
    AuthoringEnginesResponse { engines, preferred }
}

/// First available engine in preference order.
pub fn preferred_engine(engines: &[AuthoringEngineDto]) -> Option<String> {
    ENGINE_ORDER
        .iter()
        .find(|id| engines.iter().any(|engine| engine.id == **id && engine.available))
        .map(|id| (*id).to_string())
}

/// Resolve a whitelisted engine id to its executable path.
fn resolve_engine(requested: Option<&str>) -> Result<(String, PathBuf), AuthoringError> {
    if let Some(id) = requested {
        if !ENGINE_ORDER.contains(&id) {
            return Err(AuthoringError::EngineUnavailable(id.to_string()));
        }
        let path = resolve_command_path(id).ok_or_else(|| AuthoringError::EngineUnavailable(id.to_string()))?;
        return Ok((id.to_string(), path));
    }
    for id in ENGINE_ORDER {
        if let Some(path) = resolve_command_path(id) {
            return Ok(((*id).to_string(), path));
        }
    }
    Err(AuthoringError::EngineNotFound)
}

fn compile_args(engine: &str, dir: &Path) -> Vec<String> {
    let out = dir.display().to_string();
    match engine {
        "latexmk" => vec![
            "-pdf".to_string(),
            "-interaction=nonstopmode".to_string(),
            "-halt-on-error".to_string(),
            format!("-outdir={out}"),
            "main.tex".to_string(),
        ],
        "tectonic" => vec![
            "-X".to_string(),
            "compile".to_string(),
            "--outdir".to_string(),
            out,
            "main.tex".to_string(),
        ],
        _ => vec![
            "-interaction=nonstopmode".to_string(),
            "-halt-on-error".to_string(),
            format!("-output-directory={out}"),
            "main.tex".to_string(),
        ],
    }
}

async fn read_log(dir: &Path) -> Option<String> {
    let log = tokio::fs::read_to_string(dir.join("main.log")).await.ok()?;
    Some(clip_log(&log, MAX_LOG_BYTES))
}

/// Keep the tail of the log, snapping to a UTF-8 boundary.
pub fn clip_log(log: &str, max_bytes: usize) -> String {
    if log.len() <= max_bytes {
        return log.to_string();
    }
    let mut start = log.len() - max_bytes;
    while start < log.len() && !log.is_char_boundary(start) {
        start += 1;
    }
    format!("…(truncated)\n{}", &log[start..])
}

/// Parse the common LaTeX log shapes into structured diagnostics.
pub fn parse_diagnostics(log: &str) -> Vec<LatexDiagnosticDto> {
    let mut diagnostics = Vec::new();
    for line in log.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(message) = trimmed.strip_prefix('!') {
            diagnostics.push(LatexDiagnosticDto {
                severity: "error".to_string(),
                message: message.trim().to_string(),
                file: None,
                line: None,
            });
        } else if trimmed.contains("Warning:") {
            diagnostics.push(LatexDiagnosticDto {
                severity: "warning".to_string(),
                message: trimmed.to_string(),
                file: None,
                line: None,
            });
        } else if let Some(diagnostic) = parse_file_line(trimmed) {
            diagnostics.push(diagnostic);
        }
        if diagnostics.len() >= MAX_DIAGNOSTICS {
            break;
        }
    }
    diagnostics
}

fn parse_file_line(line: &str) -> Option<LatexDiagnosticDto> {
    let (file, rest) = line.split_once(':')?;
    if !file.ends_with(".tex") {
        return None;
    }
    let (line_number, message) = rest.split_once(':')?;
    let line = line_number.trim().parse::<u32>().ok()?;
    let message = message.trim();
    if message.is_empty() {
        return None;
    }
    Some(LatexDiagnosticDto {
        severity: "error".to_string(),
        message: message.to_string(),
        file: Some(file.to_string()),
        line: Some(line),
    })
}

/// Compile LaTeX source in an isolated scratch directory. The directory is
/// removed when the `TempDir` is dropped, including on error.
pub async fn compile_latex(
    work_dir: &Path,
    request: LatexCompileRequest,
) -> Result<LatexCompileResponse, AuthoringError> {
    if request.source.len() > MAX_SOURCE_BYTES {
        return Err(AuthoringError::SourceTooLarge(MAX_SOURCE_BYTES));
    }

    let (engine, program) = resolve_engine(request.engine.as_deref())?;

    tokio::fs::create_dir_all(work_dir).await?;
    let dir = tempfile::Builder::new().prefix("latex-").tempdir_in(work_dir)?;
    tokio::fs::write(dir.path().join("main.tex"), request.source.as_bytes()).await?;

    let args = compile_args(&engine, dir.path());
    let mut builder = Builder::clean_cli(program.as_os_str());
    builder.args(args);
    builder.current_dir(dir.path());

    let output = tokio::time::timeout(Duration::from_secs(COMPILE_TIMEOUT_SECS), builder.output())
        .await
        .map_err(|_| AuthoringError::Timeout)??;

    let log = read_log(dir.path()).await;
    let mut diagnostics = log.as_deref().map(parse_diagnostics).unwrap_or_default();

    let pdf = if output.status.success() {
        tokio::fs::read(dir.path().join("main.pdf")).await.ok()
    } else {
        None
    };
    let pdf_base64 = pdf.map(|bytes| base64::engine::general_purpose::STANDARD.encode(bytes));

    if pdf_base64.is_none() {
        if diagnostics.is_empty() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let message = stderr
                .lines()
                .rev()
                .find(|line| !line.trim().is_empty())
                .map(str::trim)
                .unwrap_or("LaTeX compilation failed")
                .to_string();
            diagnostics.push(LatexDiagnosticDto {
                severity: "error".to_string(),
                message,
                file: None,
                line: None,
            });
        } else if output.status.success() {
            diagnostics.push(LatexDiagnosticDto {
                severity: "error".to_string(),
                message: "compilation finished but no PDF was produced".to_string(),
                file: None,
                line: None,
            });
        }
    }

    Ok(LatexCompileResponse {
        ok: pdf_base64.is_some(),
        engine: Some(engine),
        pdf_base64,
        diagnostics,
        log,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(id: &str, available: bool) -> AuthoringEngineDto {
        AuthoringEngineDto {
            id: id.to_string(),
            label: id.to_string(),
            available,
            version: None,
        }
    }

    #[test]
    fn prefers_xelatex_over_pdflatex() {
        let engines = vec![engine("pdflatex", true), engine("xelatex", true)];
        assert_eq!(preferred_engine(&engines), Some("xelatex".to_string()));
    }

    #[test]
    fn ignores_unavailable_engines() {
        let engines = vec![engine("xelatex", false), engine("tectonic", true)];
        assert_eq!(preferred_engine(&engines), Some("tectonic".to_string()));
    }

    #[test]
    fn parses_bang_and_file_line_diagnostics() {
        let log = "! Undefined control sequence.\n./main.tex:12: LaTeX Error: Something bad.\nLaTeX Warning: Reference `x' undefined.\n";
        let diagnostics = parse_diagnostics(log);
        assert_eq!(diagnostics.len(), 3);
        assert_eq!(diagnostics[0].severity, "error");
        assert_eq!(diagnostics[1].line, Some(12));
        assert_eq!(diagnostics[1].file.as_deref(), Some("./main.tex"));
        assert_eq!(diagnostics[2].severity, "warning");
    }

    #[test]
    fn clips_log_on_char_boundary() {
        let log = "é".repeat(10);
        let clipped = clip_log(&log, 5);
        assert!(clipped.contains("truncated"));
    }

    #[test]
    fn rejects_unknown_engine_ids() {
        let error = resolve_engine(Some("bash")).expect_err("bash must not be accepted");
        assert!(matches!(error, AuthoringError::EngineUnavailable(id) if id == "bash"));
    }
}
