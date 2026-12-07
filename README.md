# Lumina — Modern Church Presentation Engine

**Lumina** (`SLI`) adalah aplikasi presentasi ibadah lintas platform (**macOS** & **Windows x64**) yang dibangun dengan **Rust + Tauri v2 + Svelte 5**. Dirancang untuk kecepatan operasional ibadah (*zero-flicker*), pemutaran video/audio ringan via streaming `Range`, serta dukungan multi-layar dan integrasi lighting **Luxora v2**.

---

## Fitur Utama

- **Arsitektur Multi-Window Tersinkronisasi:**
  - **Operator Window:** Schedule ibadah, Library (Lagu, Deck, Alkitab, Media, Props, Styles), Preview & Live monitor, Video Transport, dan Audio BGM Deck.
  - **Audience Output:** Layar jemaat (*borderless fullscreen* multi-DPI) dengan state eksplisit `Live`, `Clear Text`, `Logo`, dan `Blackout`.
  - **Stage Monitor & Backstage:** Tampilan confidence monitor untuk penyanyi/pembicara (timer, alert panggung, lirik aktif & berikutnya).
  - **Web / OBS / NDI Output:** Output via LAN HTTP/SSE (Android TV, tablet, OBS Browser Source) dan NDI opsional.
- **Pencarian Instan SQLite + FTS5:** Database lokal untuk lagu, Alkitab, dan *portable service bundle* (`.lumina`).
- **Multimedia Performa Tinggi:** Streaming video/audio lokal via protokol `media://` / `http://media.localhost` (`HTTP 206 Range`) dengan akselerasi hardware OS (`VideoToolbox` / `Media Foundation`), trim in/out, cue marker, dan sinkronisasi jam video lintas jendela.
- **Integrasi Lighting Luxora v2 (Opsional):**
  - Sinkronisasi LAN ke PC FOH Lighting (`LuxoraV2`), trigger Scene / Showfile otomatis saat item Go Live, tab kontrol cepat **Lighting**, serta **Drama Sync** timecode (`/api/sync`) otomatis untuk video bertimeline drama.
- **Action Pads & Live Props:** Otomatisasi multi-langkah (ganti mode layar, fade audio, timer panggung, overlay props, dan cue lighting) dalam satu klik.

---

## Download & Instalasi (Windows x64)

Installer Windows (`Lumina_x.x.x_x64-setup.exe` dan `.msi`) tersedia otomatis di:
- **[GitHub Releases](https://github.com/michaelyuswandi/lumina/releases)** (untuk versi rilis bertag `v*`)
- **[GitHub Actions Artifacts](https://github.com/michaelyuswandi/lumina/actions)** (setiap build terbaru dari branch `main`)

### Kebutuhan Sistem Windows
- **OS:** Windows 10 / Windows 11 (64-bit).
- **WebView2 Runtime:** Bawaan Windows 11; pada Windows 10 otomatis dipasang oleh installer `.exe` jika belum ada.
- **Opsional:**
  - **NDI Runtime** (`Processing.NDI.Lib.x64.dll` dari NDI Tools / NDI Runtime) — hanya jika mengaktifkan output/input NDI.
  - **FFmpeg** (`ffmpeg.exe` di folder aplikasi, `C:\ffmpeg\bin\`, atau `PATH`) — hanya untuk NDI video pump dan stream RTSP/MJPEG.

---

## Development & Build Lokal

### Prasyarat
- **Node.js** 22+ & **pnpm** 10+
- **Rust** (stable toolchain) + Tauri v2 system prerequisites
  - **macOS:** Xcode Command Line Tools
  - **Windows:** Visual Studio Build Tools (Desktop development with C++) & WebView2

### Perintah Utama
```bash
# Install dependency frontend
pnpm install

# Jalankan mode development
pnpm dev
pnpm tauri dev

# Verifikasi typecheck & build frontend
pnpm check
pnpm build

# Verifikasi Rust & jalankan unit tests
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml

# Build installer produksi (macOS .app/.dmg atau Windows .exe/.msi)
pnpm tauri build
```

Build installer Windows x64 otomatis dijalankan melalui GitHub Actions pada workflow [`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml).

---

## Struktur Proyek & Dokumentasi

- `src/` — Frontend **Svelte 5 + TypeScript** (`windows/operator/`, `windows/output/`, `windows/stage/`, `windows/screens/`, `windows/settings/`, `windows/remote/`, `lib/`)
- `src-tauri/src/` — Core **Rust** (`state/`, `commands/`, `db/`, `media/`, `display/`, `luxora/`, `ndi/`, `web/`, `import/`)
- `docs/` — Dokumentasi arsitektur:
  - [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
  - [`docs/MULTI_SCREEN.md`](docs/MULTI_SCREEN.md)
  - [`docs/LUXORA_INTEGRATION.md`](docs/LUXORA_INTEGRATION.md)
