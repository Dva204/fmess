# Building, Signing & Releasing aMess

## 1. Prerequisites
- Rust (stable 1.80+), Node.js 20+, and [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/).
- Run locally:
  ```bash
  npm install
  npm run tauri dev
  ```

## 2. Things You Must Configure Yourself

### A. Auto-Updater Signing Key & Endpoint
- **Never** point `plugins.updater.endpoints` or `pubkey` to upstream `toanbku/fmess`.
- Generate your own updater signing keypair (keep the private key **outside** the repository):
  ```bash
  npx tauri signer generate -w ~/.tauri/amess.key
  ```
- Paste the public key (`~/.tauri/amess.key.pub`) into `src-tauri/tauri.conf.json` under `plugins.updater.pubkey`, and set `endpoints` to your repository's `releases/latest/download/latest.json`.
- In GitHub repository **Settings → Secrets and variables → Actions**, add:
  - `TAURI_SIGNING_PRIVATE_KEY`: full contents of your private key file.
  - `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`: password if set.

### B. Offline Pro License Keypair (`amess-keygen`)
- Generate an Ed25519 keypair:
  ```bash
  cargo run --manifest-path src-tauri/Cargo.toml --bin amess-keygen -- genkey
  ```
- Save `PRIVATE_KEY` safely outside the repo (never commit it) and set `PRO_PUBLIC_KEY_B64` in `src-tauri/src/license.rs` to `PUBLIC_KEY`.
- Issue a test Pro key:
  ```bash
  cargo run --manifest-path src-tauri/Cargo.toml --bin amess-keygen -- sign --key <PRIVATE_KEY> --email user@example.com
  ```

### C. Optional OS Code Signing
- **macOS:** Set `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_PROVISIONING_PROFILE`, `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` secrets and update `src-tauri/Entitlements.signed.plist` with your Apple Team ID.
- **Windows:** Configure a code-signing certificate if you want to avoid SmartScreen warnings.

## 3. Creating a Release
1. Bump `version` in `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json`.
2. Push a tag (`git tag v0.1.0 && git push origin v0.1.0`).
3. Wait for `.github/workflows/release.yml` to build all platforms and verify `latest.json`.
4. Publish the draft release in GitHub Releases.
