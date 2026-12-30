//! Private answers use explicit Telegram entities. Model text never selects a
//! parse mode or a preview URL. Citation offsets are supplied separately.
use serde_json::{Value, json};

pub const STYLE: &str = "Use short paragraphs separated by blank lines. For longer answers use ## headings, - bullets, **bold** key phrases, *italics* and inline backticks where useful. Avoid tables and HTML.";
const LIMIT: usize = 1800;

#[derive(Default)]
struct Page {
    text: String,
    entities: Vec<Value>,
    units: usize,
}
impl Page {
    fn push(&mut self, text: &str, style: Option<&str>) {
        let length = text.encode_utf16().count();
        if let Some(kind) = style
            && length > 0
            && self.entities.len() < 90
        {
            self.entities
                .push(json!({"type":kind,"offset":self.units,"length":length}));
        }
        self.units += length;
        self.text.push_str(text);
    }

    fn line(&mut self, mut line: &str) {
        if let Some(title) = line
            .strip_prefix("### ")
            .or_else(|| line.strip_prefix("## "))
            .or_else(|| line.strip_prefix("# "))
        {
            self.push(title, Some("bold"));
            return;
        }
        if let Some(item) = line.strip_prefix("- ") {
            self.push("• ", None);
            line = item;
        }
        while let Some(i) = line.find(['*', '`']) {
            self.push(&line[..i], None);
            line = &line[i..];
            let (marker, style) = if line.starts_with("**") {
                ("**", "bold")
            } else if line.starts_with('*') {
                ("*", "italic")
            } else {
                ("`", "code")
            };
            line = &line[marker.len()..];
            if let Some((span, rest)) = line.split_once(marker)
                && !span.is_empty()
                && span.trim() == span
                && self.entities.len() < 90
            {
                self.push(span, Some(style));
                line = rest;
            } else {
                self.push(marker, None);
            }
        }
        self.push(line, None);
    }
}

pub fn pages(mut text: &str) -> Vec<(String, Vec<Value>)> {
    let mut pages = Vec::new();
    text = text.trim();
    let mut fenced = false;
    while !text.is_empty() {
        let mut units = 0;
        let end = text
            .char_indices()
            .find_map(|(i, ch)| {
                units += ch.len_utf16();
                (units > LIMIT).then_some(i)
            })
            .unwrap_or(text.len());
        let prefix = &text[..end];
        let cut = if end == text.len() {
            end
        } else {
            prefix
                .rfind("\n\n")
                .filter(|&n| n > end / 3)
                .or_else(|| prefix.rfind('\n').filter(|&n| n > end / 3))
                .or_else(|| prefix.rfind(char::is_whitespace))
                .unwrap_or(end)
        };
        let mut page = Page::default();
        for line in text[..cut].trim_end_matches('\n').split('\n') {
            if line.starts_with("```") {
                fenced = !fenced;
                continue;
            }
            if !page.text.is_empty() {
                page.push("\n", None);
            }
            if fenced {
                page.push(line, Some("code"));
            } else {
                page.line(line);
            }
        }
        if !page.text.trim().is_empty() {
            pages.push((page.text, page.entities));
        }
        text = text[cut..].trim_start();
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offsets_and_pagination() {
        let input = format!(
            "## 🙂 Plan\n- **First** *then* `x`\n\n{}",
            "🙂".repeat(2200)
        );
        let result = pages(&input);
        assert_eq!(result[0].0, "🙂 Plan\n• First then x");
        assert_eq!(
            result[0].1[1],
            json!({"type":"bold","offset":10,"length":5})
        );
        assert_eq!(result[0].1[2]["type"], "italic");
        assert_eq!(result[0].1[3]["type"], "code");
        assert!(
            result
                .iter()
                .all(|(text, _)| text.encode_utf16().count() <= LIMIT)
        );
        assert_eq!(
            result
                .iter()
                .skip(1)
                .map(|p| p.0.chars().count())
                .sum::<usize>(),
            2200
        );
    }
}
