use anyhow::Result;
use ignore::WalkBuilder;
use regex::Regex;
use serde::Serialize;
use std::path::Path;
use std::sync::Arc;

#[derive(Debug, Clone, Serialize)]
pub struct SearchResult {
    pub path: String,
    pub line_number: usize,
    pub line: String,
    pub match_start: usize,
    pub match_end: usize,
}

#[derive(Debug, Clone)]
pub struct SearchQuery {
    pub pattern: String,
    pub case_sensitive: bool,
    pub regex: bool,
    pub max_results: usize,
    pub include_patterns: Vec<String>,
}

impl Default for SearchQuery {
    fn default() -> Self {
        Self {
            pattern: String::new(),
            case_sensitive: false,
            regex: false,
            max_results: 50,
            include_patterns: vec!["*.md".to_string(), "*.loom".to_string()],
        }
    }
}

pub struct SearchEngine;

impl SearchEngine {
    pub fn search(root: &Path, query: &SearchQuery) -> Result<Vec<SearchResult>> {
        let pattern = if query.regex {
            query.pattern.clone()
        } else {
            regex::escape(&query.pattern)
        };

        let re_flags = if query.case_sensitive { "" } else { "(?i)" };
        let re_str = format!("{re_flags}{pattern}");
        let re = Regex::new(&re_str)?;
        let re = Arc::new(re);

        let mut results = Vec::new();
        let max = query.max_results;

        let walker = WalkBuilder::new(root)
            .hidden(false)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .max_depth(Some(20))
            .build();

        for entry in walker.flatten().take(10_000) {
            if results.len() >= max {
                break;
            }

            let path = entry.path();
            if !path.is_file() {
                continue;
            }

            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            let is_match = query.include_patterns.iter().any(|p| {
                if p.starts_with("*.") {
                    ext == &p[2..]
                } else {
                    path.to_string_lossy().contains(p.trim_start_matches('*'))
                }
            });
            if !query.include_patterns.is_empty() && !is_match {
                continue;
            }

            if let Ok(content) = std::fs::read_to_string(path) {
                for (i, line) in content.lines().enumerate() {
                    if results.len() >= max {
                        break;
                    }
                    if let Some(m) = re.find(line) {
                        results.push(SearchResult {
                            path: path.to_string_lossy().to_string(),
                            line_number: i + 1,
                            line: line.to_string(),
                            match_start: m.start(),
                            match_end: m.end(),
                        });
                    }
                }
            }
        }

        results.sort_by(|a, b| a.path.cmp(&b.path).then(a.line_number.cmp(&b.line_number)));
        results.truncate(max);
        Ok(results)
    }

    pub fn search_in_file(path: &Path, query: &SearchQuery) -> Result<Vec<SearchResult>> {
        let pattern = if query.regex {
            query.pattern.clone()
        } else {
            regex::escape(&query.pattern)
        };

        let re = Regex::new(&format!(
            "{}{pattern}",
            if query.case_sensitive { "" } else { "(?i)" }
        ))?;

        let content = std::fs::read_to_string(path)?;
        let mut results = Vec::new();

        for (i, line) in content.lines().enumerate() {
            if results.len() >= query.max_results {
                break;
            }
            if let Some(m) = re.find(line) {
                results.push(SearchResult {
                    path: path.to_string_lossy().to_string(),
                    line_number: i + 1,
                    line: line.to_string(),
                    match_start: m.start(),
                    match_end: m.end(),
                });
            }
        }

        Ok(results)
    }

    pub fn fuzzy_find(root: &Path, query: &str, max: usize) -> Result<Vec<String>> {
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();

        let walker = WalkBuilder::new(root)
            .hidden(false)
            .git_ignore(true)
            .max_depth(Some(10))
            .build();

        for entry in walker.flatten().take(5_000) {
            if results.len() >= max {
                break;
            }
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();

            if name.contains(&query_lower) {
                results.push(path.to_string_lossy().to_string());
            }
        }

        results.truncate(max);
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_basic_search() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("test.md");
        std::fs::write(&file, "hello world\nfoo bar\nhello again").unwrap();

        let query = SearchQuery {
            pattern: "hello".to_string(),
            ..Default::default()
        };

        let results = SearchEngine::search(dir.path(), &query).unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].line, "hello world");
        assert_eq!(results[1].line, "hello again");
    }

    #[test]
    fn test_case_insensitive() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("test.md");
        std::fs::write(&file, "Hello World\ngoodbye").unwrap();

        let query = SearchQuery {
            pattern: "hello".to_string(),
            case_sensitive: false,
            ..Default::default()
        };

        let results = SearchEngine::search(dir.path(), &query).unwrap();
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn test_fuzzy_find() {
        let dir = TempDir::new().unwrap();
        std::fs::write(dir.path().join("my-document.md"), "content").unwrap();
        std::fs::write(dir.path().join("other-notes.md"), "content").unwrap();

        let results = SearchEngine::fuzzy_find(dir.path(), "doc", 10).unwrap();
        assert_eq!(results.len(), 1);
        assert!(results[0].contains("my-document"));
    }
}
