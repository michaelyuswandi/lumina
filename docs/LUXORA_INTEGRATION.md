# Panduan & Spesifikasi Integrasi Lumina (`SLI`) ↔ Luxora v2 (`LuxoraV2`)

Dokumen ini menjelaskan kontrak komunikasi antara **Lumina** (`SLI`, PC 1 — Multimedia) dan **Luxora v2** (`LuxoraV2`, PC 2 — Lighting FOH) via LAN, serta daftar penyesuaian yang disarankan pada sisi **Luxora v2** agar penggunaan 2 PC saat ibadah berjalan otomatis dan aman.

---

## 1. Gambaran Arsitektur (2 PC Terpisah & Opt-In)

* **PC 1 (Multimedia — Lumina / `SLI`)**:
  * Fitur integrasi bersifat **opsional (default `OFF`)** di *Settings → Lighting (Luxora)*.
  * Ketika `OFF`: nol trafik jaringan, nol background polling, dan semua UI/picker lighting disembunyikan.
  * Ketika `ON`: background worker Rust (`src-tauri/src/luxora/`) berkomunikasi secara *non-blocking* (timeout singkat 380–750 ms) ke server HTTP LAN milik Luxora di port `7878`.
* **PC 2 (FOH Lighting — `LuxoraV2`)**:
  * Tetap menjadi **satu-satunya master DMX (`44 Hz`)**, HTP/LTP arbitration, motor limiter, dan safety clamping.
  * Menerima perintah tingkat tinggi (*trigger scene*, *chaser*, *atmosphere*, *standby*) dan *timecode drama* dari Lumina melalui `LanVideoSyncServer` (`0.0.0.0:7878`).

```text
[ PC 1: Lumina (SLI) ]  ──── LAN HTTP (:7878) ────►  [ PC 2: Luxora v2 ]
  • Song / Slide Go Live  ── POST /api/rpc           ──► trigger_scene / standby
  • Action Macro Pad      ── POST /api/rpc           ──► trigger_scene / chaser / wave_fx / atmosphere
  • Video/Audio Drama     ── POST /api/sync (~7-10Hz)──► TimelineEngine (LanVideoSync)
  • Ambil daftar Scene    ── POST /api/rpc           ──► get_playback_snapshot / get_timeline_snapshot
```

---

## 2. Kontrak API yang Sudah Dipanggil oleh Lumina (`SLI`)

Seluruh endpoint berikut sudah tersedia di `LuxoraV2/src-tauri/src/output/lan_http.rs` dan `rpc_bridge.rs`.

### 2.1 Status & Info Koneksi (Tanpa Auth)
1. **`GET /api/status`**
   * Digunakan oleh Lumina setiap ~3 detik (hanya saat integrasi `ON`) untuk cek apakah PC Luxora online serta memantau cue timeline aktif.
   * Respons JSON yang dibaca Lumina:
     ```json
     {
       "active_cue_code": "C04",
       "next_cue_code": "C05",
       "playhead_sec": 142.5
     }
     ```
2. **`GET /api/remote/info`**
   * Respons JSON yang dibaca Lumina:
     ```json
     {
       "enabled": true,
       "pinRequired": true,
       "readOnlyMode": false
     }
     ```

### 2.2 Autentikasi Pairing (`POST /api/remote/auth`)
* **Request**:
  ```json
  { "pin": "1234" }
  ```
* **Response (`200 OK`)**:
  ```json
  { "ok": true, "token": "<session_token>" }
  ```
* Lumina menyimpan `pin` dan `token` di SQLite (`kv_settings` key `"luxora_config"`).
* Pada setiap request `/api/rpc`, Lumina mengirim header `X-Luxora-Token: <token>`. Jika Luxora membalas `401 Unauthorized` (misalnya setelah Luxora restart), Lumina otomatis mencoba re-auth sekali dengan `pin` yang tersimpan.

### 2.3 RPC Commands (`POST /api/rpc`)
Header: `Content-Type: application/json`, `X-Luxora-Token: <token>`  
Body: `{ "cmd": "<nama_command>", "args": { ... } }`

| Command (`cmd`) | Payload `args` dari Lumina | Tujuan |
| :--- | :--- | :--- |
| `get_playback_snapshot` | `{}` | Mengambil `active_scene_id`, daftar `scenes[]` (`id`, `code`, `name`, `category`, `accent_hex`, `fade_in_sec`), dan `chasers[]` (`id`, `name`, `bpm`). |
| `get_timeline_snapshot` | `{}` | Mengambil `timeline.name` dan `sync_source` aktif. |
| `trigger_scene` | `{ "sceneId": "...", "fadeSec": 1.5 }` | Dipanggil saat Lagu / Schedule Go Live, perpindahan Slide ber-cue, atau Action Pad. |
| `release_scene_to_standby` | `{ "fadeSec": 1.2 }` | Dipanggil dari tombol Standby, Action Pad, atau Blackout (jika opsi `syncBlackout` dicentang). |
| `set_drama_atmosphere` | `{ "atmosphere": "holy", "bpm": null }` | Mengatur atmosfer drama (`normal`, `tense`, `holy`, `joy`, `battle`, `sorrow`). |
| `control_chaser` | `{ "action": "start" \| "stop", "chaserId": "...", "bpm": null }` | Menyalakan atau menghentikan chaser. |
| `set_wave_fx` | `{ "config": { "fx_type": "slow_worship_fan", "bpm": 90.0, "size": 0.35, "phase_spread_deg": 180.0, "target_group": "all" } }` | Mengaktifkan efek wave/gerakan. |
| `control_timeline_transport` | `{ "action": "arm", "syncSource": "lan_video_sync" }` | Dipanggil otomatis saat video/audio drama di Lumina mulai diputar agar Luxora berpindah ke `LanVideoSync`. |

### 2.4 Sinkronisasi Timecode Drama (`POST /api/sync`)
* Dikirim oleh Lumina (saat video/audio drama memiliki toggle **Drama Sync** aktif) pada event `play`, `pause`, `seek`, `ended`, dan interval ~140 ms saat sedang play:
  ```json
  {
    "playing": true,
    "pos_sec": 125.4,
    "duration_sec": 2610.0,
    "filename": "Drama_Natal.mp4"
  }
  ```

---

## 3. Penyesuaian yang Disarankan di `LuxoraV2`

Agar integrasi 2 PC benar-benar siap pakai untuk operasional ibadah mingguan, lakukan perubahan berikut di project **`LuxoraV2`**:

### Prioritas 1 — Persistensi PIN / Bridge Access (`src-tauri/src/output/rpc_auth.rs`)
* **Masalah saat ini**: `RemoteAccessManager::new()` selalu memanggil `generate_pin()` secara acak setiap kali Luxora dibuka. Akibatnya, setiap minggu saat PC FOH dinyalakan, operator harus mengetik PIN baru ke PC Lumina.
* **Solusi di Luxora**:
  1. Simpan konfigurasi remote (`pin`, `pin_required`, `enabled`, `read_only_mode`) ke file lokal di `get_writable_data_dir()` (misal `custom/remote_access.json`), lalu muat ulang saat `RemoteAccessManager::new()` berjalan.
  2. Pertahankan tombol *"Regenerate PIN"* di UI Remote Access kalau sewaktu-waktu ingin ganti PIN, tetapi PIN yang sama tetap bertahan saat app restart.
  3. *(Opsional)* Tambahkan juga daftar `trusted_ips` atau *"Auto-approve paired Bridge"* jika ingin pairing tanpa PIN setelah disetujui sekali di layar Luxora.

### Prioritas 2 — Eksplisitkan Action `"arm"` pada `control_timeline_transport`
* **File**: `LuxoraV2/src-tauri/src/output/rpc_audio_timeline.rs` (`handle_timeline_transport`) & `commands/timeline_commands.rs`.
* Lumina mengirim `{ "action": "arm", "syncSource": "lan_video_sync" }` sebelum mengirim `/api/sync`.
* Saat ini `sync_source` sudah di-set sebelum `match action.as_str()`, dan `"arm"` jatuh ke `_ => None`. Pastikan branch `"arm" | "set_sync_source" => None` dicatat eksplisit agar aman terhadap refactor di masa depan, serta simpan perubahan `sync_source` bila diperlukan.

### Prioritas 3 — Update UI Real-Time Saat Dipicu dari LAN (`/api/rpc` & `/api/sync`)
* Pastikan saat `trigger_scene`, `release_scene_to_standby`, `set_wave_fx`, `control_chaser`, atau `/api/sync` dipanggil dari LAN HTTP thread, state playback & visualizer 3D di frontend React Luxora tetap ikut sinkron (baik lewat Tauri `app_handle.emit(...)` dari worker/HTTP handler maupun polling snapshot di React).

### Prioritas 4 — Tombol Override / Lock dari Sisi Operator Lighting (FOH Safety)
* Tambahkan toggle **"Lock / Ignore Lumina Triggers"** di bar atas Live Mode Luxora (bisa berupa flag di `LanVideoSyncServer` / `RemoteAccessManager` yang menolak atau menunda eksekusi cue dari external bridge saat operator lighting sedang mengambil alih manual).
* Catatan: Jika mode `read_only_mode` dipakai untuk HP jemaat/viewer, pisahkan dengan lock khusus bridge atau tampilkan indikator jelas di UI Luxora bahwa *"Lumina Bridge Connected"*.

### Prioritas 5 — Pengembangan Lanjutan (Opsional)
1. **Multi-Timeline Drama berdasarkan `filename`**:
   * Saat ini `TimelineEngine` memuat 1 file `show_timeline.json`. Jika ke depan ada beberapa drama/musikal dalam satu gereja, Luxora dapat menyimpan koleksi timeline dan otomatis mencocokkan `payload.filename` (dari `/api/sync`) dengan `timeline.media_filename_hint`.
2. **mDNS Service Discovery**:
   * `LuxoraV2/Cargo.toml` sudah memiliki `mdns-sd`. Luxora dapat mendaftarkan service `_luxora-api._tcp.local.` pada port `7878` agar Lumina di PC berbeda dapat memindai dan menemukan IP Luxora secara otomatis tanpa input manual.

---

## 4. Checklist Operasional 2 PC di Gereja

1. **Jaringan**: Sambungkan PC Multimedia (Lumina) dan PC Lighting (Luxora) ke **switch/router LAN yang sama** (gunakan kabel Ethernet bila memungkinkan; hindari Guest Wi-Fi dengan *client/AP isolation*).
2. **Firewall PC Luxora**: Izinkan **TCP port `7878`** (Private Network) di Windows Defender Firewall / macOS Firewall pada PC Lighting.
3. **Pairing**:
   * Buka Luxora → lihat IP LAN & PIN pada panel **Remote Access** (misal `192.168.1.45` port `7878`).
   * Buka Lumina → **Settings (`⌘,`) → Lighting (Luxora)** → aktifkan **Enable Luxora Lighting Sync** → masukkan IP, Port, dan PIN → klik **Connect & Sync**.
4. **Pemakaian**:
   * **Lagu / Slide / Schedule**: Klik kanan lagu → pilih preset di menu **LUXORA**, atau atur di **Song Editor** (per lagu / per slide).
   * **Action Pad**: Edit Action Pad (*Worship*, *Sermon*, *Pre-Service*) → tambah step **Luxora Lighting Cue**.
   * **Drama (Video / Audio)**: Saat video klip Live (atau lagu/audio di Audio Deck), nyalakan tombol **Drama Sync** agar playhead otomatis menggerakkan timeline Luxora.
