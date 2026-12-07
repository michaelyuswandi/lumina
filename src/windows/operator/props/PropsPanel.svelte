<script lang="ts">
  import { onMount } from "svelte";
  import { propApi } from "../../../lib/propApi";
  import { PROP_PRESETS } from "../../../lib/propPresets";
  import { createBlankProp, type PropItem } from "../../../lib/propTypes";
  import type { ProjectionSnapshot } from "../../../lib/types";
  import PropCard from "./PropCard.svelte";
  import PropEditorModal from "./PropEditorModal.svelte";
  import PropShowOnModal from "./PropShowOnModal.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    onSnapshot: (snap: ProjectionSnapshot) => void;
  }

  let { snapshot, onSnapshot }: Props = $props();

  let category = $state("All");
  let showPresetMenu = $state(false);
  let editingProp = $state<PropItem | null>(null);
  let routingProp = $state<PropItem | null>(null);
  let nowMs = $state(Date.now());

  const CATEGORIES = ["All", "Branding", "Countdown", "Notice", "Composition"];
  let propsList = $derived(snapshot.props ?? []);
  let activeProps = $derived(snapshot.activeProps ?? []);
  let activeById = $derived(new Map(activeProps.map((a) => [a.propId, a])));
  let filteredProps = $derived(
    category === "All"
      ? propsList
      : propsList.filter((p) => (p.category || "Notice").toLowerCase() === category.toLowerCase()),
  );

  onMount(() => {
    const t = setInterval(() => {
      if (activeProps.length > 0) nowMs = Date.now();
    }, 500);
    return () => clearInterval(t);
  });

  async function run(fn: () => Promise<ProjectionSnapshot>) {
    try {
      const next = await fn();
      onSnapshot(next);
    } catch {}
  }
</script>

<svelte:window onclick={() => (showPresetMenu = false)} />

<div class="props-panel">
  <div class="p-toolbar">
    <div class="cat-pills">
      {#each CATEGORIES as cat (cat)}
        <button type="button" class="cat-btn" class:active={category === cat} onclick={() => (category = cat)}>
          {cat}
        </button>
      {/each}
    </div>

    <div class="p-actions">
      {#if activeProps.length > 0}
        <button
          type="button"
          class="btn-clear tabular"
          title="Clear All Active Props (⇧⌘P)"
          onclick={() => void run(() => propApi.clearAllProps())}
        >
          Clear ({activeProps.length})
        </button>
      {/if}

      <div class="new-wrap">
        <button
          type="button"
          class="btn btn-compact"
          onclick={(e) => { e.stopPropagation(); showPresetMenu = !showPresetMenu; }}
        >
          + Prop
        </button>
        {#if showPresetMenu}
          <div class="preset-menu" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") showPresetMenu = false; }}>
            <button
              type="button"
              class="pm-item"
              onclick={() => { showPresetMenu = false; editingProp = createBlankProp("New Prop"); }}
            >
              <strong>Blank Prop</strong>
              <span>Start with empty 1280×720 overlay</span>
            </button>
            <div class="pm-sep"></div>
            {#each PROP_PRESETS as pre (pre.id)}
              <button
                type="button"
                class="pm-item"
                onclick={() => { showPresetMenu = false; editingProp = pre.build(); }}
              >
                <strong>{pre.name}</strong>
                <span>{pre.description}</span>
              </button>
            {/each}
          </div>
        {/if}
      </div>
    </div>
  </div>

  <div class="scroll-area p-grid-wrap">
    {#if filteredProps.length === 0}
      <div class="empty-props">
        No props in this category. Click <strong>+ Prop</strong> to create a logo bug, countdown, QR card, or camera PiP composition.
      </div>
    {:else}
      <div class="p-grid">
        {#each filteredProps as prop (prop.id)}
          <PropCard
            {prop}
            activeState={activeById.get(prop.id) ?? null}
            screens={snapshot.screens}
            {snapshot}
            {nowMs}
            onToggle={() => void run(() => propApi.toggleProp(prop.id))}
            onEdit={() => (editingProp = prop)}
            onShowOn={() => (routingProp = prop)}
            onDuplicate={() => void run(() => propApi.duplicateProp(prop.id))}
            onDelete={() => void run(() => propApi.deleteProp(prop.id))}
          />
        {/each}
      </div>
    {/if}
  </div>
</div>

{#if editingProp}
  <PropEditorModal
    prop={editingProp}
    {snapshot}
    onSave={async (next, goLive) => {
      const saved = await propApi.upsertProp(next);
      onSnapshot(saved);
      if (goLive) {
        const target = saved.props?.find((p) => p.name === next.name && (next.id ? p.id === next.id : true)) ?? saved.props?.[saved.props.length - 1];
        if (target) {
          onSnapshot(await propApi.toggleProp(target.id, true));
        }
      }
      editingProp = null;
    }}
    onClose={() => (editingProp = null)}
  />
{/if}

{#if routingProp}
  <PropShowOnModal
    prop={routingProp}
    screens={snapshot.screens}
    onSave={async (routing) => {
      if (!routingProp) return;
      onSnapshot(await propApi.updatePropRouting(routingProp.id, routing));
      routingProp = null;
    }}
    onClose={() => (routingProp = null)}
  />
{/if}

<style>
  .props-panel { display: flex; flex-direction: column; flex: 1; min-height: 0; overflow: hidden; }
  .p-toolbar { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 6px 8px; border-bottom: 1px solid var(--border-hairline); flex-wrap: wrap; }
  .cat-pills { display: flex; gap: 3px; flex-wrap: wrap; }
  .cat-btn { height: 22px; padding: 0 7px; border: 1px solid var(--border-hairline); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; font-weight: 600; cursor: pointer; }
  .cat-btn.active { border-color: var(--accent-preview); background: var(--bg-row-selected); color: var(--text-primary); }
  .p-actions { display: flex; align-items: center; gap: 4px; }
  .btn-clear { height: 22px; padding: 0 8px; border-radius: 4px; border: 1px solid var(--accent-live); background: rgba(220, 38, 38, 0.22); color: #fecaca; font-size: 10px; font-weight: 700; cursor: pointer; }
  .new-wrap { position: relative; }
  .preset-menu { position: absolute; top: 26px; right: 0; width: 240px; max-height: 320px; overflow-y: auto; z-index: 60; border-radius: 8px; border: 1px solid var(--border-strong); background: var(--bg-panel); box-shadow: 0 14px 36px rgba(0, 0, 0, 0.55); padding: 4px; display: flex; flex-direction: column; gap: 2px; }
  .pm-item { display: flex; flex-direction: column; align-items: flex-start; gap: 1px; padding: 6px 8px; border: none; border-radius: 5px; background: transparent; text-align: left; cursor: pointer; }
  .pm-item:hover { background: var(--bg-row-hover); }
  .pm-item strong { font-size: 11px; color: var(--text-primary); }
  .pm-item span { font-size: 9.5px; color: var(--text-secondary); line-height: 1.25; }
  .pm-sep { height: 1px; background: var(--border-hairline); margin: 2px 4px; }
  .p-grid-wrap { flex: 1; padding: 8px; }
  .p-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 7px; }
  .empty-props { padding: 20px 12px; text-align: center; font-size: 11.5px; color: var(--text-secondary); line-height: 1.45; }
</style>
