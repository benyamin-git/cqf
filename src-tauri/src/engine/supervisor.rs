use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::engine::rpc::RpcClient;
use crate::state::settings::Settings;
use crate::state::AppPaths;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EngineState {
    Starting,
    Ready,
    Missing,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub state: EngineState,
    pub version: Option<String>,
    pub path: Option<String>,
    pub error: Option<String>,
}

impl EngineStatus {
    pub fn starting() -> Self {
        Self {
            state: EngineState::Starting,
            version: None,
            path: None,
            error: None,
        }
    }

    pub fn missing() -> Self {
        Self {
            state: EngineState::Missing,
            version: None,
            path: None,
            error: Some("aria2c was not found; install aria2 or locate it manually".into()),
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            state: EngineState::Error,
            version: None,
            path: None,
            error: Some(message.into()),
        }
    }
}

#[derive(Debug, Error)]
pub enum EngineStartError {
    #[error("aria2c was not found")]
    Missing,
    #[error("{0}")]
    Failed(String),
}

enum ChildKind {
    #[cfg(unix)]
    Std(std::process::Child),
    #[cfg(windows)]
    Sidecar(tauri_plugin_shell::process::CommandChild),
}

pub struct EngineSupervisor {
    pub port: u16,
    pub secret: String,
    pub client: RpcClient,
    pub version: String,
    pub path: String,
    child: Option<ChildKind>,
}

impl EngineSupervisor {
    pub async fn start(
        app: &tauri::AppHandle,
        settings: &Settings,
        paths: &AppPaths,
    ) -> Result<Self, EngineStartError> {
        let _ = app;
        let (program, display_path) = resolve_program(app, settings)?;
        let port = free_port()?;
        let secret = generate_secret();
        let args = aria2_args(port, &secret, paths);
        let child = spawn_child(app, &program, &args)?;
        let client = RpcClient::new(port, secret.clone());
        let deadline = Instant::now() + Duration::from_secs(10);

        loop {
            match client.get_version().await {
                Ok(version) => {
                    return Ok(Self {
                        port,
                        secret,
                        client,
                        version,
                        path: display_path,
                        child: Some(child),
                    });
                }
                Err(error) => {
                    let last_error = error.to_string();
                    if Instant::now() >= deadline {
                        terminate(child);
                        return Err(EngineStartError::Failed(format!(
                            "aria2 did not become ready: {last_error}"
                        )));
                    }
                }
            }

            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    pub fn client(&self) -> RpcClient {
        self.client.clone()
    }

    pub fn status(&self) -> EngineStatus {
        EngineStatus {
            state: EngineState::Ready,
            version: Some(self.version.clone()),
            path: Some(self.path.clone()),
            error: None,
        }
    }

    pub async fn shutdown(&mut self) {
        let _ = tokio::time::timeout(Duration::from_secs(2), self.client.save_session()).await;
        let _ = tokio::time::timeout(Duration::from_secs(2), self.client.shutdown()).await;

        let Some(child) = self.child.take() else {
            return;
        };

        #[cfg(unix)]
        {
            let mut child = child;
            let ChildKind::Std(process) = &mut child;
            let deadline = Instant::now() + Duration::from_secs(3);
            loop {
                match process.try_wait() {
                    Ok(Some(_)) => return,
                    Ok(None) if Instant::now() < deadline => {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    _ => break,
                }
            }
            let _ = process.kill();
            let _ = process.wait();
        }

        #[cfg(windows)]
        {
            let ChildKind::Sidecar(process) = child;
            let _ = process.kill();
        }
    }

    pub fn shutdown_blocking(&mut self) {
        tauri::async_runtime::block_on(self.shutdown());
    }
}

pub fn aria2_args(port: u16, secret: &str, paths: &AppPaths) -> Vec<String> {
    let mut args = vec![
        "--enable-rpc=true".into(),
        "--rpc-listen-all=false".into(),
        format!("--rpc-listen-port={port}"),
        format!("--rpc-secret={secret}"),
        "--continue=true".into(),
        "--auto-file-renaming=true".into(),
        format!("--save-session={}", paths.aria2_session.display()),
        "--save-session-interval=30".into(),
        format!("--log={}", paths.log.display()),
        "--log-level=notice".into(),
        "--summary-interval=0".into(),
    ];

    let has_session = std::fs::metadata(&paths.aria2_session)
        .map(|metadata| metadata.is_file() && metadata.len() > 0)
        .unwrap_or(false);

    if has_session {
        args.push(format!("--input-file={}", paths.aria2_session.display()));
    }

    args
}

pub fn generate_secret() -> String {
    use rand::RngCore;

    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn free_port() -> Result<u16, EngineStartError> {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))
        .map_err(|error| EngineStartError::Failed(format!("could not reserve a port: {error}")))?;
    let port = listener
        .local_addr()
        .map_err(|error| {
            EngineStartError::Failed(format!("could not read the reserved port: {error}"))
        })?
        .port();
    drop(listener);
    Ok(port)
}

#[cfg(target_os = "linux")]
fn resolve_program(
    _app: &tauri::AppHandle,
    settings: &Settings,
) -> Result<(PathBuf, String), EngineStartError> {
    if let Some(path) = &settings.aria2_path {
        if is_executable(path) {
            return Ok((path.clone(), path.display().to_string()));
        }
        return Err(EngineStartError::Missing);
    }

    if let Ok(path) = which::which("aria2c") {
        return Ok((path.clone(), path.display().to_string()));
    }

    Err(EngineStartError::Missing)
}

pub fn parse_aria2_version(output: &str) -> Option<String> {
    let version = output
        .lines()
        .find_map(|line| line.trim().strip_prefix("aria2 version "))?
        .split_whitespace()
        .next()?;
    let parts: Vec<&str> = version.split('.').collect();
    if parts.len() != 3
        || parts[0] != "1"
        || !parts[1].starts_with('3')
        || !parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
    {
        return None;
    }
    Some(version.to_string())
}

#[cfg(test)]
mod version_tests {
    use super::parse_aria2_version;

    #[test]
    fn accepts_the_supported_aria2_version() {
        let output = "aria2 version 1.37.0\nCopyright (C) 2006, 2019 Tatsuhiro Tsujikawa\n";
        assert_eq!(parse_aria2_version(output).as_deref(), Some("1.37.0"));
    }

    #[test]
    fn rejects_shell_errors_and_wrong_major_versions() {
        assert_eq!(parse_aria2_version("aria2c: not found"), None);
        assert_eq!(parse_aria2_version("aria2 version 1.2.0"), None);
        assert_eq!(parse_aria2_version("aria2 version 2.37.0"), None);
    }
}

#[cfg(windows)]
fn resolve_program(
    _app: &tauri::AppHandle,
    settings: &Settings,
) -> Result<(PathBuf, String), EngineStartError> {
    if let Some(path) = &settings.aria2_path {
        if path.is_file() {
            return Ok((path.clone(), path.display().to_string()));
        }
        return Err(EngineStartError::Missing);
    }
    Ok((PathBuf::from("aria2c"), "bundled aria2c.exe".into()))
}

#[cfg(target_os = "linux")]
fn is_executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;

    path.is_file()
        && std::fs::metadata(path)
            .map(|metadata| metadata.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
}

#[cfg(target_os = "linux")]
fn spawn_child(
    _app: &tauri::AppHandle,
    program: &Path,
    args: &[String],
) -> Result<ChildKind, EngineStartError> {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};

    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| EngineStartError::Failed(format!("could not start aria2c: {error}")))?;

    if let Some(stdout) = child.stdout.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                tracing::info!(target: "aria2", "{line}");
            }
        });
    }

    if let Some(stderr) = child.stderr.take() {
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                tracing::warn!(target: "aria2", "{line}");
            }
        });
    }

    Ok(ChildKind::Std(child))
}

#[cfg(windows)]
fn spawn_child(
    app: &tauri::AppHandle,
    program: &Path,
    args: &[String],
) -> Result<ChildKind, EngineStartError> {
    use tauri_plugin_shell::process::CommandEvent;
    use tauri_plugin_shell::ShellExt;

    let command = if program == Path::new("aria2c") {
        app.shell()
            .sidecar("aria2c")
            .map_err(|error| EngineStartError::Failed(format!("could not find sidecar: {error}")))?
    } else {
        app.shell().command(program)
    };
    let (mut events, child) = command
        .args(args.to_vec())
        .spawn()
        .map_err(|error| EngineStartError::Failed(format!("could not start aria2c: {error}")))?;

    tauri::async_runtime::spawn(async move {
        while let Some(event) = events.recv().await {
            match event {
                CommandEvent::Stdout(line) => {
                    tracing::info!(target: "aria2", "{}", String::from_utf8_lossy(&line));
                }
                CommandEvent::Stderr(line) => {
                    tracing::warn!(target: "aria2", "{}", String::from_utf8_lossy(&line));
                }
                CommandEvent::Error(error) => {
                    tracing::error!(target: "aria2", "{error}");
                }
                _ => {}
            }
        }
    });

    Ok(ChildKind::Sidecar(child))
}

#[cfg(unix)]
fn terminate(child: ChildKind) {
    let ChildKind::Std(mut process) = child;
    let _ = process.kill();
    let _ = process.wait();
}

#[cfg(windows)]
fn terminate(child: ChildKind) {
    let ChildKind::Sidecar(process) = child;
    let _ = process.kill();
}

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;

    fn paths(dir: &tempfile::TempDir) -> AppPaths {
        AppPaths::new(dir.path().to_path_buf())
    }

    #[test]
    fn args_cover_the_rpc_and_session_contract() {
        let dir = tempdir().unwrap();
        let args = aria2_args(6800, "secret", &paths(&dir));

        for expected in [
            "--enable-rpc=true",
            "--rpc-listen-all=false",
            "--rpc-listen-port=6800",
            "--rpc-secret=secret",
            "--continue=true",
            "--auto-file-renaming=true",
            "--save-session-interval=30",
            "--log-level=notice",
            "--summary-interval=0",
        ] {
            assert!(args.iter().any(|arg| arg == expected), "missing {expected}");
        }
    }

    #[test]
    fn includes_input_file_only_for_a_nonempty_session() {
        let dir = tempdir().unwrap();
        let paths = paths(&dir);
        std::fs::write(&paths.aria2_session, "").unwrap();
        assert!(!aria2_args(6800, "s", &paths)
            .iter()
            .any(|arg| arg.starts_with("--input-file=")));

        std::fs::write(&paths.aria2_session, "https://example.com\n").unwrap();
        assert!(aria2_args(6800, "s", &paths)
            .iter()
            .any(|arg| arg.starts_with("--input-file=")));
    }

    #[test]
    fn secrets_are_32_random_bytes_as_hex() {
        let secret = generate_secret();
        assert_eq!(secret.len(), 64);
        assert!(secret
            .chars()
            .all(|character| character.is_ascii_hexdigit()));
        assert_ne!(secret, generate_secret());
    }

    #[test]
    fn reserves_a_loopback_port() {
        let port = free_port().unwrap();
        assert!(port > 0);
    }

    #[test]
    fn status_reports_ready_fields() {
        let status = EngineStatus {
            state: EngineState::Ready,
            version: Some("1.37.0".into()),
            path: Some("/usr/bin/aria2c".into()),
            error: None,
        };
        assert_eq!(status.state, EngineState::Ready);
        assert_eq!(status.version.as_deref(), Some("1.37.0"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn executable_check_rejects_directories() {
        let dir = tempdir().unwrap();
        assert!(!is_executable(dir.path()));
    }
}
