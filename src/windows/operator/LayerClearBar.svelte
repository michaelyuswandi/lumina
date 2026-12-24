<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { api } from "../../lib/ipc";
  import type { ProjectionSnapshot } from "../../lib/types";

  interface Props {
    snapshot: ProjectionSnapshot;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
  }

  let { snapshot, onSnapshot }: Props = $props();

  let isClearText = $derived(Boolean(snapshot.textCleared || snapshot.overrideMode === "clearText"));
  let hasSlide = $derived(snapshot.overrideMode === "live" && !isClearText && Boolean(snapshot.live.item));
  let hasBg = $derived(Boolean(snapshot.globalBgMediaId || snapshot.globalBgPreset));
  let hasProps = $derived((snapshot.activeProps?.length ?? 0) > 0);
  let hasAudio = $derived(Boolean(snapshot.audioDeck?.playing));

  async function clearSlide() {
    await api.setTextCleared(!isClearText).catch(() => {});
  }

  async function clearBg() {
    try {
      let snap = await api.setBackgroundMedia(null, null, null);
      snap = await api.setBackgroundPreset(null, null, null);
      onSnapshot?.(snap);
    } catch {}
  }

  async function clearProps() {
    try {
      const snap = await invoke<ProjectionSnapshot>("clear_all_props");
      onSnapshot?.(snap);
    } catch {}
  }

  async function clearAudio() {
    await api.controlAudio({ playing: false, triggerFadeOut: true }).catch(() => {});
  }

  async function clearAll() {
    await api.setOverrideMode("blackout").catch(() => {});
    if (hasProps) await clearProps();
    if (hasAudio) await clearAudio();
  }
</script>

<div class="clear-bar" role="group" aria-label="Independent Layer Clear Controls">
  <button
    class="clr-btn all"
    class:active={snapshot.overrideMode === "blackout"}
    title="Clear All (Blackout + Props + Audio)"
    onclick={() => void clearAll()}
  >
    Clear All
  </button>
  <button
    class="clr-btn"
    class:lit={hasSlide}
    class:cleared={isClearText}
    title="Clear Slide / Motion Lyric (Background tetap jalan • F2)"
    onclick={() => void clearSlide()}
  >
    <span class="dot" class:on={hasSlide}></span>Slide
  </button>
  <button
    class="clr-btn"
    class:lit={hasBg}
    disabled={!hasBg}
    title="Clear Global Motion Background"
    onclick={() => void clearBg()}
  >
    <span class="dot" class:on={hasBg}></span>BG
  </button>
  <button
    class="clr-btn"
    class:lit={hasProps}
    disabled={!hasProps}
    title="Clear Active Overlay Props"
    onclick={() => void clearProps()}
  >
    <span class="dot" class:on={hasProps}></span>Props
  </button>
  <button
    class="clr-btn"
    class:lit={hasAudio}
    disabled={!hasAudio}
    title="Fade Out & Stop Audio Deck"
    onclick={() => void clearAudio()}
  >
    <span class="dot" class:on={hasAudio}></span>Audio
  </button>
</div>

<style>
  .clear-bar {
    display: grid;
    grid-template-columns: 1.2fr repeat(4, 1fr);
    gap: 4px;
  }
  .clr-btn {
    height: 22px;
    padding: 0 5px;
    border: 1px solid var(--border-hairline);
    border-radius: 5px;
    background: var(--bg-well);
    color: var(--text-secondary);
    font-size: 10px;
    font-weight: 600;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    cursor: pointer;
    white-space: nowrap;
  }
  .clr-btn:hover:not(:disabled) {
    border-color: var(--border-strong);
    color: var(--text-primary);
    background: var(--bg-control-hover);
  }
  .clr-btn:disabled {
    opacity: 0.42;
    cursor: default;
  }
  .clr-btn.all {
    border-color: rgba(239, 68, 68, 0.42);
    background: rgba(239, 68, 68, 0.14);
    color: #fca5a5;
  }
  .clr-btn.all:hover,
  .clr-btn.all.active {
    background: rgba(239, 68, 68, 0.28);
    border-color: #ef4444;
    color: #fff;
  }
  .clr-btn.cleared {
    border-color: rgba(245, 158, 11, 0.55);
    background: rgba(245, 158, 11, 0.16);
    color: #fde68a;
  }
  .dot {
    width: 5px;
    height: 5px;
    border-radius: 50%;
    background: #475569;
  }
  .dot.on {
    background: #22c55e;
    box-shadow: 0 0 5px #22c55e;
  }
</style>
