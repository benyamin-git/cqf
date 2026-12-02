use std::time::Duration;

use reqwest::Client;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{Map, Value};
use uuid::Uuid;

use super::types::{DownloadStatus, Gid, GlobalStat, VersionInfo};
use super::{EngineError, EngineResult};

#[derive(Debug, Deserialize)]
struct RpcErrorBody {
    #[serde(default)]
    code: i64,
    #[serde(default)]
    message: String,
}

#[derive(Debug, Deserialize)]
struct RpcResponse {
    result: Option<Value>,
    error: Option<RpcErrorBody>,
}

#[derive(Clone)]
pub struct RpcClient {
    http: Client,
    endpoint: String,
    secret: String,
}

impl RpcClient {
    pub fn new(port: u16, secret: String) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(15))
            .build()
            .expect("could not build the aria2 HTTP client");

        Self {
            http,
            endpoint: format!("http://127.0.0.1:{port}/jsonrpc"),
            secret,
        }
    }

    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }

    pub fn request_body(&self, method: &str, params: Vec<Value>) -> Value {
        let mut with_token = Vec::with_capacity(params.len() + 1);
        with_token.push(Value::String(format!("token:{}", self.secret)));
        with_token.extend(params);

        serde_json::json!({
            "jsonrpc": "2.0",
            "id": Uuid::new_v4().to_string(),
            "method": method,
            "params": with_token,
        })
    }

    pub async fn call<T: DeserializeOwned>(
        &self,
        method: &str,
        params: Vec<Value>,
    ) -> EngineResult<T> {
        let body = self.request_body(method, params);
        let response = self.http.post(&self.endpoint).json(&body).send().await?;
        let value: Value = response.json().await?;
        let result = parse_response(value)?;
        serde_json::from_value(result).map_err(EngineError::from)
    }

    async fn call_value(&self, method: &str, params: Vec<Value>) -> EngineResult<Value> {
        self.call(method, params).await
    }

    pub async fn get_version(&self) -> EngineResult<String> {
        let info: VersionInfo = self.call("aria2.getVersion", vec![]).await?;
        Ok(info.version)
    }

    pub async fn add_uri(&self, url: &str, options: Map<String, Value>) -> EngineResult<Gid> {
        self.call("aria2.addUri", add_uri_params(url, options))
            .await
    }

    pub async fn pause(&self, gid: &str) -> EngineResult<()> {
        self.call_value("aria2.pause", vec![Value::String(gid.into())])
            .await
            .map(|_| ())
    }

    pub async fn unpause(&self, gid: &str) -> EngineResult<()> {
        self.call_value("aria2.unpause", vec![Value::String(gid.into())])
            .await
            .map(|_| ())
    }

    pub async fn pause_all(&self) -> EngineResult<()> {
        self.call_value("aria2.pauseAll", vec![]).await.map(|_| ())
    }

    pub async fn unpause_all(&self) -> EngineResult<()> {
        self.call_value("aria2.unpauseAll", vec![])
            .await
            .map(|_| ())
    }

    pub async fn remove(&self, gid: &str) -> EngineResult<()> {
        self.call_value("aria2.remove", vec![Value::String(gid.into())])
            .await
            .map(|_| ())
    }

    pub async fn remove_result(&self, gid: &str) -> EngineResult<()> {
        self.call_value(
            "aria2.removeDownloadResult",
            vec![Value::String(gid.into())],
        )
        .await
        .map(|_| ())
    }

    pub async fn purge_results(&self) -> EngineResult<()> {
        self.call_value("aria2.purgeDownloadResult", vec![])
            .await
            .map(|_| ())
    }

    pub async fn tell_active(&self) -> EngineResult<Vec<DownloadStatus>> {
        self.call("aria2.tellActive", vec![]).await
    }

    pub async fn tell_waiting(&self, offset: u32, num: u32) -> EngineResult<Vec<DownloadStatus>> {
        self.call(
            "aria2.tellWaiting",
            vec![Value::from(offset), Value::from(num)],
        )
        .await
    }

    pub async fn tell_stopped(&self, offset: u32, num: u32) -> EngineResult<Vec<DownloadStatus>> {
        self.call(
            "aria2.tellStopped",
            vec![Value::from(offset), Value::from(num)],
        )
        .await
    }

    pub async fn change_global_option(&self, options: Map<String, Value>) -> EngineResult<()> {
        self.call_value("aria2.changeGlobalOption", vec![Value::Object(options)])
            .await
            .map(|_| ())
    }

    pub async fn get_global_option(&self) -> EngineResult<Map<String, Value>> {
        self.call("aria2.getGlobalOption", vec![]).await
    }

    pub async fn get_global_stat(&self) -> EngineResult<GlobalStat> {
        self.call("aria2.getGlobalStat", vec![]).await
    }

    pub async fn save_session(&self) -> EngineResult<()> {
        self.call_value("aria2.saveSession", vec![])
            .await
            .map(|_| ())
    }

    pub async fn shutdown(&self) -> EngineResult<()> {
        self.call_value("aria2.shutdown", vec![]).await.map(|_| ())
    }
}

/// Builds aria2.addUri parameters: `uris` must be an array of URI strings.
fn add_uri_params(url: &str, options: Map<String, Value>) -> Vec<Value> {
    vec![
        Value::Array(vec![Value::String(url.to_string())]),
        Value::Object(options),
    ]
}

pub fn parse_response(value: Value) -> EngineResult<Value> {
    let response: RpcResponse = serde_json::from_value(value).map_err(EngineError::from)?;

    if let Some(error) = response.error {
        return Err(EngineError::Rpc {
            code: error.code,
            message: error.message,
        });
    }

    response
        .result
        .ok_or_else(|| EngineError::Protocol("RPC response has no result".into()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn client() -> RpcClient {
        RpcClient::new(6800, "secret".into())
    }

    #[test]
    fn endpoint_is_loopback_jsonrpc() {
        assert_eq!(client().endpoint(), "http://127.0.0.1:6800/jsonrpc");
    }

    #[test]
    fn request_body_prefixes_the_token_and_keeps_method() {
        let body = client().request_body("aria2.addUri", vec![json!("https://example.com")]);

        assert_eq!(body["jsonrpc"], "2.0");
        assert_eq!(body["method"], "aria2.addUri");
        assert_eq!(body["params"][0], "token:secret");
        assert_eq!(body["params"][1], "https://example.com");
    }

    #[test]
    fn serializes_add_uri_with_and_without_options() {
        let body = client().request_body(
            "aria2.addUri",
            add_uri_params("https://example.com", Map::new()),
        );
        assert_eq!(body["params"][2], json!({}));

        let mut options = Map::new();
        options.insert("dir".into(), json!("/tmp"));
        let body = client().request_body(
            "aria2.addUri",
            add_uri_params("https://example.com", options),
        );
        assert_eq!(body["params"][1], json!(["https://example.com"]));
        assert_eq!(body["params"][2]["dir"], "/tmp");
    }

    #[test]
    fn add_uri_wraps_the_url_in_a_uri_array() {
        let params = add_uri_params("https://example.com/file.zip", Map::new());
        let body = client().request_body("aria2.addUri", params);

        assert_eq!(body["params"][0], "token:secret");
        assert_eq!(body["params"][1], json!(["https://example.com/file.zip"]));
        assert_eq!(body["params"][2], json!({}));
    }

    #[test]
    fn surfaces_rpc_errors_with_code_and_message() {
        let error = parse_response(json!({
            "jsonrpc": "2.0",
            "id": "1",
            "error": {"code": 1, "message": "Unauthorized"}
        }))
        .unwrap_err();

        match error {
            EngineError::Rpc { code, message } => {
                assert_eq!(code, 1);
                assert_eq!(message, "Unauthorized");
            }
            other => panic!("unexpected error: {other:?}"),
        }
    }

    #[test]
    fn parses_successful_results() {
        assert_eq!(
            parse_response(json!({"jsonrpc": "2.0", "id": "1", "result": "gid"})).unwrap(),
            json!("gid")
        );
    }
}
