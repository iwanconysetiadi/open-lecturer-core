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
        for (index, line) in text.lines().enumerate() {
            let line_number = (index + 1) as u32;
            for key in cited_keys(line) {
                keys.entry(key).or_default().push(CitationLocation {
                    file: file.clone(),
                    line: line_number,
                });
            }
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

/// All citation keys mentioned on one line, LaTeX and Markdown forms.
fn cited_keys(line: &str) -> Vec<String> {
    let mut keys = latex_cite_keys(line);
    keys.extend(markdown_cite_keys(line));
    keys
}

/// `\cite{a,b}`, `\citep[p. 3]{c}`, `\parencite*{d}` and friends.
fn latex_cite_keys(line: &str) -> Vec<String> {
    let bytes = line.as_bytes();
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
        let command = &line[index + 1..cursor];
        if !command.contains("cite") {
            index = cursor.max(index + 1);
            continue;
        }
        if cursor < bytes.len() && bytes[cursor] == b'*' {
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
        }
        if cursor < bytes.len() && bytes[cursor] == b'{' {
            let start = cursor + 1;
            if let Some(offset) = line[start..].find('}') {
                let end = start + offset;
                for key in line[start..end].split(',') {
                    let key = key.trim();
                    if !key.is_empty() {
                        keys.push(key.to_owned());
                    }
                }
                cursor = end + 1;
            }
        }
        index = cursor.max(index + 1);
    }
    keys
}

/// Pandoc-style `[@key]` and `[@a; @b, p. 3]`.
fn markdown_cite_keys(line: &str) -> Vec<String> {
    let mut keys = Vec::new();
    let mut rest = line;
    while let Some(start) = rest.find("[@") {
        let after = &rest[start + 2..];
        let Some(end) = after.find(']') else { break };
        for part in after[..end].split(';') {
            let token = part.trim().trim_start_matches('@').trim();
            let key = token
                .split(|c: char| c == ',' || c.is_whitespace())
                .next()
                .unwrap_or_default()
                .trim();
            if !key.is_empty() {
                keys.push(key.to_owned());
            }
        }
        rest = &after[end + 1..];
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
        assert_eq!(keys, vec!["alpha", "beta", "gamma", "delta"]);
    }

    #[test]
    fn markdown_forms_are_extracted() {
        let keys = cited_keys("Claims [@one; @two, p. 9] and [@three].");
        assert_eq!(keys, vec!["one", "two", "three"]);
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
