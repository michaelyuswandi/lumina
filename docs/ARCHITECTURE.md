# Lumina — Modern Church Presentation Engine (Architecture & Vision)

## 1. Visi & Prinsip Produk
1. **Target Platform**: Cross-platform **macOS & Windows**, dimulai dari **macOS** sebagai lingkungan dev utama.
2. **Multi-Monitor Native**: Dukungan layar *Operator*, *Audience Output* (proyektor/LED), dan *Stage Monitor* (tahap lanjut).
3. **Multimedia Lengkap**: Mendukung **Audio** (BGM/cue) dan **Video** (klip bersuara & motion background).
4. **Video Background + Teks Lagu**: Video berjalan mulus di belakang teks lirik dengan kontras terjaga.
5. **Performance #1**: Ringan untuk komputer lama, startup cepat, nol lag/frame drop saat live.
6. **Workflow Teruji, Identitas Sendiri**: Mengadopsi kemudahan operasional ala EasyWorship tanpa meniru mentah-mentah.
7. **Tampilan Desktop Pro macOS (Anti-AI-Slop)**: Gaya native macOS pro app (presisi Final Cut / Logic Pro / Raycast: system fonts, hairline `1px`, panel padat, bebas gaya web AI).
8. **Kebersihan Kode**: Batas **<= 250–300 baris per file** (`.rs`, `.ts`, `.svelte`, `.css`).

---

## 2. Pembelajaran dari RAMEDIA (Kenapa Electron Lambat & Solusi SLI)

Berdasarkan analisis arsitektur [RAMEDIA README](file:///Users/michaelsebastian/Documents/AMIN/RAMEDIA/README.md):

| Faktor di RAMEDIA | Penyebab Lambat di PC Lama | Solusi di SLI (Rust + Tauri v2) |
| :--- | :--- | :--- |
| **Electron 28+ Multi-Window** | Menjalankan proses Chromium + Node.js ganda untuk Controller, Output, Stage | Tauri v2 memakai **WebKit (Mac)** / **WebView2 (Win)** bawaan OS + 1 core Rust ringan |
| **React 18 + Framer Motion + Tailwind** | Overhead Virtual DOM + animasi JS berat di banyak layer sekaligus | **Svelte 5** (compiled, tanpa VDOM) + transisi CSS GPU `opacity` murni |
| **`better-sqlite3` + Drizzle di JS** | Serialization overhead & query di thread Node/JS | **Rust `rusqlite` + FTS5** native (<5ms search, kirim hasil minimal ke UI) |
| **IPC / BroadcastChannel + Fitur Berat** | WebRTC capture, YouTube embed, HTTP remote server membebani CPU/RAM terus-menerus | Fitur non-inti ditunda; state sync via Tauri events ringan; video di-stream via protokol `Range` lokal |

**Hal bagus dari RAMEDIA yang dipertahankan:**
- Auto-detect label bait lagu (`Verse`, `Chorus`, `Bridge`, `Tag`) saat paste/import teks.
- Importer database/RTF EasyWorship untuk migrasi lagu gereja.
- Pemisahan **Audio Deck / BGM** dari slide lirik.
- Dukungan bahasa Indonesia & Inggris di kemudian hari.

---

## 3. Stack & Struktur Modular (Batas <= 300 Baris/File)

| Layer | Pilihan | Alasan |
| :--- | :--- | :--- |
| **Core & Shell** | **Rust + Tauri v2** | Native window/display control, memory kecil, thread-safe. |
| **Frontend UI** | **Svelte 5 + TypeScript** | Reaktivitas granular ultra-cepat, bundle kecil, minim CPU di PC lama. |
| **Styling** | **Custom CSS Design Tokens** | Native macOS pro-app look, hairline borders, `tabular-nums`. |
| **Database** | **SQLite (`rusqlite` + FTS5)** | Portable 1 file, pencarian lirik instan. |
| **Media Streaming** | **Tauri Range Protocol (`media://`)** | Zero-copy streaming dari disk ke hardware decoder (`VideoToolbox` / `Media Foundation`). |

```text
SLI/
├── src-tauri/src/
│   ├── lib.rs              # Wiring Tauri & plugin
│   ├── state/              # ProjectionState, AudioState, ScheduleState
│   ├── commands/           # IPC handlers terpisah per domain
│   ├── db/                 # SQLite migrations & FTS5 queries
│   ├── media/              # Range-streaming protocol & thumbnail cache
│   └── display/            # Monitor enumeration & output positioning
├── src/
│   ├── styles/             # tokens.css, chrome.css, split-pane.css
│   ├── windows/
│   │   ├── operator/       # Schedule, Library, Preview, Live, MediaDeck
│   │   └── output/         # Dual-deck video background + text compositor
│   └── lib/                # Typed IPC wrappers & keyboard shortcuts
└── docs/
    ├── MVP_SPEC.md         # Ruang lingkup 4 fitur inti v1
    ├── ARCHITECTURE.md     # Blueprint arsitektur & pembelajaran RAMEDIA
    └── MULTI_SCREEN.md     # Arsitektur Multi-Screen (Display + On-Demand Web/OBS LAN)
```

---

## 4. Rencana Milestone

- **Phase 1 — Core Shell, Multi-Monitor & Output Control**: Tauri v2 + Svelte 5 workspace, deteksi monitor, window Output fullscreen, `Live / ClearText / Logo / Blackout`, layout Operator ala macOS pro app.
- **Phase 2 — Video Background, Klip Video & Audio Deck**: Protokol `media://` dengan HTTP `Range`, dual-deck A/B video crossfade, text scrim/shadow, dan Audio Deck.
- **Phase 3 — Song Engine & Schedule**: SQLite FTS5 song library, pengelompokan bait + hotkeys, paste/EasyWorship importer, simpan/buka Schedule.
- **Phase 4 — Ekspansi (Setelah v1 Stabil)**: Alkitab cepat lokal, Stage Monitor, **Multi-Screen Manager (Main / Singer / Backstage / OBS + On-Demand Web LAN)**, dan uji build lintas-platform Windows.
