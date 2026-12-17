<script lang="ts">
  import {
    isPolygonShape,
    isStrokeOnlyShape,
    SHAPE_CATALOG,
    SHAPE_CATEGORIES,
    shapeSvgPath,
    shapeSvgPoints,
    type ExtendedShapeKind,
    type ShapeCategoryId,
  } from "../../../lib/shapeSvg";

  interface Props {
    selected?: ExtendedShapeKind | null;
    onSelect: (kind: ExtendedShapeKind) => void;
    onClose: () => void;
  }

  let { selected = null, onSelect, onClose }: Props = $props();
  let cat = $state<"all" | ShapeCategoryId>("all");

  let items = $derived(cat === "all" ? SHAPE_CATALOG : SHAPE_CATALOG.filter((s) => s.cat === cat));
</script>

<div
  class="sp-pop"
  role="dialog"
  aria-label="Choose Shape"
  tabindex="-1"
  onclick={(e) => e.stopPropagation()}
  onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
>
  <div class="sp-tabs">
    <button type="button" class="sp-tab" class:active={cat === "all"} onclick={() => (cat = "all")}>All</button>
    {#each SHAPE_CATEGORIES as c (c.id)}
      <button type="button" class="sp-tab" class:active={cat === c.id} onclick={() => (cat = c.id)}>{c.label}</button>
    {/each}
  </div>

  <div class="sp-grid">
    {#each items as item (item.id)}
      {@const path = shapeSvgPath(item.id)}
      {@const strokeOnly = isStrokeOnlyShape(item.id)}
      <button
        type="button"
        class="sp-item"
        class:sel={selected === item.id}
        title={item.label}
        onclick={() => { onSelect(item.id); onClose(); }}
      >
        <svg class="sp-svg" viewBox="0 0 100 100">
          {#if item.id === "line"}
            <line x1="8" y1="50" x2="92" y2="50" stroke="currentColor" stroke-width="8" stroke-linecap="round" />
          {:else if item.id === "rect"}
            <rect x="10" y="18" width="80" height="64" rx="2" fill="currentColor" fill-opacity="0.28" stroke="currentColor" stroke-width="5" />
          {:else if item.id === "rounded"}
            <rect x="10" y="18" width="80" height="64" rx="16" fill="currentColor" fill-opacity="0.28" stroke="currentColor" stroke-width="5" />
          {:else if item.id === "pill"}
            <rect x="8" y="26" width="84" height="48" rx="24" fill="currentColor" fill-opacity="0.28" stroke="currentColor" stroke-width="5" />
          {:else if item.id === "circle"}
            <circle cx="50" cy="50" r="40" fill="currentColor" fill-opacity="0.28" stroke="currentColor" stroke-width="5" />
          {:else if path}
            <path
              d={path}
              fill={strokeOnly ? "none" : "currentColor"}
              fill-opacity={strokeOnly ? 0 : 0.28}
              fill-rule="evenodd"
              stroke="currentColor"
              stroke-width={strokeOnly ? 7 : 5}
              stroke-linecap="round"
              stroke-linejoin="round"
            />
          {:else if isPolygonShape(item.id)}
            <polygon
              points={shapeSvgPoints(item.id)}
              fill="currentColor"
              fill-opacity="0.28"
              stroke="currentColor"
              stroke-width="5"
              stroke-linejoin="round"
            />
          {/if}
        </svg>
        <span class="sp-lbl">{item.label}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .sp-pop {
    width: 312px; padding: 8px; border-radius: 8px;
    background: var(--bg-panel); border: 1px solid var(--border-strong);
    box-shadow: 0 16px 36px rgba(0, 0, 0, 0.68);
    display: flex; flex-direction: column; gap: 7px;
  }
  .sp-tabs { display: flex; flex-wrap: wrap; gap: 4px; }
  .sp-tab {
    height: 21px; padding: 0 7px; border-radius: 99px;
    border: 1px solid var(--border-hairline); background: var(--bg-well);
    color: var(--text-secondary); font-size: 10px; font-weight: 600; cursor: pointer;
  }
  .sp-tab.active { background: var(--accent-preview); border-color: var(--accent-preview); color: #fff; }
  .sp-grid {
    display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px;
    max-height: 248px; overflow-y: auto;
  }
  .sp-item {
    display: flex; flex-direction: column; align-items: center; gap: 3px;
    padding: 6px 4px 5px; border-radius: 6px;
    border: 1px solid var(--border-hairline); background: var(--bg-well);
    color: #cbd5e1; cursor: pointer;
  }
  .sp-item:hover { border-color: var(--accent-preview); color: #fff; background: rgba(59, 130, 246, 0.14); }
  .sp-item.sel { border-color: var(--accent-preview); background: rgba(59, 130, 246, 0.24); color: #dbeafe; }
  .sp-svg { width: 28px; height: 28px; display: block; }
  .sp-lbl { font-size: 9px; line-height: 1.1; text-align: center; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; color: var(--text-secondary); }
  .sp-item:hover .sp-lbl, .sp-item.sel .sp-lbl { color: var(--text-primary); }
</style>
