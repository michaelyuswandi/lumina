<script lang="ts">
  import { onMount } from "svelte";
  import { formatPropRemainingSec, formatPropRoutingSummary } from "../../../lib/propRouting";
  import type { ActivePropState, PropItem } from "../../../lib/propTypes";
  import { observeResize } from "../../../lib/resizePool";
  import type { OutputScreen, ProjectionSnapshot } from "../../../lib/types";
  import SlideElementsLayer from "../../output/SlideElementsLayer.svelte";

  interface Props {
    prop: PropItem;
    activeState: ActivePropState | null;
    screens: OutputScreen[];
    snapshot: ProjectionSnapshot;
    nowMs: number;
    selected?: boolean;
    onToggle: (e: MouseEvent) => void;
    onEdit: () => void;
    onShowOn: () => void;
    onDuplicate: () => void;
    onDelete: () => void;
  }

  let {
    prop,
    activeState,
    screens,
    snapshot,
    nowMs,
    selected = false,
    onToggle,
    onEdit,
    onShowOn,
    onDuplicate,
    onDelete,
  }: Props = $props();

  let isLive = $derived(Boolean(activeState));
  let remLabel = $derived(formatPropRemainingSec(activeState?.expiresAtEpochMs, nowMs));
  let routingSummary = $derived(formatPropRoutingSummary(prop, screens));
  let thumbEl = $state<HTMLDivElement | null>(null);
  let thumbScale = $state(0.13);

  onMount(() => {
    if (!thumbEl) return;
    const sync = () => {
      if (!thumbEl) return;
      const w = thumbEl.clientWidth;
      if (w > 0) thumbScale = w / 1280;
    };
    sync();
    return observeResize(thumbEl, sync);
  });
</script>

<div
  class="prop-card"
  class:is-live={isLive}
  class:is-multi-sel={selected}
  role="button"
  tabindex="0"
  onclick={(e) => onToggle(e)}
  oncontextmenu={(e) => { e.preventDefault(); onEdit(); }}
  onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); onToggle(new MouseEvent("click")); } }}
>
  <div bind:this={thumbEl} class="prop-thumb">
    <div class="prop-stage" style:transform="translate(-50%, -50%) scale({thumbScale})">
      <SlideElementsLayer
        elements={prop.elements}
        revealStep={999}
        slideKey={`card-${prop.id}`}
        animate={false}
        {snapshot}
        {nowMs}
      />
    </div>

    {#if isLive}
      <span class="live-badge tabular">
        <span class="dot"></span>
        LIVE{#if remLabel} · {remLabel}{/if}
      </span>
    {:else if prop.autoClearSec}
      <span class="auto-badge tabular">{prop.autoClearSec}s</span>
    {/if}

    {#if prop.hotkey}
      <span class="hk-badge">{prop.hotkey}</span>
    {/if}

    <div class="hover-actions" role="presentation" onclick={(e) => e.stopPropagation()}>
      <button type="button" class="act-btn" title="Show on…" onclick={onShowOn}>Route</button>
      <button type="button" class="act-btn" title="Edit Prop" onclick={onEdit}>Edit</button>
      <button type="button" class="act-btn" title="Duplicate" onclick={onDuplicate}>Dup</button>
      <button type="button" class="act-btn del" title="Delete" onclick={onDelete}>×</button>
    </div>
  </div>

  <div class="prop-meta">
    <div class="prop-name" title={prop.name}>{prop.name}</div>
    <div class="prop-sub">
      <span class="route-txt">{routingSummary}</span>
      {#if prop.mutexGroup}
        <span class="grp-tag">{prop.mutexGroup}</span>
      {/if}
    </div>
  </div>
</div>

<style>
  .prop-card {
    display: flex;
    flex-direction: column;
    border-radius: 7px;
    border: 1.5px solid var(--border-hairline);
    background: var(--bg-well);
    overflow: hidden;
    cursor: pointer;
    user-select: none;
    transition: border-color 110ms ease, background 110ms ease;
  }
  .prop-card:hover { border-color: var(--border-strong); background: var(--bg-row-hover); }
  .prop-card.is-live {
    border-color: var(--accent-live);
    box-shadow: 0 0 0 1px var(--accent-live-soft);
  }
  .prop-card.is-multi-sel {
    border-color: var(--accent-preview);
    box-shadow: 0 0 0 1px var(--accent-preview);
    background: var(--bg-row-selected);
  }
  .prop-thumb {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    background-color: #0b0e14;
    background-image:
      linear-gradient(45deg, rgba(255, 255, 255, 0.035) 25%, transparent 25%),
      linear-gradient(-45deg, rgba(255, 255, 255, 0.035) 25%, transparent 25%),
      linear-gradient(45deg, transparent 75%, rgba(255, 255, 255, 0.035) 75%),
      linear-gradient(-45deg, transparent 75%, rgba(255, 255, 255, 0.035) 75%);
    background-size: 14px 14px;
    background-position: 0 0, 0 7px, 7px -7px, -7px 0;
  }
  .prop-stage {
    position: absolute;
    width: 1280px;
    height: 720px;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%) scale(0.14);
    transform-origin: center center;
    pointer-events: none;
  }
  .live-badge, .auto-badge, .hk-badge {
    position: absolute;
    font-size: 9px;
    font-weight: 700;
    padding: 2px 5px;
    border-radius: 4px;
    line-height: 1.1;
    pointer-events: none;
  }
  .live-badge {
    top: 5px; left: 5px;
    display: inline-flex; align-items: center; gap: 4px;
    background: rgba(220, 38, 38, 0.9); color: #fff;
  }
  .dot { width: 5px; height: 5px; border-radius: 50%; background: #fff; }
  .auto-badge { top: 5px; left: 5px; background: rgba(15, 23, 42, 0.8); color: #cbd5e1; border: 1px solid rgba(255,255,255,0.14); }
  .hk-badge { bottom: 5px; left: 5px; background: rgba(0,0,0,0.65); color: #94a3b8; }
  .hover-actions {
    position: absolute;
    top: 4px;
    right: 4px;
    display: flex;
    gap: 2px;
    opacity: 0;
    transition: opacity 100ms ease;
  }
  .prop-card:hover .hover-actions { opacity: 1; }
  .act-btn {
    height: 19px;
    padding: 0 5px;
    border: 1px solid rgba(255, 255, 255, 0.18);
    border-radius: 4px;
    background: rgba(10, 12, 18, 0.85);
    color: #e2e8f0;
    font-size: 9.5px;
    font-weight: 600;
    cursor: pointer;
  }
  .act-btn:hover { background: #1e293b; color: #fff; }
  .act-btn.del:hover { background: #dc2626; border-color: #ef4444; }
  .prop-meta { padding: 5px 7px; display: flex; flex-direction: column; gap: 2px; min-width: 0; }
  .prop-name { font-size: 11px; font-weight: 600; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .prop-sub { display: flex; align-items: center; justify-content: space-between; gap: 4px; min-width: 0; }
  .route-txt { font-size: 9.5px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .grp-tag { font-size: 8.5px; padding: 1px 4px; border-radius: 3px; background: rgba(59, 130, 246, 0.15); color: #93c5fd; flex-shrink: 0; }
</style>
