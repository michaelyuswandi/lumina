# Lumina — v1 MVP Specification (4 Fitur Inti)

Dokumen kebutuhan resmi **Lumina v1** (workspace `SLI`) — fokus simpel, ringan untuk komputer/laptop gereja spesifikasi lama sekalipun, dan siap dipakai ibadah mingguan.

## 1. Tujuan Utama v1
- Menggantikan workflow inti presentasi ibadah tanpa bloat atau lag.
- Berjalan mulus di **macOS** (tahap awal development) dan dirancang portabel untuk **Windows** (PC operator gereja).
- Performa cepat sejak startup hingga pindah slide di atas video background.

---

## 2. Empat Fitur Inti (Scope Wajib v1)

### Fitur 1 — Multi-Monitor & Live Output Control
- Deteksi otomatis layar/monitor yang terhubung.
- Jendela **Audience Output** *borderless fullscreen* pada monitor proyektor/LED.
- Pemisahan **Preview Pane** (persiapan operator) dan **Live Pane** (yang tampil ke jemaat).
- 4 status output instan:
  - `Live` — Tampil penuh (background + teks).
  - `ClearText` — Teks hilang, video/gambar background tetap berjalan halus.
  - `Logo` — Menampilkan logo gereja tanpa kehilangan posisi slide.
  - `Blackout` — Layar hitam penuh `#000000` (dan mute audio aktif jika perlu).

### Fitur 2 — Schedule (Susunan Ibadah)
- Daftar urutan item ibadah (Lagu, Klip Video, Gambar/Pengumuman, Audio).
- Drag/reorder urutan ibadah tanpa mengganggu layar Live yang sedang berjalan.
- Klik item untuk Preview atau langsung tembak ke Live.
- Simpan dan buka kembali file Schedule (format `.sli` / JSON lokal).

### Fitur 3 — Song & Lyric Engine
- Library lagu berbasis **SQLite FTS5** (cari judul & potongan lirik instan).
- Pengelompokan bait semantik (`Verse`, `Chorus`, `Bridge`, `Pre-Chorus`, `Tag`, `Ending`).
- Navigasi keyboard cepat (`ArrowLeft/Right`, `1-9`, `C`, `B`, `F1-F3` / `Esc`) untuk mengimbangi Worship Leader saat ibadah spontan.
- Pengaturan tema teks sederhana namun tajam: font sistem/custom, ukuran, alignment, *drop shadow*, *text outline*, dan *background dim/scrim*.
- Importer teks polos (auto-detect label `Verse/Chorus/Bridge` seperti di RAMEDIA) + rencana importer database EasyWorship (`.db`/RTF) agar migrasi lagu gereja mudah.

### Fitur 4 — Multimedia: Video Background, Klip Video & Audio Deck
- **Video Background Loop**: Pemutaran video MP4/MOV/WebM halus di belakang teks lirik dengan transisi *crossfade* CSS/GPU ringan tanpa kedip hitam.
- **Klip Video**: Memutar video pengumuman/bumper/kesaksian bersuara ke layar jemaat lengkap dengan kontrol Play, Pause, Seek, dan Progress bar di operator.
- **Audio Deck / BGM**: Pemutar audio terpisah untuk musik pengiring/latar atau efek suara (Play, Pause, Loop, Volume, *Fade Out*).

---

## 3. Non-Goals untuk v1 (Ditunda ke v2+ agar Ringan)
Fitur berat berikut sengaja **tidak** masuk v1 supaya startup dan penggunaan RAM/CPU tetap ringan di komputer lama:
- WebRTC Screen Share / Capture & OBS Web Stream server.
- Streaming YouTube embed di dalam slide.
- Web Remote Control HTTP server (selalu nyala di background).
- Cloud Bible API & multi-view profile rumit (Alkitab lokal & Stage Monitor masuk **Phase 2** setelah 4 fitur inti solid).

---

## 4. Target Performa (Belajar dari RAMEDIA)
- Startup aplikasi **< 1.5 detik**.
- Penggunaan RAM idle **jauh di bawah Electron** (target < 120–150 MB untuk shell + UI).
- Perpindahan slide **< 16 ms** tanpa *frame drop* pada video background 1080p di hardware lama.
