use std::collections::HashSet;

use crate::engine::types::DownloadStatus;

pub fn status_url(status: &DownloadStatus) -> String {
    status
        .files
        .iter()
        .find(|file| file.selected)
        .and_then(|file| file.uris.first())
        .or_else(|| status.uris.first())
        .map(|uri| uri.uri.clone())
        .unwrap_or_default()
}

pub fn reconcile_paused(
    paused_urls: &HashSet<String>,
    snapshot: &[DownloadStatus],
) -> Vec<String> {
    let mut gids = Vec::new();

    for status in snapshot {
        if status.status == "paused" {
            continue;
        }
        let url = status_url(status);
        if paused_urls.contains(&url) && !gids.contains(&status.gid) {
            gids.push(status.gid.clone());
        }
    }

    gids
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn status(gid: &str, state: &str, url: &str) -> DownloadStatus {
        serde_json::from_value(json!({
            "gid": gid,
            "status": state,
            "uris": [{"uri": url, "status": "used"}],
            "files": [{
                "path": "/tmp/file.bin",
                "length": "10",
                "completedLength": "0",
                "selected": "true",
                "uris": [{"uri": url, "status": "used"}]
            }]
        }))
        .unwrap()
    }

    #[test]
    fn pauses_waiting_and_active_gids_by_url() {
        let paused = HashSet::from(["https://example.com/a".to_string()]);
        let statuses = vec![
            status("one", "waiting", "https://example.com/a"),
            status("two", "active", "https://example.com/b"),
            status("three", "paused", "https://example.com/a"),
        ];

        assert_eq!(reconcile_paused(&paused, &statuses), vec!["one"]);
    }

    #[test]
    fn ignores_empty_and_unknown_urls() {
        let paused = HashSet::from(["https://example.com/a".to_string()]);
        let statuses = vec![status("one", "waiting", "https://example.com/b")];
        assert!(reconcile_paused(&paused, &statuses).is_empty());
    }
}
