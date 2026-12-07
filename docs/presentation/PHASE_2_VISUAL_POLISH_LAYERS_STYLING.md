# Phase 2 — Visual Polish, Layers Panel & Rich Styling Engine

Dokumen spesifikasi teknis lengkap untuk **Phase 2** upgrade modul Presentation di **SLI — Church Presentation Engine**.

## 1. Tujuan & Target Kualitas

Menaikkan kualitas visual slide yang dihasilkan SLI setara desainer grafis profesional (Keynote / Canva / ProPresenter), dengan sinkronisasi penuh antara **Editor**, **Audience Output (`SlideElementsLayer.svelte`)**, dan **NDI Broadcast (`ndiElements.ts`)**:
1. **Visual Layers Panel**: Manajemen Z-order visual, Lock, Hide/Show, dan rename layer (menggantikan `<input type="number">` untuk Z-index).
2. **Pro Color & Gradient Picker**: Mendukung HEX, Alpha/Opacity, Linear/Radial Gradient, dan Color Swatches tema gereja.
3. **Advanced Typography & Effects**: Line height, letter spacing, vertical align, italic/underline/transform, text shadow & outline yang bisa dikustomisasi, backdrop blur (glassmorphism), dan enumerasi font lokal sistem.
4. **Rich Shapes & Image Controls**: Tambahan bentuk vektor (Arrow, Triangle, Star, Callout/Badge), drop shadow, dan filter gambar dasar.
5. **Visual Per-Slide Background Picker**: Popover dengan thumbnail grid untuk Media, Shader presets, Gradients, dan Solid Colors.

## 2. Perubahan Schema Data (Rust + TypeScript)

Semua field baru menggunakan `#[serde(default)]` di `src-tauri/src/state/presentation_models.rs` dan optional/default di `src/lib/presentationTypes.ts` agar 100% backward-compatible.

### 2.1 Penambahan pada `SlideElement`
```rust
// Layer management
#[serde(default)]
pub name: Option<String>,
#[serde(default)]
pub locked: bool,
#[serde(default)]
pub hidden: bool,

// Advanced Typography
#[serde(default)]
pub vertical_align: Option<String>,    // "top" | "center" | "bottom" (default: "center")
#[serde(default)]
pub line_height: Option<f32>,          // default: 1.24
#[serde(default)]
pub letter_spacing_em: Option<f32>,    // default: 0.0
#[serde(default)]
pub italic: bool,
#[serde(default)]
pub underline: bool,
#[serde(default)]
pub text_transform: Option<String>,    // "none" | "uppercase" | "capitalize"

// Text Shadow & Outline
#[serde(default)]
pub text_shadow_enabled: Option<bool>, // None = true (backward compatible)
#[serde(default)]
pub text_shadow_blur: Option<f32>,     // default: 16.0
#[serde(default)]
pub text_shadow_color: Option<String>, // default: "rgba(0,0,0,0.85)"
#[serde(default)]
pub text_outline_px: Option<f32>,      // default: 0.0
#[serde(default)]
pub text_outline_color: Option<String>,// default: "#000000"

// Surface & Glass Effects (Text Box, Shape, Image)
#[serde(default)]
pub backdrop_blur_px: Option<f32>,     // 0..32px untuk kartu glassmorphism
#[serde(default)]
pub box_shadow: Option<String>,        // "none" | "soft" | "medium" | "dramatic"
#[serde(default)]
pub fill_gradient: Option<String>,     // CSS linear-gradient(...) opsional untuk shape/text box

// Image Filters (khusus kind == Image)
#[serde(default)]
pub img_brightness: Option<f32>,       // default: 1.0 (0.2..2.0)
#[serde(default)]
pub img_contrast: Option<f32>,         // default: 1.0 (0.2..2.0)
#[serde(default)]
pub img_saturate: Option<f32>,         // default: 1.0 (0.0..2.0)
#[serde(default)]
pub img_blur_px: Option<f32>,          // default: 0.0 (0..24)
```

### 2.2 Penambahan pada `Slide`
```rust
#[serde(default)]
pub background_color: Option<String>,  // Solid color atau CSS gradient per slide
#[serde(default)]
pub scrim_opacity: Option<f32>,        // Override scrim 0.0..0.9 per slide
```

### 2.3 Perluasan `shapeKind`
Tambahkan dukungan bentuk baru di samping `rect`, `rounded`, `circle`, `pill`, `line`:
- `triangle`, `diamond`, `star`, `arrowRight`, `arrowLeft`, `badge`.

## 3. Struktur File Modular (Batas <= 250 Baris/File)

| File | Tanggung Jawab | Estimasi Baris |
| :--- | :--- | :--- |
| `src/components/ui/ColorPickerPopover.svelte` | Popover warna profesional: Hue/Sat picker atau HEX input + Alpha slider + Swatches + Gradient presets | ~220 |
| `src/windows/operator/presentation/LayersPanel.svelte` | Tab/drawer Layers: daftar elemen terurut Z-index (atas ke bawah), drag-reorder, toggle Eye (hidden), toggle Lock, double-click rename | ~190 |
| `src/windows/operator/presentation/TextInspector.svelte` | Inspector khusus teks: font (termasuk system fonts), size, weight, style toggles (B/I/U/TT), H/V align, spacing, shadow/outline, box BG + glass blur | ~240 |
| `src/windows/operator/presentation/ShapeInspector.svelte` | Inspector khusus shape: visual shape grid, fill/gradient, stroke, radius, glass blur, drop shadow | ~180 |
| `src/windows/operator/presentation/ImageInspector.svelte` | Inspector khusus image: thumbnail asset picker, fit mode, radius, filters (brightness/contrast/saturate/blur), shadow | ~180 |
| `src/windows/operator/presentation/SlideInspector.svelte` | Inspector properti slide: label, timer, stream routing, transitions, visual BG picker, scrim slider, video settings, notes | ~220 |
| `src/windows/operator/presentation/BgPickerPopover.svelte` | Popover pemilihan background per-slide dengan 4 tab: **Media (Grid Thumbnail)**, **Shaders**, **Gradients**, **Solid** | ~210 |
| `src/lib/shapeSvg.ts` | Path/polygon SVG & fungsi gambar Canvas 2D (untuk NDI) bagi bentuk `triangle`, `diamond`, `star`, `arrowRight`, `arrowLeft`, `badge` | ~140 |
| `src-tauri/src/commands/fonts.rs` | Tauri command opsional `list_system_fonts` (enumerasi font macOS/Windows agar bisa dipilih di dropdown font) | ~90 |

## 4. Spesifikasi Fitur Detail

### 4.1 Visual Layers Panel & Lock/Hide Behavior
- Tampilkan tab switcher ringkas di bagian atas Inspector kanan: **`Style`** | **`Layers (N)`** (atau collapsible panel di bawah filmstrip/inspector).
- Urutan tampilan: elemen dengan `zIndex` tertinggi di paling atas (standar Figma/Photoshop).
- Setiap baris layer menampilkan:
  - Icon jenis elemen (`Type`, `Shapes`, `Image`).
  - Nama layer (default: 24 karakter pertama teks untuk text, nama shape untuk shape, atau nama file media untuk image; double-click untuk rename).
  - Badge reveal step (`#1`, `#2`) jika `revealStep > 0`.
  - Tombol icon `Lock` / `Unlock` dan `Eye` / `EyeOff`.
- **Interaksi Lock & Hide**:
  - Elemen `locked === true` tidak bisa dipilih/digeser lewat klik canvas (hanya bisa dipilih di Layers panel untuk di-unlock).
  - Elemen `hidden === true` tidak dirender di Output, NDI, maupun Preview (di editor tampil redup di list layer saja).
- **Quick Layer Actions**: Tombol icon di header inspector elemen: *Bring to Front*, *Bring Forward*, *Send Backward*, *Send to Back* (`⌘]`, `⌘[`, `⇧⌘]`, `⇧⌘[`).

### 4.2 Pro Color & Gradient Picker (`ColorPickerPopover.svelte`)
- Menggantikan seluruh `<input type="color">` di inspector.
- Menampilkan tombol swatch kotak (dengan pola checkerboard di belakang warna semi-transparan agar alpha terlihat jelas).
- Saat diklik, membuka popover ringkas:
  - Tab **Solid** dan **Gradient** (khusus field yang mendukung gradient seperti Shape Fill / Text Box BG / Slide BG).
  - Input HEX + slider **Alpha (`0%–100%`)** → menyimpan format `rgba(r, g, b, a)` saat alpha < 1 atau `#rrggbb` saat solid.
  - **Quick Swatches**: Palet preset broadcast (Pure White, Soft Ivory, Warm Gold, Deep Navy, Slate Glass `rgba(15,23,42,0.72)`, Pure Black `rgba(0,0,0,0.65)`, Crimson Live, Emerald) + tombol *Clear / Transparent*.

### 4.3 Advanced Typography & Glassmorphism
- **Font Family**:
  - Grup 1: Built-in curated fonts (`System UI`, `Inter`, `Montserrat`, `Merriweather`, `Oswald`).
  - Grup 2: System fonts terdeteksi dari OS (di-cache sekali per sesi, dengan pencarian cepat).
- **Segmented Controls**:
  - Style toggles: `Bold`, `Italic`, `Underline`, `Uppercase`.
  - Horizontal Align: `AlignLeft`, `AlignCenter`, `AlignRight`.
  - Vertical Align: `AlignStartVertical`, `AlignCenterVertical`, `AlignEndVertical`.
- **Spacing**: Input angka compact `Line Height` (`0.9`–`2.2`) dan `Letter Spacing` (`-0.05em`–`0.30em`).
- **Text Shadow & Outline**:
  - Toggle `Shadow` + blur & color picker (menghapus hardcode `text-shadow` di CSS `SlideElementsLayer.svelte`).
  - `Outline` (`0–8px`) + warna stroke (`-webkit-text-stroke` + `paint-order: stroke fill`).
- **Glassmorphism (Backdrop Blur)**:
  - Slider `Glass Blur (0–24px)` untuk text box (saat punya `bgColor`) dan shape → menghasilkan kartu lower-third/pengumuman modern bergaya macOS.

### 4.4 Visual Per-Slide Background Picker (`BgPickerPopover.svelte`)
- Menggantikan dropdown teks `bg-pop` di `PresentationCanvas.svelte` dan juga dapat diakses dari `SlideInspector.svelte`.
- 4 Tab visual:
  1. **Media**: Grid 3 kolom thumbnail gambar & video dari `snapshot.media` (menggunakan `thumbUrl(m.id)`) + search box kecil + badge durasi/video.
  2. **Shaders**: Preview kartu untuk semua shader bawaan (`shader:rays`, `shader:bokeh`, `shader:clouds`, `shader:fluted`, `shader:nebula`, `shader:gold`).
  3. **Gradients**: 12 preset gradient modern (Deep Ocean, Obsidian Gold, Midnight Violet, Warm Dawn, Emerald Dusk, dll).
  4. **Solid**: Color picker solid + tombol *Inherit Deck Background*.
- Tambahkan slider **Scrim Darken (`0%–85%`)** di `SlideInspector` agar operator bisa menggelapkan background yang terlalu terang tanpa mengedit file gambar aslinya.

## 5. Sinkronisasi Rendering (Output + NDI Parity)

Setiap properti visual baru **wajib** diimplementasikan serempak di 2 tempat:
1. **`src/windows/output/SlideElementsLayer.svelte`**:
   - Filter `!el.hidden`.
   - Render vertical align (`justify-content: flex-start | center | flex-end`), `line-height`, `letter-spacing`, `font-style`, `text-decoration`, `text-transform`, dynamic `text-shadow`, `-webkit-text-stroke`, `backdrop-filter: blur(...)`, `box-shadow`, SVG shapes (`shapeSvg.ts`), dan CSS `filter` pada `<img>`.
2. **`src/lib/ndiElements.ts`**:
   - Filter `!el.hidden`.
   - Gambar bentuk baru via path Canvas 2D di `shapeSvg.ts`.
   - Terapkan `ctx.filter` untuk filter gambar (`brightness`, `contrast`, `saturate`, `blur`), dynamic shadow & `ctx.strokeText` untuk outline teks, serta vertical align dan transformasi teks (`toUpperCase()`).
   - Catatan NDI untuk `backdropBlurPx`: gunakan fallback semi-opaque tinted fill bila Canvas 2D belum menyalin backdrop agar performa 60fps NDI tetap terjaga.

## 6. Checklist Verifikasi & Acceptance Criteria

- [ ] `pnpm run lint:lines` lulus (semua file <= 300 baris).
- [ ] `pnpm run check`, `pnpm run build`, `cargo check`, dan `cargo test` lulus.
- [ ] Membuat kartu lower-third transparan (`rgba`) + glass blur + text outline tampil identik di Editor, Audience Output, dan NDI.
- [ ] Mengunci elemen di Layers Panel mencegah elemen tergeser tidak sengaja di canvas; menyembunyikan elemen menghilangkannya dari Output & NDI.
- [ ] Memilih background per-slide (Media thumbnail, Shader, Gradient, atau Solid) tersimpan permanen ke SQLite dan tetap utuh setelah restart aplikasi.
