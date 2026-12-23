<script lang="ts">
  import type { AudioCueMarker } from "../../lib/types";
  import { formatTimecode } from "../../lib/timecode";

  interface Props {
    markers: AudioCueMarker[];
    curTime: number;
    onJump: (sec: number) => void;
  }

  let { markers, curTime, onJump }: Props = $props();

  const sorted = $derived([...markers].sort((a, b) => a.timeSec - b.timeSec));
  const activeId = $derived.by(() => {
    let cur: string | null = null;
    for (const m of sorted) {
      if (curTime + 0.2 >= m.timeSec) cur = m.id;
    }
    return cur;
  });
</script>

{#if sorted.length > 0}
  <div class="bm-strip" role="list" aria-label="Video bookmarks">
    {#each sorted as mk (mk.id)}
      <button
        type="button"
        class="bm-item"
        class:active={activeId === mk.id}
        style:--bm-c={mk.color}
        title="Jump to {mk.label} ({formatTimecode(mk.timeSec, true)})"
        onclick={() => onJump(mk.timeSec)}
      >
        <span class="bm-dot" style:background={mk.color}></span>
        <span class="bm-lbl">{mk.label}</span>
        <span class="bm-t tabular">{formatTimecode(mk.timeSec, true)}</span>
      </button>
    {/each}
  </div>
{/if}

<style>
  .bm-strip {
    display: flex; flex-wrap: wrap; gap: 4px;
    padding-top: 2px; border-top: 1px solid var(--border-subtle);
  }
  .bm-item {
    display: inline-flex; align-items: center; gap: 5px; max-width: 100%;
    height: 21px; padding: 0 7px; border-radius: 4px;
    border: 1px solid var(--border-strong); background: var(--bg-well);
    color: var(--text-secondary); font-size: 10.5px; cursor: pointer;
  }
  .bm-item:hover { color: var(--text-primary); border-color: var(--bm-c, var(--border-strong)); }
  .bm-item.active {
    border-color: var(--bm-c, var(--accent-preview));
    background: color-mix(in srgb, var(--bm-c, var(--accent-preview)) 14%, var(--bg-well));
    color: var(--text-primary); font-weight: 600;
  }
  .bm-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .bm-lbl { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; max-width: 140px; }
  .bm-t { color: var(--text-muted); font-family: var(--font-mono); font-size: 9.5px; flex-shrink: 0; }
</style>
