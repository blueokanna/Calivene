use nextjson::formats::{Yaml, decode_with};
use nextjson::{Error, NsonDeserialize, Result};
use std::borrow::Cow;
use std::collections::BTreeSet;

pub(crate) fn decode_project_yaml<T: for<'de> NsonDeserialize<'de>>(source: &[u8]) -> Result<T> {
    let source = source.strip_prefix(b"\xef\xbb\xbf").unwrap_or(source);
    let Ok(text) = std::str::from_utf8(source) else {
        return decode_with(source, Yaml);
    };
    let normalized = normalize_layout(text)?;
    decode_with(normalized.as_bytes(), Yaml)
}

fn is_item(text: &str) -> bool {
    text.starts_with("- ") || text.trim_end() == "-"
}

fn block_entry(entry: &str) -> Option<(&str, &str)> {
    if entry.starts_with(['{', '[', '|', '>']) {
        return None;
    }
    let quote = entry.starts_with(['\'', '"']).then(|| entry.as_bytes()[0]);
    let (index, _) = entry.match_indices(':').find(|&(index, _)| {
        let tail = &entry[index + 1..];
        (tail.is_empty() || tail.starts_with(char::is_whitespace))
            && quote.is_none_or(|q| entry[..index].trim_end().as_bytes().last() == Some(&q))
    })?;
    Some((&entry[..index], entry[index + 1..].trim()))
}

// NextJson 0.1.6 infers a child from the next physical line and requires
// sequence items to be indented. Keep scalar parsing entirely in NextJson.
fn normalize_layout(text: &str) -> Result<Cow<'_, str>> {
    let mut lines = text.split_inclusive('\n').enumerate().peekable();
    let mut block_indent = None;
    let mut lists = Vec::new();
    let mut mappings: Vec<(usize, BTreeSet<&str>)> = Vec::new();
    let mut output = String::new();
    let mut copied = 0;
    let mut offset = 0;
    while let Some((number, line)) = lines.next() {
        let start = offset;
        offset += line.len();
        let content = line.trim_start_matches(' ');
        let indent = line.len() - content.len();
        if content.trim_end().is_empty() {
            continue;
        }
        let literal = block_indent.is_some_and(|level| indent > level);
        if !literal {
            block_indent = None;
            if content.starts_with('#') {
                continue;
            }
            while lists
                .last()
                .is_some_and(|&level| indent < level || (indent == level && !is_item(content)))
            {
                lists.pop();
            }
        }
        if !lists.is_empty() {
            output.push_str(&text[copied..start]);
            output.extend(std::iter::repeat_n(' ', lists.len()));
            copied = start;
        }
        if literal {
            continue;
        }
        while mappings.last().is_some_and(|&(level, _)| level > indent) {
            mappings.pop();
        }
        let entry = content
            .strip_prefix("- ")
            .unwrap_or(content)
            .trim_start_matches(' ');
        let level = line.len() - entry.len();
        let Some((key, tail)) = block_entry(entry) else {
            if entry.starts_with(['|', '>']) {
                block_indent = Some(indent);
            }
            continue;
        };
        if mappings.last().is_none_or(|&(i, _)| i != level) {
            if mappings.len() >= 128 {
                return Err(Error::custom("yaml: nesting limit exceeded"));
            }
            mappings.push((level, BTreeSet::new()));
        }
        // NextJson otherwise silently keeps the last occurrence in block maps.
        let raw_name = key.trim_end();
        let name = raw_name
            .strip_prefix('"')
            .and_then(|s| s.strip_suffix('"'))
            .or_else(|| {
                raw_name
                    .strip_prefix('\'')
                    .and_then(|s| s.strip_suffix('\''))
            })
            .unwrap_or(raw_name);
        if !mappings.last_mut().unwrap().1.insert(name) {
            return Err(Error::custom(format!(
                "yaml: duplicate key {name:?} on line {}",
                number + 1
            )));
        }
        // NextJson treats quotes in a plain key as delimiters. Rust type names
        // such as Box<dyn Trait + 'static> are valid plain YAML keys.
        if name == raw_name && name.contains(['\'', '"']) {
            let key_start = start + level;
            output.push_str(&text[copied..key_start]);
            output.push('\'');
            output.push_str(&name.replace('\'', "''"));
            output.push('\'');
            copied = key_start + name.len();
        }
        if tail.starts_with(['|', '>']) {
            block_indent = Some(level);
        }
        if !tail.is_empty() && !tail.starts_with('#') {
            continue;
        }
        let end = offset;
        while lines.peek().is_some_and(|(_, line)| {
            let trimmed = line.trim_start();
            trimmed.is_empty() || trimmed.starts_with('#')
        }) {
            offset += lines.next().unwrap().1.len();
        }
        let has_child = lines.peek().is_some_and(|(_, line)| {
            let next = line.trim_start_matches(' ');
            let next_indent = line.len() - next.len();
            if next_indent == level && is_item(next) {
                lists.push(level);
                return true;
            }
            next_indent > level
        });
        if tail.is_empty()
            && end == offset
            && (has_child || (level == indent && lines.peek().is_some()))
        {
            continue;
        }
        if output.capacity() == 0 {
            output.reserve(text.len());
        }
        output.push_str(&text[copied..start + level + key.len() + 1]);
        if !has_child {
            output.push_str(" null");
        }
        output.push('\n');
        copied = offset;
    }
    if copied == 0 {
        Ok(Cow::Borrowed(text))
    } else {
        output.push_str(&text[copied..]);
        Ok(Cow::Owned(output))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nextjson::Value;

    #[test]
    fn handles_flutter_spacing_comments_and_implicit_null_without_touching_block_text() {
        let yaml = b"\xef\xbb\xbfname: demo\r\ndescription: |-\r\n  nested:\r\n  # literal\r\ndependencies: # SDK\r\n\r\n # comment\r\n  flutter:\r\n    sdk: flutter\r\n  web: 'https://example.org/a#b'\r\n  any: # unspecified\r\n  last:";
        let doc: Value = decode_project_yaml(yaml).unwrap();
        assert_eq!(doc["description"].as_str(), Some("nested:\n# literal"));
        let deps = &doc["dependencies"];
        assert_eq!(deps["flutter"]["sdk"].as_str(), Some("flutter"));
        assert_eq!(deps["web"].as_str(), Some("https://example.org/a#b"));
        assert_eq!(deps.get("any"), Some(&Value::Null));
        assert_eq!(deps.get("last"), Some(&Value::Null));
    }

    #[test]
    fn preserves_sibling_scopes_and_indentless_lists() {
        let yaml = b"'cargo: options': # comment\n\n- name: debug\n  flags:\n  - --locked\n  - --offline\n- name: release\n  flags: []\nurl: https://example.org:8443/a#ref\n";
        let doc: Value = decode_project_yaml(yaml).unwrap();
        let items = &doc["cargo: options"];
        assert_eq!(items[0]["flags"][1].as_str(), Some("--offline"));
        assert_eq!(items[1]["name"].as_str(), Some("release"));
        assert_eq!(doc["url"].as_str(), Some("https://example.org:8443/a#ref"));
        let doc: Value =
            decode_project_yaml(b"items:\n- empty:\n  other: 2\n- empty: # none\n").unwrap();
        assert_eq!(doc["items"][0].get("empty"), Some(&Value::Null));
        assert_eq!(doc["items"][1].get("empty"), Some(&Value::Null));
        let doc: Value =
            decode_project_yaml(b"dart_type_rename:\n  Box<dyn Trait + 'static>: DartName\n")
                .unwrap();
        assert_eq!(
            doc["dart_type_rename"]["Box<dyn Trait + 'static>"].as_str(),
            Some("DartName")
        );
    }

    #[test]
    fn rejects_duplicate_block_keys_with_the_original_line_number() {
        let yaml = b"cargo:\n  # comment\n  debug: {}\n  'debug': {}";
        let err = decode_project_yaml::<Value>(yaml).unwrap_err();
        assert!(
            err.to_string()
                .contains("duplicate key \"debug\" on line 4")
        );
        assert!(decode_project_yaml::<Value>(b"name: \xff").is_err());
        assert!(matches!(
            normalize_layout("name: demo\nversion: 1.0.0").unwrap(),
            Cow::Borrowed(_)
        ));
    }

    #[test]
    fn rejects_multiple_documents_and_bad_indentation() {
        for source in ["name: a\n---\nname: b", "name: a\n  nested: b"] {
            assert!(decode_project_yaml::<Value>(source.as_bytes()).is_err());
        }
    }
}
