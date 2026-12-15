# Phase 3 — Reusable Broadcast Compositions, Camera PiP, Program Preview & Dynamic Tokens

Spesifikasi teknis lengkap **Phase 3** untuk membawa Props dari sekadar overlay grafis menjadi **mesin komposisi siaran (broadcast composition)**—setara dan melampaui Bagian 03 panduan [LlamaPresenter Props](https://llamapresenter.com/guides/props) (interview PiP, teaching split-screen, serta data dinamis real-time).

## 1. Tujuan Phase 3

1. Memungkinkan satu Prop menggabungkan **Kamera Live (`LiveInput`)**, **Program/Slide Preview (`ProgramPreview`)**, gambar, shape, teks, QR, dan timer dalam satu layout reusable.
2. Menyediakan **Dynamic Text Tokens** (`{{clock}}`, `{{stageTimer}}`, `{{liveTitle}}`, `{{nextTitle}}`) pada elemen `Text` di dalam Prop agar informasi selalu mutakhir otomatis.
3. Mendukung render penuh komposisi tersebut di **Native Display**, **OBS Browser Source (Web/SSE)**, dan **NDI Stream** dengan performa rendah CPU.

## 2. Ekstensi Model `SlideElement` (`src-tauri/src/state/presentation_models.rs`)

Tambahkan dua varian baru ke `ElementKind` (backward-compatible penuh):
```rust
pub enum ElementKind {
    #[default]
    Text,
    Shape,
    Image,
    Video,
    QrCode,
    Timer,
    LiveInput,       // Baru: Kamera HDMI/USB/NDI/Capture Card via live:// URI
    ProgramPreview,  // Baru: Miniatur live feed slide/konten saat ini (untuk layout PiP/teaching)
}
```
Tambahkan field opsional pada `SlideElement` (semua `#[serde(default)]`):
- `live_input_media_id: Option<String>` — merujuk ke `MediaAsset` bertipe `MediaKind::LiveInput` (`live://camera/...` atau `live://ndi/...`).
- `live_input_mirror: Option<bool>` — flip horizontal jika diperlukan untuk kamera tertentu.
- `crop_inset_pct: Option<[f32; 4]>` — `[top, right, bottom, left]` untuk crop frame kamera/preview secara presisi di dalam kartu PiP.
- `program_source_mode: Option<String>` — `"main"` (mirror konten FOH) atau `"cleanText"` (khusus teks/slide presentasi tanpa background video).

## 3. Implementasi Elemen Kamera Live (`LiveInputElementView.svelte`, ~165 baris)

Menggunakan infrastruktur `live_input_ops.rs` dan `media::stream_bridge::LiveStreamHub` yang sudah ada di `src-tauri/src/lib.rs`:
1. **Resolusi Sumber Kamera**:
   - Jika `live://camera/{deviceId}` pada window native Tauri (`isTauriRuntime`): buka `navigator.mediaDevices.getUserMedia({ video: { deviceId: { exact } }, audio: false })` melalui **Shared Camera Stream Pool (`src/lib/cameraPool.ts`, ~110 baris)**.
   - **Kenapa Shared Pool penting?** Jika prop tampil di Preview Operator + Output Window secara bersamaan, pool memastikan kamera tidak dibuka ganda secara destruktif dan stream langsung di-`stop()` ketika 0 prop/elemen memakai kamera tersebut (zero idle battery/CPU drain).
   - Jika klien adalah **Browser LAN / OBS (`!isTauriRuntime`)**: konsumsi MJPEG/HLS/WebRTC bridge lokal dari `LiveStreamHub` (`GET /api/live-stream/{mediaId}`) sehingga PC OBS terpisah tetap bisa menampilkan komposisi PiP kamera!
2. **Styling & Framing**:
   - Mendukung `fit` (`cover` / `contain`), `borderRadiusPx` (mis. PiP sudut membulat atau lingkaran), `strokeColor` / `strokeWidthPx` (bingkai kamera), `boxShadow`, dan `cropInsetPct`.
3. **Fallback Aman**:
   - Jika kamera sedang tidak terhubung/tercabut saat live, tampilkan placeholder bersih transparan/gelap di output (tidak menampilkan pesan error merah di layar jemaat) dan tampilkan badge peringatan kuning kecil hanya di panel Operator.

## 4. Implementasi `ProgramPreviewElementView.svelte` (~140 baris)

Memungkinkan layout **Teaching / Khotbah Split-Screen** atau **Interview + Slide** di satu Prop:
- Merender miniatur `StageCanvas` (atau slide aktif saat ini) di dalam kotak elemen `xPct/yPct/wPct/hPct` dengan `playVideoBg: true` dan `animateMotion: false` (ringan).
- **Guard Anti-Rekursi**: `ProgramPreviewElementView` secara ketat **tidak pernah** merender `PropsOverlayLayer` di dalamnya, mencegah infinite recursion (mirror-in-mirror).
- Contoh komposisi siap pakai (tambahkan ke `propPresets.ts`):
  - **Teaching Split-Screen (Stream)**: Latar grafis branded 100%, `ProgramPreview` (slide khotbah) di kiri (`w: 62%`), `LiveInput` (kamera pendeta) di kanan (`w: 30%`), plus `Text` judul khotbah di bawah. Operator cukup klik 1 prop untuk masuk mode teaching dan klik lagi untuk kembali ke full-screen kamera/lower-third.

## 5. Dynamic Text Tokens (`src/lib/propTokens.ts`, ~95 baris)

Pada `SlideElementsLayer.svelte`, sebelum merender teks elemen di dalam Prop, jalankan resolver token ringan:

| Token | Sumber Data | Contoh Output |
| :--- | :--- | :--- |
| `{{clock}}` | Jam lokal (`nowMs`, update tiap 1 detik) | `09:30` |
| `{{clockSec}}` | Jam lokal dengan detik | `09:30:45` |
| `{{stageTimer}}` | `snapshot.stageControl` countdown aktif | `05:12` |
| `{{liveTitle}}` | `snapshot.live.item?.title` | `Bapa Engkau Sungguh Baik` |
| `{{nextTitle}}` | Item berikutnya di `snapshot.schedule` | `Firman Tuhan` |
| `{{serviceDate}}` | Tanggal hari ini (locale ID/EN) | `Minggu, 2 Des 2026` |

- Token hanya dievaluasi jika teks mengandung `{{` (zero overhead untuk teks biasa).
- Di editor (`PresentationCanvas.svelte`), tampilkan tombol sisip token (`+ Token`) pada `TextInspector` dan preview nilai aktualnya secara live.

## 6. Sinkronisasi NDI Renderer untuk Komposisi (`src/lib/ndiRenderer.ts` & `ndiElements.ts`)

1. Tambahkan handler `liveInput` dan `programPreview` di `drawSlideElementsOnCanvas(...)`:
   - Untuk `liveInput`: gambar frame dari `<video>` aktif di `cameraPool` ke canvas 2D NDI dengan `ctx.clip()` mengikuti `borderRadiusPx`.
   - Untuk `programPreview`: gambar snapshot frame konten utama (sebelum prop digambar) ke sub-rect canvas NDI—nol render ganda!
2. Perbarui `screenNeedsPump(...)` di `src/lib/ndiRenderer.ts` agar otomatis mengaktifkan pump interval (`30fps` / sesuai `screen.ndiFps`) selama ada prop aktif yang berisi `liveInput`, `video`, `timer`, atau `{{clockSec}}` / `{{stageTimer}}`. Begitu prop dimatikan, pump otomatis berhenti kembali ke mode event-driven statis.

## 7. Checklist Verifikasi Phase 3

- [ ] Komposisi Teaching Split-Screen (`LiveInput` + `ProgramPreview` + `Shape` + `Text`) dapat dibuat di editor, disimpan, dan di-toggle live dalam 1 klik.
- [ ] Anti-rekursi terverifikasi: `ProgramPreview` menampilkan slide aktif tanpa menggambar ulang dirinya sendiri.
- [ ] Saat prop kamera dimatikan, lampu indikator webcam/capture card macOS mati dalam <= 1 detik (pool cleanup bekerja).
- [ ] Token `{{liveTitle}}` dan `{{stageTimer}}` otomatis berubah di Output, OBS Browser Source, dan NDI saat operator berpindah lagu atau menjalankan timer.
- [ ] Uji beban CPU: 1 komposisi PiP kamera + 1 logo bug pada `OutputView` + `ObsView` berjalan mulus tanpa frame drop di macOS.
