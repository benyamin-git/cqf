# CQF — Design Spec

**Status:** Draft — awaiting approval
**Date:** 2026-11-30
**Name:** CQF (“Copy, Queue, Fetch”)
**Repo:** `~/dev/cqf` → `github.com/benyamin-git/cqf` (public)

## Objective / why

CQF is a minimal, clipboard-first download manager. Copying a link anywhere on
the desktop can add it to a capture list; when the list is accepted, one settings
sheet sets the download shape (connections, concurrency, speed, folder) and the
batch is handed to aria2. The app is a lightweight Tauri desktop shell with a
Rust core, runs on Linux and Windows, and stays local: no account, no telemetry,
no server.

The point is to remove the usual copy-link → open-client → paste → configure loop
without growing into a full download suite.

## Success criteria / definition of done

1. The app builds and runs on Linux (AppImage and `.deb`) and Windows (NSIS),
   with a working tray icon and a single-instance guard.
2. Arming capture and copying links in any application adds every `http(s)` URL
   to the capture list; disarming shows the list and a live count was visible
   while armed. Repeated copies of the same normalized URL add one entry.
3. The capture list supports inline URL edit, per-item remove, manual add
   (pasting text extracts all URLs), open-in-browser, discard-all, and accept.
   Invalid or duplicate edits are marked inline and block accept.
4. Accepting opens one batch settings sheet (folder, connections per download,
   concurrent downloads, global speed limit, save-as-defaults). Start queues
   every item through aria2 with those values.
5. The queue shows filename/URL, size, progress, speed, ETA, and status; per-item
   and global pause/resume and cancel work; completed items open their file or
   folder; failed items show the aria2 error and offer Retry.
6. Restarting resumes unfinished downloads, keeps items the user paused paused,
   restores a pending capture list, and preserves the 100-item completed list.
7. Missing `aria2c` on Linux shows a setup screen with install commands and a
   binary picker; the chosen path persists. Windows needs no external install.
8. Light, Dark, and OLED themes and all six accents switch without a first-paint
   flash; OLED is opt-in; first run follows the OS for Light/Dark. The house-style
   self-check (bans and accessibility floor) passes on every screen.
9. Signed auto-update checks once on launch and installs from GitHub Releases
   once keys are configured; before keys exist the build works with updates
   disabled rather than failing.
10. `cargo test`, `cargo clippy`, `npm test`, and `npm run build` pass; no data
    leaves the machine.

## Scope

### In scope

- Tauri v2 desktop app: Rust core, React 19 + TypeScript UI.
- Clipboard capture armed by a top-bar button, with live count and full-view list.
- Manual link entry, open-in-browser, edit, remove, discard, accept.
- Batch settings sheet and persisted defaults.
- aria2c JSON-RPC engine management, session persistence, pause/resume/cancel,
  retry, open file/folder.
- Clearable completed list (last 100 items, including failures).
- Light / Dark / OLED themes, six accents, JetBrains Mono UI.
- System tray, hide-to-tray lifecycle, batch-complete notifications.
- Linux AppImage + `.deb`, Windows NSIS, GitHub Actions releases.
- Signed updater (keys generated at first release).

### Non-goals (explicitly out)

- Torrents, magnet links, Metalink, FTP/FTPS.
- Browser extension or browser integration.
- Scheduled downloads, queues that start at a time.
- Authentication, cookies, custom headers, proxy configuration.
- Per-download speed limits or per-download connection overrides.
- Mobile platforms, multiple app windows, i18n/RTL.
- Searchable full history, statistics, charts, accounts, sync, telemetry.
- A local web server, LAN access, or a dashboard port entry (desktop app only).
- Generating the updater keypair during planning.

## Decision log

| # | Decision | Rationale | Status | Source |
| --- | --- | --- | --- | --- |
| D1 | Tauri v2 desktop app with a Rust core and React webview | Clipboard watcher, tray, native downloads, small binary; matches the user’s desktop stack | decided | user |
| D2 | Target Linux + Windows | Linux is the daily machine; Windows NSIS is a first-class release target | decided | user |
| D3 | Name CQF, from “Copy, Queue, Fetch”; title “CQF”; package/binary `cqf`; `~/dev/cqf` | Sentence-initial acronym requested; `cqf` is free on npm, crates.io, GitHub | decided | user |
| D4 | React 19.3 + TypeScript + Vite 8.4 + Tailwind 4.3 | Same frontend stack as clytrade; proven with the design tokens | decided | user |
| D5 | Node 22.23 via `.nvmrc`, engines `>=22.12` | Vite 8/Tailwind 4 need it; clytrade already requires it | decided | user |
| D6 | aria2c over localhost JSON-RPC; system binary on Linux, bundled sidecar on Windows | aria2 is fast and stable, already installed on Linux; Windows gets a self-contained installer | decided | user |
| D7 | Bundle pinned aria2c 1.37.0 sidecar only in the Windows installer | No system aria2c on Windows; keeps the Windows install frictionless | decided | user |
| D8 | Linux missing aria2c → setup screen with install commands and binary picker | Clear recovery path without shipping a second Linux engine copy | decided | user |
| D9 | Capture every `http(s)` URL found in copied text; dedupe normalized URLs per session | Matches the “every copied link” ask without capturing unrelated text | decided | user |
| D10 | Capture survives minimize/hide; closing the window always hides to tray; Quit lives in the tray menu | Arming must keep working while the user copies from other apps | decided | user |
| D11 | Capture list is a full view in the main window; top-bar button arms and shows a live count | Keeps one window and a clear armed state | decided | user |
| D12 | Capture list: inline edit, remove, discard all, accept, manual add with URL extraction, open in browser | The requested flow plus the two verification affordances | decided | user |
| D13 | Pending capture list persists until accepted or discarded; armed state is not restored | Prevents losing a list on restart without silently listening after launch | decided | user |
| D14 | Accept → batch settings sheet → Start | User explicitly wants settings management at that moment | decided | user |
| D15 | Batch sheet: folder, connections/download, concurrent downloads, global speed limit, save-as-defaults checkbox; one-off unless checked | Keeps batch tuning easy without surprising default changes | decided | user |
| D16 | Settings depth is core only: no per-download caps, proxy, headers, or advanced aria2 knobs | Minimal v1 scope | decided | user |
| D17 | Only `http`/`https` links are captured and downloaded | Avoids torrent/FTP UI and extra engine modes | decided | user |
| D18 | Queue controls: per-item and global pause/resume, cancel, open file/folder | Expected download-manager basics | decided | user |
| D19 | Failed downloads auto-retry 5 times, then show the error and a Retry action | Resilience without infinite retries | decided | user |
| D20 | On restart, resume unfinished downloads and keep user-paused items paused | Predictable startup; no surprise bandwidth | decided | user |
| D21 | Completed list holds the last 100 finished/failed items and is clearable | Useful without building searchable history | decided | user |
| D22 | Persist settings/capture/queue/history as JSON plus `aria2.session`, with atomic writes | Inspectable, no database dependency | decided | user |
| D23 | Defaults: 4 connections/download, 3 concurrent downloads, unlimited speed, OS Downloads folder | Balanced starting point | decided | user |
| D24 | Download folder defaults to the OS Downloads directory and is editable | Least friction on first run | decided | user |
| D25 | Themes Light/Dark/OLED; six accents; blue default; OLED opt-in; first run follows OS | House style and the “all theme and accent options” request | decided | user + skill |
| D26 | UI language English; JetBrains Mono as the single family | Explicit user choice; one-family rule | decided | user |
| D27 | Follow the `design` skill house style; record it in `AGENTS.md` after spec approval | Required by the design skill for an undefined project | decided | user + skill |
| D28 | Batch-complete/failure notification only; no global hotkey | Quiet while capturing; arming stays the button | decided | user |
| D29 | Tauri signed updater; generate keys at first release; check on launch only | Auto-update requested; keys are a release-time secret | decided | user |
| D30 | Public GitHub repo `benyamin-git/cqf`; create with `gh` and push planning commits | `gh` is authenticated with `repo` scope | decided | user |
| D31 | License GPL-3.0-only | Consistent with clytrade and clean for bundling aria2 | decided | user |
| D32 | Focused unit tests (Rust + Vitest); no Playwright/e2e in v1 | Right-sized for the surface area | decided | user |
| D33 | GitHub Actions releases: Linux AppImage + `.deb`, Windows NSIS, versioned artifacts, draft release | Matches the release rules in `AGENTS.md` | decided | user |
| D34 | App identifier `com.cqf.app` | Follows the `com.<name>.app` pattern chosen earlier | assumed | recommendation |
| D35 | Launch shows the queue window; capture starts disarmed unless a pending list exists | Predictable first paint | decided | user |
| D36 | Window 1100×760, minimum 900×600, single instance | Comfortable for the three views; prevents duplicate engines | assumed | recommendation |
| D37 | App version 0.1.0; Rust edition 2021 | First release; broad Tauri compatibility | assumed | recommendation |
| D38 | Clipboard polled in a Rust background thread every 500 ms, off the main thread | Tauri’s clipboard read warns against main-thread use (Linux deadlock) | assumed | recommendation |
| D39 | aria2 RPC binds `127.0.0.1` on a random free port with a random 256-bit secret | Local-only control with no exposed service | assumed | recommendation |
| D40 | URL normalization: trim, drop fragment, lowercase scheme/host, drop default port; dedupe by result | Prevents trivial duplicate entries | assumed | recommendation |
| D41 | aria2 options: `continue=true`, `auto-file-renaming=true`, prealloc, session save every 30 s | Sensible download defaults without new UI | assumed | recommendation |
| D42 | Settings/capture/queue/history/logs live under the platform app-data dir; no telemetry | Local-first and easy to remove | assumed | recommendation |
| D43 | Icons: lucide-react in UI; generated monogram app icon | Functional, no decorative art | assumed | recommendation |
| D44 | Updater endpoint is the repo’s GitHub Releases `latest.json`; checks only on launch | Public releases, no background polling | assumed | recommendation |
| D45 | Notification is informational; clicking it focuses the window if the platform supports it | Avoids platform-specific action plumbing in v1 | assumed | recommendation |

## Architecture

### Components

```
React UI (views: Queue, Capture, Settings; batch sheet; engine setup)
        │  typed invoke() commands + Tauri events
        ▼
Rust core
  ├─ state/      settings.json, capture.json, queue.json, history.json (atomic)
  ├─ capture/    URL extraction, normalization, session state, clipboard poller
  ├─ engine/     aria2 supervisor, JSON-RPC client, option mapping, reconciliation
  ├─ commands/   capture, queue, settings, engine
  ├─ tray/       show/hide, arm/stop, quit
  └─ updater/    launch check, deferred signing
        │  HTTP JSON-RPC (127.0.0.1, secret)
        ▼
aria2c  (Linux: system binary; Windows: bundled sidecar)
```

### Data flow

1. **Arm** — user clicks Capture. Rust sets armed, starts the 500 ms clipboard
   poller (background thread). Each changed clipboard text is passed through URL
   extraction; new normalized URLs are appended to the session and an event
   updates the UI count.
2. **Disarm** — poller stops; the UI opens the capture view with the full list.
3. **Edit/accept** — edits are validated (`http(s)`, non-empty, no normalized
   duplicates). Accept opens the batch sheet, pre-filled from saved defaults.
4. **Start** — the app applies global options (`max-concurrent-downloads`,
   `max-overall-download-limit`), then calls `aria2.addUri` per item with
   `dir`, `max-connection-per-server`, and `split`. aria2 queues beyond the
   concurrency limit itself.
5. **Monitor** — Rust polls `tellActive`/`tellWaiting`/`tellStopped` every second
   and emits a queue snapshot. Completed/failed items are copied into the
   100-item history and a single batch notification fires when the batch settles.
6. **Restart** — aria2 is restarted with `--save-session`/`--input-file`;
   unfinished items resume, then GIDs matching persisted paused URLs are paused
   again. The capture list and history reload from JSON.

### aria2 option mapping

| UI control | aria2 |
| --- | --- |
| Connections per download (1–16) | `max-connection-per-server=N` and `split=N` |
| Concurrent downloads (1–10) | global `max-concurrent-downloads=M` |
| Global speed limit (0 = unlimited) | global `max-overall-download-limit` |
| Download folder | `dir` on each add and global `dir` |
| Pause / resume item | `aria2.pause` / `aria2.unpause` |
| Pause / resume all | `aria2.pauseAll` / `aria2.unpauseAll` |
| Cancel | `aria2.remove` + `aria2.removeDownloadResult` |
| Retry failed item | `aria2.addUri` again with the same options |
| Open file/folder | OS opener on the reported path |

RPC plumbing: JSON-RPC 2.0 over HTTP POST to `http://127.0.0.1:<port>/jsonrpc`,
`token:<secret>` as the first parameter, `reqwest` with rustls. Startup polls
`aria2.getVersion` for up to 10 seconds. Shutdown calls `aria2.saveSession`,
then `aria2.shutdown`, and kills the child after a timeout.

### Data model

- `Settings`: theme, accent, downloadDir, defaults {connectionsPerDownload,
  concurrentDownloads, speedLimitBytesPerSec}, aria2Path (Linux), update checks.
- `CaptureSession`: armed flag (runtime only), items {id, url, source, addedAt}.
- `QueueState`: pausedUrls (to restore pauses), last batch id.
- `HistoryItem`: url, filename, dir, totalBytes, finishedAt, status
  (`complete`/`error`), errorMessage (max 100).
- Pending capture edits survive a crash through a debounced atomic save.

### Platform specifics

- **Linux**: discover `aria2c` on `PATH`; fallback to the saved `aria2Path`;
  otherwise engine status `missing` and the setup screen. Clipboard uses the
  Tauri clipboard plugin (arboard 3.7 with Wayland data-control); if the
  compositor lacks data-control, XWayland is the documented fallback.
- **Windows**: `src-tauri/tauri.windows.conf.json` adds
  `bundle.externalBin: ["binaries/aria2c"]`; the pinned
  `aria2c-x86_64-pc-windows-msvc.exe` ships in the NSIS installer and is spawned
  through the shell plugin. No PATH dependency.
- No listening port other than aria2’s loopback RPC; no dashboard entry.

## Design

This section is the design note required by the `design` skill for a new
project; approval of this spec is the design gate.

- **Palette**: six house accents generated from the documented OKLCH seeds —
  blue (default), teal, green, orange, rose, violet. Components reference
  semantic roles only; no raw hex in components.
- **Themes**: Light, Dark, OLED, sharing role names. First run follows
  `prefers-color-scheme`; OLED is opt-in; theme and accent are mirrored to
  `localStorage` and applied by an inline pre-paint script to avoid a flash.
- **Type**: JetBrains Mono variable, one family, scale 12/14/16/20/24/32 px.
  Body 14–16 px; UI chrome never below 12 px; prose measure under ~80ch.
- **Density**: 40 px desktop controls (48 px touch), 36 px table rows, 64 px top
  bar, 4 px spacing steps, radii 6/8/12/16.
- **Shell**: one window, 64 px top bar with the CQF wordmark, capture button,
  theme/accent quick switch, and settings; views are Queue (default), Capture,
  and Settings. No sidebar; no second-level navigation.
- **Components**: filled primary buttons, tonal alternatives, text tertiary;
  outlined inputs with persistent labels; tables with sticky headers, text
  status chips, inline row actions; the batch sheet is a 16 px-radius dialog on
  a scrim; settings use `surface-container` cards separated by outlines, not
  shadows.
- **Accessibility floor**: 4.5:1 body contrast in all themes, visible focus
  rings, 40/48 px targets, semantic controls and labels, keyboard operability,
  and no meaning conveyed by color alone.

## Risks + rollback

- **Wayland clipboard**: some compositors do not expose data-control; capture
  falls back to XWayland, and the README documents the limitation.
- **aria2 lifecycle**: an orphaned engine would keep downloading. The supervisor
  owns the child, shuts it down on tray-quit, and kills it after a timeout.
- **RPC port race**: between probing a free port and aria2 binding it, another
  process could take it; startup retries with a new port.
- **Windows sidecar**: a missing or wrong-triple binary fails the build; CI
  builds on `windows-latest` and the check is part of the release workflow.
- **Updater keys deferred**: the updater is disabled until `pubkey` and CI
  secrets exist; the release workflow must not require signatures before then.
- **State drift**: aria2 GIDs are not stable across session restores; pause state
  is reconciled by URL, and unknown GIDs are ignored.
- **GPL**: bundling aria2 (GPLv2) with a GPL-3.0 app is compatible; the About
  screen and installer include the aria2 license and source link.
- **JetBrains Mono legibility**: dense tables use 12–14 px and tabular numerals;
  body copy stays at 14 px or above.

**Rollback**: uninstall the app and delete its app-data directory; downloads in
the user’s folder are untouched. No system services, autostart entries, or ports
are installed.

## Dependencies / ordering

1. Spec approval (this document).
2. Plan approval.
3. Tauri/React scaffold, design tokens, AGENTS.md design record.
4. State store and settings.
5. aria2 supervisor/RPC (Linux discovery, Windows sidecar).
6. Clipboard capture and URL extraction.
7. Queue commands and events.
8. Capture, batch sheet, queue, settings, setup, tray UI.
9. Updater wiring and release workflow.
10. README, docs, self-check, release.

Key external dependencies: `aria2c 1.37.0`, Tauri 2.x, React 19.3, Vite 8.4,
Tailwind 4.3, `@fontsource-variable/jetbrains-mono 5.3`, lucide-react 1.84,
`gh` 2.102 (authenticated), Node 22.23.

## Open questions

None. Every decision above is `decided` or `assumed`; the eleven `assumed`
items (D34, D36–D45) are implementation defaults flagged for review.
