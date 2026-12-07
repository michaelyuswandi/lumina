# Lumina — Live Props System (Production Architecture & Roadmap)

Dokumen induk arsitektur dan roadmap implementasi fitur **Props** tingkat produksi di **SLI (Lumina — Church Presentation Engine)**.

Terinspirasi dari konsep layer persisten di [LlamaPresenter Props](https://llamapresenter.com/guides/props), sistem Props di Lumina dirancang bukan sekadar overlay logo statis, melainkan **mesin komposisi layer live multi-tujuan** yang terintegrasi penuh dengan arsitektur Rust + Tauri v2, Multi-Screen (`Display` / `Web SSE` / `NDI`), Action Pads, Presentation Canvas, Live Camera Input, dan Remote Control.

## 1. Visi & Prinsip Arsitektur

1. **Independen dari Alur Slide**: Prop duduk di layer terpisah di atas konten slide (lirik, Alkitab, media, presentasi). Pindah slide tidak mematikan prop, dan mematikan prop tidak menghapus lagu/slide yang sedang live.
2. **Rust sebagai Single Source of Truth**: Daftar prop (`props`), status aktif (`active_props`), dan jadwal kedaluwarsa (`expires_at_epoch_ms`) dikelola sepenuhnya di `AppState` Rust. Semua klien (`OutputView`, `ObsView`, Android TV Web/SSE, `ndiRenderer`, dan `RemoteView`) merender dari `ProjectionSnapshot` yang sama.
3. **Reuse Engine Presentasi yang Sudah Ada**: Prop menggunakan ulang `SlideElement` (`Text`, `Shape`, `Image`, `Video`, `QrCode`, `Timer`, ditambah `LiveInput` & `ProgramPreview`), `TransitionSpec`, `SlideElementsLayer.svelte`, dan `PresentationCanvas.svelte`. Tidak ada duplikasi engine editor.
4. **Zero-Drift Auto-Clear**: Auto-Clear dihitung menggunakan `expires_at_epoch_ms` berbasis waktu server (Rust) dengan background reaper ringan—bukan `setTimeout` lokal per jendela yang rawan desync antar layar.
5. **Live-Worship Safety**: Mengedit prop yang sedang live tidak langsung memutus output sebelum operator menekan **Save**; tersedia tombol darurat **Clear All Props** + kebijakan `OverridePolicy` agar `Blackout` tetap aman.
6. **Kepatuhan Modularitas**: Seluruh file baru (`.rs`, `.ts`, `.svelte`, `.css`) wajib menjaga target **<= 250 baris (hard cap 300 baris)** sesuai `GEMINI.md` dan `pnpm run lint:lines`.

## 2. Urutan Layer Render (Z-Order Contract)

Semua target output (`main`, `obs`, `ndi`) mengikuti urutan tumpukan layer yang konsisten pada virtual stage `1280x720`:

1. **Layer 0 — Background Deck**: Motion video background, gambar latar, shader, atau latar transparan/chroma (`ObsBgMode`).
2. **Layer 1 — Scrim & Slide Content**: Video clip, elemen per-slide (`liveSlide.elements`), teks lirik / Alkitab / lower-third.
3. **Layer 2 — Persistent Props (`PropsOverlayLayer`)**: Semua `ActivePropState` yang lolos filter routing layar (`screen.id` & `screen.role`) dan lolos `OverridePolicy`, diurutkan berdasarkan `z_order` prop (default urutan aktivasi atau manual priority).
4. **Layer 3 — System Widgets & Emergency Override**: `StageWidgetContent` (alert khusus stage/OBS jika diaktifkan) dan layer `Blackout` (menutupi semua prop kecuali prop yang secara eksplisit memiliki `ignore_blackout: true`).

## 3. Ringkasan Roadmap 4 Fase (Production-Ready)

| Fase | Dokumen | Fokus Utama | Deliverable Utama |
| :--- | :--- | :--- | :--- |
| **Phase 1** | [`PHASE_1_CORE_ENGINE_STATE_RENDERING.md`](./PHASE_1_CORE_ENGINE_STATE_RENDERING.md) | Core Engine, State Rust, SQLite, Transisi Enter/Exit, Multi-Output Render | `prop_models.rs`, `prop_ops.rs`, Auto-Clear reaper, IPC, `PropsOverlayLayer.svelte`, integrasi `OutputView`, `ObsView`, & `ndiRenderer.ts` |
| **Phase 2** | [`PHASE_2_OPERATOR_UX_EDITOR_ROUTING.md`](./PHASE_2_OPERATOR_UX_EDITOR_ROUTING.md) | Operator Workflow, Editor Canvas, `Show On` Routing, Mutex Groups | `PropsPanel.svelte`, `TopBar` indicator, `PropEditorModal.svelte`, `PropShowOnModal.svelte`, preset bawaan, hotkeys |
| **Phase 3** | [`PHASE_3_COMPOSITIONS_CAMERA_BROADCAST.md`](./PHASE_3_COMPOSITIONS_CAMERA_BROADCAST.md) | Broadcast Compositions, Kamera PiP, Program Preview, Dynamic Tokens | `ElementKind::LiveInput`, `ElementKind::ProgramPreview`, token dinamis (`{{clock}}`, `{{stageTimer}}`, `{{liveTitle}}`), NDI live pump |
| **Phase 4** | [`PHASE_4_AUTOMATION_REMOTE_PRODUCTION.md`](./PHASE_4_AUTOMATION_REMOTE_PRODUCTION.md) | Automasi Ibadah, Action Pads, Remote Control, Bundle & QA | `MacroStep::SetProp`, schedule auto-cue, `RemoteView` props control, `bundle_ops.rs` export/import, benchmark & checklist produksi |

## 4. Peta File Baru & File yang Dimodifikasi

### Backend Rust (`src-tauri/src/`)
- **Baru**: `state/prop_models.rs`, `state/prop_ops.rs`, `state/prop_tests.rs`, `commands/props.rs`
- **Modifikasi terarah**: `state/models.rs`, `state/projection.rs`, `state/hydrate.rs`, `state/macro_models.rs`, `state/macro_ops.rs`, `state/presentation_models.rs`, `state/bundle_ops.rs`, `db/extra.rs`, `web/remote.rs`, `lib.rs`

### Frontend Svelte + TS (`src/`)
- **Baru**:
  - `src/lib/propTypes.ts`, `src/lib/propApi.ts`, `src/lib/propRouting.ts`, `src/lib/propPresets.ts`, `src/lib/propTokens.ts`
  - `src/windows/output/PropsOverlayLayer.svelte`, `src/windows/output/PropLayerItem.svelte`, `src/windows/output/LiveInputElementView.svelte`, `src/windows/output/ProgramPreviewElementView.svelte`
  - `src/windows/operator/props/PropsPanel.svelte`, `src/windows/operator/props/PropCard.svelte`, `src/windows/operator/props/PropEditorModal.svelte`, `src/windows/operator/props/PropShowOnModal.svelte`, `src/windows/operator/props/PropSettingsPane.svelte`
- **Modifikasi terarah**: `src/lib/types.ts`, `src/lib/ndiRenderer.ts`, `src/windows/output/OutputView.svelte`, `src/windows/screens/ObsView.svelte`, `src/windows/output/SlideElementsLayer.svelte`, `src/windows/operator/TopBar.svelte`, `src/windows/operator/LibraryTabs.svelte`, `src/windows/operator/ActionPadModal.svelte`, `src/windows/remote/RemoteView.svelte`
