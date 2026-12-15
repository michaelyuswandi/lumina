# Plan Implementasi: NDI Broadcast, Live Camera Pro, & Dukungan 3 OS (macOS · Windows · Linux)

> **Tanggal:** 11 Desember 2026  
> **Target:** Meningkatkan kehandalan NDI Output/Input, Live Camera/Stream, dan kompatibilitas lintas platform (**macOS**, **Windows**, **Linux**) di Lumina (`SLI`) tanpa mengorbankan kesederhanaan arsitektur Rust + Tauri v2 + Svelte 5.

---

## Arsitektur Target

```
  [HDMI/UVC Cam (1080p60 + Audio)] ──► WebView / Rust Capture ──┐
  [NDI-In / RTSP / RTMP (1080p)]  ──► FFmpeg / NDI Receiver  ───┤──► [Rust State & Compositor]
  [Slide UI / Props / Video Klip] ──► VideoPump + Overlay    ───┘        │
                                                                         ├──► Layar Fisik (macOS / Win / Linux)
                                                                         ├──► NDI Out (RGBA Video + Overlay + PCM Audio)
                                                                         └──► LAN Web / OBS Browser Source (SSE)
```

---

## Tahap 1 — Implementasi Langsung (Produksi & 3 OS Ready)

### 1.1 NDI Output: Audio Sync & Alpha-Overlay Compositing
- **Masalah sebelumnya:**
  - `NdiSendCreate` menyetel `clock_audio: false` dan hanya mengirim video (`NDIlib_send_send_video_v2`) sehingga video klip bersuara tidak mengeluarkan audio lewat NDI.
  - Saat `VideoPump` aktif memutar video klip, `push_rgba_frame` dari frontend langsung diabaikan sehingga lirik, lower-third, dan Live Props tidak tampil di atas video NDI.
- **Implementasi:**
  - `src-tauri/src/ndi/compositor.rs`: Porter-Duff Source-Over RGBA alpha-blender (`blend_overlay_onto_video`) untuk menumpuk frame UI transparan (`overlay_rgba`) di atas frame video klip (`video_rgba`) secara real-time di Rust sebelum dikirim ke NDI.
  - `src-tauri/src/ndi/audio_pump.rs`: Loader dinamis simbol `NDIlib_send_send_audio_v2` (`NdiAudioFrameV2`, 48 kHz stereo planar `f32`) dan `AudioPump` berbasis FFmpeg (`-ar 48000 -ac 2 -f f32le`) yang sinkron dengan `seek_seconds`, `looping`, `volume`, dan `muted` dari `video_transport`.
  - `src-tauri/src/ndi/ffi.rs` & `src-tauri/src/ndi/mod.rs`: Expose `raw_ptr()` + `clock_audio: true`, dukung deteksi `NDI_RUNTIME_DIR_V6`/`V5` di Linux juga, dan pisahkan `video_slot` vs `overlay_slot` pada `ActiveNdiSender`.
  - `src-tauri/src/ndi/video_pump.rs`: Tambahkan deteksi FFmpeg sidecar di samping binary executable (`ffmpeg-<target-triple>` / `ffmpeg`) untuk kesiapan Tauri `externalBin`.

### 1.2 Live Camera (HDMI/UVC) & NDI/Stream Input Pro
- **Masalah sebelumnya:**
  - Kamera (`live://camera/...`) dikunci 30fps dan selalu `audio: false`.
  - NDI Receiver & RTSP/RTMP bridge dikunci 720p (`scale=1280:-2`), `-q:v 6`, dan `24 fps`.
- **Implementasi:**
  - `src/lib/split.ts` & `src/lib/cameraPool.ts`: Parsing query parameter pada URI live input (`live://camera/<id>?w=1920&h=1080&fps=60&audio=1`) sehingga operator dapat memilih resolusi (`1080p`/`720p`), frame rate (`60fps`/`30fps`), dan pass-through audio.
  - `src-tauri/src/media/stream_bridge.rs` & `src-tauri/src/ndi/receiver.rs`: Parsing query parameter (`?w=1920&fps=30&q=4`) pada `live://ndi/...`, `live://stream/...`, dan `live://rtmp-listen/...` dengan default yang lebih tajam (`1280px`, `30fps`, `-q:v 4`) serta opsi `1080p 30/60fps`.
  - `src/windows/operator/LiveInputModal.svelte`: Menambahkan kontrol UI ringkas untuk Resolusi/FPS/Audio pada tab HDMI Camera serta preset Kualitas (`1080p 30fps`, `720p 30fps`, `720p 60fps`) pada tab Stream & NDI LAN.

### 1.3 Dukungan Penuh 3 OS (macOS, Windows, Linux)
- **Display & Fullscreen Linux (`src-tauri/src/display/screen.rs`):**
  - Menyamakan perilaku `set_fullscreen(true)` untuk target `#[cfg(any(target_os = "windows", target_os = "linux"))]` saat mode fullscreen non-transparan agar bekerja andal di X11 maupun Wayland/XWayland.
- **Packaging Linux (`src-tauri/tauri.conf.json`):**
  - Menambahkan konfigurasi `bundle.linux.deb` dengan dependensi GStreamer (`gstreamer1.0-plugins-good`, `gstreamer1.0-plugins-bad`, `gstreamer1.0-plugins-ugly`, `gstreamer1.0-libav`) agar video MP4/H.264 dan WebKitGTK berjalan stabil di distro Ubuntu/Debian baru.
- **CI/CD 3 OS (`.github/workflows/build-release.yml`):**
  - Matrix build otomatis untuk **macOS** (Apple Silicon `aarch64-apple-darwin` & Intel `x86_64-apple-darwin`), **Windows x64** (`nsis` + `msi`), dan **Linux x64** (`AppImage` + `.deb`) lengkap dengan `pnpm check`, `pnpm lint:lines`, dan `cargo test`.

---

## Tahap 2 — Roadmap Lanjutan (Native Broadcast GPU Engine)

Setelah Tahap 1 stabil di lapangan, langkah berikutnya untuk menyamai level IMAG ultra-low-latency (sub-2 frame) di semua OS:
1. **Ganti MJPEG Bridge ke WebRTC Lokal (`str0m`)**: Memungkinkan decoding H.264/HEVC berbasis hardware (VideoToolbox / D3D11VA / VA-API) untuk NDI-In dan RTSP/RTMP lengkap dengan audio.
2. **Native Camera & Audio Capture di Rust (`nokhwa` + `cpal`)**: Kontrol langsung format warna (`YUY2`/`NV12`/`MJPG`), auto-reconnect, dan mixer audio per input tanpa bergantung pada izin WebView.
3. **Native GPU Compositor (`wgpu`) & NDI HX3**: Menyatukan kamera, video klip, shader, dan layer slide ke dalam satu texture GPU zero-copy menuju layar proyektor native dan NDI 6 HX3.
