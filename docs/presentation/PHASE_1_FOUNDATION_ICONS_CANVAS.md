# Phase 1 — Pro Foundation, Vector Icon System & Precision Canvas

Dokumen spesifikasi teknis lengkap untuk **Phase 1** upgrade modul Presentation di **SLI — Church Presentation Engine**.

## 1. Tujuan & Target Kualitas

Mengubah editor presentasi dari MVP dasar menjadi editor bergaya native macOS pro-app (Keynote / Final Cut Pro / ProPresenter) yang cepat, presisi, dan modular:
1. **Sistem Icon Vektor Terpusat**: Mengganti seluruh simbol Unicode (`←`, `↶`, `↷`, `↑`, `↓`, `×`, `▶`, `★`, `✨`) dan label singkat mentah (`Dup`, `Del`, `Clr`) dengan SVG icon profesional yang konsisten.
2. **Modularisasi Kode**: Memecah `PresentationEditorView.svelte`, `PresentationCanvas.svelte`, dan `ElementInspector.svelte` sebelum menambah fitur agar seluruh file tetap patuh pada batas **<= 250 baris (hard cap 300 baris)** di `npm run lint:lines`.
3. **Precision Canvas**: 8-point resize, rotation handle, aspect ratio lock (`Shift`), multi-select + marquee selection, alignment & distribution toolbar, zoom/pan, safe-area guides, drag-drop media, dan true WYSIWYG inline text editing.
4. **Full Keyboard & Safety Workflow**: Shortcut standar editor (`Delete`, `⌘D`, `⌘C/⌘V`, `⌘A`, `Arrow` nudge), undo/redo menyeluruh, serta proteksi *unsaved changes*.
5. **Perbaikan Bug Data Kritis**: Menambahkan `background_preset` per-slide di Rust (`presentation_models.rs`) agar tidak terbuang saat disimpan dari `AiDeckModal.svelte` atau editor.

## 2. Aturan Arsitektur & Invarian

- **Batas ukuran file**: Semua file `.svelte`, `.ts`, `.rs`, `.css` wajib <= 250 baris (maksimal keras 300 baris).
- **Live-worship safety**: Mengedit deck di editor tidak pernah mengubah output live hingga operator menekan `Save & Push Live` / `Save & Go Live`.
- **Backward compatibility**: Semua field baru di Rust struct wajib memakai `#[serde(default)]` agar data SQLite lama tetap bisa dibuka tanpa migrasi destruktif.
- **Native macOS pro-app craft**: Hairline `1px`, permukaan gelap netral (`--bg-panel`, `--bg-well`), `tabular-nums` untuk angka koordinat/ukuran/zoom, tidak ada efek glow berlebihan atau padding besar.

## 3. Sistem Icon Vektor & Design Tokens

### 3.1 Instalasi & Wrapper
- Pasang dependensi: `pnpm add lucide-svelte`
- Buat komponen wrapper: `src/components/ui/Icon.svelte` (~60 baris)
  - Props: `name: IconName`, `size?: number` (default `15`), `strokeWidth?: number` (default `1.65`), `class?: string`.
  - Pastikan semua icon menggunakan `aria-hidden="true"` dan `flex-shrink: 0`.
  - Buat komponen kecil `src/components/ui/IconButton.svelte` (~55 baris) yang mendukung `icon`, `label?`, `tooltip`, `shortcut?` (mis. `⌘Z`), `active?`, `variant?: "default" | "ghost" | "danger" | "live"`, `disabled?`.

### 3.2 Pemetaan Penggantian Icon (Wajib 100% Terganti)

| Lokasi | Sebelumnya | Icon Baru (`lucide-svelte`) | Catatan UX |
| :--- | :--- | :--- | :--- |
| Top Bar — Back | `← Back` | `ChevronLeft` + label `Back` | Cek `isDirty` sebelum keluar |
| Top Bar — Undo / Redo | `↶` / `↷` | `Undo2` / `Redo2` | Tooltip `Undo (⌘Z)` / `Redo (⇧⌘Z)` |
| Top Bar — Stream Routing | Teks `Stream ON` / `Room Only` | `Radio` (ON) / `Monitor` (Room Only) | Status warna hijau/amber halus |
| Top Bar — Auto Loop | Label `Loop` + select | `Repeat` + compact select | Tampilkan badge detik jika aktif |
| Top Bar — Deck Transition | `Tx: Default` | `Sparkles` atau `Blend` + summary | Buka `TransitionPicker` |
| Top Bar — Save Actions | 3 tombol teks polos | `Save`, `CalendarPlus`, `Cast` / `Radio` | Hirarki tombol jelas |
| Filmstrip — Add Slide / Media | `+Slide`, `+Media` | `Plus`, `ImagePlus` | Compact icon + teks ringkas |
| Filmstrip — Card Actions | `↑`, `↓`, `Dup`, `×` permanen | `Copy`, `Trash2`, `MoreHorizontal` | Hanya muncul saat hover / context menu; urutan pakai drag-and-drop |
| Canvas Bar — Insert Tools | `+ Text`, `+ Shape`, `+ Image`, `+ Slide BG` | `Type`, `Shapes`, `Image`, `Wallpaper` | Toolbar tengah ala Keynote |
| Canvas Bar — Preview Motion | `▶ Preview Motion` / `■ Stop Motion` | `Play` / `Square` | Highlight aksen saat playing |
| Canvas Bar — Zoom & Guides | Belum ada | `ZoomIn`, `ZoomOut`, `Maximize2`, `Grid3x3`, `Frame` (Safe Area) | Di sisi kanan canvas bar |
| Inspector — Element Actions | `Dup`, `Del`, `Clr` | `Copy`, `Trash2`, `X` | Icon-only dengan tooltip |
| Inspector — Copy/Paste Style | Teks `Copy Style` / `Paste Style` | `Paintbrush`, `ClipboardPaste` | Segmented / compact button |
| Decks Tab (`DecksTabPanel`) | `★`, `☆`, `✨ AI`, `Import`, `Edit`, `+` | `Star`, `Sparkles`, `FolderInput`, `Pencil`, `Plus` | Konsisten dengan editor |

## 4. Pemecahan File & Modularisasi

Pecah modul editor ke folder `src/windows/operator/presentation/`:

| File | Tanggung Jawab | Estimasi Baris |
| :--- | :--- | :--- |
| `src/components/ui/Icon.svelte` | Registry icon `lucide-svelte` terpusat | ~70 |
| `src/components/ui/IconButton.svelte` | Tombol icon/teks pro-app dengan tooltip & badge shortcut | ~70 |
| `src/lib/canvasGeometry.ts` | Helper murni: 8-point resize math, rotation angle math, snap guides, bounding box multi-select, align & distribute | ~220 |
| `src/windows/operator/PresentationEditorView.svelte` | Shell utama: state `draft`, `undoStack`/`redoStack`, `selectedElIds: string[]`, clipboard elemen, keyboard handler global, dirty guard | ~230 |
| `src/windows/operator/presentation/EditorTopBar.svelte` | Header editor: Back, Title (dengan undo commit on blur), Undo/Redo, Stream, Loop, Transition, Save buttons | ~150 |
| `src/windows/operator/presentation/SlideFilmstrip.svelte` | Panel kiri: daftar thumbnail slide, drag-to-reorder (pointer drag), hover actions, context menu, tombol `+ Slide` & `+ Media` | ~220 |
| `src/windows/operator/presentation/CanvasToolbar.svelte` | Toolbar atas canvas: Insert tools, Alignment bar (muncul saat >= 2 elemen dipilih), Zoom selector, Safe-Area toggle, Preview Motion | ~190 |
| `src/windows/operator/presentation/CanvasHandles.svelte` | Overlay interaksi: 8-point resize handles, rotation handle + sudut derajat live, snap guide lines, marquee selection box | ~200 |
| `src/windows/operator/PresentationCanvas.svelte` | Stage container, zoom transform, background render, `SlideElementsLayer`, WYSIWYG inline text edit, drag-drop file/media | ~230 |
| `src/windows/operator/ElementInspector.svelte` | Router inspector (memilih `MultiSelectInspector`, `TextInspector`, `ShapeInspector`, `ImageInspector`, atau `SlideInspector`) | ~110 |

## 5. Spesifikasi Fitur Detail

### 5.1 Perbaikan Bug Backend & State (`presentation_models.rs` & `presentationTypes.ts`)
1. **Rust `Slide` struct (`src-tauri/src/state/presentation_models.rs`)**:
   ```rust
   #[serde(default)]
   pub background_preset: Option<String>,
   ```
2. **TypeScript `Slide` interface (`src/lib/types.ts`)**:
   - Pastikan `backgroundPreset?: string | null;` tersedia di `Slide`.
3. **Resolusi style (`src/lib/style.ts`)**:
   - Dalam `resolveItemStyle(item, snapshot, slide)`: jika `slide?.backgroundPreset` ada dan `slide.backgroundMediaId` kosong, prioritaskan `slide.backgroundPreset` di atas `item.backgroundPreset`.
4. **Undo/Redo Lengkap & Dirty Guard**:
   - Semua mutasi deck (`title`, `sendToStream`, `loopEnabled`, `loopIntervalSec`, `transition`, tambah/hapus/pindah slide, edit elemen) wajib melewati `commitChange(...)`.
   - Tambahkan state `isDirty` (dibandingkan dengan snapshot terakhir saat buka/simpan). Jika `isDirty === true` dan user klik `Back`, tampilkan dialog konfirmasi ringkas (*Discard Changes* / *Save & Close* / *Cancel*).

### 5.2 Canvas Precision: 8-Point Resize, Rotation & Smart Snapping
- **8-Point Resize Handles** (`nw`, `n`, `ne`, `e`, `se`, `s`, `sw`, `w`):
  - Setiap handle berukuran `8x8px` (hit area `14x14px`), warna putih dengan border `1.5px solid var(--accent-preview)`.
  - Tahan `Shift` saat resize sudut (`nw/ne/se/sw`) untuk mempertahankan *aspect ratio* awal.
  - Tahan `Alt`/`Option` untuk resize simetris dari titik tengah.
  - Minimal ukuran elemen: `wPct >= 2`, `hPct >= 2` (kecuali `shapeKind === "line"`).
- **Rotation Handle**:
  - Posisi `22px` di atas sisi tengah-atas bounding box elemen terpilih, terhubung dengan garis tipis `1px`.
  - Hitung sudut menggunakan `Math.atan2(clientY - centerY, clientX - centerX)`.
  - Tahan `Shift` untuk snap kelipatan `15°` (`0°`, `15°`, `30°`, `45°`, `90°`, dst).
  - Tampilkan pill kecil (`45°`) di dekat kursor selama proses rotasi.
- **Smart Snap Guides**:
  - Snap terhadap: pusat canvas (`50%`), margin aman (`5%`, `10%`, `90%`, `95%`), serta tepi & pusat elemen lain.
  - Tahan `Cmd`/`Ctrl` saat drag untuk *temporarily disable snapping*.

### 5.3 Multi-Select, Marquee & Alignment Toolbar
- Ubah state seleksi dari `selectedElId: string | null` menjadi `selectedElIds: string[]`.
- **Cara seleksi**:
  - Klik elemen → pilih 1 elemen.
  - `Shift + Klik` elemen → toggle tambah/hapus dari `selectedElIds`.
  - Drag di area kosong stage → gambar kotak **Marquee Selection** (`rgba(59,130,246,0.14)` + border biru `1px`) untuk memilih semua elemen yang beririsan.
- **Multi-Move**: Drag salah satu elemen yang terseleksi akan menggeser seluruh elemen di `selectedElIds` secara bersamaan dengan 1 snapshot Undo.
- **Alignment & Distribution** (di `CanvasToolbar` atau `MultiSelectInspector`):
  - 1 elemen terpilih: Align ke Canvas (*Left, Center H, Right, Top, Middle V, Bottom*).
  - >= 2 elemen terpilih: Align relatif terhadap *selection bounding box* + **Distribute Horizontally** & **Distribute Vertically** (untuk >= 3 elemen).

### 5.4 Full Keyboard Shortcuts di Editor
Pastikan shortcut tidak aktif saat fokus berada di `<input>`, `<textarea>`, atau `<select>` (kecuali `Escape` dan `⌘Enter`):
- `⌘Z` / `⇧⌘Z`: Undo / Redo.
- `⌘S`: Save deck (tanpa menutup editor, tampilkan toast singkat `"Saved"`).
- `Delete` / `Backspace`: Hapus semua elemen di `selectedElIds`.
- `⌘D`: Duplicate elemen terpilih (offset `+2.5%` X/Y) atau duplicate slide aktif jika tidak ada elemen terpilih.
- `⌘C` / `⌘V`: Copy & Paste elemen (tersimpan di memori editor sehingga bisa paste ke slide lain!).
- `⌘A`: Pilih semua elemen di slide aktif.
- `ArrowUp/Down/Left/Right`: Nudge elemen `0.25%` (`~3px` di 1280x720); tahan `Shift` untuk nudge `2%` (`~25px`).
- `Escape`: Keluar dari inline text edit → atau deselect elemen.
- `[` / `]`: Pindah slide sebelumnya / berikutnya saat tidak sedang edit teks.

### 5.5 Zoom, Safe-Area Overlay & Drag-Drop Media
- **Zoom Controls**: Pilihan `Fit` (default), `50%`, `75%`, `100%`, `125%`, `150%` + tombol `-` / `+` + shortcut `⌘0` (Fit). Saat zoom > Fit, container canvas bisa di-scroll/pan (`Space + Drag`).
- **Safe-Area Guides Toggle**: Overlay non-interaktif garis putus-putus halus di **90% Title Safe** (`inset: 5%`) dan **80% Broadcast Safe** (`inset: 10%`) + crosshair tengah tipis.
- **Drag-and-Drop**:
  - Dukung drop file gambar/video langsung dari macOS Finder (via Tauri file-drop event) ke canvas untuk menambah elemen Image atau mengganti Slide BG.

### 5.6 True WYSIWYG Inline Text Editing
- Saat double-click elemen teks, render `<textarea>` (atau `contenteditable` terkelola) di dalam container virtual `1280x720` yang sama (`v1280`), bukan di koordinat layar terpisah.
- Gunakan `font-size: {el.fontSizePx}px`, `padding: {el.paddingPx}px`, `border-radius: {el.borderRadiusPx}px`, `background: {el.bgColor ?? "transparent"}`, `text-align: {el.align}`, dan `line-height: 1.24` yang **identik 100%** dengan `SlideElementsLayer.svelte` sehingga teks tidak bergeser sedikit pun saat masuk/keluar mode edit.

### 5.7 Filmstrip Drag-to-Reorder & Context Menu
- Hapus bar tombol 4 biji permanen di bawah setiap slide card.
- Ganti dengan:
  - Drag handle / pointer drag untuk memindahkan urutan slide dengan garis indikator biru di antara kartu.
  - Hover overlay kecil di pojok kanan atas thumbnail (`Duplicate`, `Delete`).
  - Klik kanan pada slide card menampilkan context menu: *Duplicate Slide*, *Insert Blank Slide After*, *Stream: Inherit / Stream ON / Room Only*, *Delete Slide*.

## 6. Checklist Verifikasi & Acceptance Criteria

- [ ] `pnpm run lint:lines` lulus 100% (tidak ada file > 300 baris).
- [ ] `pnpm run check` & `pnpm run build` lulus tanpa error TypeScript/Svelte.
- [ ] `cargo check` & `cargo test` di `src-tauri/` lulus (termasuk unit test `presentation_tests.rs` untuk `background_preset` per-slide).
- [ ] Nol simbol Unicode untuk tombol kontrol di seluruh modul presentasi.
- [ ] Uji manual: Resize dari ke-8 sisi, rotasi dengan `Shift` snap 15°, multi-select + align/distribute, copy-paste elemen antar slide, undo/redo setelah edit title & drag elemen, peringatan saat klik Back dengan perubahan belum disimpan, dan inline edit teks tanpa pergeseran visual.
