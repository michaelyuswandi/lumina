<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { AudioTrackMeta, VideoTransport } from "../../lib/types";
  import AudioIcon from "./AudioIcon.svelte";

  interface Props {
    transport: VideoTransport;
    curTime: number;
    durTime: number;
    meta?: AudioTrackMeta;
    luxoraEnabled?: boolean;
    dramaSync?: boolean;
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

  let { transport, curTime, durTime, meta = undefined, luxoraEnabled = false, dramaSync = false, onToggleDramaSync, onControlVideo }: Props = $props();

  const speeds = [0.25, 0.5, 0.75, 1, 1.25, 1.5, 2];

  function fmtTime(sec: number): string {
    if (!Number.isFinite(sec) || sec <= 0) return "00:00";
    const s = Math.floor(sec);
    const m = Math.floor(s / 60);
    return `${String(m).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
  }

  function jump(delta: number) {
    const maxSec = durTime > 0 ? durTime : Number.MAX_SAFE_INTEGER;
    const target = Math.max(0, Math.min(maxSec, curTime + delta));
    onControlVideo({ seekSeconds: target });
  }

  let trimInPct = $derived(durTime > 0 && meta?.trimStartSec ? Math.min(100, (meta.trimStartSec / durTime) * 100) : 0);
  let trimOutPct = $derived(durTime > 0 && meta?.trimEndSec ? Math.min(100, (meta.trimEndSec / durTime) * 100) : 100);
</script>

<div class="vtb">
  <div class="seek-row">
    <button class="btn-mini tabular" title="Back 10s" aria-label="Back 10 seconds" onclick={() => jump(-10)}>-10s</button>
    <div class="seek-wrap">
      {#if trimInPct > 0 || trimOutPct < 100}
        <div class="trim-range" style:left="{trimInPct}%" style:width="{Math.max(0, trimOutPct - trimInPct)}%"></div>
      {/if}
      {#each meta?.cueMarkers ?? [] as mk (mk.id)}
        {#if durTime > 0}
          <button
            type="button"
            class="cue-pip"
            style:left="{Math.min(100, (mk.timeSec / durTime) * 100)}%"
            style:background={mk.color}
            title="Bookmark: {mk.label} ({fmtTime(mk.timeSec)})"
            onclick={() => onControlVideo({ seekSeconds: mk.timeSec })}
          ></button>
        {/if}
      {/each}
      <input
        class="seek-bar"
        type="range"
        min="0"
        max={durTime > 0 ? durTime : 100}
        step="0.2"
        value={curTime}
        disabled={durTime <= 0}
        oninput={(e) => onControlVideo({ seekSeconds: Number(e.currentTarget.value) })}
      />
    </div>
    <button class="btn-mini tabular" title="Forward 10s" aria-label="Forward 10 seconds" onclick={() => jump(10)}>+10s</button>
    <span class="seek-time tabular">{fmtTime(curTime)} / {fmtTime(durTime)}</span>
  </div>

  <div class="ctrl-row">
    <div class="btn-group">
      <button
        class="btn btn-compact icon-btn play-btn"
        class:playing={transport.playing}
        title={transport.playing ? "Pause" : "Play"}
        aria-label={transport.playing ? "Pause" : "Play"}
        onclick={() => onControlVideo({ playing: !transport.playing })}
      >
        <AudioIcon name={transport.playing ? "pause" : "play"} size={12} />
      </button>
      <button
        class="btn btn-compact icon-btn"
        title="Stop and reset to start"
        aria-label="Stop"
        onclick={() => onControlVideo({ playing: false, seekSeconds: meta?.trimStartSec ?? 0 })}
      >
        <AudioIcon name="stop" size={12} />
      </button>
      <button
        class="btn btn-compact icon-btn"
        class:active-chip={transport.looping}
        title={transport.looping ? "Loop: On" : "Loop: Off"}
        aria-label="Toggle Loop"
        aria-pressed={transport.looping}
        onclick={() => onControlVideo({ looping: !transport.looping })}
      >
        <AudioIcon name="repeat" size={12} />
      </button>
      {#if luxoraEnabled && onToggleDramaSync}
        <button
          class="btn btn-compact icon-btn"
          class:active-chip={dramaSync}
          title="Drama Sync: Stream video timecode to Luxora Drama Timeline (/api/sync)"
          aria-label="Toggle Drama Sync"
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
        title="Playback Speed (synced to Output)"
        value={String(transport.playbackRate)}
        onchange={(e) => onControlVideo({ playbackRate: Number(e.currentTarget.value) })}
      >
        {#each speeds as spd (spd)}
          <option value={String(spd)}>{spd}x</option>
        {/each}
      </select>

      <button
        class="btn btn-compact icon-btn"
        class:active-mute={transport.muted}
        title={transport.muted ? "Unmute Output Video Audio" : "Mute Output Video Audio"}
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
        title="Output Volume"
        oninput={(e) =>
          onControlVideo({ volume: Number(e.currentTarget.value), muted: false })}
      />
      <span class="vol-pct tabular">
        {transport.muted ? "0%" : `${Math.round(transport.volume * 100)}%`}
      </span>
    </div>
  </div>
</div>

<style>
  .vtb { display: flex; flex-direction: column; gap: 6px; }
  .seek-row { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .btn-mini {
    height: 20px; padding: 0 5px; border: 1px solid var(--border-strong); border-radius: 4px;
    background: var(--bg-well); color: var(--text-secondary); font-size: 10px; font-weight: 600;
    cursor: pointer; flex-shrink: 0;
  }
  .btn-mini:hover { background: var(--bg-control-hover); color: var(--text-primary); }
  .seek-wrap { position: relative; flex: 1; min-width: 0; display: flex; align-items: center; }
  .trim-range { position: absolute; height: 3px; background: rgba(34, 197, 94, 0.55); pointer-events: none; border-radius: 2px; }
  .cue-pip { position: absolute; top: -4px; width: 6px; height: 6px; border-radius: 50%; border: 1px solid #0b0d12; padding: 0; cursor: pointer; z-index: 3; transform: translateX(-50%); }
  .seek-bar { width: 100%; min-width: 0; accent-color: var(--accent-live); position: relative; z-index: 1; }
  .seek-time { font-family: var(--font-mono); font-size: 10px; color: var(--text-secondary); flex-shrink: 0; }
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
