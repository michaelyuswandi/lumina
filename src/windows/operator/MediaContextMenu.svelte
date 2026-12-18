<script lang="ts">
  import type { MediaAsset } from "../../lib/types";

  interface Props {
    asset: MediaAsset;
    collections: string[];
    x: number;
    y: number;
    onClose: () => void;
    onPlayLive: () => void;
    onAddSchedule: () => void;
    onSetItemBg: () => void;
    onSetGlobalBg: () => void;
    onLoadAudio: () => void;
    onToggleFavorite: () => void;
    onSetCollections: (next: string[]) => void;
    onInspect: () => void;
    onRemove: () => void;
    bulkCount?: number;
    onRemoveMany?: () => void;
  }

  let {
    asset,
    collections,
    x,
    y,
    onClose,
    onPlayLive,
    onAddSchedule,
    onSetItemBg,
    onSetGlobalBg,
    onLoadAudio,
    onToggleFavorite,
    onSetCollections,
    onInspect,
    onRemove,
    bulkCount = 0,
    onRemoveMany,
  }: Props = $props();

  let isAudio = $derived(asset.kind === "audio" || asset.mime.startsWith("audio/"));
  let isLive = $derived(asset.kind === "liveInput" || asset.path.startsWith("live://"));
  let menuEl = $state<HTMLDivElement | null>(null);
  let menuW = $state(204);
  let menuH = $state(320);

  $effect(() => {
    if (!menuEl) return;
    menuW = menuEl.offsetWidth || 204;
    menuH = menuEl.offsetHeight || 320;
  });

  let clampedX = $derived(Math.max(8, Math.min(x, window.innerWidth - menuW - 8)));
  let clampedY = $derived.by(() => {
    const vh = window.innerHeight;
    if (y + menuH <= vh - 8) return Math.max(8, y);
    const flipped = y - menuH;
    return flipped >= 8 ? flipped : Math.max(8, vh - menuH - 8);
  });

  function toggleCol(col: string) {
    const has = asset.collections.includes(col);
    onSetCollections(has ? asset.collections.filter((c) => c !== col) : [...asset.collections, col]);
  }
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape") onClose(); }} />

<div
  class="ctx-backdrop"
  role="presentation"
  onclick={onClose}
  oncontextmenu={(e) => { e.preventDefault(); onClose(); }}
>
  <div
    bind:this={menuEl}
    class="ctx-menu"
    role="menu"
    tabindex="-1"
    style:left="{clampedX}px"
    style:top="{clampedY}px"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => e.stopPropagation()}
  >
    <div class="ctx-title">{asset.name}</div>
    {#if !isLive}
      <button class="ctx-item" onclick={() => { onInspect(); onClose(); }}>Inspect / Prepare Media…</button>
      <div class="ctx-sep"></div>
    {/if}
    {#if isAudio}
      <button class="ctx-item" onclick={() => { onLoadAudio(); onClose(); }}>Load &amp; Play in Audio Deck</button>
    {:else}
      <button class="ctx-item" onclick={() => { onPlayLive(); onClose(); }}>Play / Project Live</button>
      <button class="ctx-item" onclick={() => { onAddSchedule(); onClose(); }}>Add to Schedule</button>
      <div class="ctx-sep"></div>
      <button class="ctx-item" onclick={() => { onSetItemBg(); onClose(); }}>Set as Previewed Item BG</button>
      <button class="ctx-item" onclick={() => { onSetGlobalBg(); onClose(); }}>Set as Global BG</button>
    {/if}

    <div class="ctx-sep"></div>
    <button class="ctx-item" onclick={() => { onToggleFavorite(); onClose(); }}>
      {asset.isFavorite ? "★ Remove Favorite" : "☆ Mark Favorite"}
    </button>

    {#if collections.length > 0}
      <div class="ctx-sep"></div>
      <div class="ctx-sub">GROUPS</div>
      {#each collections as col (col)}
        {@const checked = asset.collections.includes(col)}
        <button class="ctx-item" onclick={() => toggleCol(col)}>
          {checked ? "✓" : "○"} {col}
        </button>
      {/each}
    {/if}

    <div class="ctx-sep"></div>
    {#if bulkCount > 1 && onRemoveMany}
      <button class="ctx-item danger" onclick={() => { onRemoveMany(); onClose(); }}>Remove {bulkCount} Selected</button>
    {/if}
    <button class="ctx-item danger" onclick={() => { onRemove(); onClose(); }}>Remove Media</button>
  </div>
</div>

<style>
  .ctx-backdrop { position: fixed; inset: 0; z-index: 80; }
  .ctx-menu { position: fixed; width: 204px; max-height: calc(100vh - 16px); overflow-y: auto; padding: 4px; background: var(--bg-panel); border: 1px solid var(--border-strong); border-radius: 6px; box-shadow: 0 12px 30px rgba(0, 0, 0, 0.5); display: flex; flex-direction: column; gap: 1px; }
  .ctx-title { padding: 4px 8px; font-size: 11px; font-weight: 600; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ctx-sub { padding: 3px 8px 1px; font-size: 9.5px; font-weight: 700; color: var(--text-muted); letter-spacing: 0.06em; }
  .ctx-sep { height: 1px; background: var(--border-hairline); margin: 3px 4px; }
  .ctx-item { height: 26px; padding: 0 8px; border: none; border-radius: 4px; background: transparent; color: var(--text-primary); font-size: 12px; text-align: left; cursor: pointer; }
  .ctx-item:hover { background: var(--bg-row-selected); }
  .ctx-item.danger { color: #fda4af; }
</style>
