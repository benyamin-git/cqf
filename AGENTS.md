# CQF

Minimal clipboard-first download manager.
Tauri v2 + Rust core + React 19 UI, for Linux and Windows.
License: GPL-3.0-only.

## Commands

- `nvm use` — Node 22.23.2 (`.nvmrc`)
- `npm install`
- `npm run dev` — Vite dev server
- `npm run tauri dev` — desktop app in dev
- `npm test` — Vitest
- `npm run build` — typecheck + Vite build
- `cargo test --manifest-path src-tauri/Cargo.toml`
- `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`

There is no web server port: CQF is a desktop app, so it has no dashboard entry.

## Design

- Palette: skill `design` — six accents, default blue
- Themes: Light / Dark / OLED; first run follows prefers-color-scheme; OLED opt-in
- Type: JetBrains Mono variable (single family)
- Approved: 2026-11-30

## State

- `.ai-state` is git-ignored; one line describing where work last stopped.

## Releases

- Artifacts carry the release tag: `CQF-v<version>-linux-x86_64.AppImage`,
  `CQF-v<version>-linux-amd64.deb`, `CQF-v<version>-windows-x64-setup.exe`.
- Version must match the tag, `package.json`, `src-tauri/Cargo.toml`, and
  `src-tauri/tauri.conf.json`.
