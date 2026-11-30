import { invoke } from "@tauri-apps/api/core";
import type {
  BatchPayload,
  CaptureState,
  EngineStatus,
  QueueSnapshot,
  Settings,
  UpdateInfo,
} from "./types";

export const api = {
  captureArm: () => invoke<CaptureState>("capture_arm"),
  captureDisarm: () => invoke<CaptureState>("capture_disarm"),
  captureState: () => invoke<CaptureState>("capture_state"),
  captureAddText: (text: string) =>
    invoke<CaptureState>("capture_add_text", { text }),
  captureUpdateUrl: (id: string, url: string) =>
    invoke<CaptureState>("capture_update_url", { id, url }),
  captureRemove: (id: string) =>
    invoke<CaptureState>("capture_remove", { id }),
  captureClear: () => invoke<CaptureState>("capture_clear"),
  captureAccept: (payload: BatchPayload) =>
    invoke<void>("capture_accept", { payload }),
  openExternalUrl: (url: string) =>
    invoke<void>("open_external_url", { url }),
  settingsGet: () => invoke<Settings>("settings_get"),
  settingsUpdate: (settings: Settings) =>
    invoke<Settings>("settings_update", { settings }),
  pickDownloadFolder: () =>
    invoke<string | null>("pick_download_folder"),
  engineStatus: () => invoke<EngineStatus>("engine_status"),
  engineRestart: () => invoke<EngineStatus>("engine_restart"),
  enginePickPath: () => invoke<string | null>("engine_pick_path"),
  engineSetPath: (path: string) => invoke<EngineStatus>("engine_set_path", { path }),
  pendingUpdate: () => invoke<UpdateInfo | null>("pending_update"),
  installUpdate: () => invoke<void>("install_update"),
  queueSnapshot: () => invoke<QueueSnapshot>("queue_snapshot"),
  queuePause: (gid: string) => invoke<void>("queue_pause", { gid }),
  queueResume: (gid: string) => invoke<void>("queue_resume", { gid }),
  queueCancel: (gid: string) => invoke<void>("queue_cancel", { gid }),
  queuePauseAll: () => invoke<void>("queue_pause_all"),
  queueResumeAll: () => invoke<void>("queue_resume_all"),
  queueRetry: (id: string) => invoke<void>("queue_retry", { id }),
  queueClearCompleted: () => invoke<void>("queue_clear_completed"),
  openDownloadPath: (path: string, reveal: boolean) =>
    invoke<void>("open_download_path", { path, reveal }),
};
