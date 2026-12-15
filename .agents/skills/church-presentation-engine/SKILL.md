---
name: church-presentation-engine
description: >-
  Architecture and implementation workflow for building SLI, an original,
  performance-first church presentation app in Rust and Tauri (Mac-first,
  Windows-ready). Covers native pro-app macOS UI craft, multi-window
  projection, hardware-accelerated video/audio playback, song/lyric engine,
  Bible search, and strict <=300-line modular code hygiene.
---

# Church Presentation Engine (Rust + Tauri)

Use this skill when designing or implementing features in the SLI workspace.

## 1. Product Principles
- **Original UX, Proven Workflows**: Adopt the speed and live-reliability strengths of EasyWorship-class tools without copying EasyWorship's dated layout.
- **Performance #1 (Low-Spec PC Safe)**: Learned from Electron-based predecessors (RAMEDIA), never bundle heavy JS animation engines (e.g., Framer Motion) or always-on background WebRTC/HTTP servers in v1. Target zero-frame-drop 1080p video backgrounds, instant keyboard slide switching (`<16ms` state dispatch), minimal RAM footprint, and hardware-accelerated CSS/video compositing.
- **Mac-First, Windows-Ready**: Build and verify on macOS first (Apple Silicon / WebKit / CoreGraphics display bounds), avoiding macOS-only hacks in core Rust logic so Windows (WebView2) stays clean.
- **Modular <= 300 Lines Rule**: Every `.rs`, `.ts`, `.svelte`/`.tsx`, and `.css` file stays **<= 300 lines** (ideal 100–250 lines). Split large modules immediately into focused submodules.

## 2. Native Desktop UI Standards (Anti-AI-Slop)
Design the Operator window like a native macOS creative/production tool (Final Cut Pro, Logic Pro, Things, Raycast):
- **Typography**: System UI (`-apple-system, BlinkMacSystemFont, "SF Pro Text"`) and monospace (`SF Mono` / `ui-monospace`) with `font-variant-numeric: tabular-nums` for timers, verse numbers, and slide indices.
- **Surfaces & Chrome**: Deep neutral charcoal/slate workspace surfaces (`#16171a`, `#1d1f23`, `#25282e`) with crisp `1px` hairline borders, compact toolbars, and native-feeling split panes—not puffy rounded web cards.
- **Restraint**: One clear accent color for active/live states (e.g., restrained amber/emerald/red for `LIVE` tally indicator). Zero decorative gradients, zero stacked pill badges, zero nested cards.
- **Desktop Ergonomics**: Dense scannable rows, resizable split panels, contextual inspector, full keyboard navigation, and unmistakable `LIVE` vs `PREVIEW` visual distinction.

## 3. Multi-Window & Projection State Machine
- **Windows**:
  - `main`: Operator Control Window (Schedule, Library tabs, Preview, Live Monitor, Quick Media/Audio Deck).
  - `output`: Frameless fullscreen Audience Output window positioned on the chosen secondary display.
  - `stage` (optional): Confidence monitor for worship team/speaker (current + next slide + clock/timer).
- **Authoritative Rust State (`ProjectionState`)**:
  - `active_item`, `slide_index`, `override_mode: Normal | ClearText | Logo | Blackout`, `background_layer`, `audio_state`, `transition_ms`.
  - Push snapshots atomically via Tauri events (`emit_to`) and expose `get_projection_state` on window mount so output windows never desync.
  - Background editing or schedule reordering must NEVER alter live output unless explicitly pushed live.

## 4. Multimedia & Video Background Pipeline
- **Zero-IPC-Copy Streaming**: Serve local video, audio, and image files via a Tauri custom URI scheme protocol supporting HTTP `Range` requests (`206 Partial Content`) so WebKit (`AVFoundation`/VideoToolbox) and WebView2 decode H.264/HEVC/MP4/WebM natively in hardware.
- **Dual-Deck Background Compositor**: Maintain two video/media slots (A/B) in the Output window so transitioning between two motion backgrounds crossfades smoothly without black flashes or decoder hiccups.
- **Audio Support**:
  - Independent audio cues / backing tracks / announcements with play, pause, loop, seek, volume, and smooth fade-out (`rodio`/`kira` in Rust or dedicated audio deck synced with Rust state).
  - Media items with embedded audio respect `Blackout` / emergency mute rules.

## 5. Core Domain Engines
1. **Song & Lyric Engine**: Stanza grouping (`Verse`, `Chorus`, `Bridge`, `Pre-Chorus`, `Tag`), non-linear hotkey jumping (`1-9`, `C`, `B`, arrow keys), custom text theme/scrim/shadow, SQLite FTS5 instant search, importers (Plain Text, ChordPro, OpenLyrics).
2. **Schedule / Service Order**: Ordered playlist supporting Songs, Scriptures, Video/Audio items, and Image/Announcement slides; portable bundle save/load.
3. **Bible Engine**: Local SQLite FTS5 multi-translation lookup + automatic verse pagination.

## 6. Verification Checklist
1. Check file line counts (`wc -l`) to ensure no code file exceeds 300 lines.
2. Run `cargo check` / `cargo test` and frontend typecheck/build.
3. Visually verify Operator + Output windows together (video background looping + lyric overlay + `ClearText`/`Logo`/`Blackout` + audio cues) with zero flicker.
