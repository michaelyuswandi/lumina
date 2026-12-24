<script lang="ts">
  import { onMount } from "svelte";
  import type { AudioTrackMeta, OverrideMode, VideoTransport } from "../../lib/types";

  interface Props {
    transport: VideoTransport;
    overrideMode: OverrideMode;
    meta?: AudioTrackMeta;
    disabled: boolean;
    onAct: (payload: Record<string, unknown>, msg?: string) => void;
  }

  let { transport, overrideMode, meta = undefined, disabled, onAct }: Props = $props();
  let nowMs = $state(Date.now());
  let scrubbing = $state(false);
  let scrubValue = $state(0);

  onMount(() => {
    const id = setInterval(() => { nowMs = Date.now(); }, 500);
    return () => clearInterval(id);
  });

  let duration = $derived(transport.durationSeconds ?? 0);
  let estimatedPos = $derived.by(() => {
    const base = transport.positionUpdatedMs ? (transport.positionSeconds ?? 0) : (transport.seekSeconds ?? 0);
    if (!transport.playing || (overrideMode !== "live" && overrideMode !== "clearText") || !transport.positionUpdatedMs) return Math.max(0, base);
    const elapsed = Math.max(0, (nowMs - transport.positionUpdatedMs) / 1000);
    const adv = base + elapsed * (transport.playbackRate || 1);
    return duration > 0.1 ? Math.min(duration, Math.max(0, adv)) : Math.max(0, adv);
  });
  let shownPos = $derived(scrubbing ? scrubValue : estimatedPos);

  function fmt(sec: number): string {
    if (!Number.isFinite(sec) || sec <= 0) return "00:00";
    const s = Math.floor(sec);
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const rem = s % 60;
    return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}` : `${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
  }
</script>

<div class="rm-vid">
  <div class="vid-top">
    <span class="vid-lbl">VIDEO</span>
    <span class="vid-state">{transport.playing && (overrideMode === "live" || overrideMode === "clearText") ? "PLAYING" : "PAUSED"}</span>
    <span class="vid-time tabular">{fmt(shownPos)}{duration > 0 ? ` / ${fmt(duration)}` : ""}</span>
  </div>

  {#if duration > 0}
    <div class="scrub-wrap">
      <input
        class="scrub"
        type="range"
        min="0"
        max={duration}
        step="0.5"
        value={shownPos}
        {disabled}
        oninput={(e) => { scrubbing = true; scrubValue = Number(e.currentTarget.value); }}
        onchange={(e) => { scrubbing = false; onAct({ type: "controlVideo", seekSeconds: Number(e.currentTarget.value) }); }}
      />
    </div>
  {/if}

  {#if (meta?.cueMarkers?.length ?? 0) > 0}
    <div class="cue-row">
      {#each meta?.cueMarkers ?? [] as mk (mk.id)}
        <button class="cue-btn" {disabled} onclick={() => onAct({ type: "controlVideo", seekSeconds: mk.timeSec }, mk.label)}>
          <span class="c-dot" style:background={mk.color}></span>{mk.label} ({fmt(mk.timeSec)})
        </button>
      {/each}
    </div>
  {/if}

  <div class="seek-btns">
    <button class="v-btn" {disabled} onclick={() => onAct({ type: "controlVideo", seekSeconds: meta?.trimStartSec ?? 0 }, "Restart")}>↺ 0:00</button>
    <button class="v-btn tabular" {disabled} onclick={() => onAct({ type: "controlVideo", seekDelta: -15 })}>-15s</button>
    <button class="v-btn tabular" {disabled} onclick={() => onAct({ type: "controlVideo", seekDelta: -5 })}>-5s</button>
    <button class="v-btn primary" {disabled} onclick={() => onAct({ type: "controlVideo", playing: !transport.playing })}>
      {transport.playing ? "⏸ Pause" : "▶ Play"}
    </button>
    <button class="v-btn tabular" {disabled} onclick={() => onAct({ type: "controlVideo", seekDelta: 5 })}>+5s</button>
    <button class="v-btn tabular" {disabled} onclick={() => onAct({ type: "controlVideo", seekDelta: 15 })}>+15s</button>
    <button class="v-btn tabular" {disabled} onclick={() => onAct({ type: "controlVideo", seekDelta: 30 })}>+30s</button>
  </div>

  <div class="vid-btm">
    <button class="v-chip" class:on={transport.muted} {disabled} onclick={() => onAct({ type: "controlVideo", muted: !transport.muted })}>
      {transport.muted ? "🔇 Muted" : "🔊 Sound"}
    </button>
    <button class="v-chip" class:on={transport.looping} {disabled} onclick={() => onAct({ type: "controlVideo", looping: !transport.looping })}>
      Loop
    </button>
    <select
      class="v-sel tabular"
      {disabled}
      value={String(transport.playbackRate || 1)}
      onchange={(e) => onAct({ type: "controlVideo", playbackRate: Number(e.currentTarget.value) })}
    >
      {#each [0.5, 0.75, 1, 1.25, 1.5, 2] as spd (spd)}
        <option value={String(spd)}>{spd}x</option>
      {/each}
    </select>
    <label class="v-vol">
      <span>Vol</span>
      <input type="range" min="0" max="1" step="0.05" value={transport.volume} {disabled} oninput={(e) => onAct({ type: "controlVideo", volume: Number(e.currentTarget.value) })} />
    </label>
  </div>
</div>

<style>
  .rm-vid { display: flex; flex-direction: column; gap: 8px; padding: 10px 12px; border: 1px solid #262b36; border-radius: 10px; background: #141820; }
  .vid-top { display: flex; align-items: center; gap: 8px; }
  .vid-lbl { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: rgba(229, 72, 77, 0.22); color: #fda4af; }
  .vid-state { font-size: 11px; font-weight: 700; color: #cbd5e1; }
  .vid-time { margin-left: auto; font-size: 12px; color: #94a3b8; }
  .scrub-wrap { display: flex; align-items: center; padding: 2px 0; }
  .scrub { width: 100%; height: 6px; accent-color: #3b82f6; }
  .cue-row { display: flex; gap: 6px; flex-wrap: wrap; }
  .cue-btn { display: inline-flex; align-items: center; gap: 5px; height: 26px; padding: 0 8px; border-radius: 6px; border: 1px solid #334155; background: #0f172a; color: #e2e8f0; font-size: 11px; font-weight: 600; cursor: pointer; }
  .c-dot { width: 7px; height: 7px; border-radius: 50%; }
  .seek-btns { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 4px; }
  .v-btn { height: 34px; padding: 0 2px; border-radius: 7px; border: 1px solid #334155; background: #1e293b; color: #f8fafc; font-size: 11px; font-weight: 700; cursor: pointer; }
  .v-btn.primary { background: #2563eb; border-color: #3b82f6; grid-column: span 1; }
  .v-btn:disabled, .v-chip:disabled { opacity: 0.4; cursor: not-allowed; }
  .vid-btm { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .v-chip { height: 30px; padding: 0 9px; border-radius: 6px; border: 1px solid #334155; background: #0f172a; color: #cbd5e1; font-size: 11.5px; font-weight: 600; cursor: pointer; }
  .v-chip.on { border-color: #3b82f6; background: rgba(59, 130, 246, 0.22); color: #dbeafe; }
  .v-sel { height: 30px; padding: 0 6px; border-radius: 6px; border: 1px solid #334155; background: #0f172a; color: #e2e8f0; font-size: 11.5px; font-weight: 600; }
  .v-vol { flex: 1; min-width: 100px; display: flex; align-items: center; gap: 6px; font-size: 11px; color: #94a3b8; }
  .v-vol input { flex: 1; accent-color: #3b82f6; }
</style>
