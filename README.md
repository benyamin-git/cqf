# CQF

CQF is a clipboard-first download manager for Linux and Windows. It watches the
clipboard while Capture is armed, collects http and https links, and sends
accepted batches to aria2.

> Early development. v0.1.2 is the latest release.

## Download

| Platform | Download |
| --- | --- |
| Linux x86_64 (AppImage) | [CQF-v0.1.2-linux-x86_64.AppImage](https://github.com/benyamin-git/cqf/releases/download/v0.1.2/CQF-v0.1.2-linux-x86_64.AppImage) |
| Linux amd64 (deb) | [CQF-v0.1.2-linux-amd64.deb](https://github.com/benyamin-git/cqf/releases/download/v0.1.2/CQF-v0.1.2-linux-amd64.deb) |
| Windows x64 (installer) | [CQF-v0.1.2-windows-x64-setup.exe](https://github.com/benyamin-git/cqf/releases/download/v0.1.2/CQF-v0.1.2-windows-x64-setup.exe) |

Older versions and prereleases are on the
[releases page](https://github.com/benyamin-git/cqf/releases).

Linux builds use the system aria2 installation. Windows builds bundle
`aria2c.exe` from the official aria2 1.37.0 release.

## Install

### Linux

Run the AppImage:

```sh
chmod +x CQF-v0.1.2-linux-x86_64.AppImage
./CQF-v0.1.2-linux-x86_64.AppImage
```

Or install the deb package:

```sh
sudo apt install ./CQF-v0.1.2-linux-amd64.deb
```

Install aria2 before the first download:

```sh
sudo apt install aria2
```

The first-run screen also accepts an existing `aria2c` binary if it is not on
`PATH`.

### Windows

Run `CQF-v0.1.2-windows-x64-setup.exe`. aria2 is bundled, so no separate engine
install is needed.

### From source

Prerequisites:

- Node.js 22.12 or newer
- Rust stable
- aria2 1.37 on Linux
- On Debian or Ubuntu: `libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf`

```sh
npm ci
npm run tauri dev
```

Build a release bundle:

```sh
npm run tauri build
```

## First run and capture flow

1. Click **Capture** in the top bar. CQF starts watching the clipboard.
2. Copy an http or https link from another app. CQF adds it to the Capture
   list and updates the count in the top bar.
3. Review the list. Each row can be edited, opened in a browser, or removed.
   **Add links** accepts pasted text and extracts every link it finds.
4. Click **Accept**, then choose the folder, connections per download,
   concurrent downloads, and speed limit in the batch sheet.
5. The download appears in the Queue view. Pause, resume, cancel, and retry
   actions are available there. Completed and failed items are kept in the
   Completed list.

Closing the window hides CQF to the tray. Capture keeps running while the window
is hidden. The tray menu can show the window, arm or stop capture, and quit.

## Settings

- **Appearance** switches between Light, Dark, and OLED themes and six accents.
  The choice applies immediately and is saved.
- **Downloads** sets the default folder, connections per download (1–16),
  concurrent downloads (1–10), and speed limit (0 means unlimited).
- **Engine** shows the aria2 status, version, and path. Use **Change path** to
  select another `aria2c` binary.
- **Updates** stores the automatic update preference.
- **About** lists the version, license, and aria2 source link.

The batch sheet starts with the saved download defaults. Check **Save as
defaults** to persist the values used for that batch.

## Data and storage

CQF stores its state under the platform app-data directory for `com.cqf.app`:

- `settings.json`
- `capture.json`
- `queue.json`
- `history.json`

Writes are atomic. The aria2 session and log live in app data; downloads go to
the folder selected in Settings.

## Features

- **Clipboard capture** — collects http and https links from the clipboard while
  armed and ignores duplicates.
- **Editable capture list** — update, remove, or paste more links before
  accepting a batch.
- **Batch controls** — set connections, concurrency, speed limit, and download
  folder per batch.
- **Live queue** — progress, speed, ETA, and pause/resume/cancel from aria2
  snapshots.
- **Completed history** — open a finished file, reveal it in the folder, retry
  failed downloads, or clear the list.
- **Tray lifecycle** — close to hide, single-instance focus, and one completion
  notification per batch.
- **Themes and accents** — Light, Dark, and OLED themes with six accent colors.

## Known limitations

- Only http and https links are accepted. BitTorrent, magnet links, and Metalink
  are not handled.
- Desktop only. There is no mobile or web build.
- Linux needs aria2 1.3x installed or selected on the first-run screen.
- Capture is limited to text on the clipboard. Files and images are ignored.

## Tests

```sh
npm test
cargo test --manifest-path src-tauri/Cargo.toml
cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
```

## Release process

Check that the three version fields agree, then create and push a version tag:

```sh
node scripts/verify-version.mjs 0.1.2
git tag v0.1.2
git push origin v0.1.2
```

The release workflow builds the Linux AppImage and deb packages and the Windows
installer, then creates a draft GitHub release.

### Signed updates

Updater artifacts are enabled only when `CQF_UPDATER_PUBKEY` is set as a
repository variable. Generate a key once and store it outside the repository:

```sh
npm run tauri signer generate -w ~/.cqf/cqf.key
```

Add the private key and its password as repository secrets, and the public key
as a repository variable:

```sh
gh secret set TAURI_SIGNING_PRIVATE_KEY < ~/.cqf/cqf.key
gh secret set TAURI_SIGNING_PRIVATE_KEY_PASSWORD
gh variable set CQF_UPDATER_PUBKEY --body "<pubkey>"
```

Without `CQF_UPDATER_PUBKEY`, release builds skip updater artifacts and the
in-app update check stays disabled. With it, the workflow signs the installers,
uploads the `.sig` files, and generates `latest.json` for the configured
endpoint.

## License

CQF is licensed under GPL-3.0-only. See [LICENSE](LICENSE).

aria2 is third-party software distributed under GPLv2. The Windows build ships
the license text in
[`src-tauri/resources/aria2-COPYING.txt`](src-tauri/resources/aria2-COPYING.txt);
source and build notes are in
[`src-tauri/resources/aria2-SOURCE.txt`](src-tauri/resources/aria2-SOURCE.txt).
The aria2 source repository is <https://github.com/aria2/aria2>.
