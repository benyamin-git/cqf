use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::capture::extract_http_urls;
use crate::state::capture::{CaptureRuntime, CaptureSession, CaptureSource, CaptureState};
use crate::state::AppState;

pub trait ClipboardSource: Send + Sync {
    fn read_text(&self) -> Result<String, String>;
}

pub struct TauriClipboardSource {
    app: AppHandle,
}

impl ClipboardSource for TauriClipboardSource {
    fn read_text(&self) -> Result<String, String> {
        self.app
            .clipboard()
            .read_text()
            .map_err(|error| error.to_string())
    }
}

pub type ChangeCallback = Arc<dyn Fn(&CaptureSession) + Send + Sync>;

pub struct WatcherHandle {
    stop: Arc<AtomicBool>,
    join: Option<JoinHandle<()>>,
}

impl WatcherHandle {
    pub fn stop(mut self) {
        self.shutdown();
    }

    fn shutdown(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for WatcherHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub struct ClipboardPoller {
    last_hash: Option<u64>,
}

impl ClipboardPoller {
    pub fn new() -> Self {
        Self { last_hash: None }
    }

    pub fn poll(
        &mut self,
        source: &dyn ClipboardSource,
        capture: &CaptureRuntime,
        on_change: Option<&(dyn Fn(&CaptureSession) + Send + Sync)>,
    ) -> usize {
        if !capture.is_armed() {
            self.last_hash = None;
            return 0;
        }

        let text = match source.read_text() {
            Ok(text) => text,
            Err(error) => {
                tracing::warn!(%error, "clipboard read failed; retrying");
                return 0;
            }
        };

        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let hash = hasher.finish();

        if self.last_hash == Some(hash) {
            return 0;
        }
        self.last_hash = Some(hash);

        let urls = extract_http_urls(&text);
        if urls.is_empty() {
            return 0;
        }

        let (added, snapshot) = {
            let mut session = capture
                .session
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let added = session.add_urls(&urls, CaptureSource::Clipboard);
            (added, session.clone())
        };

        if added == 0 {
            return 0;
        }

        if let Err(error) = snapshot.save(&capture.path) {
            tracing::warn!(%error, "could not persist captured links");
        }

        if let Some(callback) = on_change {
            callback(&snapshot);
        }

        added
    }
}

impl Default for ClipboardPoller {
    fn default() -> Self {
        Self::new()
    }
}

pub struct CaptureWatcher;

impl CaptureWatcher {
    pub fn start(app: AppHandle) -> WatcherHandle {
        let capture = app.state::<AppState>().capture.clone();
        let source: Box<dyn ClipboardSource> = Box::new(TauriClipboardSource { app: app.clone() });
        let emit_app = app.clone();
        let emit_capture = capture.clone();
        let on_change: ChangeCallback = Arc::new(move |session: &CaptureSession| {
            let payload = CaptureState::new(emit_capture.is_armed(), session);
            let _ = emit_app.emit("capture://changed", payload);
        });

        Self::start_with_source(source, capture, Duration::from_millis(500), Some(on_change))
    }

    pub fn start_with_source(
        source: Box<dyn ClipboardSource>,
        capture: Arc<CaptureRuntime>,
        interval: Duration,
        on_change: Option<ChangeCallback>,
    ) -> WatcherHandle {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_for_thread = stop.clone();

        let join = thread::Builder::new()
            .name("cqf-clipboard".into())
            .spawn(move || {
                let mut poller = ClipboardPoller::new();
                while !stop_for_thread.load(Ordering::Relaxed) {
                    poller.poll(source.as_ref(), &capture, on_change.as_deref());
                    thread::sleep(interval);
                }
            })
            .map_err(|error| tracing::error!(%error, "could not start clipboard watcher"))
            .ok();

        WatcherHandle { stop, join }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    use tempfile::tempdir;

    use super::*;
    use crate::state::capture::CaptureSession;

    struct FakeSource {
        texts: Mutex<VecDeque<Result<String, String>>>,
    }

    impl FakeSource {
        fn new(texts: Vec<Result<String, String>>) -> Self {
            Self {
                texts: Mutex::new(texts.into()),
            }
        }
    }

    impl ClipboardSource for FakeSource {
        fn read_text(&self) -> Result<String, String> {
            self.texts
                .lock()
                .unwrap()
                .pop_front()
                .unwrap_or_else(|| Ok(String::new()))
        }
    }

    fn runtime() -> (Arc<CaptureRuntime>, tempfile::TempDir) {
        let dir = tempdir().unwrap();
        let runtime = Arc::new(CaptureRuntime::new(
            CaptureSession::default(),
            dir.path().join("capture.json"),
        ));
        runtime.set_armed(true);
        (runtime, dir)
    }

    #[test]
    fn adds_new_links_and_ignores_repeats() {
        let (runtime, _dir) = runtime();
        let source = FakeSource::new(vec![
            Ok("https://example.com/a".into()),
            Ok("https://example.com/a".into()),
            Ok("copy https://example.com/a".into()),
            Ok("https://example.com/b".into()),
        ]);
        let mut poller = ClipboardPoller::new();

        assert_eq!(poller.poll(&source, &runtime, None), 1);
        assert_eq!(poller.poll(&source, &runtime, None), 0);
        assert_eq!(poller.poll(&source, &runtime, None), 0);
        assert_eq!(poller.poll(&source, &runtime, None), 1);

        assert_eq!(runtime.snapshot().items.len(), 2);
    }

    #[test]
    fn ignores_clipboard_while_disarmed_and_captures_after_arming() {
        let (runtime, _dir) = runtime();
        runtime.set_armed(false);
        let mut poller = ClipboardPoller::new();
        let disarmed = FakeSource::new(vec![Ok("https://example.com/a".into())]);

        assert_eq!(poller.poll(&disarmed, &runtime, None), 0);
        assert!(runtime.snapshot().items.is_empty());

        runtime.set_armed(true);
        let armed = FakeSource::new(vec![Ok("https://example.com/a".into())]);
        assert_eq!(poller.poll(&armed, &runtime, None), 1);
    }

    #[test]
    fn read_errors_do_not_stop_the_poller() {
        let (runtime, _dir) = runtime();
        let source = FakeSource::new(vec![
            Err("clipboard busy".into()),
            Ok("https://example.com/a".into()),
        ]);
        let mut poller = ClipboardPoller::new();

        assert_eq!(poller.poll(&source, &runtime, None), 0);
        assert_eq!(poller.poll(&source, &runtime, None), 1);
    }

    #[test]
    fn stop_sets_the_flag_and_joins_the_thread() {
        let (runtime, _dir) = runtime();
        runtime.set_armed(false);
        let source = FakeSource::new(Vec::new());
        let handle = CaptureWatcher::start_with_source(
            Box::new(source),
            runtime,
            Duration::from_millis(2),
            None,
        );

        thread::sleep(Duration::from_millis(10));
        let start = Instant::now();
        handle.stop();
        assert!(start.elapsed() < Duration::from_secs(2));
    }
}
