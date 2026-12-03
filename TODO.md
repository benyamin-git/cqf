# TODO

Open work for CQF. Items are removed when they are done.

## Release and updates

- [ ] **Set up signed updates and ship the first signed release**
  - v0.1.3 is intentionally unsigned: `CQF_UPDATER_PUBKEY` is unset, so the
    release workflow skips `.sig` files and `latest.json`, and the in-app update
    check stays disabled.
  - Generate the key outside the repository:
    `npm run tauri signer generate -w ~/.cqf/cqf.key`.
  - Set the `CQF_UPDATER_PUBKEY` repository variable and the
    `TAURI_SIGNING_PRIVATE_KEY` / `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secrets.
  - Cut the next release tag. Confirm the `.sig` files and `latest.json` are
    attached, install that build manually once, then verify the update check.
  - Builds through v0.1.3 cannot auto-update. The `.deb` package cannot
    self-update; the AppImage and Windows installer are the updater targets.
