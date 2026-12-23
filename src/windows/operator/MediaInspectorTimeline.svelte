<script lang="ts">
  import { detectWaveformTarget, type DragMode } from "../../lib/mediaInspectorHelpers";
  import { drawWaveformCanvas, fmtSec } from "../../lib/waveformDraw";
  import type { AudioCueMarker } from "../../lib/types";

  interface Props {
    mediaKind: "video" | "audio";
    showTrimFields: boolean;
    duration: number;
    effectiveCurrentTime: number;
    canJump: boolean;
    peaks: number[] | null;
    loadErr: string | null;
    markers: AudioCueMarker[];
    trimIn: number;
    trimOut: number;
    fadeInMs: number;
    fadeOutMs: number;
    playbackRate: number;
    onSeek: (sec: number, autoPlay?: boolean) => void;
  }

  let {
    mediaKind,
    showTrimFields,
    duration,
    effectiveCurrentTime,
    canJump,
    peaks,
    loadErr,
    markers,
    trimIn = $bindable(),
    trimOut = $bindable(),
    fadeInMs = $bindable(),
    fadeOutMs = $bindable(),
    playbackRate = $bindable(),
    onSeek,
  }: Props = $props();

  let dragMode = $state<DragMode>("auto");
  let activeDragKind = $state<Exclude<DragMode, "auto"> | null>(null);
  let waveZoom = $state(1);
  let canvasEl = $state<HTMLCanvasElement | null>(null);

  $effect(() => {
    const canvas = canvasEl;
    if (!canvas) return;
    drawWaveformCanvas(canvas, { duration, trimIn, trimOut, fadeInMs, fadeOutMs, peaks, markers, canJump, effectiveCurrentTime });
  });

  function applyCanvasPointer(e: PointerEvent, kind: Exclude<DragMode, "auto">) {
    if (!canvasEl || duration <= 0) return;
    const rect = canvasEl.getBoundingClientRect();
    const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const sec = Number((ratio * duration).toFixed(1));
    const effOut = trimOut > 0 ? trimOut : duration;
    if (kind === "in") {
      trimIn = Math.min(sec, Math.max(0, effOut - 0.5));
    } else if (kind === "out") {
      trimOut = Math.max(trimIn + 0.5, Math.min(duration, sec));
    } else if (kind === "fadeIn") {
      fadeInMs = Math.min(10000, Math.max(0, Math.round(Math.max(0, Math.min(10, sec - trimIn)) * 1000)));
    } else if (kind === "fadeOut") {
      fadeOutMs = Math.min(10000, Math.max(0, Math.round(Math.max(0, Math.min(10, effOut - sec)) * 1000)));
    } else {
      onSeek(sec);
    }
  }
</script>

<div class="wave-tools">
  <div class="seg">
    {#each [
      ["auto", "Auto"],
      ["in", `In (${fmtSec(trimIn)})`],
      ["out", `Out (${fmtSec(trimOut > 0 ? trimOut : duration)})`],
      ["fadeIn", "Fade In"],
      ["fadeOut", "Fade Out"],
      ["scrub", "Scrub"],
    ] as [mode, lbl] (mode)}
      <button
        class="seg-btn"
        class:in={mode === "in"}
        class:out={mode === "out"}
        class:on={dragMode === mode}
        onclick={() => (dragMode = mode as DragMode)}
      >{lbl}</button>
    {/each}
  </div>
  {#if canJump}
    <button class="mini-btn" onclick={() => onSeek(trimIn, mediaKind === "video")}>Test In</button>
    <button class="mini-btn" onclick={() => onSeek(Math.max(trimIn, (trimOut > 0 ? trimOut : duration) - 3), mediaKind === "video")}>Test Out</button>
  {/if}
</div>

<div class="wave-scroll">
  <div class="wave-wrap" style:width="{waveZoom * 100}%">
    <canvas
      bind:this={canvasEl}
      width={Math.round(520 * waveZoom)}
      height="82"
      class="wave-canvas"
      onpointerdown={(e) => {
        const kind = detectWaveformTarget(e, canvasEl, dragMode, duration, trimIn, trimOut, fadeInMs, fadeOutMs, markers, (sec) => onSeek(sec));
        activeDragKind = kind;
        (e.currentTarget as HTMLCanvasElement).setPointerCapture(e.pointerId);
        applyCanvasPointer(e, kind);
      }}
      onpointermove={(e) => { if (activeDragKind) applyCanvasPointer(e, activeDragKind); }}
      onpointerup={() => (activeDragKind = null)}
      onpointercancel={() => (activeDragKind = null)}
    ></canvas>
    {#if !peaks && !loadErr}<span class="wave-msg">Analyzing waveform…</span>{/if}
    {#if loadErr && duration <= 0}<span class="wave-msg err">Waveform unavailable: {loadErr}</span>{/if}
  </div>
</div>

<div class="zoom-row">
  <span class="z-lbl">Zoom:</span>
  {#each [1, 2, 4, 8] as z (z)}
    <button class="z-btn" class:on={waveZoom === z} onclick={() => (waveZoom = z)}>{z}×</button>
  {/each}
  <span class="z-hint">Auto: drag garis In/Out/Fade, klik flag bookmark, klik area lain untuk scrub</span>
</div>

{#if showTrimFields}
  <div class="grid-2">
    <label class="fld">
      <span class="lbl-in">In Point (sec) — {fmtSec(trimIn)}</span>
      <div class="row-in">
        <input class="num tabular" type="number" min="0" step="0.5" max={duration || 3600} bind:value={trimIn} />
        {#if canJump}<button class="mini-btn" onclick={() => (trimIn = Number(effectiveCurrentTime.toFixed(1)))}>Now</button>{/if}
      </div>
    </label>
    <label class="fld">
      <span class="lbl-out">Out Point (sec) — {fmtSec(trimOut > 0 ? trimOut : duration)}</span>
      <div class="row-in">
        <input class="num tabular" type="number" min="0" step="0.5" max={duration || 3600} bind:value={trimOut} />
        {#if canJump}<button class="mini-btn" onclick={() => (trimOut = Number(effectiveCurrentTime.toFixed(1)))}>Now</button>{/if}
      </div>
    </label>
    <label class="fld"><span>Fade In (ms)</span><input class="num tabular" type="number" min="0" max="10000" step="250" bind:value={fadeInMs} /></label>
    <label class="fld"><span>Fade Out (ms)</span><input class="num tabular" type="number" min="0" max="10000" step="250" bind:value={fadeOutMs} /></label>
    {#if mediaKind === "video"}
      <label class="fld span-2">
        <span>Play Rate ({Math.round(playbackRate * 100)}% / {playbackRate.toFixed(2)}×)</span>
        <input type="range" min="0.2" max="2" step="0.05" bind:value={playbackRate} />
      </label>
    {/if}
  </div>
{/if}

<style>
  .wave-tools { display: flex; align-items: center; gap: 5px; padding: 8px 12px 0; }
  .seg { display: flex; flex: 1; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .seg-btn { flex: 1; border: none; background: transparent; color: var(--text-secondary); font-size: 10px; padding: 4px 4px; cursor: pointer; font-family: var(--font-mono); white-space: nowrap; }
  .seg-btn.on { background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-weight: 600; }
  .seg-btn.in.on { background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .seg-btn.out.on { background: var(--badge-amber-bg); color: var(--badge-amber-fg); }

  .wave-scroll { margin: 8px 12px 4px; border: 1px solid var(--border-strong); border-radius: 5px; overflow-x: auto; background: #0e1015; }
  .wave-wrap { position: relative; height: 82px; cursor: ew-resize; }
  .wave-canvas { width: 100%; height: 100%; display: block; }
  .wave-msg { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; font-size: 11px; color: #94a3b8; pointer-events: none; padding: 0 8px; text-align: center; }
  .wave-msg.err { color: #fda4af; }

  .zoom-row { display: flex; align-items: center; gap: 4px; padding: 0 12px 6px; }
  .z-lbl { font-size: 10px; color: var(--text-muted); }
  .z-btn { border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-secondary); font-size: 10px; border-radius: 3px; padding: 1px 6px; cursor: pointer; }
  .z-btn.on { border-color: var(--badge-blue-border); color: var(--badge-blue-fg); background: var(--badge-blue-bg); }
  .z-hint { margin-left: auto; font-size: 9.5px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .grid-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 10px; padding: 8px 12px; }
  .fld { display: flex; flex-direction: column; gap: 4px; font-size: 10.5px; color: var(--text-secondary); }
  .fld input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .span-2 { grid-column: span 2; }
  .lbl-in { color: var(--badge-green-fg); } .lbl-out { color: var(--badge-amber-fg); }
  .row-in { display: flex; gap: 4px; }
  .num { width: 100%; min-width: 0; height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; font-family: var(--font-mono); }
  .mini-btn { border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-primary); border-radius: 4px; height: 24px; padding: 0 8px; font-size: 10.5px; cursor: pointer; flex-shrink: 0; }
</style>
