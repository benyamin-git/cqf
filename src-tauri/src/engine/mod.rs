pub mod options;
pub mod reconcile;
pub mod rpc;
pub mod supervisor;
pub mod types;

use thiserror::Error;

pub use options::{build_add_options, build_global_options};
pub use rpc::RpcClient;
pub use supervisor::{EngineStartError, EngineState, EngineStatus, EngineSupervisor};
pub use types::{DownloadStatus, FileInfo, Gid, GlobalStat, UriInfo};

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("aria2 RPC error {code}: {message}")]
    Rpc { code: i64, message: String },
    #[error("aria2 request failed: {0}")]
    Http(#[from] reqwest::Error),
    #[error("aria2 returned invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("aria2 protocol error: {0}")]
    Protocol(String),
}

pub type EngineResult<T> = Result<T, EngineError>;
