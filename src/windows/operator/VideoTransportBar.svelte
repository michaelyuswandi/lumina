<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { formatTimecode, parseTimecode } from "../../lib/timecode";
  import type { AudioTrackMeta, VideoTransport } from "../../lib/types";
  import AudioIcon from "./AudioIcon.svelte";
  import VideoBookmarkStrip from "./VideoBookmarkStrip.svelte";

  interface Props {
    transport: VideoTransport;
    curTime: number;
    durTime: number;
    meta?: AudioTrackMeta;
    luxoraEnabled?: boolean;
    dramaSync?: boolean;
    compact?: boolean;
    onToggleDramaSync?: () => void;
    onControlVideo: (opts: {
      playing?: boolean;
      looping?: boolean;
      muted?: boolean;
      volume?: number;
      seekSeconds?: number;
      playbackRate?: number;
    }) => void;
  }

  let {
    transport, curTime, durTime, meta = undefined,
    luxoraEnabled = false, dramaSync = false, compact = false,
    onToggleDramaSync, onControlVideo,
  }: Props = $props();

  const speeds = [0.25, 0.5, 0.75, 1, 1.25, 1.5, 2];
  const zoomLevels = [1, 2, 4, 8];

  let zoom = $state(1);
  let editingTc = $state(false);
  let tcDraft = $state("");

  function jump(dir: -1 | 1, e: MouseEvent) {
    const step = e.altKey ? 0.1 : e.shiftKey ? 1 : 5;
    const maxSec = durTime > 0 ? durTime : Number.MAX_SAFE_INTEGER;
    const target = Math.max(0, Math.min(maxSec, curTime + dir * step));
    onControlVideo({ seekSeconds: target });
  }

  function startEditTc(e: FocusEvent & { currentTarget: HTMLInputElement }) {
    editingTc = true;
    tcDraft = formatTimecode(curTime, true);
    queueMicrotask(() => e.currentTarget.select());
  }

  function commitTc() {
    if (!editingTc) return;
    editingTc = false;
    const parsed = parseTimecode(tcDraft, durTime > 0 ? durTime : undefined);
    if (parsed !== null) onControlVideo({ seekSeconds: parsed });
  }

  function onTcKeydown(e: KeyboardEvent) {
    if (e.key === "Enter") { e.preventDefault(); commitTc(); (e.currentTarget as HTMLInputElement).blur(); }
    else if (e.key === "Escape") { editingTc = false; (e.currentTarget as HTMLInputElement).blur(); }
  }

  let winSpan = $derived(durTime > 0 ? durTime / zoom : 100);
  let winMin = $derived.by(() => {
    if (durTime <= 0 || zoom <= 1) return 0;
    const half = winSpan / 2;
    return Math.max(0, Math.min(durTime - winSpan, curTime - half));
  });
  let winMax = $derived(durTime > 0 ? Math.min(durTime, winMin + winSpan) : 100);
  let toPct = (sec: number) => (winSpan > 0 ? ((sec - winMin) / winSpan) * 100 : 0);

  let trimInSec = $derived(meta?.trimStartSec ?? 0);
  let trimOutSec = $derived(meta?.trimEndSec && meta.trimEndSec > 0 ? meta.trimEndSec : durTime);
  let trimLeftPct = $derived(Math.max(0, Math.min(100, toPct(trimInSec))));
  let trimRightPct = $derived(Math.max(0, Math.min(100, toPct(trimOutSec))));
</script>

<div class="vtb" class:compact>
  <div class="seek-row">
    <button
      type="button"
      class="btn-mini icon-step"
      title="Backward 5s (Shift: 1s · Alt: 0.1s)"
      aria-label="Backward"
      onclick={(e) => jump(-1, e)}
    >
      <Icon name="chevron-left" size={12} />
    </button>

    <div class="seek-wrap">
      {#if durTime > 0 && (trimInSec > 0 || (meta?.trimEndSec ?? 0) > 0)}
        <div
          class="trim-range"
          style:left="{trimLeftPct}%"
          style:width="{Math.max(0, trimRightPct - trimLeftPct)}%"
        ></div>
      {/if}
      {#each meta?.cueMarkers ?? [] as mk (mk.id)}
        {@const pct = toPct(mk.timeSec)}
        {#if durTime > 0 && pct >= 0 && pct <= 100}
          <button
            type="button"
            class="cue-pip"
            style:left="{pct}%"
            style:background={mk.color}
            title="Bookmark: {mk.label} ({formatTimecode(mk.timeSec, true)})"
            onclick={() => onControlVideo({ seekSeconds: mk.timeSec })}
          ></button>
        {/if}
      {/each}
      <input
        class="seek-bar"
        type="range"
        min={winMin}
        max={winMax}
        step="0.05"
        value={Math.max(winMin, Math.min(winMax, curTime))}
        disabled={durTime <= 0}
        oninput={(e) => onControlVideo({ seekSeconds: Number(e.currentTarget.value) })}
      />
    </div>

    <button
      type="button"
      class="btn-mini icon-step"
      title="Forward 5s (Shift: 1s · Alt: 0.1s)"
      aria-label="Forward"
      onclick={(e) => jump(1, e)}
    >
      <Icon name="chevron-right" size={12} />
    </button>

    <div class="tc-wrap" title="Click to type exact timestamp (MM:SS.t or HH:MM:SS)">
      <input
        class="tc-input tabular"
        type="text"
        aria-label="Seek timestamp"
        value={editingTc ? tcDraft : formatTimecode(curTime, true)}
        onfocus={startEditTc}
        oninput={(e) => (tcDraft = e.currentTarget.value)}
        onblur={commitTc}
        onkeydown={onTcKeydown}
      />
      <span class="tc-sep">/</span>
      <span class="tc-dur tabular">{formatTimecode(durTime)}</span>
    </div>
  </div>

  <div class="ctrl-row">
    <div class="btn-group">
      <button
        type="button"
        class="btn btn-compact icon-btn play-btn"
        class:playing={transport.playing}
        title={transport.playing ? "Pause" : "Play"}
        aria-label={transport.playing ? "Pause" : "Play"}
        onclick={() => onControlVideo({ playing: !transport.playing })}
      >
        <AudioIcon name={transport.playing ? "pause" : "play"} size={12} />
      </button>
      <button
        type="button"
        class="btn btn-compact icon-btn"
        title="Stop and reset to start"
        aria-label="Stop"
        onclick={() => onControlVideo({ playing: false, seekSeconds: meta?.trimStartSec ?? 0 })}
      >
        <AudioIcon name="stop" size={12} />
      </button>
      <button
        type="button"
        class="btn btn-compact icon-btn"
        class:active-chip={transport.looping}
        title={transport.looping ? "Loop: On" : "Loop: Off"}
        aria-label="Toggle Loop"
        aria-pressed={transport.looping}
        onclick={() => onControlVideo({ looping: !transport.looping })}
      >
        <AudioIcon name="repeat" size={12} />
      </button>
      <select
        class="speed-select tabular"
        title="Slider Zoom for precise scrubbing"
        aria-label="Slider Zoom"
        value={String(zoom)}
        onchange={(e) => (zoom = Number(e.currentTarget.value))}
      >
        {#each zoomLevels as z (z)}
          <option value={String(z)}>{z}×</option>
        {/each}
      </select>
      {#if luxoraEnabled && onToggleDramaSync}
        <button
          type="button"
          class="btn btn-compact icon-btn"
          class:active-chip={dramaSync}
          title="Timeline Sync: Stream video timecode to Luxora Timeline"
          aria-label="Toggle Timeline Sync"
          aria-pressed={dramaSync}
          onclick={onToggleDramaSync}
        >
          <Icon name="lightbulb" size={12} />
        </button>
      {/if}
    </div>

    <div class="btn-group">
      <select
        class="speed-select tabular"
        title="Playback Speed"
        value={String(transport.playbackRate)}
        onchange={(e) => onControlVideo({ playbackRate: Number(e.currentTarget.value) })}
      >
        {#each speeds as spd (spd)}
          <option value={String(spd)}>{spd}x</option>
        {/each}
      </select>

      <button
        type="button"
        class="btn btn-compact icon-btn"
        class:active-mute={transport.muted}
        title={transport.muted ? "Unmute Video Audio" : "Mute Video Audio"}
        aria-label={transport.muted ? "Unmute" : "Mute"}
        aria-pressed={transport.muted}
        onclick={() => onControlVideo({ muted: !transport.muted })}
      >
        <AudioIcon name={transport.muted ? "muted" : "volume"} size={12} />
      </button>

      <input
        class="vol-slider"
        type="range"
        min="0"
        max="1"
        step="0.02"
        value={transport.muted ? 0 : transport.volume}
        title="Volume"
        oninput={(e) =>
          onControlVideo({ volume: Number(e.currentTarget.value), muted: false })}
      />
      <span class="vol-pct tabular">
        {transport.muted ? "0%" : `${Math.round(transport.volume * 100)}%`}
      </span>
    </div>
  </div>

  <VideoBookmarkStrip
    markers={meta?.cueMarkers ?? []}
    {curTime}
    onJump={(sec) => onControlVideo({ seekSeconds: sec })}
  />
</div>

<style>
  .vtb { display: flex; flex-direction: column; gap: 6px; }
  .seek-row { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .btn-mini {
    height: 22px; padding: 0 5px; border: 1px solid var(--border-strong); border-radius: 4px;
    background: var(--bg-well); color: var(--text-secondary); font-size: 10px; font-weight: 600;
    cursor: pointer; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center;
  }
  .icon-step { width: 22px; padding: 0; }
  .btn-mini:hover { background: var(--bg-control-hover); color: var(--text-primary); }
  .seek-wrap { position: relative; flex: 1; min-width: 0; display: flex; align-items: center; }
  .trim-range { position: absolute; height: 3px; background: rgba(34, 197, 94, 0.55); pointer-events: none; border-radius: 2px; }
  .cue-pip { position: absolute; top: -4px; width: 6px; height: 6px; border-radius: 50%; border: 1px solid #0b0d12; padding: 0; cursor: pointer; z-index: 3; transform: translateX(-50%); }
  .seek-bar { width: 100%; min-width: 0; accent-color: var(--accent-live); position: relative; z-index: 1; }
  .tc-wrap { display: inline-flex; align-items: center; gap: 3px; flex-shrink: 0; font-family: var(--font-mono); font-size: 10px; color: var(--text-secondary); }
  .tc-input {
    width: 56px; height: 20px; padding: 0 4px; border: 1px solid var(--border-hairline); border-radius: 4px;
    background: var(--bg-well); color: var(--text-primary); font-family: var(--font-mono); font-size: 10px;
    text-align: center; outline: none;
  }
  .tc-input:focus { border-color: var(--accent-preview); background: var(--bg-panel); }
  .tc-sep { color: var(--text-muted); }
  .tc-dur { color: var(--text-secondary); }
  .ctrl-row { display: flex; align-items: center; justify-content: space-between; gap: 6px; flex-wrap: wrap; }
  .btn-group { display: flex; align-items: center; gap: 4px; min-width: 0; }
  .icon-btn { width: 24px; padding: 0; }
  .play-btn.playing { border-color: var(--badge-green-border); background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .active-chip { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .active-mute { border-color: var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); }
  .speed-select {
    height: 22px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 4px;
    background: var(--bg-well); color: var(--text-primary); font-size: 10.5px; outline: none;
  }
  .vol-slider { width: 52px; accent-color: var(--accent-preview); }
  .vol-pct { font-size: 10px; color: var(--text-secondary); width: 28px; text-align: right; }
</style>
