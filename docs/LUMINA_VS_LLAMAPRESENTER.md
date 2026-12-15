# Catatan Tech Stack & Perbandingan: Lumina (`SLI`) vs LlamaPresenter

> **Tanggal Audit:** 11 Desember 2026  
> **Objek Audit:** **LlamaPresenter `v0.4.4`** (`/Applications/LlamaPresenter.app`, Universal macOS `arm64` + `x86_64`, built `2026-12-05`) vs **Lumina (`SLI` `v0.1.2`)** (berdasarkan codebase `SLI` saat ini).

---

## 1. Catatan Tech Stack LlamaPresenter (`v0.4.4`)

Dari inspeksi langsung bundle `/Applications/LlamaPresenter.app` (`708 MB`), arsitektur LlamaPresenter menggabungkan **Electron shell + Local Next.js Server + Native macOS FFI (`koffi`)**:

| Layer | Teknologi yang Dipakai LlamaPresenter | Detail Temuan di Bundle |
| :--- | :--- | :--- |
| **Desktop Shell** | **Electron `44.5.1`** | `Electron Framework.framework`, helper apps (GPU, Plugin, Renderer), `Squirrel.framework` + `electron-updater` `6.8.9`, min macOS `13.0`. Main process (`src/main/*.js` di `app.asar`, `25 MB`) di-obfuscate. |
| **App Server Lokal** | **Next.js `16.4.6`** + **Node.js `24.x`** | `Contents/Resources/app-server/` (`170 MB`) menjalankan standalone `next` server (`server.js`). Codebase juga mendukung deploy web via `@opennextjs/cloudflare` + `wrangler`. |
| **Frontend UI** | **React `19.2.8`**, **TypeScript 5**, **Tailwind CSS v4** | `@tanstack/react-query` `5.102.8`, `zod`, `tailwind-merge`, `class-variance-authority`, `clsx`, `lucide-react`, `react-icons`. |
| **Animasi & Loops** | **Motion**, **GSAP**, **Hyperframes** | `motion` `13.1.1`, `gsap.min.js`, dan `@hyperframes/player` `0.9.70` (`hyperframe.runtime.iife.js`) untuk 70+ preset HTML/CSS animated backgrounds (`worship-loops`). |
| **Database & Cloud** | **SQLite (`better-sqlite3` `13.0.3`)** + **Supabase** | Lokal memakai `better-sqlite3`; cloud/auth/sync memakai `@supabase/supabase-js` & `@supabase/ssr`; billing `dodopayments`; email `nodemailer`. |
| **Native Bridge (FFI)** | **`koffi` `3.3.1`** (`darwin_arm64` & `darwin_x64`) | Node.js C FFI untuk memanggil `.dylib` langsung tanpa N-API addon per library. |
| **Syphon (macOS)** | **`libsyphon.dylib`** (Universal) | Linked ke `IOSurface.framework`, `CoreVideo`, `Cocoa`, `AppKit` untuk zero-copy GPU texture sharing di macOS. |
| **Screen/Window Capture** | **`libwindowcapture.dylib`** (Universal) | Linked ke `ScreenCaptureKit.framework` & `CoreGraphics` untuk capture jendela/layar sebagai video input. |
| **NDI** | **Dynamic Load NDI Runtime via `koffi`** | `src/main/ndi.js` mencari `NDI_RUNTIME_DIR_V6` / `V5` atau path sistem (library NDI tidak di-bundle di dalam `.app`). |
| **Media & Dokumen** | **`mediabunny` `1.66.2`**, **`@matbee/libreoffice-converter` `2.7.2`**, **`jszip`** | Konversi PPT/PPTX/PPSX/POTX/ODP/PDF (slide dirender jadi gambar) dan pemrosesan media. |
| **AI & Agent (MCP)** | **`@modelcontextprotocol/sdk` `1.32.2`** | `agentMcp.js`, `agentChat.js`, `llamaChat.js`, plus `SKILL.md` + dokumentasi terstruktur. AI memakai akun **Claude Code** atau **Codex** milik user (login via browser, tanpa setup API key manual). |

---

## 2. Perbandingan Arsitektur & Fitur: Lumina (`SLI`) vs LlamaPresenter

| Aspek | Lumina (`SLI` `v0.1.2`) | LlamaPresenter (`v0.4.4`) | Lebih Baik |
| :--- | :--- | :--- | :--- |
| **Core & Runtime** | **Rust + Tauri v2 (`2.12.7`)** memakai WebKit/WebView2 OS | **Electron `44.5.1`** (Chromium) + **Node.js `24.x`** + **Next.js `16.4.6` server** | **Lumina** — jauh lebih ringan di RAM/CPU & startup cepat, tanpa menjalankan browser engine + Next.js server sekaligus. |
| **Ukuran & Footprint** | Ringan (WebView OS, tanpa Chromium + `170 MB` app-server) | **`708 MB`** bundle app (`170 MB` `app-server` + `25 MB` `app.asar` + Chromium) | **Lumina** — jauh lebih hemat storage dan cocok untuk PC/laptop gereja lama. |
| **Frontend Engine** | **Svelte 5** (compiled, tanpa VDOM) + **Custom CSS Tokens** | **React 19** + **Tailwind CSS v4** + `motion` | **Lumina** — overhead render & update state live slide lebih kecil. |
| **Database Lokal** | **Rust `rusqlite` + FTS5** native | **`better-sqlite3`** di proses Node.js Next.js server | **Lumina** — query FTS5 langsung di Rust tanpa hop HTTP/IPC ke Node server. |
| **Media Streaming** | Protokol **`media://` (HTTP 206 Range)** langsung ke hardware decoder OS | Web/Next.js + Electron + `mediabunny` + `sharedTexture.js` | **Lumina** untuk kesederhanaan & efisiensi video lokal; **LlamaPresenter** lebih kaya di compositing GPU/alpha/capture. |
| **Model Lisensi & Offline** | **100% Gratis, offline-first**, tanpa watermark, tanpa login wajib | Free web berbatas volume; Free desktop ada **watermark**, butuh **Pro seat** untuk hapus watermark & library template | **Lumina** — bebas watermark, bebas langganan, dan nol ketergantungan cloud saat ibadah. |
| **Multi-Output & Broadcast** | Fisik + **LAN Web/SSE (`port 4242`)** + **OBS Browser Source** + **NDI Out/In** (Rust FFI) | Fisik + Web/OBS Link + **NDI (Straight/Premultiplied Alpha)** + **Syphon (Mac)** + **Placement Grid** | **LlamaPresenter** — dukungan **Syphon**, mode Alpha (`Opaque`/`Straight`/`Premultiplied`), **Keystone**, **Color Correction**, dan **Test Patterns** lebih lengkap. |
| **Video Input / Capture** | Webcam (`getUserMedia`), NDI In, RTSP/HTTP, RTMP Listener (via FFmpeg MJPEG bridge) | Kamera + NDI In + **Native Window/Screen Capture** (`ScreenCaptureKit`) | **LlamaPresenter** — ada native `ScreenCaptureKit` untuk capture jendela aplikasi lain secara langsung. |
| **Import Presentasi (`.pptx`)** | XML parser langsung di Rust (`pptx.rs`) → objek canvas editable, **tanpa animasi/chart kompleks** | Konversi ke gambar per slide (`libreoffice-converter`) → akurat secara visual, tapi teks tidak bisa diedit | **Tergantung kebutuhan** — Lumina unggul karena teks hasil import masih bisa diedit; LlamaPresenter unggul dalam akurasi visual PPT kompleks. |
| **Motion & Visual Backgrounds** | **6 Built-in Three.js GPU Shaders** + file video lokal | **70+ HTML/GSAP/Hyperframes Worship Loops** + **AI Video Studio** + online template library | **LlamaPresenter** — variasi motion loops built-in dan AI generator jauh lebih banyak. |
| **Konteks Gereja & Otomasi** | **Alkitab TB Indonesia offline**, **EasyWorship Importer**, **Audio BGM Deck**, **Live Props (mutex/timer)**, **Action Pads**, **Lighting Luxora v2** | Cakupan fitur standar gereja global (Looks, Masks, Agenda Timers, Messages, Props, Actions), tanpa BGM Deck terpisah & tanpa integrasi lighting khusus | **Lumina** — jauh lebih siap untuk workflow gereja Indonesia & terintegrasi lighting Luxora v2. |
| **AI & MCP** | Built-in Rust MCP Server + AI Helper (butuh endpoint OpenAI-compatible / CLIProxy) | Built-in MCP + **Llama AI** yang langsung connect ke **Claude Code / Codex** via browser login (tanpa setup API key manual) | **LlamaPresenter** di sisi UX onboarding AI; **Lumina** di sisi arsitektur MCP native Rust. |
| **Web Sync / Cloud** | Portabel lokal (`.lumina`/`.json` bundle) | Cloud sync via **Supabase** + bisa akses **Web Console** langsung di browser | **LlamaPresenter** — jika butuh tim prepare ibadah dari rumah lewat web. |

---

## 3. Kesimpulan: Mana yang Lebih Baik?

1. **Secara Arsitektur & Fondasi Performa: Lumina (`SLI`) Jauh Lebih Baik.**
   Memilih **Rust + Tauri v2 + Svelte 5 + `rusqlite`** daripada **Electron + Next.js standalone server + React** adalah keputusan arsitektur yang tepat. LlamaPresenter memikul dua beban besar sekaligus: Chromium (Electron) *plus* server Node.js/Next.js `16` di background (`708 MB` di disk). Untuk aplikasi live worship yang harus *zero-flicker* dan berjalan mulus di komputer gereja dengan spek pas-pasan, fondasi Lumina jauh lebih efisien, cepat, dan mudah dipelihara (terutama dengan disiplin batas `<= 300` baris per file).

2. **Secara Kebutuhan Gereja Indonesia & Fitur Operasional Harian: Lumina Lebih Unggul.**
   Lumina langsung menyediakan Alkitab TB Indonesia offline, EasyWorship Importer (`Songs.db`/RTF), Audio BGM Deck dengan auto-fade saat Blackout, Live Props dengan mutex/timer, LAN Web Remote tanpa install app, dan sinkronisasi lighting **Luxora v2**—semuanya gratis tanpa watermark.

3. **Secara Kematangan Output Broadcast & Polishing Fitur Pro: LlamaPresenter Lebih Unggul Saat Ini.**
   Terlihat jelas tim LlamaPresenter fokus kuat pada kualitas output AV broadcast (Syphon, Alpha Straight/Premultiplied, Keystone, Color Correction, ScreenCaptureKit, Test Patterns) serta kemudahan UX volunteer (70+ HTML worship loops & koneksi Claude/Codex tanpa konfigurasi CLIProxy/API key).

---

## 4. Backlog Implementasi: Hal Bagus dari LlamaPresenter untuk Diadopsi ke Lumina (`SLI`)

Daftar ini dicatat sebagai roadmap peningkatan Lumina agar tetap ringan di **Rust + Tauri v2 + Svelte 5**, sambil mengambil keunggulan praktis dari LlamaPresenter:

- [x] **Keystone Calibration & Alignment Grid per Output** *(Diimplementasikan 11 Des 2026)*
  - **Yang sudah dibuat:** `KeystoneCorners` & `keystoneGrid` pada `OutputScreen` (`screen_models.rs`), command ringan `calibrate_screen` (`commands/screens.rs`), solver homografi `matrix3d` (`src/lib/keystone.ts`), wrapper `KeystoneStage.svelte` + SVG alignment grid, dan pad interaktif 4-sudut di `ScreenCalibrationSection.svelte`.
  - **Sisa P1 (opsional nanti):** **Color Correction** (RGB/Gamma/Black) dan **Test Patterns** tambahan (grayscale/color bars/A-V sync).

- [ ] **P1 — Alpha Mode (`Straight` / `Premultiplied` / `Opaque`) & Syphon Output (macOS)**
  - **Temuan audit:** NDI **True Alpha RGBA** sudah ada di Lumina (`NDI_FOURCC_RGBA` di `ffi.rs` + `compositor.rs` Porter-Duff Source-Over RGBA). Yang tersisa adalah opsi eksplisit memilih `Straight` vs `Premultiplied` alpha jika dibutuhkan switcher tertentu, serta **Syphon Output** khusus macOS (`IOSurface` / `libsyphon`).

- [ ] **P2 — Native Window / Screen Capture sebagai Video Source**
  - **Tujuan:** Operator bisa menampilkan jendela aplikasi lain (Zoom, browser, YouTube, media player eksternal) langsung sebagai layer input di Lumina tanpa capture card.
  - **Arah Implementasi:** Gunakan `ScreenCaptureKit` di macOS (`#[cfg(target_os = "macos")]`) dan Windows Graphics Capture / Desktop Duplication di Windows (`#[cfg(target_os = "windows")]`), terintegrasi ke pipeline media/source Lumina.

- [ ] **P2 — Koleksi Preset HTML/GSAP/Canvas Motion Loops (Ringan)**
  - **Tujuan:** Melengkapi 6 Three.js GPU Shaders yang sudah ada dengan preset *animated worship loops* berbasis HTML/CSS/Canvas ringan (ukuran KB, visual setara video background).
  - **Arah Implementasi:** Manfaatkan dukungan **HTML Slide Deck** & GPU compositing di `src/` untuk memuat preset loop lokal offline tanpa ketergantungan server eksternal.

- [ ] **P2 — Onboarding AI Zero-Friction (Auto-Detect Local CLI / Auth)**
  - **Tujuan:** Volunteer tidak perlu menyalakan endpoint `localhost:8317` / CLIProxy atau mengisi API key secara manual.
  - **Arah Implementasi:** Perluas `src-tauri/src/commands/ai.rs` agar bisa mendeteksi CLI lokal (`claude`, `codex`, dll.) serta status login-nya otomatis dari UI, sambil tetap menjaga MCP server Rust (`src-tauri/src/mcp/`) sebagai penyedia tools.

- [ ] **P3 — Opsi Hybrid Import `.pptx` (Editable XML vs Presisi Gambar)**
  - **Tujuan:** Memberi pilihan saat import file PowerPoint yang berisi grafik/SmartArt/layout kompleks.
  - **Arah Implementasi:** Pertahankan `src-tauri/src/import/pptx.rs` untuk mode *Editable Canvas*, dan tambahkan opsi fallback *"Render sebagai Gambar (Presisi Layout)"* bila LibreOffice terdeteksi di sistem user.

