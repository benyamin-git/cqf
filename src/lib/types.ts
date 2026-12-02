export type Theme = "light" | "dark" | "oled";
export type Accent = "blue" | "teal" | "green" | "orange" | "rose" | "violet";
export type View = "queue" | "capture" | "settings";

export interface BatchDefaults {
  connectionsPerDownload: number;
  concurrentDownloads: number;
  speedLimitBytesPerSec: number;
}

export interface Settings {
  theme: Theme;
  accent: Accent;
  downloadDir: string;
  defaults: BatchDefaults;
  aria2Path: string | null;
  updatesEnabled: boolean;
  deletePartialOnCancel: boolean;
}

export interface CaptureItem {
  id: string;
  url: string;
  source: "clipboard" | "manual";
  addedAt: number;
}

export interface CaptureState {
  armed: boolean;
  items: CaptureItem[];
  invalidIds: string[];
}

export type DownloadState =
  | "active"
  | "waiting"
  | "paused"
  | "complete"
  | "error"
  | "removed";

export interface DownloadView {
  gid: string;
  url: string;
  filename: string;
  dir: string;
  totalBytes: number;
  completedBytes: number;
  speedBps: number;
  etaSecs: number | null;
  status: DownloadState;
  error: string | null;
  canOpen: boolean;
}

export interface HistoryItem {
  id: string;
  url: string;
  filename: string;
  dir: string;
  totalBytes: number;
  finishedAt: number;
  status: "complete" | "error";
  error: string | null;
}

export interface QueueSnapshot {
  active: DownloadView[];
  waiting: DownloadView[];
  completed: HistoryItem[];
  totals: { active: number; waiting: number; downSpeedBps: number };
}

export interface EngineStatus {
  state: "starting" | "ready" | "missing" | "error";
  version: string | null;
  path: string | null;
  error: string | null;
}

export interface BatchPayload extends BatchDefaults {
  downloadDir: string;
  saveAsDefaults: boolean;
}

export interface UpdateInfo {
  version: string;
  notes: string | null;
}
