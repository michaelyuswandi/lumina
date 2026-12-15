# SLI — Church Presentation Engine (Rust + Tauri)

Project-level rules for building an original, high-performance, pro-grade church presentation app (Mac-first, cross-platform Windows) powered by Rust and Tauri.

## Product & Design Guardrails
- **Original Identity**: Take proven church-presentation workflows (EasyWorship-class speed & reliability), never clone EasyWorship's UI or copy it verbatim.
- **Native macOS Pro-App Craft**: UI must look and feel like a tactile native macOS pro app (Final Cut / Logic Pro / Raycast precision: system fonts, crisp 1px hairlines, restrained neutral surfaces, `tabular-nums`, compact split panes). Zero generic "AI web dashboard" slop (no glowing gradients, pill badges, floating glass cards, or oversized padding).
- **Performance #1**: Optimize for zero-flicker transitions, instant slide jumps, hardware-accelerated video backgrounds, and low memory overhead. Never pass media blobs over JSON IPC; stream local video/audio via range-capable Tauri custom protocol/asset URLs.
- **Platform Target**: Develop and polish on **macOS** first while keeping all Rust paths, display logic, SQLite storage, and media codecs portable to **Windows**.

## Core Architecture Invariants
- **Rust owns authoritative state**: Persistent SQLite (FTS5), media indexing/thumbnails, display enumeration, audio/media state, and the live projection state machine live in Rust.
- **Multi-window reactive views**: Operator window, Audience Output window(s), and Stage Monitor render from synchronized Tauri state/events; frontend windows never diverge in live slide state.
- **Live-worship safety**: Background editing, importing, or schedule reordering must never interrupt, clear, or flicker the active live output.
- **Explicit output states**: Treat `Live`, `ClearText`, `Logo`, and `Blackout` as first-class states in the projection state machine.

## Code Hygiene & File-Size Limits
- **Strict file size cap**: Keep every source file (`.rs`, `.ts`, `.tsx`, `.svelte`, `.css`) concise and modular — **target <= 250 lines, hard cap 300 lines**. Split early by responsibility (`state/`, `commands/`, `db/`, `media/`, `display/`, `components/`).
- Validate Tauri IPC command payloads with typed Rust structs (`serde`) and return structured errors instead of panicking.
- Run `cargo check` and frontend typecheck/build after every code change.
- Refer to `.agents/skills/church-presentation-engine/SKILL.md` and `docs/ARCHITECTURE.md` for architecture and module boundaries.
