# Lumina — Multi-Screen & Web/OBS Output Architecture

Dokumen ini menjelaskan arsitektur **Multi-Screen Management** di Lumina (`SLI`), yang mendukung kombinasi **layar fisik (GPU/HDMI/DisplayPort/VGA)** dan **layar berbasis web lewat LAN (Android TV, tablet, dan OBS Browser Source)** dari satu state Live yang sama.

---

## 1. Prinsip Desain

1. **Single Authoritative Live State**: Operator hanya mengendalikan satu `ProjectionSnapshot` di Rust (lagu/ayat aktif, indeks slide, mode override `Live / ClearText / Logo / Blackout`, media transport, timer, dan alert).
2. **N Screen Profiles Independen**: Setiap output direpresentasikan sebagai `OutputScreen` dengan **Role/Layout**, **Transport**, dan **Aturan Visual/Override** masing-masing.
3. **Zero Idle Bloat (On-Demand Web Server)**: Server HTTP + SSE untuk output Web/OBS **hanya aktif ketika minimal satu screen bertipe `web` sedang dinyalakan**. Saat semua screen `web` mati, port dilepas dan server berhenti total.
4. **Single Frontend Codebase**: Komponen Svelte di `src/windows/` dipakai bersama oleh jendela native Tauri (via Tauri IPC) dan browser eksternal (via HTTP + Server-Sent Events fallback di `src/lib/ipc.ts`).
5. **Read-Only External Endpoints**: Klien browser (Android TV, iPad, OBS) hanya menerima snapshot proyeksi dan stream media yang di-whitelist; tidak ada endpoint mutasi state dari jaringan.

---

## 2. Model Data (`OutputScreen`)

Setiap profil layar (`OutputScreen`) memiliki properti berikut:

| Field | Tipe | Penjelasan |
| :--- | :--- | :--- |
| `id` | `string` | Identifier unik stabil (mis. `main`, `singer`, `backstage`, `obs`, `scr-101`). |
| `name` | `string` | Nama tampilan di UI Operator (mis. `"Main FOH"`, `"TV Backstage"`, `"OBS Lower-Third"`). |
| `role` | `ScreenRole` | Layout renderer: `main` \| `singer` \| `backstage` \| `obs`. |
| `transport` | `ScreenTransport` | Jalur keluar: `display` (native Tauri window) atau `web` (LAN HTTP + SSE). |
| `enabled` | `bool` | Status aktif/nonaktif layar. |
| `displayId` | `string \| null` | ID monitor fisik untuk `transport = "display"` (format unik `name#x,y` jika ada monitor kembar). |
| `placement` | `OutputPlacement` | `auto` \| `windowed` \| `fullscreen` (untuk `transport = "display"`). |
| `followOverrides` | `bool` | Apakah layar ikut menyembunyikan konten saat `ClearText` / `Logo` / `Blackout`. |
| `obsBgMode` | `ObsBgMode` | Mode latar untuk `role = "obs"`: `transparent` \| `chromaGreen` \| `chromaBlue` \| `solidBlack`. |
| `obsLowerThird` | `bool` | Untuk `role = "obs"`: tampilkan lirik/ayat sebagai bar Lower-Third rata bawah. |
| `obsShowMedia` | `bool` | Untuk `role = "obs"`: tampilkan klip video / slide gambar fullscreen saat aktif, lalu kembali ke Lower-Third untuk lagu/ayat. |
| `fontScalePct` | `u16` | Skala ukuran teks per layar (60–160%, default 100%). |

---

## 3. Empat Role Output & Perilakunya

### A. `main` — Layar Utama (FOH / Jemaat)
- Menampilkan `StageCanvas` penuh: video/image background dual-deck, scrim, teks lirik/ayat sesuai template & style item, serta pemutaran video klip bersuara.
- Mengikuti penuh seluruh status override: `Live`, `ClearText`, `Logo`, dan `Blackout`.

### B. `singer` — Layar Worship Leader & Singers
- Kontras tinggi di latar hitam pekat (`#07080b`) tanpa video background agar teks mudah dibaca dari jarak panggung.
- Menampilkan **Current Slide** (teks besar + tag bait `V1`/`C`/`B`), **Next Slide** (termasuk preview slide pertama item berikutnya di Schedule), **Jam**, **Countdown Timer**, dan **Alert Banner**.
- Tetap mempertahankan keterbacaan lirik saat FOH berada di mode `ClearText` (menampilkan indikator status FOH agar penyanyi tidak kehilangan lirik).

### C. `backstage` — Layar Kru, Usher & Ruang Tunggu
- Dirancang untuk TV Android atau monitor kru produksi:
  - Status FOH real-time (`LIVE`, `CLEAR TEXT`, `LOGO`, `BLACKOUT`) + status klip video / audio BGM.
  - **Countdown Timer besar** dan **Jam digital**.
  - **Alert Banner** dari operator.
  - **Current Item** (ringkasan lirik aktif) dan **Up Next Queue** (daftar hingga 4 item berikutnya di Schedule).

### D. `obs` — Feed Livestream / OBS Studio
- Dirancang untuk komputer OBS terpisah lewat **OBS Browser Source** (atau Window Capture lokal):
  - Pada item Lagu / Alkitab: merender **Lower-Third** rata bawah (`transparent` alpha channel secara default, atau `chromaGreen` `#00FF00` / `chromaBlue` `#0000FF` / `solidBlack`).
  - Pada item Klip Video / Gambar Pengumuman (jika `obsShowMedia = true`): otomatis menampilkan media secara penuh agar jemaat online melihat pengumuman/bumper, lalu kembali ke Lower-Third saat pindah ke lagu/ayat.
  - Reaksi terhadap `ClearText` / `Logo` / `Blackout`: menyembunyikan teks lower-third saat `ClearText`, dan opsional mengikuti `Logo` / `Blackout` sesuai `followOverrides`.

---

## 4. Transport Adapter

### 4.1 Native Hardware Display (`transport: "display"`)
- Membuka `WebviewWindow` Tauri dengan label `screen-{id}` mengarah ke `index.html#/screen/{id}`.
- Jika ada 2 monitor dengan nama model identik, ID monitor didisambiguasi memakai koordinat posisi sehingga pemilihan layar tetap konsisten.
- Mendukung mode `Auto` (windowed 16:9 di layar utama, borderless fullscreen di monitor eksternal), `Win 16:9`, dan `Fullscreen`.

### 4.2 On-Demand LAN Web Output (`transport: "web"`)
- Dikelola oleh modul `src-tauri/src/web/` (`std::net::TcpListener` + thread ringan, tanpa tambahan dependency HTTP berat):
  - **Lifecycle**: Start otomatis ketika ada ≥ 1 screen `web` berstatus `enabled = true` (atau saat user mengaktifkan Web Server). Stop otomatis dan menutup semua koneksi saat 0 screen `web` aktif.
  - **Port**: Default `4242` (dapat dikonfigurasi di Settings, disimpan di `kv_settings` `"web_port"`).
  - **Endpoint**:
    - `GET /` dan `/assets/*` — Serve bundle frontend Svelte dari Tauri `AssetResolver` (production `.app`) atau fallback folder `dist/` (mode `tauri dev`).
    - `GET /api/snapshot` — Snapshot `ProjectionSnapshot` JSON terkini (`Cache-Control: no-store`).
    - `GET /api/events` — Stream **Server-Sent Events (SSE)** (`text/event-stream`). Mengirim snapshot awal saat terhubung, mem-push event `projection` setiap state berubah, dan mengirim heartbeat `: keepalive` setiap 15 detik agar browser Android TV / OBS tidak memutus koneksi.
    - `GET /api/media/{id}` & `GET /api/thumb/{id}` — Streaming media & thumbnail dengan dukungan penuh HTTP `206 Partial Content` (`Range`) menggunakan logika bersama di `src-tauri/src/media/`.
- **URL Klien**:
  - Perangkat di jaringan lokal mengakses `http://{lan_ip}:{port}/#/screen/{screen_id}`.
  - Di OBS Studio (PC berbeda): tambah **Browser Source**, masukkan URL tersebut, atur `1920x1080`, dan biarkan background default `transparent`.

### 4.3 Jalur Ekspansi Masa Depan (NDI / Syphon)
- Model `ScreenTransport` dapat diperluas di masa depan dengan varian `ndi` (mis. melalui `ScreenCaptureKit` macOS ke NDI sender) tanpa mengubah struktur `ProjectionSnapshot`, UI Screen Manager, atau komponen layout Svelte.
