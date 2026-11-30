use std::collections::HashSet;

use url::Url;

const MAX_URL_LEN: usize = 8192;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UrlError {
    NotHttp,
    Parse,
    TooLong,
}

impl std::fmt::Display for UrlError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotHttp => write!(formatter, "only http and https links are supported"),
            Self::Parse => write!(formatter, "the link is not a valid URL"),
            Self::TooLong => write!(formatter, "the link is longer than 8192 characters"),
        }
    }
}

impl std::error::Error for UrlError {}

fn trim_trailing_punctuation(raw: &str) -> &str {
    let mut value = raw.trim();

    while let Some(last) = value.chars().last() {
        if !matches!(
            last,
            '.' | ',' | ';' | ':' | '!' | '?' | '\'' | '"' | ')' | ']' | '}'
        ) {
            break;
        }

        if last == ')' && value.matches('(').count() >= value.matches(')').count() {
            break;
        }

        value = &value[..value.len() - last.len_utf8()];
    }

    value
}

pub fn normalize_http_url(raw: &str) -> Result<String, UrlError> {
    let cleaned = trim_trailing_punctuation(raw);

    if cleaned.is_empty() {
        return Err(UrlError::Parse);
    }
    if cleaned.len() > MAX_URL_LEN {
        return Err(UrlError::TooLong);
    }

    let mut url = Url::parse(cleaned).map_err(|_| UrlError::Parse)?;

    if !matches!(url.scheme(), "http" | "https") {
        return Err(UrlError::NotHttp);
    }

    url.set_fragment(None);
    Ok(url.to_string())
}

pub fn unique_urls(existing: &[String], candidates: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();

    for raw in existing {
        seen.insert(normalize_http_url(raw).unwrap_or_else(|_| raw.trim().to_string()));
    }

    let mut result = Vec::new();
    for raw in candidates {
        if let Ok(url) = normalize_http_url(raw) {
            if seen.insert(url.clone()) {
                result.push(url);
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_scheme_host_port_and_fragment() {
        assert_eq!(
            normalize_http_url("  HTTPS://EXAMPLE.COM:443/Path#frag  ").unwrap(),
            "https://example.com/Path"
        );
        assert_eq!(
            normalize_http_url("http://example.com:80").unwrap(),
            "http://example.com/"
        );
    }

    #[test]
    fn rejects_non_http_and_invalid_urls() {
        assert_eq!(
            normalize_http_url("ftp://example.com/a"),
            Err(UrlError::NotHttp)
        );
        assert_eq!(
            normalize_http_url("magnet:?xt=urn:btih:abc"),
            Err(UrlError::NotHttp)
        );
        assert_eq!(normalize_http_url("not a url"), Err(UrlError::Parse));
        assert_eq!(normalize_http_url(""), Err(UrlError::Parse));
    }

    #[test]
    fn rejects_overlong_urls() {
        let url = format!("https://example.com/{}", "a".repeat(8192));
        assert_eq!(normalize_http_url(&url), Err(UrlError::TooLong));
    }

    #[test]
    fn trims_common_trailing_punctuation() {
        assert_eq!(
            normalize_http_url("https://example.com/a).").unwrap(),
            "https://example.com/a"
        );
        assert_eq!(
            normalize_http_url("https://example.com/a,").unwrap(),
            "https://example.com/a"
        );
    }

    #[test]
    fn dedupes_against_existing_and_candidates() {
        let existing = vec!["https://example.com/a".to_string()];
        let candidates = vec![
            "https://EXAMPLE.com/a#frag".to_string(),
            "https://example.com/b".to_string(),
            "not-a-url".to_string(),
            "https://example.com/b".to_string(),
        ];

        assert_eq!(
            unique_urls(&existing, &candidates),
            vec!["https://example.com/b"]
        );
    }
}
