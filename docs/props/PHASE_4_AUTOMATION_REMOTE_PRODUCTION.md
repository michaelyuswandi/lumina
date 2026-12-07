# Phase 4 — Automation (Action Pads & Schedule Cues), Remote Control, Bundles & Production QA

Spesifikasi teknis lengkap **Phase 4** untuk mengintegrasikan Props ke seluruh ekosistem operasional ibadah di SLI—sehingga gereja dapat menjalankan ibadah dari awal sampai akhir dengan minim klik, dukungan operator kedua via HP/iPad, serta portabilitas penuh antar komputer.

## 1. Tujuan Phase 4

1. Mengintegrasikan Props ke **Action Pads / Macros** (`MacroStep`) untuk orkestrasi 1-klik tiap sesi ibadah.
2. Mendukung **Schedule Cue Triggers** (menyalakan/mematikan prop otomatis ketika item tertentu di Schedule masuk Live).
3. Membuka kontrol Props dari **Phone/iPad Remote Control** (`web/remote.rs` & `RemoteView.svelte`) dengan sistem izin yang aman.
4. Menyertakan definisi Props dan media yang direferensikannya dalam **Service Bundle Export/Import** (`.lumina` zip) agar jadwal + prop mudah dipindahkan dari laptop persiapan ke PC gereja.
5. Menuntaskan audit performa, reliabilitas live, dan checklist rilis produksi.

## 2. Integrasi Action Pads / Macros (`macro_models.rs`, `macro_ops.rs`, `ActionPadModal.svelte`)

Tambahkan dua varian baru ke `MacroStep` di `src-tauri/src/state/macro_models.rs`:
```rust
pub enum MacroStep {
    SetOverride { mode: OverrideMode },
    Audio { action: String, media_id: Option<String> },
    SetTemplate { template_id: String },
    StageTimer { action: String, duration_sec: Option<u32> },
    StageAlert { active: bool, text: Option<String> },
    PreviewSection { section_title: String, auto_live: bool },
    // Baru untuk Props:
    SetProp { prop_id: String, active: bool },
    ClearAllProps { #[serde(default)] group_filter: Option<String> },
}
```

### Contoh Alur Ibadah 1-Klik di Default Macros
- **Pre-Service**: `SetOverride(Logo)` + `SetProp(countdown, true)` + `SetProp(logo-stream, true)` + `Audio(play)`.
- **Worship**: `Audio(fadeOut)` + `SetProp(countdown, false)` + `SetOverride(Live)` *(Logo Stream tetap menyala tanpa tersentuh!)*.
- **Sermon**: `SetOverride(ClearText)` + `SetProp(sermon-lower-third, true)` *(otomatis Auto-Clear 12 detik)* + `StageTimer(start, 2700)`.
- **Closing**: `ClearAllProps(None)` + `SetOverride(Logo)` + `Audio(play)`.

Di `ActionPadModal.svelte`, tambahkan pemilih step *Prop ON/OFF* (dropdown dari `snapshot.props`) dan *Clear All Props* (opsional filter grup).

## 3. Schedule Item Auto-Cue (Opsional per `ScheduleEntry`)

Tambahkan field opsional pada `ScheduleEntry` (`src-tauri/src/state/models.rs`):
```rust
#[serde(default)]
pub on_live_prop_actions: Vec<SchedulePropCue>,

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedulePropCue {
    pub prop_id: String,
    pub active: bool,
}
```
- **Perilaku**: Saat `go_live` dijalankan pada `ScheduleEntry` yang memiliki `on_live_prop_actions`, `state/projection.rs` mengeksekusi cue prop secara atomik dalam lock state yang sama (1 kali `broadcast_snapshot`, nol flicker).
- **UI**: Pada context menu item di `SchedulePanel.svelte`, tambahkan submenu `"Attach Prop Cue…"` dan tampilkan dot/badge kecil di baris schedule jika item tersebut memicu prop otomatis (mis. item *"Persembahan"* otomatis menyalakan Prop *QRIS Corner*).

## 4. Kontrol Props dari Remote HP / iPad (`web/remote.rs`, `remote_models.rs`, `RemoteView.svelte`)

1. **Permission Guard (`RemoteConfig`)**:
   - Tambahkan flag `allow_props_control: bool` (default `true` untuk role operator, `false` untuk mode read-only/stage-only) dan tetap patuh pada `remote_config.live_locked`.
2. **Endpoint REST di `src-tauri/src/web/remote.rs`**:
   - `POST /api/remote/props/toggle` -> body `{ "propId": "...", "active": true|false|null }`
   - `POST /api/remote/props/clear` -> body `{ "groupFilter": null | "lower-third" }`
   - Validasi token sesi remote + cek `live_locked` + broadcast snapshot ke semua layar.
3. **UI Tab `Props` di `RemoteView.svelte`**:
   - Tampilkan grid tombol taktil besar (mobile-friendly) berisi daftar `snapshot.props`, indikator merah aktif + sisa detik Auto-Clear, dan tombol **Clear All Props** di bagian atas.
   - Kasus penggunaan nyata: tim multimedia/usher bisa menyalakan *QR Persembahan* atau *Lower-Third Nama Pembicara* dari HP di belakang ruangan tanpa mengganggu operator utama yang fokus di lirik pujian.

## 5. Service Bundle Export / Import (`src-tauri/src/state/bundle_ops.rs`)

Saat operator menjalankan **Export Service Bundle**:
1. Kumpulkan semua `PropItem` yang direferensikan oleh `action_macros`, `schedule` (`on_live_prop_actions`), atau yang dipilih operator untuk ikut di-bundle (`include_props: bool`, default `true`).
2. Kumpulkan seluruh `media_id` yang dipakai di dalam `prop.elements` (`Image` / `Video`) agar file asetnya ikut terkemas di dalam ZIP bundle.
3. Saat **Import Service Bundle** di komputer gereja:
   - Lakukan deduplikasi media berbasis `content_hash` seperti alur existing.
   - Remap `media_id` di dalam `PropItem.elements` ke ID media lokal hasil import.
   - Jangan menimpa prop lokal secara diam-diam jika nama/ID bentrok; gunakan suffix atau policy konflik yang sama dengan song/template import.

## 6. Performa, Keamanan & Edge Cases Produksi

| Skenario Edge Case | Perilaku Wajib di Produksi |
| :--- | :--- |
| **Prop memiliki media yang file-nya terhapus dari disk** | Elemen media tidak crash/broken icon; tampilkan badge peringatan di `PropCard` operator, sembunyikan elemen rusak secara bersih di Output/OBS. |
| **Operator spam klik toggle prop dengan transisi 800ms** | State exiting dibatalkan bersih tanpa orphan DOM node atau memory leak timer. |
| **Komputer sleep / wake saat prop punya Auto-Clear** | Karena expiry berbasis `SystemTime` epoch ms di Rust, saat bangun dari sleep prop yang lewat waktunya langsung dibersihkan oleh reaper dalam <= 250ms. |
| **Prop aktif saat aplikasi ditutup & dibuka kembali** | `active_props` sengaja **tidak** di-restore otomatis saat startup (dimulai bersih = 0 aktif) agar tidak menampilkan grafik sisa ibadah minggu lalu secara tidak sengaja saat proyektor baru dinyalakan. |
| **Window Output baru dibuka saat prop sudah live** | `OutputView` / `ObsView` mengambil `getSnapshot()` awal dan langsung merender semua `active_props` yang sedang hidup (tanpa delay). |
| **Batas jumlah prop aktif bersamaan** | Soft cap disarankan 8 prop aktif bersamaan untuk menjaga performa PC lama, dengan warning halus di UI jika melebihi. |

## 7. Master Verification & Release Checklist (End-to-End)

- [ ] **Rust Tests**: `cargo test` mencakup unit test `prop_ops`, `macro_ops` (`SetProp`/`ClearAllProps`), `bundle_ops` (round-trip export/import prop + media remap), dan `remote` endpoints.
- [ ] **Frontend & Hygiene**: `pnpm run check`, `pnpm run build`, dan `pnpm run lint:lines` lulus 100% (nol file > 300 baris).
- [ ] **Multi-Screen Sync**: Uji serentak di 1 Native Main Output + 1 OBS Browser Source (LAN SSE) + 1 NDI Output + 1 Remote HP; latensi toggle prop < 80ms, Auto-Clear sinkron, nol flicker pada video background.
- [ ] **Live-Worship Safety**: Edit prop yang sedang aktif -> output tidak berkedip -> klik Save -> perubahan tampil mulus; tekan `Esc` (`Blackout`) -> prop dengan `hideOnBlackout: true` langsung hilang.
- [ ] **Cross-Platform Readiness**: Tidak ada path hardcoded macOS di `prop_models.rs` / `prop_ops.rs`; seluruh serialization `serde` dan WebView CSS/Canvas kompatibel dengan WebView2 Windows.
