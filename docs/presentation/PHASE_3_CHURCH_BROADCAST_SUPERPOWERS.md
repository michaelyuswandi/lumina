# Phase 3 — Church & Broadcast Superpowers

Dokumen spesifikasi teknis lengkap untuk **Phase 3** upgrade modul Presentation di **SLI — Church Presentation Engine**.

## 1. Tujuan & Target Kualitas

Menghadirkan fitur-fitur khusus ibadah, konferensi, dan siaran langsung (broadcast) yang membedakan SLI dari software presentasi umum seperti PowerPoint/Keynote:
1. **Slide Layout & Master Templates**: Buat slide cantik dalam 1 klik dengan template terstruktur (*Title Cover*, *Sermon Point*, *Scripture Quote*, *2-Column*, *Image + Text*, *Lower Third*, *Countdown Cover*).
2. **Elemen Khusus Broadcast & Gereja**:
   - **QR Code Element** (memanfaatkan `src/lib/qrcode.ts` yang sudah tersedia di proyek!).
   - **Live Clock & Countdown Timer Element** (hitung mundur pra-ibadah atau jam live langsung di dalam slide).
   - **Embedded Video (PiP) Element** (video klip di dalam kotak elemen, bukan hanya full-screen background).
   - **Scripture Insert Block** (tarik ayat langsung dari modul Alkitab SLI ke slide presentasi).
3. **Skip / Disable Slide & Section Color Tags**: Lewati slide saat live tanpa menghapusnya, dan kelompokkan slide berdasarkan segmen ibadah/khotbah.

## 2. Perubahan Schema Data (Rust + TypeScript)

### 2.1 Perluasan `ElementKind` (`presentation_models.rs` & `presentationTypes.ts`)
```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementKind {
    #[default]
    Text,
    Shape,
    Image,
    Video,
    QrCode,
    Timer,
}
```

### 2.2 Field Khusus Elemen Baru pada `SlideElement`
```rust
// QR Code (kind == QrCode)
#[serde(default)]
pub qr_value: Option<String>,          // URL / teks WiFi / link persembahan
#[serde(default)]
pub qr_fg_color: Option<String>,       // default: "#111827"
#[serde(default)]
pub qr_bg_color: Option<String>,       // default: "#ffffff"
#[serde(default)]
pub qr_caption: Option<String>,        // Label kecil di bawah QR (opsional)

// Live Clock / Countdown Timer (kind == Timer)
#[serde(default)]
pub timer_mode: Option<String>,        // "countdown" | "targetTime" | "clock"
#[serde(default)]
pub timer_duration_sec: Option<u32>,   // Untuk mode countdown (mis. 300 = 5 menit)
#[serde(default)]
pub timer_target_hhmm: Option<String>, // Untuk mode targetTime (mis. "09:00")
#[serde(default)]
pub timer_format: Option<String>,      // "mm:ss" | "hh:mm:ss" | "clock24" | "clock12"
#[serde(default)]
pub timer_end_text: Option<String>,    // Teks saat 00:00 (mis. "Ibadah Segera Dimulai")

// Video PiP (kind == Video)
#[serde(default)]
pub video_loop: Option<bool>,          // default: true
#[serde(default)]
pub video_muted: Option<bool>,         // default: true
#[serde(default)]
pub video_playback_rate: Option<f32>,  // default: 1.0
```

### 2.3 Penambahan pada `Slide`
```rust
#[serde(default)]
pub disabled: bool,                    // Skip slide saat live navigation & auto-loop
#[serde(default)]
pub group_label: Option<String>,       // Nama segmen (mis. "Opening", "Poin 1", "Pengumuman")
#[serde(default)]
pub group_color: Option<String>,       // Warna accent strip di filmstrip (hex)
```

## 3. Struktur File Modular (Batas <= 250 Baris/File)

| File | Tanggung Jawab | Estimasi Baris |
| :--- | :--- | :--- |
| `src/lib/slideLayouts.ts` | Definisi 8+ preset layout slide siap pakai (generator `SlideElement[]` dengan proporsi `1280x720` yang rapi & seimbang) | ~210 |
| `src/windows/operator/presentation/SlideLayoutPopover.svelte` | Popover visual saat klik dropdown di sebelah `+ Slide` (preview wireframe tiap layout) | ~150 |
| `src/windows/operator/presentation/QrInspector.svelte` | Inspector khusus QR Code: input URL/teks, warna FG/BG, padding/radius, caption, preset format (Link / WiFi) | ~140 |
| `src/windows/operator/presentation/TimerInspector.svelte` | Inspector khusus Timer/Clock: pilih mode (`Countdown` / `Target Time` / `Live Clock`), durasi/jam target, format, end-text, styling font | ~170 |
| `src/windows/operator/presentation/VideoElInspector.svelte` | Inspector khusus Video PiP: pilih video asset dengan thumbnail, fit, loop, mute, speed, radius | ~140 |
| `src/windows/operator/presentation/ScriptureInsertModal.svelte` | Modal cepat untuk mencari ayat dari backend Alkitab SLI dan memasukkannya sebagai 2 elemen terformat (Isi Ayat + Referensi) ke slide aktif | ~180 |
| `src/windows/output/TimerElementView.svelte` | Komponen renderer live timer/clock (tick 250ms dengan `tabular-nums`, sinkron waktu sistem untuk `targetTime`/`clock`) | ~110 |
| `src/windows/output/QrElementView.svelte` | Komponen renderer QR SVG/Canvas menggunakan `src/lib/qrcode.ts` | ~80 |

## 4. Spesifikasi Fitur Detail

### 4.1 Slide Layouts & Master Templates (`slideLayouts.ts`)
Tombol `+ Slide` di `SlideFilmstrip` menjadi split button: klik utama menambah slide blank (atau duplikasi layout terakhir), klik panah kecil membuka `SlideLayoutPopover`:
1. **Blank**: Kanvas kosong.
2. **Title Cover**: Judul besar center (`64px`), subjudul (`28px`), garis aksen tipis (`shapeKind: "line"`).
3. **Sermon Point**: Badge nomor poin (`shapeKind: "pill"`), judul poin kiri atas, daftar bullet dengan `revealStep` bertahap (`1, 2, 3`).
4. **Scripture Quote**: Kartu glassmorphism gelap di tengah, teks ayat serif (`Merriweather`), referensi kanan bawah warna aksen emas.
5. **Two Columns**: Judul atas + 2 kolom kartu sejajar (kiri & kanan).
6. **Media Left + Text Right**: Placeholder gambar/video di sisi kiri (`42%`), judul & deskripsi di sisi kanan (`46%`).
7. **Lower Third Announcement**: Bar transparan di 22% bagian bawah (siap pakai untuk overlay livestream/NDI!).
8. **Pre-Service Countdown**: Judul sambutan + elemen `Timer` besar di tengah + QR Code pojok kanan bawah.

### 4.2 QR Code Element (Memanfaatkan `src/lib/qrcode.ts`)
- Di `CanvasToolbar`, tambahkan menu `+ Widget` (atau tombol icon langsung): **QR Code**, **Timer/Clock**, **Video PiP**, **Scripture**.
- Saat elemen `QrCode` ditambahkan:
  - Default `qrValue = "https://example.org"`, background putih solid, padding `10px`, border-radius `12px`, `wPct: 22`, `hPct: 39` (rasio kotak 1:1 pada kanvas 16:9!).
  - Dukung helper **WiFi QR** (otomatis format `WIFI:T:WPA;S:<ssid>;P:<pass>;;`) di `QrInspector` untuk WiFi tamu gereja.
  - Render identik di `SlideElementsLayer.svelte` (`QrElementView`) dan di `ndiElements.ts` (gambar modul QR langsung ke Canvas 2D menggunakan matrix dari `qrcode.ts`).

### 4.3 Live Clock & Countdown Timer Element
- Mendukung 3 mode praktis di ibadah:
  1. **Countdown**: Hitung mundur dari durasi (`timerDurationSec`) saat slide mulai tampil Live (di editor menampilkan angka statis durasi awal, saat *Preview Motion* atau *Live* berjalan real-time).
  2. **Target Time** (paling populer untuk pra-ibadah): Ketik jam target mis. `09:00` atau `17:00` → otomatis menghitung mundur ke jam tersebut secara sinkron di semua layar (Operator, Audience, Stage, NDI) tanpa drift!
  3. **Live Clock**: Menampilkan jam aktual (`HH:MM` atau `HH:MM:SS`).
- Wajib menggunakan `font-variant-numeric: tabular-nums` agar angka tidak bergetar saat detik berganti.
- Ketika countdown mencapai `00:00`, tampilkan `timerEndText` jika diisi (jika kosong tampilkan `00:00`).

### 4.4 Embedded Video (PiP) Element
- Memungkinkan menaruh video klip, bumper kecil, atau motion graphic di sebagian area slide (mis. sisi kiri 45%) sementara teks pengumuman atau jadwal ada di sisi kanan.
- Mendukung `object-fit` (`cover`/`contain`), `borderRadiusPx`, `loop`, `muted`, `playbackRate`.
- Di filmstrip thumbnail (`playVideoBg={false}`), tampilkan thumbnail statis video (`thumbUrl(el.mediaId)`) agar tidak membebani decoder video saat ada 20+ slide.

### 4.5 Scripture Insert Block
- Tombol icon `BookOpen` di `CanvasToolbar` membuka `ScriptureInsertModal`.
- Menggunakan IPC pencarian Alkitab yang sudah ada di SLI (`BiblePanel`).
- Saat operator memilih 1 atau rentang ayat (mis. `Yohanes 3:16`), otomatis menambahkan grup 2 elemen rapi ke slide aktif:
  - Elemen teks isi ayat (font serif/editorial, `align: "center"`).
  - Elemen teks referensi (`Yohanes 3:16 — TB`, warna aksen, ukuran lebih kecil).

### 4.6 Skip / Disable Slide & Group Color Tags
- **Rust Navigation Logic (`src-tauri/src/state/presentation_ops.rs`)**:
  - Perbarui `apply_step_live` agar saat stepping maju/mundur (`delta = +1` / `-1`), slide dengan `disabled == true` otomatis **dilewati** (kecuali semua slide disabled).
  - Auto-loop timer juga melewati slide yang `disabled`.
  - Operator tetap bisa mengklik langsung slide disabled secara manual jika mendadak diperlukan.
- **UI Filmstrip**:
  - Slide `disabled` tampil dengan opacity `45%`, ikon `EyeOff` kecil, dan garis diagonal halus.
  - Jika `groupColor` diisi, tampilkan strip warna `3px` di sisi kiri kartu filmstrip + pill nama `groupLabel`.

## 5. Sinkronisasi Rendering (Output + NDI Parity)

- **`SlideElementsLayer.svelte`**: Tambahkan branch `el.kind === "video"`, `el.kind === "qrCode"`, `el.kind === "timer"`.
- **`ndiElements.ts`**:
  - `qrCode`: Render QR matrix langsung dengan `ctx.fillRect` tajam (pixel-crisp di 1920x1080).
  - `timer`: Hitung string waktu saat ini dari `Date.now()` / `phaseMs` dan render teks dengan `tabular-nums`.
  - `video`: Render frame video jika element video tersedia atau fallback ke thumbnail poster agar NDI tidak blank.

## 6. Checklist Verifikasi & Acceptance Criteria

- [ ] `pnpm run lint:lines` lulus (semua file <= 300 baris).
- [ ] `cargo check`, `cargo test` (tambah unit test skip disabled slide di `presentation_tests.rs`), `pnpm run check`, dan `pnpm run build` lulus.
- [ ] QR Code hasil render bisa langsung di-scan oleh kamera ponsel dari layar Audience Output dan NDI.
- [ ] Countdown mode `Target Time` menunjukkan detik yang sinkron persis antara Operator Preview, Audience Output, dan NDI.
- [ ] Slide yang ditandai *Skip/Disabled* dilewati secara otomatis saat operator menekan Space / Panah Kanan di mode Live.
