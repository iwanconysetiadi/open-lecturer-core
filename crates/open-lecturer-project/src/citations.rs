//! Deterministic citation-integrity scan for a project workspace.
//!
//! Reads LaTeX/Markdown sources for citation keys and `.bib` files for
//! definitions, then reports keys that are cited but undefined and entries that
//! are defined but never cited. No model is involved, so the result is stable
//! across runs and can gate "done".

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use open_lecturer_api_types::{CitationLocation, ProjectCitationsResponse};

/// Files larger than this are skipped: a 2 MB source is not a citation list.
const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// Directories that never contain manuscript sources.
const SKIP_DIRS: &[&str] = &["node_modules", "target", "dist", "out", "build", ".next", "vendor"];

/// Scan `root` for citation integrity and return a report for `project_id`.
pub fn scan(project_id: &str, root: &Path) -> ProjectCitationsResponse {
    let mut sources: Vec<PathBuf> = Vec::new();
    let mut bibs: Vec<PathBuf> = Vec::new();
    walk(root, &mut sources, &mut bibs);

    let mut definitions: BTreeSet<String> = BTreeSet::new();
    let mut bib_files: Vec<String> = Vec::new();
    for path in &bibs {
        let Some(text) = read_text(path) else { continue };
        definitions.extend(parse_bib_keys(&text));
        bib_files.push(relative(root, path));
    }
    bib_files.sort();

    let mut keys: BTreeMap<String, Vec<CitationLocation>> = BTreeMap::new();
    let mut files_scanned: u32 = 0;
    for path in &sources {
        let Some(text) = read_text(path) else { continue };
        files_scanned += 1;
        let file = relative(root, path);
        for (key, line) in cited_keys(&text) {
            keys.entry(key).or_default().push(CitationLocation {
                file: file.clone(),
                line,
            });
        }
    }

    let missing: Vec<String> = keys
        .keys()
        .filter(|key| !definitions.contains(*key))
        .cloned()
        .collect();
    let unused: Vec<String> = definitions
        .iter()
        .filter(|key| !keys.contains_key(*key))
        .cloned()
        .collect();

    ProjectCitationsResponse {
        project_id: project_id.to_owned(),
        files_scanned,
        bib_files,
        keys,
        missing,
        unused,
    }
}

/// Every citation key in `text`, with its 1-based line. Handles commands that
/// span lines, because a key list is sometimes wrapped by the editor.
fn cited_keys(text: &str) -> Vec<(String, u32)> {
    let mut keys = latex_cite_occurrences(text);
    keys.extend(markdown_cite_occurrences(text));
    keys.sort_by_key(|(_, offset)| *offset);
    keys.into_iter()
        .map(|(key, offset)| (key, line_at(text, offset)))
        .collect()
}

/// `\cite{a,b}`, `\citep[p. 3]{c}`, `\parencite*{d}` and friends.
fn latex_cite_occurrences(text: &str) -> Vec<(String, usize)> {
    let bytes = text.as_bytes();
    let mut keys = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'\\' {
            index += 1;
            continue;
        }
        let mut cursor = index + 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_alphabetic() {
            cursor += 1;
        }
        let command = &text[index + 1..cursor];
        if !command.contains("cite") {
            index = cursor.max(index + 1);
            continue;
        }
        if cursor < bytes.len() && bytes[cursor] == b'*' {
            cursor += 1;
        }
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        while cursor < bytes.len() && bytes[cursor] == b'[' {
            let mut depth = 0usize;
            while cursor < bytes.len() {
                match bytes[cursor] {
                    b'[' => depth += 1,
                    b']' => {
                        depth -= 1;
                        if depth == 0 {
                            cursor += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                cursor += 1;
            }
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
        }
        if cursor < bytes.len() && bytes[cursor] == b'{' {
            let start = cursor + 1;
            if let Some(offset) = text[start..].find('}') {
                let end = start + offset;
                let body = &text[start..end];
                for part in body.split(',') {
                    let trimmed = part.trim_start();
                    let key_end = trimmed
                        .find(|c: char| c == ',' || c.is_whitespace())
                        .unwrap_or(trimmed.len());
                    let key = &trimmed[..key_end];
                    if !key.is_empty() {
                        // Point at the command, not the key: a wrapped key list
                        // should still link to the line the reader must open.
                        keys.push((key.to_owned(), index));
                    }
                }
                cursor = end + 1;
            }
        }
        index = cursor.max(index + 1);
    }
    keys
}

/// Pandoc-style `[@key]` and `[@a; @b, p. 3]`, possibly wrapped across lines.
fn markdown_cite_occurrences(text: &str) -> Vec<(String, usize)> {
    let mut keys = Vec::new();
    let mut rest_start = 0usize;
    while let Some(found) = text[rest_start..].find("[@") {
        let open = rest_start + found;
        let after = open + 2;
        let Some(close_offset) = text[after..].find(']') else { break };
        let close = after + close_offset;
        let body = &text[after..close];
        for part in body.split(';') {
            let trimmed = part.trim_start().trim_start_matches('@').trim();
            let key_end = trimmed
                .find(|c: char| c == ',' || c.is_whitespace())
                .unwrap_or(trimmed.len());
            let key = &trimmed[..key_end];
            if !key.is_empty() {
                keys.push((key.to_owned(), open));
            }
        }
        rest_start = close + 1;
    }
    keys
}

/// Keys defined by `@article{key,` / `@book(key,` entries.
fn parse_bib_keys(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut keys = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'@' {
            index += 1;
            continue;
        }
        let mut cursor = index + 1;
        while cursor < bytes.len() && bytes[cursor].is_ascii_alphabetic() {
            cursor += 1;
        }
        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if cursor < bytes.len() && (bytes[cursor] == b'{' || bytes[cursor] == b'(') {
            cursor += 1;
            while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                cursor += 1;
            }
            let start = cursor;
            while cursor < bytes.len()
                && !matches!(bytes[cursor], b',' | b'}' | b')')
                && !bytes[cursor].is_ascii_whitespace()
            {
                cursor += 1;
            }
            let key = text[start..cursor].trim();
            if !key.is_empty() {
                keys.push(key.to_owned());
            }
        }
        index = cursor.max(index + 1);
    }
    keys
}

fn line_at(text: &str, offset: usize) -> u32 {
    let end = offset.min(text.len());
    (text[..end].bytes().filter(|byte| *byte == b'\n').count() + 1) as u32
}

fn walk(dir: &Path, sources: &mut Vec<PathBuf>, bibs: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(file_type) = entry.file_type() else { continue };
        if file_type.is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with('.') || SKIP_DIRS.contains(&name.as_str()) {
                continue;
            }
            walk(&path, sources, bibs);
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let Some(extension) = path.extension().and_then(|value| value.to_str()) else {
            continue;
        };
        match extension.to_ascii_lowercase().as_str() {
            "tex" | "md" | "markdown" => sources.push(path),
            "bib" => bibs.push(path),
            _ => {}
        }
    }
}

fn read_text(path: &Path) -> Option<String> {
    let metadata = fs::metadata(path).ok()?;
    if metadata.len() > MAX_FILE_BYTES {
        return None;
    }
    match fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(_) => fs::read(path).ok().map(|bytes| String::from_utf8_lossy(&bytes).into_owned()),
    }
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::{cited_keys, parse_bib_keys, scan};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn latex_forms_are_extracted() {
        let keys = cited_keys(r"See \cite{alpha,beta} and \citep[p. 3]{gamma} and \parencite*{delta}.");
        let names: Vec<&str> = keys.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(names, vec!["alpha", "beta", "gamma", "delta"]);
    }

    #[test]
    fn markdown_forms_are_extracted() {
        let keys = cited_keys("Claims [@one; @two, p. 9] and [@three].");
        let names: Vec<&str> = keys.iter().map(|(key, _)| key.as_str()).collect();
        assert_eq!(names, vec!["one", "two", "three"]);
    }

    #[test]
    fn citation_wrapped_across_lines_keeps_its_line_numbers() {
        let text = "Intro\n\\cite{\n  alpha,\n  beta\n}\nEnd";
        let keys = cited_keys(text);
        assert_eq!(keys[0].0, "alpha");
        assert_eq!(keys[0].1, 2, "command line, not the key line");
        assert_eq!(keys[1].0, "beta");
        assert_eq!(keys[1].1, 2);
    }

    #[test]
    fn non_citation_commands_are_ignored() {
        let keys = cited_keys(r"\section{Intro} \label{sec:intro} \ref{sec:intro}");
        assert!(keys.is_empty(), "unexpected keys: {keys:?}");
    }

    #[test]
    fn bib_keys_are_parsed_across_entry_shapes() {
        let text = "@article{alpha,\n title={A}\n}\n@book(beta, title={B})\n@misc{ gamma ,}";
        let keys = parse_bib_keys(text);
        assert_eq!(keys, vec!["alpha", "beta", "gamma"]);
    }

    #[test]
    fn scan_reports_missing_and_unused_keys() {
        let dir = temp_dir("scan");
        fs::create_dir_all(dir.join("chapters")).unwrap();
        fs::write(
            dir.join("chapters/ch01.tex"),
            "Text \\cite{alpha,missing} and [@alpha].\n",
        )
        .unwrap();
        fs::write(dir.join("references.bib"), "@article{alpha,\n}\n@book{unused,\n}\n").unwrap();
        fs::create_dir_all(dir.join(".git")).unwrap();
        fs::write(dir.join(".git/hidden.tex"), "\\cite{hidden}").unwrap();

        let report = scan("project-1", &dir);
        assert_eq!(report.files_scanned, 1);
        assert_eq!(report.bib_files, vec!["references.bib"]);
        assert_eq!(report.missing, vec!["missing"]);
        assert_eq!(report.unused, vec!["unused"]);
        assert!(report.keys.contains_key("alpha"));
        assert!(!report.keys.contains_key("hidden"), "hidden directories must be skipped");
        assert_eq!(report.keys["alpha"].len(), 2);

        fs::remove_dir_all(&dir).ok();
    }

    fn temp_dir(prefix: &str) -> PathBuf {
        let base = std::env::temp_dir();
        let unique = format!(
            "ol-citations-{prefix}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|value| value.as_nanos())
                .unwrap_or_default()
        );
        let dir = base.join(unique);
        fs::create_dir_all(&dir).unwrap();
        dir
    }
}
