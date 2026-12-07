# Phase 2 — Operator UX, Prop Editor Canvas, `Show On` Routing & Mutex Groups

Spesifikasi teknis lengkap **Phase 2** untuk membangun antarmuka operator bergaya native macOS pro-app, editor prop yang me-reuse Presentation Canvas, dialog routing per layar (`Show on`), dan alur kerja cepat untuk operator saat ibadah live.

## 1. Tujuan Phase 2

1. Operator dapat melihat, menyalakan, mematikan, dan membersihkan semua prop dalam 1 klik dengan indikator visual sejelas mungkin (outline merah + counter aktif + sisa waktu Auto-Clear).
2. Operator dapat membuat dan mengedit prop menggunakan canvas presisi 1280x720 yang sudah ada (`PresentationCanvas.svelte` + `ElementInspector.svelte`) tanpa membangun editor kedua.
3. Operator dapat mengatur **Show on** (Projector, Stream, atau layar individual), **Auto-Clear**, **Enter/Exit Transitions**, **Mutex Group**, dan **Override Policy** per prop.
4. Menyediakan galeri **Starter Presets** agar gereja baru bisa langsung memakai Logo Bug, Countdown, Lower-Third Notice, dan QR Persembahan dalam hitungan detik.

## 2. Arsitektur UI Operator (Native macOS Pro-App Craft)

### 2.1 Tab `Props` di `LibraryTabs.svelte` + `PropsPanel.svelte` (~210 baris)
Tambahkan tab **Props** sejajar dengan tab *Songs*, *Bible*, *Media*, *Decks*, dan *Templates* (atau bisa juga di-pin sebagai drawer cepat):
- **Header Panel**:
  - Search/filter kategori ringkas (`All`, `Branding`, `Countdown`, `Notice`, `Composition`).
  - Badge jumlah aktif (`2 Live` dengan aksen merah `--accent-live` + `tabular-nums`).
  - Tombol **Clear All** (aktif/merah lembut saat `activeProps.length > 0`, shortcut `⇧⌘P`).
  - Tombol **+ New Prop** (dropdown: *Blank Prop* atau *From Preset*).
- **Grid Kartu (`PropCard.svelte`, ~150 baris)**:
  - Aspect ratio `16:9` dengan mini live-preview merender `SlideElementsLayer` pada latar checkerboard gelap (menunjukkan area transparan secara jelas).
  - **Status Aktif**: Border `2px solid var(--accent-live)` + titik tally merah di pojok kiri atas + badge countdown sisa detik Auto-Clear (`00:14`, `tabular-nums`) jika prop memakai Auto-Clear.
  - **Badge Routing Ringkas** di footer kartu: ikon kecil `Monitor` (Projector), `Radio` (Stream), atau jumlah layar spesifik (`2 scr`) agar operator tahu prop ini akan muncul di mana sebelum mengkliknya.
  - **Interaksi**:
    - **Single Click** kartu -> langsung toggle Live ON / OFF (`api.toggleProp`).
    - **Hover / Context Menu (`...` atau klik kanan)** -> *Edit Prop*, *Show on…*, *Duplicate*, *Move Up/Down (Z-Order)*, *Delete*.

### 2.2 Indikator Live di `TopBar.svelte`
Tambahkan tombol status kompak di sebelah tombol `Alert/Timer`:
- Saat `activeProps.length === 0`: tombol subtle `Props` (klik membuka popover daftar prop cepat).
- Saat `activeProps.length > 0`: tombol highlight merah lembut `Props • {count}` (klik kiri membuka popover quick-toggle + tombol **Clear All Props** di atasnya, agar operator yang sedang berada di tab *Songs* atau *Bible* tetap bisa memantau & mematikan prop tanpa pindah tab).

### 2.3 Dialog Routing `PropShowOnModal.svelte` (~175 baris)
Meniru kejelasan dialog *Show on* di [LlamaPresenter Props](https://llamapresenter.com/guides/props), disesuaikan dengan model `OutputScreen` SLI:
1. **Toggle Level Output**:
   - Switch **Projector / In-Room (`Main`)** -> `routing.showOnProjector`
   - Switch **Livestream / OBS / NDI (`Obs`)** -> `routing.showOnStream`
2. **Pemilihan Layar Individual (Opsional / Advanced)**:
   - Toggle `"Route to specific screens only"`.
   - Saat aktif, tampilkan checkbox untuk setiap `OutputScreen` yang terdaftar di `snapshot.screens` lengkap dengan badge transport (`Display`, `Web`, `NDI`) dan role (`Main`, `Obs`, `Backstage`, `Singer`).
   - Contoh penggunaan nyata: kirim prop *Logo Gereja* hanya ke `OBS Stream`, atau kirim prop *Pengumuman Parkir* hanya ke `Main Audience` dan `Backstage TV` tanpa masuk ke siaran YouTube.
3. **Preview Ringkas**: Di bagian bawah modal, tampilkan ringkasan teks natural, mis. `"Will appear on: OBS Stream (Web), NDI Feed 1"`.

## 3. Prop Editor (`PropEditorModal.svelte` + `PropSettingsPane.svelte`)

Alih-alih membuat editor terpisah dari nol, `PropEditorModal.svelte` (~220 baris) bertindak sebagai shell fullscreen/overlay yang me-reuse komponen presentasi:
- **Canvas Tengah**: Menggunakan `PresentationCanvas.svelte` dengan latar belakang **Preview Underlay Switcher**:
  - Operator dapat memilih underlay simulasi saat mendesain prop: *Transparent Checkerboard*, *Sample Worship Lyrics*, *Sample Lower-Third OBS*, atau *Live Output Snapshot* (agar posisi logo/countdown/QR benar-benar pas tidak menabrak teks lirik!).
- **Toolbar Atas**: Menggunakan `CanvasToolbar.svelte` (`+ Text`, `+ Shape`, `+ Image`, `+ Video`, `+ QR Code`, `+ Timer`, Alignment, Zoom, Safe-Area Guides 90%/80%).
- **Inspector Kanan**:
  - Saat elemen terpilih -> render `ElementInspector.svelte` yang sudah ada.
  - Saat tidak ada elemen terpilih (klik area kosong) -> render **`PropSettingsPane.svelte`** (~195 baris) yang berisi:
    1. **Identity**: Nama prop, Kategori, Mutex Group (autocomplete grup yang ada atau ketik baru), Z-Order Priority, Hotkey (`Alt+1`–`Alt+9`).
    2. **Timing & Auto-Clear**: Toggle Auto-Clear + input detik (preset cepat `5s`, `10s`, `15s`, `30s`, `60s`, atau custom).
    3. **Transitions**:
       - **Enter Transition**: Reuse `TransitionPicker.svelte` (`Cut`, `Fade`, `Crossfade`, `Zoom`, `Push`, `Wipe`, `BlurFade` + durasi ms + arah).
       - **Exit Transition**: Checkbox `"Match Enter Transition"` (default `true`). Jika dimatikan, tampilkan `TransitionPicker.svelte` kedua khusus animasi keluar (mis. *Fade In 400ms* -> *Cut Out 0ms* atau *Push Out Down*).
    4. **Routing (`Show on`)**: Tombol ringkas membuka `PropShowOnModal` atau toggle inline Projector/Stream.
    5. **Override Policy**: Checkbox *Hide on Blackout* (default ON), *Hide on Logo* (default ON), *Hide on Clear Text* (default OFF).
- **Save Safety**:
  - Tombol **Save** (simpan ke library; jika prop sedang live, update otomatis tanpa mematikan).
  - Tombol **Save & Go Live** (simpan lalu langsung aktifkan prop).
  - Dirty-check guard saat menekan `Escape` atau tombol `Close`.

## 4. Galeri Starter Presets (`src/lib/propPresets.ts`, ~180 baris)

Saat operator klik **+ New Prop -> From Preset**, sediakan template siap pakai dengan koordinat broadcast-safe (`1280x720`):
1. **Church Logo Bug (Stream Only)**: Elemen `Image` di pojok kanan atas (`x: 84%, y: 4%, w: 12%, h: 10%`), `showOnProjector: false`, `showOnStream: true`, `Fade 350ms`.
2. **Pre-Service Countdown**: Card semi-transparan di kanan bawah (`Shape` + `Timer` + label `Text` *"Ibadah segera dimulai"*), `showOnProjector: true`, `showOnStream: true`, `hideOnClearText: false`.
3. **Speaker Lower-Third**: `Shape` bar gradien + 2 `Text` (Nama Pembicara & Jabatan/Tema), `mutexGroup: "lower-third"`, `autoClearSec: 12`, Enter `Push Right 420ms`, Exit `Fade 300ms`.
4. **QR Offering / Info Corner Card**: `Shape` card + `QrCode` + caption singkat di pojok kiri bawah, `autoClearSec: 30`, `showOnProjector: true`, `showOnStream: true`.
5. **Room Notice Pill**: Banner ringkas di atas layar untuk notifikasi ruangan (mis. nomor plat mobil / panggilan orang tua), `showOnProjector: true`, `showOnStream: false`, `autoClearSec: 20`.

## 5. Keyboard Shortcuts (`src/lib/shortcuts.ts`)

Tambahkan shortcut global operator (aktif saat fokus bukan di input teks):
- `⇧⌘P`: **Clear All Props** seketika.
- `Alt+1` sampai `Alt+9`: Toggle prop yang memiliki `hotkey` terpasang (berguna untuk operator tanpa harus memindahkan mouse dari daftar lirik).

## 6. Checklist Verifikasi Phase 2

- [ ] Operator bisa membuat prop baru dari nol maupun preset, menaruh teks/gambar/QR/timer di canvas 1280x720 dengan underlay simulasi lirik, dan menyimpannya.
- [ ] Klik kartu prop langsung menyalakan/mematikan dengan border merah + sisa detik Auto-Clear tampil real-time di kartu dan di `TopBar`.
- [ ] Dialog `Show on` berhasil mengirim prop *Stream Only* ke `ObsView` tanpa muncul di `OutputView`, dan routing layar spesifik bekerja untuk multi-monitor.
- [ ] Mutex group: menyalakan *Speaker B* di grup `"lower-third"` otomatis menjalankan transisi Exit pada *Speaker A* dan Enter pada *Speaker B*.
- [ ] Seluruh file baru/modifikasi lulus `pnpm run lint:lines` (`<= 300` baris).
