//! Address bar (omnibox) input resolution.
//!
//! Decides whether the text typed into the address bar is a URL to navigate to
//! or a search query, and normalises it into something the browser engine can
//! load. The heuristics intentionally mirror Chrome so that users switching
//! from Google Chrome never have to think about the difference.

use url::Url;

/// Search engine used when the input is not a URL.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum SearchEngine {
    /// Google (default, matches Chrome).
    #[default]
    Google,
    /// DuckDuckGo.
    DuckDuckGo,
    /// Brave Search.
    Brave,
    /// Yandex.
    Yandex,
    /// Startpage.
    Startpage,
}

impl SearchEngine {
    /// Every supported engine, in the order they are offered in settings.
    pub const ALL: [SearchEngine; 5] = [
        SearchEngine::Google,
        SearchEngine::DuckDuckGo,
        SearchEngine::Brave,
        SearchEngine::Yandex,
        SearchEngine::Startpage,
    ];

    /// Short stable identifier, also used in settings files.
    pub fn name(self) -> &'static str {
        match self {
            SearchEngine::Google => "google",
            SearchEngine::DuckDuckGo => "duckduckgo",
            SearchEngine::Brave => "brave",
            SearchEngine::Yandex => "yandex",
            SearchEngine::Startpage => "startpage",
        }
    }

    /// Parses a value produced by [`SearchEngine::name`].
    pub fn from_name(name: &str) -> Option<Self> {
        let needle = name.trim().to_ascii_lowercase();
        SearchEngine::ALL
            .into_iter()
            .find(|engine| engine.name() == needle.as_str())
    }

    /// Builds the search results URL for `query`.
    pub fn query_url(self, query: &str) -> String {
        let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
        match self {
            SearchEngine::Google => format!("https://www.google.com/search?q={encoded}"),
            SearchEngine::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded}"),
            SearchEngine::Brave => format!("https://search.brave.com/search?q={encoded}"),
            SearchEngine::Yandex => format!("https://yandex.ru/search/?text={encoded}"),
            SearchEngine::Startpage => {
                format!("https://www.startpage.com/sp/search?query={encoded}")
            }
        }
    }
}

/// What the address bar decided to do with the user's input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Navigation {
    /// Navigate to this already-normalised URL.
    Url(String),
    /// Run this text through a search engine.
    Search {
        /// The raw query, as typed.
        query: String,
        /// Engine that should handle the query.
        engine: SearchEngine,
    },
    /// Nothing to do (the input was empty).
    Empty,
}

impl Navigation {
    /// `true` when there is nothing to navigate to.
    pub fn is_empty(&self) -> bool {
        matches!(self, Navigation::Empty)
    }

    /// The URL the browser should actually load, if any.
    pub fn target(&self) -> Option<String> {
        match self {
            Navigation::Url(url) => Some(url.clone()),
            Navigation::Search { query, engine } => Some(engine.query_url(query)),
            Navigation::Empty => None,
        }
    }

    /// The search query, when the input was treated as a search.
    pub fn query(&self) -> Option<&str> {
        match self {
            Navigation::Search { query, .. } => Some(query),
            _ => None,
        }
    }
}

/// Schemes that are allowed to be navigated to directly.
const ALLOWED_SCHEMES: &[&str] = &[
    "http",
    "https",
    "file",
    "about",
    "chrome",
    "view-source",
    "argentum",
];

/// Schemes that are never navigated to from the address bar: they either run
/// script (`javascript:`) or smuggle content past the origin model (`data:`).
/// Chrome sends these to the search engine, and so do we.
const BLOCKED_SCHEMES: &[&str] = &["javascript", "data", "vbscript", "blob", "filesystem"];

/// Resolves address-bar input into a navigation decision.
///
/// ```
/// # use argentum_core::url_bar::{resolve, Navigation, SearchEngine};
/// match resolve("localhost:3000", SearchEngine::Google) {
///     Navigation::Url(url) => assert_eq!(url, "http://localhost:3000/"),
///     other => panic!("expected a URL, got {other:?}"),
/// }
/// ```
pub fn resolve(input: &str, engine: SearchEngine) -> Navigation {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Navigation::Empty;
    }

    // "?query" always searches, even for something that would parse as a URL.
    if let Some(rest) = trimmed.strip_prefix('?') {
        let query = rest.trim();
        if query.is_empty() {
            return Navigation::Empty;
        }
        return search(query, engine);
    }

    if let Some((raw_scheme, _)) = split_scheme(trimmed) {
        let scheme = raw_scheme.to_ascii_lowercase();
        if ALLOWED_SCHEMES.contains(&scheme.as_str()) && !has_whitespace(trimmed) {
            if let Ok(url) = Url::parse(trimmed) {
                return Navigation::Url(url.to_string());
            }
        }
        if BLOCKED_SCHEMES.contains(&scheme.as_str()) {
            return search(trimmed, engine);
        }
        // A scheme-shaped prefix can also be a host and a port, e.g.
        // "localhost:3000" or "example.com:8080/path". A port is required here,
        // otherwise "mailto:someone@example.com" would look like a host.
        if let Some(navigation) = host_port_navigation(trimmed) {
            return navigation;
        }
        return search(trimmed, engine);
    }

    if let Some(navigation) = bare_host_navigation(trimmed) {
        return navigation;
    }
    search(trimmed, engine)
}

fn search(query: &str, engine: SearchEngine) -> Navigation {
    Navigation::Search {
        query: query.to_string(),
        engine,
    }
}

/// Splits `scheme:rest`, returning `None` when the prefix is not a valid scheme.
fn split_scheme(input: &str) -> Option<(&str, &str)> {
    let colon = input.find(':')?;
    let scheme = &input[..colon];
    let mut chars = scheme.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
        return None;
    }
    Some((scheme, &input[colon..]))
}

fn has_whitespace(input: &str) -> bool {
    input.chars().any(char::is_whitespace)
}

/// The authority part of a host-like input: everything before `/`, `?` or `#`,
/// with any `user:password@` prefix removed.
fn authority_of(input: &str) -> &str {
    let end = input.find(['/', '?', '#']).unwrap_or(input.len());
    let head = &input[..end];
    match head.rsplit_once('@') {
        Some((_, host)) => host,
        None => head,
    }
}

fn is_port(text: &str) -> bool {
    !text.is_empty() && text.len() <= 5 && text.bytes().all(|b| b.is_ascii_digit())
}

/// Splits an authority into host and optional port, understanding bracketed
/// IPv6 literals such as `[::1]:3000`.
fn split_host_port(authority: &str) -> Option<(&str, Option<&str>)> {
    if let Some(rest) = authority.strip_prefix('[') {
        let closing = rest.find(']')?;
        let host_end = closing + 2; // '[' plus the index of ']' plus one
        let host = &authority[..host_end];
        let tail = &authority[host_end..];
        if tail.is_empty() {
            return Some((host, None));
        }
        let port = tail.strip_prefix(':')?;
        return if is_port(port) {
            Some((host, Some(port)))
        } else {
            None
        };
    }
    match authority.split_once(':') {
        None => Some((authority, None)),
        Some((host, port)) => {
            if is_port(port) {
                Some((host, Some(port)))
            } else {
                None
            }
        }
    }
}

/// Interprets `input` as a host (`example.com/path`, `127.0.0.1`, …) and
/// returns the navigation for it, or `None` when it does not look like one.
fn bare_host_navigation(input: &str) -> Option<Navigation> {
    if has_whitespace(input) {
        return None;
    }
    let authority = authority_of(input);
    if authority.is_empty() {
        return None;
    }
    let (host, _port) = split_host_port(authority)?;
    if !is_plausible_host(host) {
        return None;
    }
    navigation_for(host, input)
}

/// Like [`bare_host_navigation`], but only for `host:port` input — that is how
/// a scheme-shaped prefix (`localhost:3000`) is recognised as a host.
fn host_port_navigation(input: &str) -> Option<Navigation> {
    if has_whitespace(input) {
        return None;
    }
    let (host, port) = split_host_port(authority_of(input))?;
    if port.is_none() || !is_plausible_host(host) {
        return None;
    }
    navigation_for(host, input)
}

fn navigation_for(host: &str, input: &str) -> Option<Navigation> {
    let scheme = if is_local_host(host) { "http" } else { "https" };
    Url::parse(&format!("{scheme}://{input}"))
        .ok()
        .map(|url| Navigation::Url(url.to_string()))
}

fn is_plausible_host(host: &str) -> bool {
    if host.starts_with('[') {
        return host.len() > 2 && host.ends_with(']');
    }
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    if host.parse::<std::net::Ipv4Addr>().is_ok() {
        return true;
    }
    let host = host.strip_suffix('.').unwrap_or(host);
    match host.rsplit_once('.') {
        Some((label, tld)) => !label.is_empty() && is_plausible_tld(tld),
        None => false,
    }
}

fn is_plausible_tld(tld: &str) -> bool {
    if tld.len() < 2 || tld.len() > 24 {
        return false;
    }
    if tld.starts_with('-') || tld.ends_with('-') {
        return false;
    }
    tld.chars().all(|c| c.is_alphanumeric() || c == '-')
}

/// Loopback hosts are served over plain HTTP, everything else defaults to
/// HTTPS (the same preference Chrome has).
fn is_local_host(host: &str) -> bool {
    let unbracketed = host.strip_prefix('[').and_then(|h| h.strip_suffix(']'));
    let host = unbracketed.unwrap_or(host);
    if host.eq_ignore_ascii_case("localhost") || host.to_ascii_lowercase().ends_with(".localhost") {
        return true;
    }
    host.parse::<std::net::IpAddr>().is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn url_of(input: &str) -> String {
        match resolve(input, SearchEngine::Google) {
            Navigation::Url(url) => url,
            other => panic!("expected a URL for {input:?}, got {other:?}"),
        }
    }

    fn query_of(input: &str) -> String {
        match resolve(input, SearchEngine::Google) {
            Navigation::Search { query, .. } => query,
            other => panic!("expected a search for {input:?}, got {other:?}"),
        }
    }

    #[test]
    fn empty_input_does_nothing() {
        assert_eq!(resolve("", SearchEngine::Google), Navigation::Empty);
        assert_eq!(resolve("   \t\n ", SearchEngine::Google), Navigation::Empty);
    }

    #[test]
    fn words_become_a_search() {
        assert_eq!(query_of("rust browser"), "rust browser");
        assert_eq!(query_of("  how to learn rust  "), "how to learn rust");
    }

    #[test]
    fn question_mark_forces_a_search() {
        assert_eq!(query_of("?example.com"), "example.com");
        assert_eq!(query_of("? localhost:3000"), "localhost:3000");
        assert_eq!(resolve("?", SearchEngine::Google), Navigation::Empty);
    }

    #[test]
    fn bare_domains_get_https() {
        assert_eq!(url_of("example.com"), "https://example.com/");
        assert_eq!(
            url_of("example.com/path?q=1"),
            "https://example.com/path?q=1"
        );
        assert_eq!(url_of("sub.example.com."), "https://sub.example.com./");
        assert_eq!(url_of("example.com:8080/x"), "https://example.com:8080/x");
    }

    #[test]
    fn explicit_scheme_is_kept() {
        assert_eq!(url_of("http://example.com"), "http://example.com/");
        assert_eq!(url_of("HTTPS://EXAMPLE.COM/A"), "https://example.com/A");
        assert_eq!(url_of("file:///tmp/notes.txt"), "file:///tmp/notes.txt");
        assert_eq!(url_of("about:blank"), "about:blank");
    }

    #[test]
    fn localhost_and_ips_get_http() {
        assert_eq!(url_of("localhost:3000"), "http://localhost:3000/");
        assert_eq!(url_of("127.0.0.1"), "http://127.0.0.1/");
        assert_eq!(
            url_of("127.0.0.1:8080/admin"),
            "http://127.0.0.1:8080/admin"
        );
        assert_eq!(url_of("[::1]:3000"), "http://[::1]:3000/");
        assert_eq!(url_of("localhost/status"), "http://localhost/status");
    }

    #[test]
    fn idn_is_punycoded() {
        let url = url_of("сайт.рф");
        assert!(url.starts_with("https://xn--"), "unexpected URL: {url}");
        assert!(url.is_ascii(), "URL should be ASCII: {url}");
        assert!(!url.contains(' '));
    }

    #[test]
    fn script_and_data_urls_are_searched_not_opened() {
        assert_eq!(query_of("javascript:alert(1)"), "javascript:alert(1)");
        assert_eq!(
            query_of("data:text/html,<h1>hi</h1>"),
            "data:text/html,<h1>hi</h1>"
        );
    }

    #[test]
    fn unknown_scheme_shaped_prefix_falls_back_to_search() {
        assert_eq!(query_of("foo:bar"), "foo:bar");
        assert_eq!(
            query_of("mailto:someone@example.com"),
            "mailto:someone@example.com"
        );
    }

    #[test]
    fn whitespace_breaks_url_parsing() {
        assert_eq!(query_of("example .com"), "example .com");
        assert_eq!(query_of("https://exa mple.com"), "https://exa mple.com");
    }

    #[test]
    fn search_urls_are_percent_encoded() {
        let url = SearchEngine::Google.query_url("rust browser");
        assert!(url.starts_with("https://www.google.com/search?q="));
        assert!(url.contains("rust"));
        assert!(!url.contains(' '));

        let cyrillic = SearchEngine::Yandex.query_url("кот");
        assert!(cyrillic.starts_with("https://yandex.ru/search/?text="));
        assert!(
            cyrillic.is_ascii(),
            "query must be percent-encoded: {cyrillic}"
        );
    }

    #[test]
    fn engines_round_trip_through_their_names() {
        for engine in SearchEngine::ALL {
            assert_eq!(SearchEngine::from_name(engine.name()), Some(engine));
        }
        assert_eq!(SearchEngine::from_name(" NOPE "), None);
        assert_eq!(SearchEngine::default(), SearchEngine::Google);
    }

    #[test]
    fn navigation_target_matches_decision() {
        assert_eq!(resolve("", SearchEngine::Google).target(), None);
        assert_eq!(
            resolve("example.com", SearchEngine::Google)
                .target()
                .as_deref(),
            Some("https://example.com/")
        );
        assert_eq!(
            resolve("rust browser", SearchEngine::DuckDuckGo)
                .target()
                .as_deref(),
            Some("https://duckduckgo.com/?q=rust+browser")
        );
        assert!(resolve("", SearchEngine::Google).is_empty());
    }
}
