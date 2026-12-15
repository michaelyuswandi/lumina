# Perbandingan Jujur: Lumina (`SLI`) vs EasyWorship 8

> **Tanggal Audit:** 11 Desember 2026  
> **Objek Perbandingan:** **Lumina (`SLI` v0.1.2)** (berdasarkan audit langsung codebase Rust/Tauri v2 + Svelte 5) vs **EasyWorship 8** (berdasarkan rilis resmi hingga Build `8.1.116` November 2026).

Dokumen ini disusun secara objektif untuk memetakan kelebihan, kekurangan, serta celah fitur nyata antara Lumina dan EasyWorship agar tim pengembang maupun tim multimedia gereja dapat mengambil keputusan berdasarkan fakta—bukan asumsi.

---

## 1. Ringkasan Eksekutif

- **Lumina (`SLI`)** unggul jauh pada **biaya (gratis/self-built)**, **arsitektur ringan (Rust + Tauri v2 + SQLite FTS5)**, **fleksibilitas multi-layar tanpa batas slot (Fisik + LAN Web/SSE + OBS Lower-Third + NDI)**, **Alkitab TB Indonesia bawaan offline**, **editor slide canvas modern + HTML Slide Deck**, **remote control via browser LAN tanpa install aplikasi**, serta **ekosistem otomasi unik (Action Pads, AI Helper, MCP Server, Auto-Match Background, dan integrasi lighting Luxora v2)**.
- **EasyWorship 8** unggul kuat pada **kematangan produk (25+ tahun, >800 ulasan 4.6/5)**, **ekosistem lisensi & konten siap pakai (CCLI SongSelect 500.000+ lagu, 90–99 terjemahan Alkitab resmi, 51.700+ aset media Premium + Online Media Designer)**, **integrasi produksi standar industri (MIDI dua arah, Stream Deck / Companion, NDI 6.3.2 & HX3 native, PowerPoint native dengan animasi, Key & Fill / Alpha Channel hardware)**, serta **dukungan resmi & pelatihan (onboarding, telepon/chat/email, komunitas besar)**.
- **Catatan Penting 2026:** Keunggulan lama *"EasyWorship hanya untuk Windows"* **sudah tidak berlaku lagi** sejak EasyWorship 8 merilis dukungan native **Apple Silicon macOS (macOS 14+)** pada April 2026 (namun Mac berbasis Intel masih tidak didukung secara native).

---

## 2. Tabel Perbandingan Head-to-Head

| Kategori | Lumina (`SLI` v0.1.2) | EasyWorship 8 (Build 8.1.116) |
| :--- | :--- | :--- |
| **Harga & Lisensi** | **Gratis** (dikembangkan internal / tanpa langganan bulanan) | **Berlangganan** berbasis jumlah jemaat per kampus: Basic mulai **$17,50/bln** ($210/thn), Premium mulai **$27,50/bln** ($330/thn). Tidak ada paket gratis permanen (hanya trial 30 hari). |
| **Platform OS** | **macOS** (Apple Silicon & Intel via Tauri) & **Windows 10/11 x64** | **Windows 10/11** & **macOS 14+ (khusus Apple Silicon)** — Mac Intel tidak didukung native. |
| **Arsitektur & Performa** | Rust + Tauri v2 + Svelte 5 + SQLite FTS5 + streaming video `media://` (HTTP 206 Range). Sangat ringan, installer kecil, state terpusat di Rust (*zero-flicker*). | Aplikasi native desktop matang (C++/engine internal), membutuhkan GPU dedicated (mis. NVIDIA GTX) untuk multi-output/4K/foldback yang mulus. |
| **Jumlah & Tipe Output Layar** | **Fleksibel / tidak dikunci 3 slot**: 4 role (`Main`, `Singer`, `Backstage`, `OBS`) lewat **Layar Fisik**, **LAN Web/SSE** (`port 4242` ke Smart TV/iPad/OBS Browser Source), dan **NDI**. | **Maksimal 3 output** (`Main`, `Stage/Foldback`, `Alternate`). Tidak ada output web browser LAN bawaan untuk Smart TV/OBS Browser Source. |
| **Stage Monitor (Foldback)** | Ada (`Singer` & `Backstage` terpisah) + **Visual Stage Layout Editor** + alert panggung + status FOH + queue backstage. Bisa dikirim lewat kabel HDMI maupun LAN Web (iPad/TV). | Ada (`Display Foldback`), menampilkan slide aktif, next slide, jam, dan alert. Membutuhkan port display fisik/splitter/DualHead2Go. |
| **Alkitab & Terjemahan** | **TB (Terjemahan Baru Indonesia) langsung terbundel offline & gratis**, pencarian cepat referensi + FTS5. Import custom via XML/JSON/TXT/`.gz`. | **90–99 terjemahan (32 bahasa)** resmi. Namun terjemahan berhak cipta **dibeli terpisah**: **TB ($29)**, **BIMK ($29)**, NIV/NKJV/NLT ($29/versi). Gratis hanya KJV/ASV/public domain. |
| **Database Lagu & CCLI** | Import mudah dari **EasyWorship (`Songs.db`/RTF)** dan **Batch TXT**. Pencarian fuzzy + *smart schedule list matching*. **Belum ada integrasi CCLI SongSelect** & pelaporan hak cipta otomatis. | **CCLI SongSelect built-in** (akses langsung 500.000+ lagu berlisensi, format otomatis, laporan hak cipta otomatis) + **Song Reflow** (1/2/4 baris atau per bait). |
| **Editor Slide & Konten** | **Visual Slide Canvas Editor** (Text, Shape, Image, Video PiP, QR Code, Countdown/Clock, Scripture Block, Layers, Build Order, Alignment) + **HTML Slide Deck** + **6 GPU Shader Backgrounds (Three.js)** + export PDF/gambar. | Editor slide redesain di EW 8 (tema konsisten satu klik), plus **Online Media Designer** & **51.700+ background/countdown/title media** (paket Premium). |
| **PowerPoint & PDF** | Import `.pptx` (parsing XML koordinat, teks, styling dasar, & gambar statis — **tanpa animasi/transisi/chart/video PowerPoint**) dan tampilkan **PDF** langsung sebagai deck. | Integrasi **Microsoft PowerPoint** (termasuk peningkatan kompatibilitas macOS di EW 8.1) sehingga kontrol & transisi PPT lebih terjaga, namun pengguna melaporkan sesekali bug slide hitam di versi tertentu. |
| **NDI & Streaming (OBS/vMix)** | **OBS Browser Source via LAN** (Alpha Transparent / Chroma Key + Lower-Third otomatis) + **NDI Out/In** (RGBA). *Catatan teknis:* NDI video klip di Lumina bergantung pada **FFmpeg** eksternal & frame UI di-push dari frontend (bukan NDI HX3 native); NDI audio belum di-clock (`clock_audio: false`). | **NDI 6.3.2 (In & Out) + NDI HX3** bawaan, Alpha Channel native ke OBS/vMix/Wirecast, plus dukungan **Alpha Key hardware** untuk video switcher. |
| **Live Camera / Video Input** | Mendukung **Webcam/Capture Card** (`getUserMedia`, video-only tanpa audio), **NDI Receiver**, **RTSP/HTTP**, dan **RTMP Listener** (via jembatan MJPEG 1280px 24fps + FFmpeg tanpa audio). | **Live Feeds** native untuk kamera/capture card/mixer dengan kontrol **Color Space (YUY2/MJPG)**, **Aspect Ratio**, dan **Audio Volume/Mute** bawaan. |
| **Audio BGM & Playback** | **Audio BGM Deck independen** (playlist, antrean, shuffle, reorder, volume, Fade Out, auto-mute saat Blackout, audio per item). | Pemutaran audio di jadwal/background standar, namun tidak menonjolkan BGM Deck terpisah dengan auto-fade blackout seperti Lumina. |
| **Remote Control** | **Web Remote via Browser LAN** (buka URL di HP/tablet/laptop tanpa install app), keamanan **PIN**, pembagian peran (Clicker/Assistant). | **Aplikasi Native EasyWorship Remote** (iOS & Android, gratis, mendukung swipe & View-Only mode) — membutuhkan pairing & Bonjour di Windows. |
| **Kontrol Eksternal & Otomasi** | **Action Pads (Makro)**, **Live Props** (dengan auto-clear & mutex), **Integrasi Lighting Luxora v2** (auto-cue + Drama Sync timecode), **MCP Server**, **AI Assistant**, **Auto-Match Background**. **Belum ada MIDI & Stream Deck plugin.** | **MIDI dua arah** (sinkronisasi dengan Ableton, MultiTracks Playback, Loop Community Prime), **Plugin resmi Elgato Stream Deck & Companion**. **Tidak ada lighting sync native seperti Luxora atau AI/MCP.** |
| **Cloud Sync & Perencanaan** | Berbasis lokal + **Service Bundle portabel (`.lumina`/`.json`)** untuk pindah antar PC. Belum ada cloud sync real-time. | **EasyWorship Planning (Beta)** gratis untuk perencanaan ibadah online + upgrade database EW 8.1 untuk persiapan cloud sync (belum sepenuhnya matang di 2026). |
| **Bahasa UI, Support & Stabilitas** | Ramah konteks gereja Indonesia (Alkitab TB bawaan, shortcut spontan V/C/B/P/T). **Versi awal (`0.1.2`)**, belum ada tim support 24/7, forum besar, atau library video training resmi. | UI hanya Bahasa Inggris, namun **sangat matang (>25 tahun)**, tim support manusia (telepon/chat/email), live onboarding, video training, dan komunitas ribuan gereja. |

---

## 3. Kelebihan Lumina dibanding EasyWorship (Plus Lumina)

1. **Gratis & Tanpa Biaya Langganan Berulang**  
   EasyWorship 8 hanya menyediakan model langganan ($210–$330+/tahun tergantung jumlah jemaat) ditambah biaya plugin Alkitab ($29 per versi untuk TB/BIMK). Lumina menghilangkan seluruh biaya lisensi berulang tersebut.
2. **Alkitab TB Indonesia Langsung Siap Pakai Offline**  
   Untuk gereja di Indonesia, Lumina langsung membundel Alkitab **Terjemahan Baru (TB)** secara offline dengan pencarian FTS5 cepat sejak pertama kali dijalankan—tanpa harus membeli add-on $29.
3. **Multi-Layar Tanpa Batas 3 Slot + LAN Web Output (`port 4242`)**  
   EasyWorship 8 membatasi output pada 3 jalur (`Main`, `Stage`, `Alternate`). Lumina memungkinkan banyak layar independen (`Main`, `Singer`, `Backstage`, `OBS`) yang bisa dikirim tidak hanya via kabel HDMI, tetapi juga lewat **jaringan LAN ke Smart TV/Android TV, iPad, atau OBS Browser Source** (dengan *zero idle bloat* karena server hanya aktif jika dibutuhkan).
4. **Remote Control Tanpa Install Aplikasi & Lebih Aman**  
   Siapa pun (WL, pengkhotbah, atau asisten operator) cukup membuka browser HP di Wi-Fi lokal dengan **PIN** dan hak akses berbasis peran, tanpa repot install aplikasi iOS/Android atau konfigurasi Bonjour.
5. **Fitur Modern yang Tidak Dimiliki EasyWorship**  
   - **6 Built-in GPU Shader Backgrounds (Three.js)** yang halus tanpa menyita kapasitas hard disk untuk file video besar.
   - **HTML Slide Deck** untuk menampilkan konten interaktif/web langsung di layar ibadah.
   - **Audio BGM Deck independen** dengan antrean playlist, shuffle, dan fade-out otomatis saat Blackout.
   - **Action Pads (Makro)** dan **Live Props** (dengan *mutex group* & *auto-clear timer*).
   - **Integrasi Lighting Luxora v2** (auto-trigger scene saat *Go Live* & sinkronisasi timecode drama).
   - **AI Helper, MCP Server, Smart Schedule Matcher, & Auto-Match Background** berdasarkan tempo/tag lagu.
6. **Migrasi Ramah dari EasyWorship**  
   Lumina sudah memiliki **EasyWorship Importer** (`Songs.db`/RTF) serta **Batch TXT Importer**, sehingga gereja yang sudah lama memakai EasyWorship bisa memindahkan database lagunya tanpa mengetik ulang.

---

## 4. Kekurangan Lumina dibanding EasyWorship (Minus Lumina — Jujur)

1. **Belum Ada Integrasi MIDI & Plugin Stream Deck / Companion**  
   Di lingkungan produksi gereja modern yang memakai Ableton Live, MultiTracks Playback, Loop Community Prime, atau Elgato Stream Deck, EasyWorship 8 unggul telak karena sudah mendukung MIDI dua arah dan plugin Stream Deck resmi. Di Lumina, fitur ini belum ada.
2. **Tidak Ada CCLI SongSelect & Laporan Hak Cipta Otomatis**  
   EasyWorship 8 terhubung langsung ke katalog 500.000+ lagu CCLI SongSelect lengkap dengan formatting dan pelaporan hak cipta otomatis. Di Lumina, operator harus mengimpor atau mengetik lirik lagu secara manual/lewat TXT/AI.
3. **Tidak Ada Katalog Terjemahan Alkitab Resmi Siap Klik & Belum Ada Alkitab Paralel**  
   Lumina baru membundel TB (meski mendukung import XML/JSON/TXT manual). EasyWorship menyediakan 90–99 terjemahan resmi lintas 32 bahasa yang tinggal dipasang. *(Catatan: baik Lumina maupun EasyWorship menurut ulasan pengguna sama-sama masih lemah pada tampilan Alkitab paralel/bilingual secara native).*
4. **Import PowerPoint (`.pptx`) Masih Bersifat Statis**  
   Parser `.pptx` di Lumina (`src-tauri/src/import/pptx.rs`) mengekstrak koordinat, teks, styling dasar, warna/gambar background, dan gambar tertanam menjadi slide canvas. **Animasi PowerPoint, transisi khusus, SmartArt, grafik/chart kompleks, dan video tertanam tidak ikut terbawa.** Jika pengkhotbah membawa file PPT berat dengan banyak animasi, EasyWorship (yang berintegrasi dengan PowerPoint) lebih aman.
5. **Keterbatasan Teknis NDI & Live Video Input**  
   - **NDI Output di Lumina:** Membutuhkan instalasi manual NDI Runtime; untuk memutar video klip lewat NDI membutuhkan **FFmpeg** eksternal; belum mendukung **NDI HX3** dan belum mengirimkan clock audio NDI (`clock_audio: false`).
   - **Live Input (Kamera / RTSP / RTMP / NDI In):** Kamera via `getUserMedia` berjalan tanpa audio (`audio: false`), sedangkan stream jaringan/NDI In dijembatani lewat **MJPEG 1280px 24fps tanpa audio (`-an`)** menggunakan FFmpeg. Untuk kebutuhan *live camera* 60fps berlatensi ultra-rendah + audio (seperti *IMAG* di ruang ibadah besar), feed native EasyWorship jauh lebih matang.
6. **Tidak Ada Perpustakaan Media Bawaan (Selain 6 Shader)**  
   EasyWorship Premium menyertakan 51.700+ motion background, countdown, dan title media plus Online Media Designer. Di Lumina, gereja harus menyiapkan sendiri koleksi video background/bumper di luar 6 GPU shader bawaan.
7. **Kematangan Produk, Ekosistem, & Dukungan**  
   Lumina masih berada pada versi **`0.1.2`**. Meskipun arsitekturnya modern dan rapi, belum ada rekam jejak pengujian bertahun-tahun di ribuan gereja, belum ada layanan *customer support* resmi (chat/telepon), video tutorial terstruktur, atau komunitas pengguna besar seperti EasyWorship.
8. **AI Helper Bergantung pada Setup Eksternal**  
   Fitur AI di Lumina (`commands/ai.rs`) membutuhkan endpoint OpenAI-compatible / **CLIProxy** yang berjalan terpisah—cukup teknis bagi volunteer gereja biasa jika tidak disiapkan oleh admin.

---

## 5. Kapan Pilih Lumina vs Kapan Pilih EasyWorship?

### Pilih **Lumina (`SLI`)** jika:
- Gereja ingin **bebas biaya langganan tahunan** dan langsung butuh **Alkitab TB Indonesia offline**.
- Butuh **multi-layar fleksibel** (misalnya Proyektor Utama + Stage Monitor di iPad/TV via Wi-Fi + Lower-Third transparan ke OBS di PC streaming terpisah) tanpa beli splitter/capture card mahal.
- Sudah atau berencana memakai **Luxora v2** untuk sinkronisasi lighting otomatis.
- Tim operator nyaman menggunakan **web remote**, **PDF/canvas slide**, **BGM Deck**, dan memiliki admin teknis yang bisa menangani pembaruan aplikasi.

### Pilih **EasyWorship 8** jika:
- Gereja membutuhkan **stabilitas teruji 25+ tahun**, **customer support resmi**, dan training video untuk melatih volunteer non-teknis dengan cepat.
- Ibadah sangat bergantung pada **CCLI SongSelect**, banyak **terjemahan Alkitab resmi** (NIV/NLT/NKJV/dll.), atau **51.700+ aset media siap pakai**.
- Produksi gereja menggunakan **MIDI sync** (Ableton/MultiTracks/Prime), **Elgato Stream Deck**, **PowerPoint beranimasi**, atau **NDI 6 / HX3 & live camera feed** berlatensi rendah dengan audio.

---

## 6. Rekomendasi Prioritas Pengembangan Lumina (Gap Closure)

Jika tujuan Lumina adalah menyaingi atau melampaui EasyWorship secara menyeluruh di gereja skala menengah–besar, prioritas penutupan celah yang paling berdampak adalah:

1. **Dukungan MIDI & Bitfocus Companion / Stream Deck API** — Lumina sudah punya Web/HTTP server (`port 4242`) dan MCP; menambahkan endpoint HTTP/OSC/MIDI trigger akan langsung membuka integrasi ke Stream Deck, Ableton, dan MultiTracks.
2. **Alkitab Paralel (Bilingual, mis. TB + NIV/ESV)** — Ini justru salah satu keluhan nyata pengguna EasyWorship; jika Lumina punya mode *Dual Translation* native, ini menjadi pembeda besar bagi gereja bilingual.
3. **Song Reflow Cepat (1/2/4 Baris per Slide)** — Fitur yang baru disukai di EasyWorship 8.1; sangat membantu merapikan lirik hasil import secara instan.
4. **Peningkatan Pipeline NDI & Live Camera** — Menambahkan audio NDI/capture, opsi 1080p 30/60fps tanpa bottleneck MJPEG, serta pengecekan runtime yang lebih ramah pengguna non-teknis.
5. **Onboarding & Panduan Volunteer** — Menambahkan mode tutorial singkat / dokumentasi pengguna berbahasa Indonesia agar volunteer baru bisa belajar dalam 15 menit.

---

## 7. Referensi Verifikasi

- **Codebase Lumina (`SLI` v0.1.2):** `README.md`, `package.json`, `src-tauri/src/lib.rs`, `src-tauri/src/ndi/mod.rs`, `src-tauri/src/ndi/ffi.rs`, `src-tauri/src/import/pptx.rs`, `src-tauri/src/bible/parser.rs`, `src-tauri/src/media/stream_bridge.rs`, `src-tauri/src/commands/ai.rs`, `src/lib/split.ts`.
- **Sumber Resmi EasyWorship (diperiksa Desember 2026):**
  - EasyWorship Features: https://easyworship.com/software/features
  - EasyWorship Pricing: https://easyworship.com/software/pricing
  - EasyWorship Release Notes (8.0 & 8.1): https://easyworship.com/software/release-notes
  - EasyWorship Bible Plugins (TB & BIMK): https://easyworship.com/software/bibles
  - EasyWorship System Requirements: https://easyworship.com/software/requirements
  - EasyWorship Reviews (Capterra / Software Advice / Learn of Christ 2026)
