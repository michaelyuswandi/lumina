<script lang="ts">
  import type { OutputScreen, ScreenContentMode, SliceRegion } from "../../lib/types";

  interface Props {
    screen: OutputScreen;
    onUpdate: (patch: Partial<OutputScreen>) => void;
  }

  let { screen, onUpdate }: Props = $props();

  let cw = $derived(screen.canvasWidth ?? 1280);
  let ch = $derived(screen.canvasHeight ?? 720);
  let pack = $derived(screen.packMode ?? "none");
  let cMode = $derived<ScreenContentMode>(screen.contentMode ?? "full");

  function ratioKey(): string {
    if (cw === 1280 && ch === 720) return "16:9";
    if (cw === 1680 && ch === 720) return "21:9";
    if (cw === 2560 && ch === 720) return "32:9";
    if (cw === 3840 && ch === 720) return "48:9";
    if (cw === 720 && ch === 1280) return "9:16";
    return "custom";
  }

  function applyRatio(key: string) {
    if (key === "16:9") onUpdate({ canvasWidth: 1280, canvasHeight: 720 });
    else if (key === "21:9") onUpdate({ canvasWidth: 1680, canvasHeight: 720 });
    else if (key === "32:9") onUpdate({ canvasWidth: 2560, canvasHeight: 720 });
    else if (key === "48:9") onUpdate({ canvasWidth: 3840, canvasHeight: 720 });
    else if (key === "9:16") onUpdate({ canvasWidth: 720, canvasHeight: 1280 });
  }

  function sliceKey(): string {
    if (pack === "strip3") return "pack-strip3";
    if (pack === "quad4") return "pack-quad4";
    const s = screen.sliceRegion;
    if (!s) return "full";
    if (Math.abs(s.wPct - 50) < 0.5 && s.xPct < 1) return "split2-l";
    if (Math.abs(s.wPct - 50) < 0.5 && Math.abs(s.xPct - 50) < 1) return "split2-r";
    if (Math.abs(s.wPct - 33.33) < 0.5 && s.xPct < 1) return "split3-l";
    if (Math.abs(s.wPct - 33.33) < 0.5 && Math.abs(s.xPct - 33.33) < 1) return "split3-c";
    if (Math.abs(s.wPct - 33.33) < 0.5 && Math.abs(s.xPct - 66.67) < 1) return "split3-r";
    return "custom";
  }

  function applySlicePreset(k: string) {
    const mk = (xPct: number, wPct: number): SliceRegion => ({ xPct, yPct: 0, wPct, hPct: 100 });
    if (k === "full") onUpdate({ packMode: "none", sliceRegion: null });
    else if (k === "split2-l") onUpdate({ packMode: "none", sliceRegion: mk(0, 50) });
    else if (k === "split2-r") onUpdate({ packMode: "none", sliceRegion: mk(50, 50) });
    else if (k === "split3-l") onUpdate({ packMode: "none", sliceRegion: mk(0, 33.3333) });
    else if (k === "split3-c") onUpdate({ packMode: "none", sliceRegion: mk(33.3333, 33.3333) });
    else if (k === "split3-r") onUpdate({ packMode: "none", sliceRegion: mk(66.6667, 33.3333) });
    else if (k === "pack-strip3") onUpdate({ packMode: "strip3", sliceRegion: null });
    else if (k === "pack-quad4") onUpdate({ packMode: "quad4", sliceRegion: null });
  }
</script>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">Canvas Aspect / Size</div>
    <div class="stg-sub">Non-16:9 ultrawide videotron or vertical LED</div>
  </div>
  <div class="vid-ctrl">
    <select class="stg-select" value={ratioKey()} onchange={(e) => applyRatio(e.currentTarget.value)}>
      <option value="16:9">16:9 Standard (1280×720)</option>
      <option value="21:9">21:9 Ultrawide (1680×720)</option>
      <option value="32:9">32:9 Dual-HDMI (2560×720)</option>
      <option value="48:9">48:9 Triple-HDMI (3840×720)</option>
      <option value="9:16">9:16 Vertical Banner (720×1280)</option>
      <option value="custom">Custom ({cw}×{ch})</option>
    </select>
    <div class="wh-row">
      <input type="number" min="320" max="7680" step="10" value={cw} onchange={(e) => onUpdate({ canvasWidth: Math.max(320, Number(e.currentTarget.value) || 1280) })} />
      <span>×</span>
      <input type="number" min="240" max="4320" step="10" value={ch} onchange={(e) => onUpdate({ canvasHeight: Math.max(240, Number(e.currentTarget.value) || 720) })} />
    </div>
  </div>
</div>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">HDMI Slice / VGA Packing</div>
    <div class="stg-sub">Span 1 canvas across 2–3 HDMI or pack into 1 VGA port</div>
  </div>
  <select class="stg-select" value={sliceKey()} onchange={(e) => applySlicePreset(e.currentTarget.value)}>
    <option value="full">Full Canvas (No Slice)</option>
    <option value="split3-l">3-HDMI Split: Left (0–33%)</option>
    <option value="split3-c">3-HDMI Split: Center (33–67%)</option>
    <option value="split3-r">3-HDMI Split: Right (67–100%)</option>
    <option value="split2-l">2-HDMI Split: Left (0–50%)</option>
    <option value="split2-r">2-HDMI Split: Right (50–100%)</option>
    <option value="pack-strip3">VGA Limited: Pack 3 Strips (1 Port)</option>
    <option value="pack-quad4">VGA Limited: Pack 2×2 Quad (1 Port 4K)</option>
  </select>
</div>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">Content Zone Filter</div>
    <div class="stg-sub">Separate lyrics wings vs center presentation</div>
  </div>
  <select class="stg-select" value={cMode} onchange={(e) => onUpdate({ contentMode: e.currentTarget.value as ScreenContentMode })}>
    <option value="full">Full (All Layers)</option>
    <option value="lyricsBg">Lyrics + Background Only</option>
    <option value="mediaOnly">Decks / Media Only</option>
    <option value="bgOnly">Background Only</option>
  </select>
</div>

<style>
  .vid-ctrl { display: flex; flex-direction: column; align-items: flex-end; gap: 5px; }
  .wh-row { display: flex; align-items: center; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .wh-row input { width: 64px; height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; text-align: center; }
</style>
