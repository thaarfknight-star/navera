use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Instant;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedEntry {
    pub name: String,
    pub name_lower: String,
    pub path: String,
    pub parent: String,
    pub is_dir: bool,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub query: String,
    pub elapsed_ms: f64,
    pub total_indexed: usize,
    pub calc_result: Option<String>,
    pub matches: Vec<IndexedEntry>,
}

pub struct MftIndex {
    entries: Vec<IndexedEntry>,
    excludes: Vec<String>,
}

impl Default for MftIndex {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            excludes: vec![
                "node_modules".into(),
                "target".into(),
                ".git".into(),
                "$Recycle.Bin".into(),
            ],
        }
    }
}

impl MftIndex {
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn index_directory(&mut self, root: &Path, max_entries: usize) -> usize {
        let mut added = 0usize;
        let walker = WalkDir::new(root).into_iter().filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            !self.excludes.iter().any(|ex| ex.eq_ignore_ascii_case(&name))
        });

        for entry in walker.flatten() {
            if added >= max_entries {
                break;
            }
            let p = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let parent = p
                .parent()
                .map(|x| x.to_string_lossy().to_string())
                .unwrap_or_default();
            let size_bytes = entry.metadata().map(|m| if m.is_dir() { 0 } else { m.len() }).unwrap_or(0);
            self.entries.push(IndexedEntry {
                name_lower: name.to_lowercase(),
                name,
                path: p.to_string_lossy().to_string(),
                parent,
                is_dir: entry.file_type().is_dir(),
                size_bytes,
            });
            added += 1;
        }
        added
    }

    pub fn query(&self, raw_query: &str, limit: usize) -> SearchResponse {
        let start = Instant::now();
        let trimmed = raw_query.trim();
        let calc_result = eval_expression(trimmed).map(|v| {
            if (v - v.round()).abs() < 1e-9 {
                format!("{}", v.round() as i64)
            } else {
                format!("{:.6}", v).trim_end_matches('0').trim_end_matches('.').to_string()
            }
        });

        let q = trimmed.to_lowercase();
        let mut scored: Vec<(u8, &IndexedEntry)> = self
            .entries
            .iter()
            .filter_map(|e| {
                if q.is_empty() {
                    return Some((2, e));
                }
                if e.name_lower == q {
                    Some((0, e))
                } else if e.name_lower.starts_with(&q) {
                    Some((1, e))
                } else if e.name_lower.contains(&q) || e.path.to_lowercase().contains(&q) {
                    Some((2, e))
                } else {
                    None
                }
            })
            .collect();

        scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name_lower.cmp(&b.1.name_lower)));
        let matches = scored.into_iter().take(limit).map(|(_, e)| e.clone()).collect();

        SearchResponse {
            query: trimmed.to_string(),
            elapsed_ms: start.elapsed().as_secs_f64() * 1000.0,
            total_indexed: self.entries.len(),
            calc_result,
            matches,
        }
    }
}

/// Safe recursive-descent arithmetic evaluator for Alt+Space instant calculator.
pub fn eval_expression(input: &str) -> Option<f64> {
    let trimmed = input.trim();
    if trimmed.is_empty() || !trimmed.chars().any(|c| matches!(c, '+' | '-' | '*' | '/')) {
        return None;
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '*' | '/' | '(' | ')' | '.' | ' '))
    {
        return None;
    }
    let bytes: Vec<u8> = trimmed.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    let mut pos = 0usize;
    let val = parse_expr(&bytes, &mut pos)?;
    if pos == bytes.len() && val.is_finite() {
        Some(val)
    } else {
        None
    }
}

fn parse_expr(b: &[u8], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_term(b, pos)?;
    while *pos < b.len() {
        match b[*pos] {
            b'+' => { *pos += 1; lhs += parse_term(b, pos)?; }
            b'-' => { *pos += 1; lhs -= parse_term(b, pos)?; }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_term(b: &[u8], pos: &mut usize) -> Option<f64> {
    let mut lhs = parse_factor(b, pos)?;
    while *pos < b.len() {
        match b[*pos] {
            b'*' => { *pos += 1; lhs *= parse_factor(b, pos)?; }
            b'/' => {
                *pos += 1;
                let rhs = parse_factor(b, pos)?;
                if rhs.abs() < f64::EPSILON { return None; }
                lhs /= rhs;
            }
            _ => break,
        }
    }
    Some(lhs)
}

fn parse_factor(b: &[u8], pos: &mut usize) -> Option<f64> {
    if *pos >= b.len() { return None; }
    if b[*pos] == b'-' {
        *pos += 1;
        return Some(-parse_factor(b, pos)?);
    }
    if b[*pos] == b'(' {
        *pos += 1;
        let v = parse_expr(b, pos)?;
        if *pos < b.len() && b[*pos] == b')' {
            *pos += 1;
            return Some(v);
        }
        return None;
    }
    let start = *pos;
    while *pos < b.len() && (b[*pos].is_ascii_digit() || b[*pos] == b'.') {
        *pos += 1;
    }
    std::str::from_utf8(&b[start..*pos]).ok()?.parse::<f64>().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calc_evaluates_correctly() {
        assert_eq!(eval_expression("256 * 4"), Some(1024.0));
        assert_eq!(eval_expression("(10 + 20) / 5"), Some(6.0));
        assert_eq!(eval_expression("hello.rs"), None);
    }
}
