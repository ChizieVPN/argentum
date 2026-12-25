//! Importing bookmarks from Google Chrome.
//!
//! Two formats are supported, because those are the two a user can actually get
//! hold of:
//!
//! * the **profile file** — `~/.config/google-chrome/Default/Bookmarks`
//!   (Windows: `%LOCALAPPDATA%\Google\Chrome\User Data\Default\Bookmarks`,
//!   macOS: `~/Library/Application Support/Google/Chrome/Default/Bookmarks`),
//!   which is JSON;
//! * the **HTML export** produced by `chrome://bookmarks` → *Export bookmarks*
//!   (Netscape bookmark file format).
//!
//! Chrome timestamps count microseconds since 1601-01-01; [`chrome_time_to_unix`]
//! converts them into the seconds-since-1970 the rest of Argentum uses.

use serde_json::Value;

/// Microseconds between the Chrome/Windows epoch (1601-01-01) and the Unix epoch.
const CHROME_EPOCH_OFFSET_MICROS: i64 = 11_644_473_600 * 1_000_000;

/// A bookmark recognised in a Chrome export, before it is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportedBookmark {
    /// Title Chrome stored for the bookmark.
    pub title: String,
    /// Target URL.
    pub url: String,
    /// Folder path (innermost folder name), if the bookmark is in one.
    pub folder: Option<String>,
    /// Creation time as a Unix timestamp, when Chrome had one.
    pub added_at: Option<u64>,
}

/// Why an import could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportError {
    /// The JSON profile file was malformed.
    Json(String),
    /// The JSON parsed but had no `roots` object — not a Chrome bookmarks file.
    MissingRoots,
}

impl std::fmt::Display for ImportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImportError::Json(message) => write!(f, "invalid Bookmarks JSON: {message}"),
            ImportError::MissingRoots => {
                write!(f, "not a Chrome bookmarks file: no \"roots\" object")
            }
        }
    }
}

impl std::error::Error for ImportError {}

/// Converts a Chrome timestamp (microseconds since 1601-01-01) to Unix seconds.
///
/// Returns `None` for timestamps before 1970, which cannot be represented.
pub fn chrome_time_to_unix(chrome_micros: i64) -> Option<u64> {
    let unix_micros = chrome_micros.checked_sub(CHROME_EPOCH_OFFSET_MICROS)?;
    if unix_micros < 0 {
        return None;
    }
    Some((unix_micros / 1_000_000) as u64)
}

/// Parses a Chrome `Bookmarks` profile file.
///
/// `bookmark_bar` entries end up without a folder (they are the ones shown on
/// the bar), while `other` and `synced` entries keep their root as a folder so
/// nothing is lost.
pub fn parse_bookmarks_json(json: &str) -> Result<Vec<ImportedBookmark>, ImportError> {
    let root: Value =
        serde_json::from_str(json).map_err(|err| ImportError::Json(err.to_string()))?;
    let roots = root
        .get("roots")
        .and_then(Value::as_object)
        .ok_or(ImportError::MissingRoots)?;

    let mut imported = Vec::new();
    if let Some(bar) = roots.get("bookmark_bar") {
        collect_json_children(bar, None, &mut imported);
    }
    for (key, fallback) in [("other", "Other bookmarks"), ("synced", "Mobile bookmarks")] {
        if let Some(node) = roots.get(key) {
            let name = node.get("name").and_then(Value::as_str).unwrap_or(fallback);
            collect_json_children(node, Some(name), &mut imported);
        }
    }
    Ok(imported)
}

fn collect_json_children(node: &Value, folder: Option<&str>, out: &mut Vec<ImportedBookmark>) {
    let Some(children) = node.get("children").and_then(Value::as_array) else {
        return;
    };
    for child in children {
        collect_json_node(child, folder, out);
    }
}

fn collect_json_node(node: &Value, folder: Option<&str>, out: &mut Vec<ImportedBookmark>) {
    if node.get("type").and_then(Value::as_str) == Some("url") {
        let url = node.get("url").and_then(Value::as_str).unwrap_or("").trim();
        if url.is_empty() {
            return;
        }
        let title = node
            .get("name")
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
            .unwrap_or(url);
        let added_at = node
            .get("date_added")
            .and_then(|value| match value {
                Value::String(raw) => raw.parse::<i64>().ok(),
                Value::Number(number) => number.as_i64(),
                _ => None,
            })
            .and_then(chrome_time_to_unix);
        out.push(ImportedBookmark {
            title: title.to_string(),
            url: url.to_string(),
            folder: folder.map(str::to_string),
            added_at,
        });
        return;
    }

    // A folder: its own name becomes the folder for everything inside it.
    let name = node.get("name").and_then(Value::as_str);
    let child_folder = name.or(folder);
    collect_json_children(node, child_folder, out);
}

/// Parses a Netscape bookmark file, as exported by `chrome://bookmarks`.
///
/// The parser is deliberately forgiving: it does not build a DOM, it only
/// follows `<DL>`/`</DL>` pairs to track the current folder and picks up
/// `<A HREF>` (bookmarks) and `<H3>` (folder names).
pub fn parse_bookmarks_html(html: &str) -> Result<Vec<ImportedBookmark>, ImportError> {
    let lower = html.to_ascii_lowercase();
    let mut imported = Vec::new();
    let mut folders: Vec<String> = Vec::new();
    let mut pending_folder: Option<String> = None;
    let mut cursor = 0;

    while let Some(offset) = lower[cursor..].find('<') {
        let start = cursor + offset;
        let Some(tag_len) = lower[start..].find('>') else {
            break;
        };
        let tag_end = start + tag_len + 1;
        let tag = &html[start..tag_end];
        let tag_lower = &lower[start..tag_end];
        cursor = tag_end;

        let closing = tag_lower.starts_with("</");
        match (tag_name(tag_lower), closing) {
            ("dl", false) => {
                if let Some(folder) = pending_folder.take() {
                    folders.push(folder);
                }
            }
            ("dl", true) => {
                folders.pop();
            }
            ("h3", false) => {
                let (text, next) = text_until(html, &lower, cursor, "</h3>");
                cursor = next;
                let name = decode_html_entities(text.trim());
                if !name.is_empty() {
                    pending_folder = Some(name);
                }
            }
            ("a", false) => {
                let (text, next) = text_until(html, &lower, cursor, "</a>");
                cursor = next;
                let Some(url) = attr(tag, "href") else {
                    continue;
                };
                let url = url.trim().to_string();
                if url.is_empty() {
                    continue;
                }
                let title = decode_html_entities(text.trim());
                let added_at = attr(tag, "add_date").and_then(|raw| parse_html_timestamp(&raw));
                imported.push(ImportedBookmark {
                    title: if title.is_empty() { url.clone() } else { title },
                    url,
                    folder: folders.last().cloned(),
                    added_at,
                });
            }
            _ => {}
        }
    }
    Ok(imported)
}

/// Timestamps in the HTML export are Unix seconds, but some exports carry
/// microsecond 1601-based values; both are accepted.
fn parse_html_timestamp(raw: &str) -> Option<u64> {
    let value = raw.trim().parse::<i64>().ok()?;
    if value >= 1_000_000_000_000 {
        chrome_time_to_unix(value)
    } else if value >= 0 {
        Some(value as u64)
    } else {
        None
    }
}

/// Name of a tag, lowercased and without `<`, `</` or attributes.
fn tag_name(tag_lower: &str) -> &str {
    let body = tag_lower.strip_prefix('<').unwrap_or(tag_lower);
    let body = body.strip_prefix('/').unwrap_or(body);
    let end = body
        .find(|c: char| !c.is_ascii_alphanumeric())
        .unwrap_or(body.len());
    &body[..end]
}

/// Text between `cursor` and the next occurrence of `needle_lower`.
///
/// The second value is the cursor position the caller should continue from.
fn text_until<'a>(
    html: &'a str,
    lower: &str,
    cursor: usize,
    needle_lower: &str,
) -> (&'a str, usize) {
    match lower[cursor..].find(needle_lower) {
        Some(offset) => {
            let end = cursor + offset;
            (&html[cursor..end], end + needle_lower.len())
        }
        None => (&html[cursor..], html.len()),
    }
}

/// Reads an attribute value out of a raw start tag.
fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{name}=");
    let mut search_from = 0;
    while let Some(offset) = lower[search_from..].find(&needle) {
        let at = search_from + offset;
        let boundary = at == 0 || !lower.as_bytes()[at - 1].is_ascii_alphanumeric();
        if !boundary {
            search_from = at + needle.len();
            continue;
        }
        let rest = &tag[at + needle.len()..];
        let value = if let Some(quote_rest) = rest.strip_prefix('"') {
            quote_rest.split('"').next().unwrap_or("")
        } else if let Some(quote_rest) = rest.strip_prefix('\'') {
            quote_rest.split('\'').next().unwrap_or("")
        } else {
            rest.split(|c: char| c.is_whitespace() || c == '>')
                .next()
                .unwrap_or("")
        };
        return Some(decode_html_entities(value));
    }
    None
}

/// Decodes the HTML entities that show up in bookmark titles.
///
/// Covers the named entities Chrome writes plus numeric `&#123;` / `&#x1F;`
/// escapes. Unknown entities are left untouched rather than dropped.
pub fn decode_html_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(position) = rest.find('&') {
        out.push_str(&rest[..position]);
        rest = &rest[position..];
        let entity_end = rest.find(';').filter(|end| *end <= 10);
        let Some(end) = entity_end else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let entity = &rest[1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            "nbsp" => Some('\u{a0}'),
            _ => decode_numeric_entity(entity),
        };
        match decoded {
            Some(character) => {
                out.push(character);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn decode_numeric_entity(entity: &str) -> Option<char> {
    let digits = entity.strip_prefix('#')?;
    let code = match digits.strip_prefix(['x', 'X']) {
        Some(hex) => u32::from_str_radix(hex, 16).ok()?,
        None => digits.parse::<u32>().ok()?,
    };
    char::from_u32(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE_JSON: &str = r#"
    {
      "checksum": "abc",
      "roots": {
        "bookmark_bar": {
          "children": [
            {
              "date_added": "13348540800000000",
              "name": "Rust",
              "type": "url",
              "url": "https://www.rust-lang.org/"
            },
            {
              "children": [
                {
                  "name": "Docs",
                  "type": "url",
                  "url": "https://docs.rs/"
                }
              ],
              "name": "Dev",
              "type": "folder"
            }
          ],
          "name": "Bookmarks bar",
          "type": "folder"
        },
        "other": {
          "children": [
            {
              "name": "Example",
              "type": "url",
              "url": "https://example.com/"
            }
          ],
          "name": "Other bookmarks",
          "type": "folder"
        },
        "synced": {
          "children": [],
          "name": "Mobile bookmarks",
          "type": "folder"
        }
      },
      "version": 1
    }
    "#;

    #[test]
    fn chrome_timestamps_are_converted() {
        assert_eq!(
            chrome_time_to_unix(0),
            None,
            "1601 is before the Unix epoch"
        );
        assert_eq!(chrome_time_to_unix(11_644_473_600 * 1_000_000), Some(0));
        assert_eq!(
            chrome_time_to_unix(11_644_473_600 * 1_000_000 + 1_700_000_000 * 1_000_000),
            Some(1_700_000_000)
        );
        assert_eq!(chrome_time_to_unix(i64::MIN), None);
    }

    #[test]
    fn json_imports_the_bar_and_other_bookmarks() {
        let imported = parse_bookmarks_json(SAMPLE_JSON).expect("valid JSON");
        let urls: Vec<&str> = imported.iter().map(|item| item.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://www.rust-lang.org/",
                "https://docs.rs/",
                "https://example.com/"
            ]
        );
    }

    #[test]
    fn json_keeps_folders() {
        let imported = parse_bookmarks_json(SAMPLE_JSON).expect("valid JSON");
        assert_eq!(imported[0].folder, None, "bar bookmarks live on the bar");
        assert_eq!(imported[1].folder.as_deref(), Some("Dev"));
        assert_eq!(imported[1].title, "Docs");
        assert_eq!(
            imported[2].folder.as_deref(),
            Some("Other bookmarks"),
            "hidden roots become folders so nothing is lost"
        );
    }

    #[test]
    fn json_converts_dates() {
        let imported = parse_bookmarks_json(SAMPLE_JSON).expect("valid JSON");
        assert_eq!(imported[0].added_at, Some(1_704_067_200));
        assert_eq!(
            imported[1].added_at, None,
            "no date_added means no timestamp"
        );
    }

    #[test]
    fn json_errors_are_reported() {
        assert!(matches!(
            parse_bookmarks_json("{ not json"),
            Err(ImportError::Json(_))
        ));
        assert_eq!(
            parse_bookmarks_json("{\"version\": 1}"),
            Err(ImportError::MissingRoots)
        );
    }

    #[test]
    fn json_skips_empty_urls_and_uses_the_url_as_title() {
        let json = r#"{"roots": {"bookmark_bar": {"children": [
            {"name": "", "type": "url", "url": "https://nameless.test/"},
            {"name": "Broken", "type": "url", "url": "   "}
        ]}}}"#;
        let imported = parse_bookmarks_json(json).expect("valid JSON");
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].title, "https://nameless.test/");
    }

    const SAMPLE_HTML: &str = r#"<!DOCTYPE NETSCAPE-Bookmark-file-1>
<META HTTP-EQUIV="Content-Type" CONTENT="text/html; charset=UTF-8">
<TITLE>Bookmarks</TITLE>
<H1>Bookmarks</H1>
<DL><p>
    <DT><H3 ADD_DATE="1700000000" LAST_MODIFIED="1700000100">Dev &amp; tools</H3>
    <DL><p>
        <DT><A HREF="https://www.rust-lang.org/" ADD_DATE="1704067200" ICON="data:image/png;base64,AA==">Rust &lt;lang&gt;</A>
        <DT><A HREF="https://docs.rs/">Docs</A>
    </DL><p>
    <DT><A HREF="https://example.com/?a=1&amp;b=2">Example &#8212; home</A>
</DL><p>
"#;

    #[test]
    fn html_imports_bookmarks_and_entities() {
        let imported = parse_bookmarks_html(SAMPLE_HTML).expect("valid HTML");
        let urls: Vec<&str> = imported.iter().map(|item| item.url.as_str()).collect();
        assert_eq!(
            urls,
            vec![
                "https://www.rust-lang.org/",
                "https://docs.rs/",
                "https://example.com/?a=1&b=2"
            ]
        );
        assert_eq!(imported[0].title, "Rust <lang>");
        assert_eq!(imported[2].title, "Example — home");
    }

    #[test]
    fn html_tracks_folder_nesting() {
        let imported = parse_bookmarks_html(SAMPLE_HTML).expect("valid HTML");
        assert_eq!(imported[0].folder.as_deref(), Some("Dev & tools"));
        assert_eq!(imported[1].folder.as_deref(), Some("Dev & tools"));
        assert_eq!(imported[2].folder, None, "the folder was closed by </DL>");
    }

    #[test]
    fn html_converts_add_date() {
        let imported = parse_bookmarks_html(SAMPLE_HTML).expect("valid HTML");
        assert_eq!(imported[0].added_at, Some(1_704_067_200));
        assert_eq!(imported[1].added_at, None);
    }

    #[test]
    fn html_without_bookmarks_is_empty_not_an_error() {
        let imported = parse_bookmarks_html("<html><body>nothing here</body></html>")
            .expect("no error for markup without bookmarks");
        assert!(imported.is_empty());
        let truncated = parse_bookmarks_html("<DL><DT><A HREF=\"https://a.test\">A");
        assert_eq!(truncated.expect("tolerant parse").len(), 1);
    }

    #[test]
    fn entity_decoding_covers_the_useful_cases() {
        assert_eq!(decode_html_entities("a &amp; b"), "a & b");
        assert_eq!(decode_html_entities("&lt;tag&gt;"), "<tag>");
        assert_eq!(decode_html_entities("&quot;x&quot;"), "\"x\"");
        assert_eq!(decode_html_entities("it&apos;s"), "it's");
        assert_eq!(decode_html_entities("a&nbsp;b"), "a\u{a0}b");
        assert_eq!(decode_html_entities("&#65;&#x42;"), "AB");
        assert_eq!(decode_html_entities("100% & more"), "100% & more");
        assert_eq!(decode_html_entities("&unknown;"), "&unknown;");
    }

    #[test]
    fn attributes_are_read_without_prefix_confusion() {
        let tag = "<A HREF=\"https://a.test\" ICONHREF=\"no\" ADD_DATE=\"1\">";
        assert_eq!(attr(tag, "href").as_deref(), Some("https://a.test"));
        assert_eq!(attr(tag, "add_date").as_deref(), Some("1"));
        assert_eq!(attr(tag, "icon").as_deref(), None);
    }
}
