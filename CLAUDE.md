# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

验证码多平台自动填充工具。Android 手机无感监听短信验证码，通过云端中转推送到桌面端，桌面端自动填入浏览器或复制到剪贴板。

**架构**：Android App → (E2E加密/WebSocket) → Cloud Relay Server → (E2E加密/WebSocket) → Desktop App (Tauri) + Browser Extension

**平台**：Android 16 (侧载), Ubuntu 20.04, Windows 10, Server: Ubuntu 22.04 LTS

## Repository Structure

```
share_checkcode/
├── android/          # Android App (Kotlin + Jetpack Compose)
├── desktop/          # Tauri v2 Desktop App (Rust backend + React/TS frontend)
│   ├── src-tauri/   # Rust source
│   └── src/         # Web frontend
├── extension/        # Browser Extension (WebExtension, MV3)
├── server/           # Cloud Relay Server (Rust + tokio-tungstenite)
```

## Build & Run Commands

### Server
```bash
cd server
cargo build
cargo run  # starts on ws://0.0.0.0:8080
```

### Desktop App
```bash
cd desktop
npm install
npm run tauri dev    # dev mode with hot reload
npm run tauri build  # production build
```
Ubuntu 20.04 requires: `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev libdbus-1-dev`

### Android App
```bash
cd android
./gradlew assembleDebug        # debug APK
./gradlew installDebug         # install to device
./gradlew test                 # run unit tests
```

### Browser Extension
Load `extension/` as unpacked extension in Chrome/Edge/Firefox.

## Tech Stack

- **Android**: Kotlin, Jetpack Compose, Coroutines, OkHttp, X25519 + AES-256-GCM
- **Server**: Rust, tokio, tokio-tungstenite, Docker
- **Desktop**: Tauri v2 (Rust backend), React + TypeScript + TailwindCSS (frontend)
- **Extension**: WebExtension API (Manifest V3), vanilla JS or lightweight framework

## Key Design Decisions

- **E2E Encryption**: Codes encrypted on-device before transit; server only relays ciphertext. X25519 key exchange + AES-256-GCM.
- **SMS Capture**: Primary: `NotificationListenerService` (less user-visible). Fallback: `BroadcastReceiver` with `RECEIVE_SMS` + Foreground Service.
- **Pairing**: Desktop generates 6-digit code + public key; phone enters code; keys exchanged via code-derived encryption.
- **Browser Extension Communication**: Local WebSocket (localhost:PORT) from Tauri; Native Messaging as alternative.
- **Ubuntu 20.04**: WebKitGTK 2.32 is below Tauri v2's 2.40+ requirement. AppImage packaging is the primary solution.

## Protocol

WebSocket JSON messages between client and server:
- `{ "type": "register", "device_id": "...", "device_type": "android|desktop" }`
- `{ "type": "pair", "pairing_code": "..." }`
- `{ "type": "code", "target_device": "...", "encrypted_payload": "..." }`
- `{ "type": "ping" }` / `{ "type": "pong" }`

Encryption: `{ "nonce": "base64", "ciphertext": "base64" }` — AES-256-GCM with random nonce per message.
