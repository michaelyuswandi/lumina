# Phase 4 — Motion Timeline, Build Order & Pro Broadcast Workflow

Dokumen spesifikasi teknis lengkap untuk **Phase 4** upgrade modul Presentation di **SLI — Church Presentation Engine**.

## 1. Tujuan & Target Kualitas

Menyempurnakan pengalaman animasi, kontrol live, dan ekspor aset agar setara Keynote & ProPresenter untuk kebutuhan produksi gereja skala besar:
1. **Visual Build Order Panel**: Mengganti input angka `revealStep` dengan daftar urutan animasi visual yang bisa di-drag, lengkap dengan trigger **On Click**, **With Previous**, dan **After Previous**.
2. **Exit & Emphasis Animations**: Melengkapi animasi `Entrance` yang sudah ada dengan efek `Emphasis` (Pulse, Float, Subtle Zoom, Glow) dan `Exit` saat berpindah step/slide.
3. **Interactive Step Preview di Editor**: Tombol step-by-step (`Step 0 → Step 1 → Step 2`) langsung di editor tanpa harus menunggu autoplay selesai.
4. **Live Edit Sync & Deck Export**: Push perubahan cepat saat deck sedang live dengan indikator jelas, serta ekspor deck ke **PDF** atau **PNG Slide Pack** (1920x1080) untuk dibagikan ke tim multimedia/jemaat.

## 2. Perubahan Schema Data (Rust + TypeScript)

### 2.1 Perluasan `ElementMotion` (`presentation_models.rs` & `presentationTypes.ts`)
```rust
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ElementEmphasisKind {
    #[default]
    None,
    Pulse,
    Float,
    SubtleZoom,
    Shimmer,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BuildTrigger {
    #[default]
    OnClick,       // Masuk saat revealStep tercapai
    WithPrevious,  // Masuk bersamaan dengan elemen sebelumnya
    AfterPrevious, // Masuk otomatis setelah duration + delay elemen sebelumnya
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementMotion {
    #[serde(default)]
    pub entrance: ElementAnimKind,
    #[serde(default)]
    pub emphasis: ElementEmphasisKind,
    #[serde(default)]
    pub exit: ElementAnimKind,
    #[serde(default = "default_anim_ms")]
    pub duration_ms: u32,
    #[serde(default)]
    pub delay_ms: u32,
    #[serde(default)]
    pub reveal_step: u32,
    #[serde(default)]
    pub trigger: BuildTrigger,
    #[serde(default)]
    pub build_order: u32,
}
```
> Semua field baru memiliki `#[serde(default)]` sehingga deck lama otomatis memakai `emphasis: None`, `exit: None`, `trigger: OnClick`, `build_order: 0`.

## 3. Struktur File Modular (Batas <= 250 Baris/File)

| File | Tanggung Jawab | Estimasi Baris |
| :--- | :--- | :--- |
| `src/lib/buildOrder.ts` | Helper kalkulasi timeline: mengurutkan build items, menghitung `effectiveDelayMs` untuk `WithPrevious`/`AfterPrevious`, sinkronisasi `revealStep` | ~140 |
| `src/windows/operator/presentation/BuildOrderPanel.svelte` | Drawer/tab Build Order: daftar langkah animasi drag-to-reorder, dropdown trigger (`On Click` / `With Previous` / `After Previous`), mini timeline bar | ~220 |
| `src/windows/operator/presentation/MotionInspector.svelte` | Sub-panel motion di inspector elemen: tab `In` (Entrance), `Action` (Emphasis), `Out` (Exit) dengan duration & delay | ~160 |
| `src/lib/deckExport.ts` | Renderer offscreen Canvas 1920x1080 (memanfaatkan `ndiElements.ts` + background renderer) untuk ekspor PNG zip/folder atau PDF multi-halaman | ~210 |
| `src-tauri/src/commands/presentation_export.rs` | Tauri command `save_exported_slide_images` / `save_exported_pdf` dengan native macOS Save Dialog | ~130 |

## 4. Spesifikasi Fitur Detail

### 4.1 Visual Build Order Panel (`BuildOrderPanel.svelte`)
- Dapat dibuka dari tab ke-3 di Inspector kanan: **`Style`** | **`Layers`** | **`Motion`** (menjaga layout tetap kompak tanpa memenuhi layar).
- Menampilkan seluruh elemen yang memiliki animasi atau `revealStep > 0` (plus tombol *Add to Build Order* untuk elemen statis).
- **Visual Grouping**:
  - Elemen dengan `trigger === "onClick"` menampilkan badge klik (`Click #1`, `Click #2`, dst).
  - Elemen `withPrevious` dan `afterPrevious` ditampilkan menjorok sedikit di bawah parent-nya dengan ikon rantai/panah waktu.
  - Mini bar horizontal di tiap baris menggambarkan visual `delayMs` + `durationMs` (skala proporsional).
- **Drag-to-Reorder**:
  - Menarik baris mengubah `buildOrder` dan secara otomatis menghitung ulang `revealStep` seluruh elemen di slide tersebut.
- **Interactive Step Controls**:
  - Di header `BuildOrderPanel` (dan `CanvasToolbar` saat preview), sediakan kontrol: `⏮ Reset (Step 0)`, `◀ Prev Step`, `▶ Play All`, `Step ▶` (`1 / 4`). Operator bisa menguji persis seperti menekan Spacebar saat live!

### 4.2 Entrance, Emphasis & Exit Animations
- **Entrance** (sudah ada, ditambah easing lebih halus): `none`, `fadeIn`, `riseUp`, `slideLeft`, `slideRight`, `zoomIn`, `blurReveal`, `typeReveal`.
- **Emphasis** (loop halus selama elemen tampil):
  - `pulse`: skala `1.0 → 1.035 → 1.0` (`2.6s ease-in-out infinite`).
  - `float`: translasi Y `0 → -6px → 0` (`3.2s ease-in-out infinite`).
  - `subtleZoom`: perlahan membesar `1.0 → 1.05` (`8s ease-out forwards` — cocok untuk foto/background).
  - `shimmer`: kilau opacity halus (`2.8s ease-in-out infinite`).
- **Exit**:
  - Dijalankan saat slide keluar (sinkron dengan `SlideTransitionStage.svelte`) menggunakan inverse keyframes (`fadeOut`, `riseDown`, `zoomOut`, `blurOut`).
- **Perhitungan `AfterPrevious` (`src/lib/buildOrder.ts`)**:
  - Jika elemen B bertipe `afterPrevious` mengikuti elemen A pada `revealStep` yang sama, `effectiveDelayMs(B) = effectiveDelayMs(A) + A.durationMs + B.delayMs`.

### 4.3 Live Edit Sync Indicator & Safe Push
- Saat membuka deck yang **sedang tampil Live** (`isCurrentlyLive === true`):
  - Tampilkan indikator halus di `EditorTopBar`: dot merah berkedip halus + label `LIVE DECK` dan status `Unpublished changes` jika `isDirty === true`.
  - Shortcut `⇧⌘Enter` langsung mengeksekusi **Save & Push Live** (memperbarui `live_frozen_item` tanpa flicker berkat arsitektur state Rust di `presentation_ops.rs`).
  - Opsional toggle **Auto-Push on Save** untuk operator yang sedang merevisi pengumuman mendadak di tengah ibadah.

### 4.4 Export Deck (PNG Pack 1080p & PDF Handout)
- Akses lewat tombol/menu `Export` (icon `Share` / `Download`) di `EditorTopBar` dan context menu `DecksTabPanel`:
  1. **Export as PNG Slides (1920×1080)**:
     - Memilih folder tujuan lewat Tauri dialog.
     - Merender tiap slide pada `revealStep = 999` (semua elemen terlihat) menggunakan pipeline Canvas 2D (`ndiElements.ts` + background preset/image/video poster) → simpan `01_SlideLabel.png`, `02_SlideLabel.png`, dst.
  2. **Export as PDF**:
     - Menghasilkan PDF multi-halaman (16:9 landscape) berisi semua slide aktif (opsional: *Include Presenter Notes* di bawah slide untuk handout pembicara/tim).
- Tampilkan progress bar ringkas di footer modal/toast dan tombol *Reveal in Finder* (`@tauri-apps/plugin-opener`) setelah selesai.

## 5. Checklist Verifikasi & Acceptance Criteria

- [ ] `pnpm run lint:lines` lulus 100% (semua file <= 300 baris).
- [ ] `cargo check`, `cargo test`, `pnpm run check`, dan `pnpm run build` lulus tanpa warning/error.
- [ ] Drag-reorder di `BuildOrderPanel` langsung memperbarui urutan klik di Preview Motion maupun saat Live dengan Spacebar.
- [ ] Kombinasi `On Click` → `With Previous` → `After Previous` berjalan presisi tanpa tabrakan timing di `SlideElementsLayer.svelte`.
- [ ] Animasi `Emphasis` berjalan mulus di 60fps tanpa memicu layout reflow (hanya `transform` & `opacity`).
- [ ] Ekspor PNG Pack 1920x1080 dan PDF berhasil menyimpan file valid ke disk macOS dan dapat langsung dibuka dari Finder.
