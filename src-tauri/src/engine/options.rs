use std::path::Path;

use serde_json::{Map, Value};

use crate::state::settings::BatchDefaults;

pub fn build_add_options(download_dir: &Path, connections: u8) -> Map<String, Value> {
    let mut options = Map::new();
    options.insert(
        "dir".into(),
        Value::String(download_dir.display().to_string()),
    );
    options.insert(
        "max-connection-per-server".into(),
        Value::String(connections.to_string()),
    );
    options.insert("split".into(), Value::String(connections.to_string()));
    options
}

pub fn build_global_options(defaults: &BatchDefaults) -> Map<String, Value> {
    let mut options = Map::new();
    options.insert(
        "max-concurrent-downloads".into(),
        Value::String(defaults.concurrent_downloads.to_string()),
    );
    options.insert(
        "max-overall-download-limit".into(),
        Value::String(defaults.speed_limit_bytes_per_sec.to_string()),
    );
    options
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn maps_default_add_options() {
        let options = build_add_options(Path::new("/downloads"), 4);

        assert_eq!(options.get("dir"), Some(&json!("/downloads")));
        assert_eq!(
            options.get("max-connection-per-server"),
            Some(&json!("4"))
        );
        assert_eq!(options.get("split"), Some(&json!("4")));
    }

    #[test]
    fn maps_single_connection_add_options() {
        let options = build_add_options(Path::new("/tmp"), 1);

        assert_eq!(
            options.get("max-connection-per-server"),
            Some(&json!("1"))
        );
        assert_eq!(options.get("split"), Some(&json!("1")));
    }

    #[test]
    fn maps_unlimited_global_defaults() {
        let defaults = BatchDefaults {
            connections_per_download: 4,
            concurrent_downloads: 3,
            speed_limit_bytes_per_sec: 0,
        };
        let options = build_global_options(&defaults);

        assert_eq!(
            options.get("max-concurrent-downloads"),
            Some(&json!("3"))
        );
        assert_eq!(
            options.get("max-overall-download-limit"),
            Some(&json!("0"))
        );
    }

    #[test]
    fn maps_a_five_mebibyte_speed_limit() {
        let defaults = BatchDefaults {
            connections_per_download: 1,
            concurrent_downloads: 1,
            speed_limit_bytes_per_sec: 5 * 1024 * 1024,
        };
        let options = build_global_options(&defaults);

        assert_eq!(
            options.get("max-concurrent-downloads"),
            Some(&json!("1"))
        );
        assert_eq!(
            options.get("max-overall-download-limit"),
            Some(&json!("5242880"))
        );
    }
}
