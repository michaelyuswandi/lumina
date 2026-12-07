# Phase 1 — Core Engine, Authoritative Rust State, Persistence & Multi-Output Rendering

Spesifikasi teknis lengkap **Phase 1** untuk membangun fondasi backend Rust, penyimpanan SQLite, sinkronisasi Auto-Clear, transisi Enter/Exit, serta pipeline render lintas output (`Display`, `Web/SSE`, dan `NDI`).

## 1. Tujuan Phase 1

1. Menambahkan `props` (library reusable) dan `active_props` (layer yang sedang live) ke `ProjectionSnapshot` secara backward-compatible.
2. Menyimpan definisi prop secara persisten di SQLite (`kv_settings` key `"props"` atau tabel khusus) tanpa merusak database lama.
3. Menjamin sinkronisasi **Auto-Clear** dan **Mutex Group** secara atomik di Rust.
4. Merender prop secara konsisten dengan transisi Enter/Exit terpisah di `OutputView.svelte`, `ObsView.svelte`, dan `ndiRenderer.ts`.

## 2. Skema Data Rust (`src-tauri/src/state/prop_models.rs`, ~190 baris)

```rust
use serde::{Deserialize, Serialize};
use super::presentation_models::SlideElement;
use super::screen_models::ScreenRole;
use super::transition_models::{MotionTransitionKind, TransitionDirection, TransitionSpec};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropRouting {
    /// Jika true, tampil di semua layar ber-role Main (Projector/LED)
    #[serde(default = "default_true")]
    pub show_on_projector: bool,
    /// Jika true, tampil di semua layar ber-role Obs (Stream/NDI)
    #[serde(default = "default_true")]
    pub show_on_stream: bool,
    /// Opsional: override daftar ID layar spesifik (OutputScreen.id).
    /// Jika tidak kosong, hanya layar dengan ID di daftar ini yang merender prop.
    #[serde(default)]
    pub screen_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropOverridePolicy {
    /// Sembunyikan prop saat OverrideMode::ClearText (default: false -> prop tetap hidup!)
    #[serde(default)]
    pub hide_on_clear_text: bool,
    /// Sembunyikan prop saat OverrideMode::Logo (default: true)
    #[serde(default = "default_true")]
    pub hide_on_logo: bool,
    /// Sembunyikan prop saat OverrideMode::Blackout (default: true demi live-worship safety)
    #[serde(default = "default_true")]
    pub hide_on_blackout: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PropItem {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub category: String,              // mis. "Branding", "Countdown", "Notice", "Composition"
    #[serde(default)]
    pub elements: Vec<SlideElement>,   // Reuse 100% SlideElement dari presentation_models.rs
    #[serde(default = "default_prop_enter")]
    pub enter_transition: TransitionSpec,
    /// Jika None, exit otomatis mengikuti enter_transition
    #[serde(default)]
    pub exit_transition: Option<TransitionSpec>,
    /// Auto-clear dalam detik (None atau 0 = tetap hidup sampai dimatikan manual)
    #[serde(default)]
    pub auto_clear_sec: Option<u32>,
    /// Grup eksklusif (mis. "lower-third", "corner-bug"). Menyalakan prop di grup sama otomatis mematikan prop lain di grup itu.
    #[serde(default)]
    pub mutex_group: Option<String>,
    #[serde(default)]
    pub z_order: i32,
    #[serde(default)]
    pub routing: PropRouting,
    #[serde(default)]
    pub override_policy: PropOverridePolicy,
    #[serde(default)]
    pub hotkey: Option<String>,        // mis. "Alt+1" .. "Alt+9"
    #[serde(default)]
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivePropState {
    pub prop_id: String,
    pub activated_at_epoch_ms: u64,
    /// Diisi jika PropItem.auto_clear_sec > 0
    #[serde(default)]
    pub expires_at_epoch_ms: Option<u64>,
    /// Urutan aktivasi untuk tie-breaker z_order
    pub activation_seq: u64,
}
```

### Integrasi ke `ProjectionSnapshot` (`src-tauri/src/state/models.rs`)
Tambahkan dua field baru dengan `#[serde(default)]`:
```rust
#[serde(default)]
pub props: Vec<PropItem>,
#[serde(default)]
pub active_props: Vec<ActivePropState>,
```

## 3. State Operations & Auto-Clear Reaper (`src-tauri/src/state/prop_ops.rs`, ~230 baris)

Operasi inti di `impl AppState`:
1. `upsert_prop(&self, prop: PropItem) -> Result<ProjectionSnapshot, String>`
   - Validasi `name` tidak kosong, normalisasi `auto_clear_sec` (`Some(0)` -> `None`).
   - Simpan ke `data.props` dan persist ke SQLite (`db.save_props(&data.props)`).
   - **Live-worship safety**: Jika prop yang sedang aktif diperbarui, `active_props` tetap aktif dengan definisi terbaru tanpa mereset timer kecuali `auto_clear_sec` berubah dari `None` ke `Some`.
2. `delete_prop(&self, prop_id: &str) -> Result<ProjectionSnapshot, String>`
   - Hapus dari `data.props` sekaligus hapus dari `data.active_props` bila sedang aktif.
3. `duplicate_prop(&self, prop_id: &str) -> Result<ProjectionSnapshot, String>`
   - Gandakan prop dengan ID baru (`prop-{seq}`) dan nama `"{name} (Copy)"`.
4. `toggle_prop(&self, prop_id: &str, force_active: Option<bool>) -> Result<ProjectionSnapshot, String>`
   - Jika targetnya **aktifkan**:
     - Cek `mutex_group`: jika `Some(g)` (non-empty), hapus seluruh `active_props` lain yang memiliki `mutex_group == Some(g)`.
     - Hitung `now_ms = SystemTime::now()...` dan `expires_at_epoch_ms = prop.auto_clear_sec.map(|s| now_ms + (s as u64) * 1000)`.
     - Masukkan/perbarui `ActivePropState` dengan `activation_seq += 1`.
   - Jika targetnya **matikan**:
     - Hapus entry `prop_id` dari `data.active_props`.
5. `clear_all_props(&self, group_filter: Option<String>) -> Result<ProjectionSnapshot, String>`
   - Jika `group_filter` `None`: kosongkan seluruh `data.active_props`.
   - Jika `Some(g)`: hanya matikan prop di grup tersebut.
6. `reorder_props(&self, ordered_ids: Vec<String>) -> Result<ProjectionSnapshot, String>`
   - Memperbarui urutan kartu di panel dan `z_order` default.
7. `reap_expired_props(&self, now_ms: u64) -> Option<ProjectionSnapshot>`
   - Menghapus `active_props` dengan `expires_at_epoch_ms <= Some(now_ms)`.
   - Mengembalikan `Some(snapshot)` **hanya jika ada perubahan** (zero idle broadcast).

### Background Reaper di `src-tauri/src/lib.rs`
Di dalam `.setup(|app| ...)`, jalankan satu thread ringan dengan interval `250ms`:
- Cek apakah `active_props` memiliki item dengan `expires_at_epoch_ms.is_some()`.
- Jika tidak ada yang punya expiry, langsung sleep (CPU ~0%).
- Jika ada yang kedaluwarsa, panggil `reap_expired_props(now_ms)` lalu `commands::broadcast_snapshot(&bg_app, &snap)` sehingga native window, Web/SSE, dan NDI menerima perintah keluar serentak.

## 4. Persistensi SQLite (`src-tauri/src/db/extra.rs` & `state/hydrate.rs`)

- Gunakan helper `save_props(&self, props: &[PropItem])` dan `load_props(&self) -> Result<Vec<PropItem>, String>` melalui `kv_settings` key `"props"` (mengikuti pola `save_schedule` & `save_theme` agar nol migrasi destruktif).
- Saat pertama kali aplikasi dijalankan pada database kosong (`hydrate.rs`), seed 3 starter prop siap pakai (*Church Logo Bug*, *Pre-Service Countdown*, *Info / QR Badge*) agar operator bisa langsung mencoba tanpa konfigurasi awal yang rumit.

## 5. IPC Commands (`src-tauri/src/commands/props.rs`, ~110 baris)

Daftarkan di `src-tauri/src/commands/mod.rs` dan `src-tauri/src/lib.rs`:
- `upsert_prop(prop: PropItem)`
- `delete_prop(prop_id: String)`
- `duplicate_prop(prop_id: String)`
- `toggle_prop(prop_id: String, active: Option<bool>)`
- `clear_all_props(group_filter: Option<String>)`
- `update_prop_routing(prop_id: String, routing: PropRouting)`
- `reorder_props(ordered_ids: Vec<String>)`

Setiap command memanggil `commands::broadcast_snapshot(&app, &snap)` setelah mutasi berhasil.

## 6. Frontend Types, Routing & Transisi Enter/Exit

### 6.1 Pure Routing Helper (`src/lib/propRouting.ts`, ~95 baris)
Fungsi murni `resolveVisiblePropsForScreen(snapshot, screen)`:
1. Filter `snapshot.activeProps` yang definisinya ada di `snapshot.props`.
2. Evaluasi `routing`:
   - Jika `prop.routing.screenIds.length > 0`: hanya tampil jika `screenIds.includes(screen.id)`.
   - Jika kosong:
     - `screen.role === "main"` -> cek `prop.routing.showOnProjector`.
     - `screen.role === "obs"` -> cek `prop.routing.showOnStream`.
     - `screen.role === "singer" | "backstage"` -> tidak tampil secara default kecuali ID layar secara eksplisit dimasukkan di `screenIds`.
3. Evaluasi `overridePolicy` terhadap `effectiveMode` layar (`screen.followOverrides ? snapshot.overrideMode : "live"`):
   - `clearText` -> sembunyi jika `hideOnClearText === true`.
   - `logo` -> sembunyi jika `hideOnLogo === true`.
   - `blackout` -> sembunyi jika `hideOnBlackout === true`.
4. Urutkan ascending berdasarkan `(prop.zOrder, active.activationSeq)`.

### 6.2 Komponen Render (`PropsOverlayLayer.svelte` & `PropLayerItem.svelte`, masing-masing <= 160 baris)
- **Manajemen Exiting State**:
  - `PropsOverlayLayer.svelte` menyimpan daftar `renderedProps` lokal dengan status `"entering" | "active" | "exiting"`.
  - Ketika sebuah `propId` hilang dari `resolveVisiblePropsForScreen(...)`, jangan langsung unmount dari DOM. Ubah statusnya menjadi `"exiting"`, jalankan animasi CSS dari `exitTransition ?? enterTransition`, lalu hapus dari `renderedProps` setelah `durationMs + 30ms` (dengan `Cut` = `0ms`).
  - Jika operator menyalakan kembali prop yang sedang `"exiting"`, batalkan timer unmount dan kembalikan ke `"entering"` dengan mulus.
- **Mapping Transisi**:
  - Reuse `TransitionSpec` (`cut`, `fade`, `crossfade`, `zoom`, `push`, `wipe`, `blurFade`) via CSS keyframe/transform GPU-only (`opacity`, `transform`, `clip-path`, `filter`) tanpa layout reflow.
- **Virtual Stage 1280x720**:
  - Render di dalam `.virtual-1280` dengan `scale(stageScale)` yang identik dengan `StageCanvas.svelte`, lalu delegasikan elemen ke `SlideElementsLayer.svelte`.

### 6.3 Integrasi ke Semua Output
1. **`OutputView.svelte`**: Pasang `<PropsOverlayLayer {snapshot} {screen} />` di dalam `.safe-box` dengan `z-index: 30` di atas `<video class="clip-video">` maupun `<StageCanvas />`.
2. **`ObsView.svelte`**: Pasang `<PropsOverlayLayer {snapshot} {screen} />` di atas layer media/lower-third dan di bawah `overlayWidgets` (atau setara dengan `z-index: 25`). Pastikan saat prop aktif pada `ObsView` dengan latar `transparent`, alpha channel tetap bersih untuk OBS Browser Source.
3. **`src/lib/ndiRenderer.ts`**:
   - Setelah menggambar background/slide/lower-third di `renderScreenToNdi(...)`, panggil `resolveVisiblePropsForScreen(snapshot, screen)`.
   - Untuk setiap prop aktif, render `prop.elements` menggunakan `drawSlideElementsOnCanvas(...)` yang sudah ada di `src/lib/ndiElements.ts`!
   - Tambahkan `activeProps` hash ke `lastKeyByScreen` di `syncNdiScreens(...)` dan pastikan `screenNeedsPump(...)` mengembalikan `true` jika ada prop aktif yang mengandung elemen `timer`, `video`, atau `scrollDir`.

## 7. Checklist Verifikasi Phase 1

- [ ] Unit test Rust (`src-tauri/src/state/prop_tests.rs`): upsert, delete, toggle, mutex group auto-switch, Auto-Clear expiry reaper, dan backward-compat deserialize JSON snapshot lama tanpa field `props`.
- [ ] `cargo check` & `cargo test` lulus 100%.
- [ ] `pnpm run check`, `pnpm run build`, dan `pnpm run lint:lines` lulus tanpa file > 300 baris.
- [ ] Verifikasi multi-window: nyalakan 2 prop bersamaan -> pindah slide lagu -> kedua prop tetap tampil tanpa flicker -> ubah ke `ClearText` (prop tetap tampil) -> ubah ke `Blackout` (prop ikut hilang sesuai policy).
- [ ] Verifikasi Auto-Clear: prop 5 detik mati serentak di Output Window, OBS Browser Source (SSE), dan NDI feed.
