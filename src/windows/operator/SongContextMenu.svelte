<script lang="ts">
  import { applyStatePayload } from "../../lib/ipc";
  import { formatLuxoraCueLabel, luxoraApi, resolveVideoDramaSync, setVideoDramaSync, subscribeLuxoraStatus } from "../../lib/luxoraApi";
  import type { LuxoraStatus, PresentationItem, ProjectionSnapshot } from "../../lib/types";

  interface Props {
    item: PresentationItem;
    collections: string[];
    snapshot?: ProjectionSnapshot;
    x: number;
    y: number;
    onClose: () => void;
    onPreview: () => void;
    onGoLive: () => void;
    onEdit: () => void;
    onToggleFavorite: () => void;
    onSetCollections: (next: string[]) => void;
    onAddSchedule: () => void;
    onDuplicate: () => void;
    onDelete: () => void;
    bulkCount?: number;
    onDeleteMany?: () => void;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
  }

  let {
    item,
    collections,
    snapshot,
    x,
    y,
    onClose,
    onPreview,
    onGoLive,
    onEdit,
    onToggleFavorite,
    onSetCollections,
    onAddSchedule,
    onDuplicate,
    onDelete,
    bulkCount = 0,
    onDeleteMany,
    onSnapshot,
  }: Props = $props();

  let luxStatus = $state<LuxoraStatus | null>(null);
  $effect(() => {
    if (!snapshot?.luxoraConfig?.enabled) return;
    return subscribeLuxoraStatus((s) => (luxStatus = s));
  });
  let itemLuxCue = $derived(snapshot?.luxoraCues?.[`item:${item.id}`] ?? null);
  let clipMeta = $derived(item.clipMediaId ? snapshot?.audioMeta?.[item.clipMediaId] : undefined);
  let videoDramaSync = $derived(item.kind === "video" ? resolveVideoDramaSync(snapshot, item, clipMeta) : { enabled: false, autoArmed: false });

  let menuEl = $state<HTMLDivElement | null>(null);
  let menuW = $state(196);
  let menuH = $state(300);

  $effect(() => {
    if (!menuEl) return;
    menuW = menuEl.offsetWidth || 196;
    menuH = menuEl.offsetHeight || 300;
  });

  let clampedX = $derived(Math.max(8, Math.min(x, window.innerWidth - menuW - 8)));
  let clampedY = $derived.by(() => {
    const vh = window.innerHeight;
    if (y + menuH <= vh - 8) return Math.max(8, y);
    const flipped = y - menuH;
    return flipped >= 8 ? flipped : Math.max(8, vh - menuH - 8);
  });

  function toggleCol(col: string) {
    const has = item.collections.includes(col);
    onSetCollections(has ? item.collections.filter((c) => c !== col) : [...item.collections, col]);
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") onClose();
  }}
/>

<div
  class="ctx-backdrop"
  role="presentation"
  onclick={onClose}
  oncontextmenu={(e) => {
    e.preventDefault();
    onClose();
  }}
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
    <div class="ctx-title">{item.title}</div>
    <button class="ctx-item" onclick={() => { onPreview(); onClose(); }}>Preview</button>
    <button class="ctx-item" onclick={() => { onGoLive(); onClose(); }}>Go Live</button>
    <div class="ctx-sep"></div>
    {#if item.kind !== "video"}
      <button class="ctx-item" onclick={() => { onEdit(); onClose(); }}>
        {item.kind === "presentation" || item.kind === "image" || item.kind === "announcement" ? "Edit Deck…" : "Edit Song & Style…"}
      </button>
      <button class="ctx-item" onclick={() => { onToggleFavorite(); onClose(); }}>
        {item.isFavorite ? "★ Remove Favorite" : "☆ Mark Favorite"}
      </button>
      <button class="ctx-item" onclick={() => { onDuplicate(); onClose(); }}>Duplicate Song</button>
    {/if}
    <button class="ctx-item" onclick={() => { onAddSchedule(); onClose(); }}>Add to Schedule</button>
    {#if snapshot?.luxoraConfig?.enabled}
      <div class="ctx-sep"></div>
      <div class="ctx-sub">LUXORA ({formatLuxoraCueLabel(itemLuxCue, luxStatus?.scenes ?? [])})</div>
      <select
        class="ctx-sel"
        value={itemLuxCue?.action === "loadShowfile" ? `show:${itemLuxCue.showFilename ?? ""}` : (itemLuxCue?.sceneId ?? "")}
        onchange={(e) => {
          const val = e.currentTarget.value;
          if (!val) {
            void luxoraApi.setCue(`item:${item.id}`, null).then((s) => { onSnapshot?.(s); onClose(); });
            return;
          }
          if (val.startsWith("show:")) {
            const fname = val.slice(5);
            const sf = luxStatus?.showfiles?.find((x) => x.filename === fname);
            void luxoraApi.setCue(`item:${item.id}`, { action: "loadShowfile", showFilename: fname, showName: sf?.name ?? fname }).then((s) => { onSnapshot?.(s); onClose(); });
            return;
          }
          const sc = luxStatus?.scenes.find((s) => s.id === val);
          void luxoraApi.setCue(`item:${item.id}`, { action: "triggerScene", sceneId: val, sceneLabel: sc ? `${sc.code} ${sc.name}`.trim() : val }).then((s) => { onSnapshot?.(s); onClose(); });
        }}
      >
        <option value="">No Lighting Cue</option>
        {#if (luxStatus?.showfiles?.length ?? 0) > 0}
          <optgroup label="Load Luxora Showfile">
            {#each luxStatus?.showfiles ?? [] as sf (sf.filename)}
              <option value={`show:${sf.filename}`}>Show: {sf.name || sf.filename}</option>
            {/each}
          </optgroup>
        {/if}
        <optgroup label="Trigger Scene">
          {#each luxStatus?.scenes ?? [] as sc (sc.id)}
            <option value={sc.id}>{sc.code ? `${sc.code} — ` : ""}{sc.name}</option>
          {/each}
        </optgroup>
      </select>
      {#if item.kind === "video" && item.clipMediaId}
        <button
          class="ctx-item"
          onclick={() => {
            if (!item.clipMediaId || !snapshot) return;
            void setVideoDramaSync(item.clipMediaId, clipMeta, !videoDramaSync.enabled).then((res) => {
              const next = snapshot ? applyStatePayload(snapshot, res) : null;
              if (next) onSnapshot?.(next);
            });
          }}
        >
          {videoDramaSync.enabled ? "✓" : "○"} Drama Sync on Live{videoDramaSync.autoArmed ? " (Auto)" : ""}
        </button>
      {/if}
    {/if}
    {#if item.kind !== "video" && collections.length > 0}
      <div class="ctx-sep"></div>
      <div class="ctx-sub">GROUPS</div>
      {#each collections as col (col)}
        {@const checked = item.collections.includes(col)}
        <button class="ctx-item" onclick={() => toggleCol(col)}>
          {checked ? "✓" : "○"} {col}
        </button>
      {/each}
    {/if}
    {#if item.kind !== "video"}
      <div class="ctx-sep"></div>
      {#if bulkCount > 1 && onDeleteMany}
        <button class="ctx-item danger" onclick={() => { onDeleteMany(); onClose(); }}>Delete {bulkCount} Selected</button>
      {/if}
      <button class="ctx-item danger" onclick={() => { onDelete(); onClose(); }}>Delete {item.kind === "presentation" || item.kind === "image" || item.kind === "announcement" ? "Deck" : "Song"}</button>
    {/if}
  </div>
</div>

<style>
  .ctx-backdrop {
    position: fixed;
    inset: 0;
    z-index: 80;
  }

  .ctx-menu {
    position: fixed;
    width: 196px;
    max-height: calc(100vh - 16px);
    overflow-y: auto;
    padding: 4px;
    border-radius: 7px;
    border: 1px solid var(--border-strong);
    background: var(--bg-panel);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .ctx-title {
    padding: 4px 8px 5px;
    font-size: 11px;
    font-weight: 600;
    color: var(--text-muted);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ctx-sub {
    padding: 3px 8px 1px;
    font-size: 9.5px;
    font-weight: 600;
    letter-spacing: 0.05em;
    color: var(--text-muted);
  }

  .ctx-item {
    height: 26px;
    padding: 0 8px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text-primary);
    text-align: left;
    font-size: 12px;
    cursor: pointer;
  }

  .ctx-item:hover {
    background: var(--accent-preview);
    color: #ffffff;
  }

  .ctx-item.danger {
    color: #fda4af;
  }

  .ctx-item.danger:hover {
    background: var(--accent-live);
    color: #ffffff;
  }

  .ctx-sep {
    height: 1px;
    margin: 3px 4px;
    background: var(--border-hairline);
  }
  .ctx-sel {
    margin: 2px 4px 4px;
    height: 25px;
    padding: 0 6px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg-well);
    color: var(--text-primary);
    font-size: 11px;
  }
</style>
