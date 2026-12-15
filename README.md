# Lumina (`SLI`) — Modern Church Presentation Engine

**Lumina** adalah aplikasi presentasi ibadah modern lintas platform (**macOS** & **Windows x64**) yang dibangun dari nol dengan **Rust + Tauri v2 + Svelte 5 + SQLite (FTS5)**. Dirancang untuk operasional multimedia gereja yang cepat, stabil (*zero-flicker*), ringan di hardware lama maupun modern, serta mendukung multi-layar fisik, streaming LAN ke Android TV / OBS, kontrol remote HP/tablet, hingga sinkronisasi lighting **Luxora v2**.

---

## Mengapa Lumina? (Keunggulan Arsitektur Tauri v2 + Rust)

Banyak aplikasi presentasi modern memakai **Electron** (Chromium + Node.js penuh), yang terkenal boros RAM dan berat saat membuka jendela Operator, Output proyektor, dan Stage Monitor bersamaan—terutama di PC/laptop gereja berspesifikasi standar. Lumina memilih arsitektur native **Rust + Tauri v2**:

| Aspek | Aplikasi Berbasis Electron / Runtime Berat | Lumina (`Rust + Tauri v2 + Svelte 5`) |
| :--- | :--- | :--- |
| **Engine Browser** | Membundel proses Chromium + Node.js utuh (~150–300+ MB baseline per instance) | Memakai **WebView bawaan OS** (**WKWebView** di macOS, **WebView2** di Windows) dengan 1 core **Rust** ringan |
| **Rendering UI** | Virtual DOM (React) & re-render tree JS | **Svelte 5** (*compiled*, tanpa Virtual DOM) + CSS Design Tokens (`1px` hairline, `tabular-nums`) |
| **Database & Pencarian** | Query JS/Node dengan overhead serialisasi IPC | **SQLite (`rusqlite`) + FTS5** native di Rust untuk pencarian lirik & ayat instan |
| **Pemutaran Video & Audio** | Sering menyalin buffer lewat JS/IPC atau heavy Chromium sandbox | Streaming **zero-copy** dari disk lewat protokol lokal **`media://`** (`HTTP 206 Partial Content / Range`) ke hardware decoder OS (**VideoToolbox** macOS / **Media Foundation** Windows) |
| **Web / OBS Server** | Daemon HTTP/WebSocket aktif terus meski tidak dipakai | **Zero Idle Bloat**: LAN Web & SSE server (`port 4242`) **hanya menyala** saat minimal satu layar `web` aktif |
| **Keamanan Live Ibadah** | State UI dan output sering berbagi thread JS yang sama | **Rust memegang state tunggal otoritatif**: edit lagu, import, atau ubah urutan Schedule di background tidak akan memutus atau membuat layar Live berkedip |

### Ringkasan Keunggulan Praktis Saat Ibadah
- **Installer ringkas & startup cepat**: Tidak membawa runtime Chromium ganda di dalam aplikasi.
- **Zero-flicker saat pindah mode**: Status `Live`, `Clear Text`, `Logo`, dan `Blackout` dikelola sebagai state eksplisit di Rust dengan sinkronisasi event ke seluruh jendela.
- **Workflow secepat EasyWorship, tanpa keterbatasan layout lama**: Klik langsung item/bait, *spontaneous worship hotkeys* (`V`, `C`, `B`, `P`, `T`), sekaligus punya editor slide canvas modern ala software kreatif pro.

---

## Detail Fitur Lengkap

### 1. Operator Workspace & Live Safety
- **Schedule Ibadah Fleksibel**: Susun urutan pujian, ayat, video bumper, pengumuman gambar/PDF, hingga presentasi; drag-and-drop dan reorder tetap aman saat output sedang **Live**.
- **Preview & Live Dual-Monitor**: Panel Preview & Live terpisah, lengkap dengan **Video Transport Bar** (Play/Pause, seek bar, loop, kecepatan putar, trim In/Out, cue markers) dan sinkronisasi playhead lintas jendela.
- **Library Dock Terorganisir (6 Tab)**: **Songs**, **Decks**, **Bible**, **Media**, **Props**, dan **Styles** dilengkapi *Collections*, *Favorites*, pencarian cepat, serta **kontrol ukuran grid/thumbnail (`XS | S | M | L`)** di Slide Deck, Media, Decks, Styles, dan Props.
- **Service Bundle Portabel (`.lumina` / `.json`)**: Simpan dan buka jadwal ibadah lengkap beserta aset medianya untuk dipindahkan antar laptop persiapan dan PC operator.
- **Action Pads**: Makro sekali klik untuk menggabungkan beberapa aksi sekaligus (ubah mode output, fade-out Audio Deck, nyalakan timer/props, dan kirim cue lighting).

### 2. Multi-Screen Engine (Fisik, LAN Web/OBS, & NDI)
Dari satu state **Live** di Rust, Lumina mampu menggerakkan banyak layar independen sekaligus dengan 4 peran (*role*):
- **`Main` (Audience / Proyektor / Videotron)**: Tampilan utama jemaat dengan dukungan dual-deck crossfade background, video klip bersuara, elemen canvas, props, dan kepatuhan penuh terhadap `Live / ClearText / Logo / Blackout`.
- **`Singer` (Stage Monitor)**: Tampilan kontras tinggi (`#07080b`) untuk Worship Leader & Singers—menampilkan lirik/slide aktif, *Next Slide*, jam, timer countdown, alert panggung, dan indikator status FOH saat mode `ClearText`. Dilengkapi **Visual Stage Layout Editor** untuk mengatur posisi widget.
- **`Backstage` (Kru / Usher / Ruang Tunggu)**: Status FOH real-time (`LIVE`, `CLEAR TEXT`, `LOGO`, `BLACKOUT`), status video/BGM audio, timer besar, jam digital, alert operator, dan daftar *Up Next Queue*.
- **`OBS` (Livestream Feed)**: Mendukung **Lower-Third** rata bawah dengan background **Transparent (Alpha)**, **Chroma Green**, **Chroma Blue**, atau **Solid Black**, serta mode otomatis fullscreen ketika memutar video bumper/pengumuman (`obsShowMedia`).

**Jalur Output yang Didukung:**
- **Layar Fisik (`display`)**: Multi-monitor DPI-aware dengan mode `Auto`, `Win 16:9`, atau `Fullscreen` borderless.
- **LAN Web Output (`web`)**: Buka `http://<IP-Lokal>:4242/#/screen/<id>` di Smart TV / Android TV, iPad, atau **OBS Browser Source** di komputer streaming terpisah dengan pembaruan real-time via **Server-Sent Events (SSE)**.
- **NDI® Output / Input (Opsional)**: Dukungan NDI runtime (`Processing.NDI.Lib.x64.dll` / `libndi.dylib`) serta pompa video/stream RTSP/MJPEG bila FFmpeg tersedia.

### 3. Multimedia, GPU Shaders & Audio BGM Deck
- **Protokol Streaming `media://` dengan HTTP Range (`206`)**: Pemutaran video `.mp4`, `.mov`, `.webm`, `.mkv`, dan audio `.mp3`, `.wav`, `.m4a`, `.ogg`, `.flac` berjalan mulus tanpa memenuhi memori IPC.
- **6 Built-in GPU Shader Backgrounds (Three.js)**: `Light Rays`, `Warm Bokeh`, `Clouds`, `Fluted Glass`, `Deep Nebula`, dan `Molten Gold` yang ringan, mulus (*loop* tanpa batas), dan siap dipakai tanpa perlu mengunduh file video besar—selain opsi gradient, solid color, serta media video/gambar dual-deck.
- **Audio BGM Deck Independen**: Playlist audio terpisah untuk musik pengiring sebelum ibadah, doa, atau persembahan—mendukung antrean, shuffle, reorder, volume, Fade Out, serta opsi *auto-mute/fade* saat `Blackout`.

### 4. Presentation Editor, PDF & PowerPoint Import
- **Visual Slide Canvas Editor**: Tambah dan edit bebas elemen **Text**, **Shape**, **Image**, **Video PiP**, **QR Code**, **Countdown / Clock Timer**, dan **Scripture Block** lengkap dengan **Layers Panel**, **Build Order**, **Motion & Transform**, **Safe Guides**, **Alignment/Distribute**, dan **Slide Layout** presisi.
- **Import `.pptx` & `.pdf`**: Impor presentasi PowerPoint (`.pptx`) dengan ekstraksi koordinat, styling teks, dan gambar tertanam, atau tampilkan langsung dokumen **PDF** multi-halaman sebagai slide deck.

### 5. Alkitab Offline, Importer Lagu & AI Helper
- **Alkitab Terbundel (`TB` — Terjemahan Baru)**: Langsung tersedia secara offline sejak pertama dijalankan dengan pencarian referensi cepat (contoh: `Yoh 3:16`) maupun pencarian kata kunci via SQLite FTS5, serta mendukung import terjemahan tambahan (XML / teks / `.gz`).
- **Migrasi Mudah dari EasyWorship & TXT**:
  - **EasyWorship Importer**: Pindai folder database `Songs.db` / RTF EasyWorship dengan opsi *Skip Duplicates* atau *Overwrite*.
  - **Batch TXT Importer**: Impor satu atau banyak file `.txt` sekaligus dengan deteksi otomatis tag bait (`Verse`, `Chorus`, `Bridge`, `Tag`)—kompatibel dengan line ending Windows (`CRLF`) maupun macOS/Linux (`LF`).
- **AI Lyric/Slide Assistant (Opsional)**: Helper berbasis endpoint OpenAI-compatible/CLIProxy untuk membantu merapikan atau menyusun slide lagu.

### 6. Web Remote Control, Live Props & Integrasi Lighting Luxora v2
- **Remote Control via Browser LAN**: Kendalikan navigasi slide, trigger item, maupun persiapan jadwal dari HP/tablet/laptop kedua dengan keamanan **PIN** dan pembagian peran (**Clicker**, **Assistant**, dll.).
- **Live Props & Overlays**: Tampilkan pengumuman/lower-third/countdown/logo di atas slide aktif tanpa mengganggu aliran lagu, lengkap dengan *auto-clear timer* dan *mutex group*.
- **Integrasi Lighting Luxora v2 (Opsional, Default `OFF`)**: Hubungkan PC Multimedia (Lumina) ke PC Lighting FOH (**Luxora v2**) via LAN (`port 7878`) untuk auto-trigger scene/showfile saat item *Go Live* serta **Drama Sync Timecode (`/api/sync`)** otomatis saat memutar video atau audio drama.

---

## Keyboard Shortcuts Penting

Aktif setiap kali jendela Operator fokus (di luar kolom input teks):

| Shortcut | Fungsi |
| :--- | :--- |
| `→` / `↓` / `Space` / `PgDn` | Slide **Live** berikutnya |
| `←` / `↑` / `PgUp` | Slide **Live** sebelumnya |
| `1` – `9` | Lompat langsung ke slide 1–9 pada item Live |
| `Enter` | Push item yang sedang dipilih di Preview ke **Live** |
| `V` / `P` / `C` / `B` / `T` | Lompat spontan ke **Verse** (cycle V1/V2/V3...), **Pre-Chorus**, **Chorus**, **Bridge**, atau **Tag/Ending** |
| `F1` | Mode **Live** (Background + Teks penuh) |
| `F2` | **Clear Text** (Tahan background video/gambar, sembunyikan teks) |
| `F3` | **Logo** gereja |
| `Esc` | **Blackout** (Layar hitam + jeda klip video) |
| `⌘` / `Ctrl` + `1`–`6` | Pindah cepat tab Library (`Songs`, `Decks`, `Bible`, `Media`, `Props`, `Styles`) |
| `⌘` / `Ctrl` + `,` | Buka Preferences / Settings |
| `⌘` / `Ctrl` + `O` | Buka Service Schedule (`.lumina` / `.json`) |
| `⌘` / `Ctrl` + `S` | Simpan Service Schedule |
| `⌘` / `Ctrl` + `Shift` + `P` | Bersihkan seluruh Live Props aktif |
| `⌘` / `Ctrl` + `Shift` + `F` | Fade Out Audio Deck |

---

## Download & Instalasi (Windows x64 & macOS)

Installer Windows (`Lumina_x.x.x_x64-setup.exe` dan `.msi`) dibangun otomatis melalui GitHub Actions dan tersedia di:
- **[GitHub Releases](https://github.com/michaelyuswandi/lumina/releases)** — untuk versi rilis resmi bertag `v*`
- **[GitHub Actions Artifacts](https://github.com/michaelyuswandi/lumina/actions)** — untuk setiap build terbaru dari branch `main`

### Kebutuhan Sistem Windows
- **OS:** Windows 10 / Windows 11 (64-bit).
- **WebView2 Runtime:** Sudah terpasang bawaan di Windows 11; pada Windows 10 akan dipasang otomatis oleh installer `.exe` bila belum ada.
- **Opsional:**
  - **NDI Runtime** (`Processing.NDI.Lib.x64.dll` dari NDI Tools / NDI Runtime) — hanya jika mengaktifkan output/input NDI.
  - **FFmpeg** (`ffmpeg.exe` di folder aplikasi, `C:\ffmpeg\bin\`, atau `PATH`) — hanya untuk NDI video pump dan stream RTSP/MJPEG.

---

## Development & Build Lokal

### Prasyarat
- **Node.js** 22+ & **pnpm** 10+
- **Rust** (stable toolchain) + prasyarat Tauri v2:
  - **macOS:** Xcode Command Line Tools
  - **Windows:** Visual Studio Build Tools (*Desktop development with C++*) & WebView2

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

# Verifikasi Rust & jalankan seluruh unit test
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml

# Cek batas ukuran file (<= 300 baris)
pnpm lint:lines

# Build aplikasi/installer produksi (macOS .app/.dmg atau Windows .exe/.msi)
pnpm tauri build
```

Build installer Windows x64 otomatis dikonfigurasi pada [`.github/workflows/build-windows.yml`](.github/workflows/build-windows.yml).

---

## Struktur Proyek & Dokumentasi Tambahan

- `src/` — Frontend **Svelte 5 + TypeScript** (`windows/operator/`, `windows/output/`, `windows/stage/`, `windows/screens/`, `windows/remote/`, `windows/settings/`, `components/`, `lib/`, `styles/`)
- `src-tauri/src/` — Core **Rust** (`state/`, `commands/`, `db/`, `bible/`, `media/`, `display/`, `luxora/`, `ndi/`, `web/`, `import/`)
- `docs/` — Dokumentasi teknis internal:
  - [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md)
  - [`docs/MULTI_SCREEN.md`](docs/MULTI_SCREEN.md)
  - [`docs/LUXORA_INTEGRATION.md`](docs/LUXORA_INTEGRATION.md)

---

## Lisensi, Dukungan & Kebijakan Code Signing

### Lisensi Open Source
Lumina dirilis sebagai perangkat lunak bebas dan sumber terbuka di bawah lisensi **GNU General Public License v3.0 (`GPL-3.0-only`)** — lihat file [`LICENSE`](LICENSE). Seluruh kode sumber aplikasi bersifat terbuka tanpa komponen *proprietary* dan tanpa *commercial dual-licensing*.

### Donasi & Dukungan Berbayar (Opsional)
- **Aplikasi Gratis Penuh:** Seluruh fitur Lumina tersedia gratis dan terbuka tanpa batasan lisensi, *paywall*, atau watermark.
- **Donasi & Jasa Support:** Dukungan sukarela (*donations*) serta layanan berbayar opsional (seperti jasa instalasi, pelatihan operator gereja, atau bantuan troubleshooting prioritas) bersifat terpisah sebagai layanan dan tidak membatasi hak pengguna di bawah GPL-3.0.

### Code Signing Policy (Windows)
> Free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org)

- **Authors:** [@michaelyuswandi](https://github.com/michaelyuswandi)
- **Reviewers:** [@michaelyuswandi](https://github.com/michaelyuswandi)
- **Approvers:** [@michaelyuswandi](https://github.com/michaelyuswandi)

Seluruh rilis Windows resmi dibangun otomatis dari repositori publik ini melalui GitHub Actions. Untuk pelaporan kerentanan keamanan, lihat [`SECURITY.md`](SECURITY.md).

### Privacy Policy
Lumina berjalan secara **offline-first** dan **tidak** mengumpulkan telemetri, analitik, atau mengirimkan data pengguna ke server eksternal mana pun. Koneksi jaringan hanya digunakan apabila secara eksplisit diaktifkan atau dikonfigurasi oleh pengguna (misalnya server LAN Web/OBS lokal pada port `4242`, sinkronisasi lighting LAN Luxora v2, stream NDI/RTSP lokal, atau endpoint AI yang dimasukkan sendiri oleh pengguna).

