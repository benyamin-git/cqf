use serde::de::{self, Deserializer};
use serde::Deserialize;
use serde_json::Value;

pub type Gid = String;

fn de_u64<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    match Value::deserialize(deserializer)? {
        Value::String(text) => text
            .parse()
            .map_err(|_| de::Error::custom("expected an unsigned integer string")),
        Value::Number(number) => number
            .as_u64()
            .ok_or_else(|| de::Error::custom("expected an unsigned integer")),
        Value::Null => Ok(0),
        _ => Err(de::Error::custom("expected a number or numeric string")),
    }
}

fn de_u32<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: Deserializer<'de>,
{
    match Value::deserialize(deserializer)? {
        Value::String(text) => text
            .parse()
            .map_err(|_| de::Error::custom("expected an unsigned integer string")),
        Value::Number(number) => number
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
            .ok_or_else(|| de::Error::custom("expected an unsigned integer")),
        Value::Null => Ok(0),
        _ => Err(de::Error::custom("expected a number or numeric string")),
    }
}

fn de_bool<'de, D>(deserializer: D) -> Result<bool, D::Error>
where
    D: Deserializer<'de>,
{
    match Value::deserialize(deserializer)? {
        Value::Bool(value) => Ok(value),
        Value::String(text) => match text.as_str() {
            "true" | "1" => Ok(true),
            "false" | "0" => Ok(false),
            _ => Err(de::Error::custom("expected a boolean string")),
        },
        Value::Number(number) => Ok(number.as_u64().unwrap_or(0) != 0),
        Value::Null => Ok(false),
        _ => Err(de::Error::custom("expected a boolean")),
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UriInfo {
    #[serde(default)]
    pub uri: String,
    #[serde(default)]
    pub status: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileInfo {
    #[serde(default)]
    pub path: String,
    #[serde(default, deserialize_with = "de_u64")]
    pub length: u64,
    #[serde(default, deserialize_with = "de_u64")]
    pub completed_length: u64,
    #[serde(default, deserialize_with = "de_bool")]
    pub selected: bool,
    #[serde(default)]
    pub uris: Vec<UriInfo>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadStatus {
    #[serde(default)]
    pub gid: Gid,
    #[serde(default)]
    pub status: String,
    #[serde(default, deserialize_with = "de_u64")]
    pub total_length: u64,
    #[serde(default, deserialize_with = "de_u64")]
    pub completed_length: u64,
    #[serde(default, deserialize_with = "de_u64")]
    pub download_speed: u64,
    #[serde(default, deserialize_with = "de_u32")]
    pub connections: u32,
    #[serde(default)]
    pub error_message: String,
    #[serde(default)]
    pub files: Vec<FileInfo>,
    #[serde(default)]
    pub uris: Vec<UriInfo>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GlobalStat {
    #[serde(default, deserialize_with = "de_u64")]
    pub download_speed: u64,
    #[serde(default, deserialize_with = "de_u32")]
    pub num_active: u32,
    #[serde(default, deserialize_with = "de_u32")]
    pub num_waiting: u32,
    #[serde(default, deserialize_with = "de_u32")]
    pub num_stopped: u32,
    #[serde(default, deserialize_with = "de_u32")]
    pub num_stopped_total: u32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct VersionInfo {
    #[serde(default)]
    pub version: String,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn deserializes_a_tell_status_fixture() {
        let value = json!({
            "gid": "2089b05ecca3d829",
            "status": "active",
            "totalLength": "1048576",
            "completedLength": "524288",
            "downloadSpeed": "1024",
            "connections": "4",
            "errorMessage": "",
            "files": [
                {
                    "path": "/tmp/file.bin",
                    "length": "1048576",
                    "completedLength": "524288",
                    "selected": "true",
                    "uris": [{"uri": "https://example.com/file.bin", "status": "used"}]
                }
            ],
            "uris": [{"uri": "https://example.com/file.bin", "status": "used"}]
        });

        let status: DownloadStatus = serde_json::from_value(value).unwrap();

        assert_eq!(status.gid, "2089b05ecca3d829");
        assert_eq!(status.status, "active");
        assert_eq!(status.total_length, 1_048_576);
        assert_eq!(status.completed_length, 524_288);
        assert_eq!(status.download_speed, 1024);
        assert_eq!(status.connections, 4);
        assert_eq!(status.files[0].path, "/tmp/file.bin");
        assert_eq!(status.uris[0].uri, "https://example.com/file.bin");
    }

    #[test]
    fn tolerates_missing_and_numeric_fields() {
        let status: DownloadStatus = serde_json::from_value(json!({
            "gid": "g",
            "status": "waiting",
            "totalLength": 10,
            "completedLength": 0
        }))
        .unwrap();

        assert_eq!(status.total_length, 10);
        assert_eq!(status.completed_length, 0);
        assert!(status.files.is_empty());
    }

    #[test]
    fn deserializes_global_stats() {
        let stat: GlobalStat = serde_json::from_value(json!({
            "downloadSpeed": "2048",
            "numActive": "1",
            "numWaiting": "2",
            "numStopped": "3"
        }))
        .unwrap();

        assert_eq!(stat.download_speed, 2048);
        assert_eq!(stat.num_active, 1);
        assert_eq!(stat.num_waiting, 2);
        assert_eq!(stat.num_stopped, 3);
    }
}
