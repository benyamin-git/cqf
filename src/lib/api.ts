import { invoke } from "@tauri-apps/api/core";
import type { BatchPayload, CaptureState, EngineStatus, Settings } from "./types";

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
};
