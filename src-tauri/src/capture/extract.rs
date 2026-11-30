use std::collections::HashSet;

use linkify::LinkFinder;

use crate::capture::normalize::{normalize_http_url, UrlError};

const MAX_URLS: usize = 100;

pub fn extract_http_urls(text: &str) -> Vec<String> {
    let finder = LinkFinder::new();
    let mut urls = Vec::new();
    let mut seen = HashSet::new();

    for link in finder.links(text) {
        if urls.len() >= MAX_URLS {
            break;
        }

        match normalize_http_url(link.as_str()) {
            Ok(url) => {
                if seen.insert(url.clone()) {
                    urls.push(url);
                }
            }
            Err(UrlError::NotHttp | UrlError::Parse | UrlError::TooLong) => continue,
        }
    }

    urls
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_plain_and_multiple_urls_in_order() {
        let text = "see https://example.com/a and http://b.test/x.";
        assert_eq!(
            extract_http_urls(text),
            vec!["https://example.com/a", "http://b.test/x"]
        );
    }

    #[test]
    fn extracts_markdown_links_and_trims_punctuation() {
        let text = "[docs](https://example.com/docs), (https://example.com/x).";
        assert_eq!(
            extract_http_urls(text),
            vec!["https://example.com/docs", "https://example.com/x"]
        );
    }

    #[test]
    fn keeps_balanced_parentheses_in_urls() {
        assert_eq!(
            extract_http_urls("https://en.wikipedia.org/wiki/Foo_(bar)"),
            vec!["https://en.wikipedia.org/wiki/Foo_(bar)"]
        );
    }

    #[test]
    fn ignores_non_http_schemes_and_bare_hosts() {
        let text = "ftp://example.com/a magnet:?xt=urn:btih:x www.example.com";
        assert!(extract_http_urls(text).is_empty());
    }

    #[test]
    fn caps_at_one_hundred_urls() {
        let text = (0..101)
            .map(|index| format!("https://example.com/{index}"))
            .collect::<Vec<_>>()
            .join(" ");
        assert_eq!(extract_http_urls(&text).len(), 100);
    }

    #[test]
    fn drops_invalid_and_duplicate_urls() {
        let text = "https://example.com/a https://EXAMPLE.com/a#x not-a-url";
        assert_eq!(extract_http_urls(text), vec!["https://example.com/a"]);
    }

    #[test]
    fn normalize_is_used_for_the_result() {
        assert_eq!(
            extract_http_urls("HTTPS://EXAMPLE.COM:443/path#frag"),
            vec!["https://example.com/path"]
        );
        assert_eq!(
            normalize_http_url("https://example.com").unwrap(),
            "https://example.com/"
        );
    }
}
