pub mod extract;
pub mod normalize;
pub mod watcher;

pub use extract::extract_http_urls;
pub use normalize::{normalize_http_url, unique_urls, UrlError};
