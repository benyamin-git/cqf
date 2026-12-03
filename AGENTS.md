# CQF

Minimal clipboard-first download manager.
Tauri v2 + Rust core + React 19 UI, for Linux and Windows.
License: GPL-3.0-only.

## Commands

- `nvm use` — Node 22.23.2 (`.nvmrc`)
- `npm ci`
- `npm run dev` — Vite dev server
- `npm run tauri dev` — desktop app in dev
- `npm test` — Vitest
- `npm run build` — typecheck + Vite build
- `npm run tokens:check` — verify generated theme tokens
- `npm run tauri:build` — desktop release bundle
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`
- `node scripts/verify-version.mjs 0.1.3` — check all version fields
- `node scripts/fetch-aria2-windows.mjs --verify` — verify the Windows sidecar

There is no web server port: CQF is a desktop app, so it has no dashboard entry.

## Design

- Palette: skill `design` — six accents, default blue
- Themes: Light / Dark / OLED; first run follows prefers-color-scheme; OLED opt-in
- Type: JetBrains Mono variable (single family)
- Approved: 2026-11-30
- App icon: skill `pcon` two-sign mark (`sa` + `ku`), white on black;
  source `app-icon.svg`, regenerate with `npx tauri icon app-icon.svg`

## State

- `.ai-state` is git-ignored; one line describing where work last stopped.
- Open work is tracked in `TODO.md`.

## Manual checks

The agent shell has no `DISPLAY` or `WAYLAND_DISPLAY`, so GUI checks (tray,
notifications, clipboard, theme rendering, setup screen) must be run by the user
on a desktop session.

## Releases

- Artifacts carry the release tag: `CQF-v<version>-linux-x86_64.AppImage`,
  `CQF-v<version>-linux-amd64.deb`, `CQF-v<version>-windows-x64-setup.exe`.
- Version must match the tag, `package.json`, `src-tauri/Cargo.toml`, and
  `src-tauri/tauri.conf.json`.
- Signed updater artifacts stay disabled until `CQF_UPDATER_PUBKEY` is set; see
  `TODO.md`.
