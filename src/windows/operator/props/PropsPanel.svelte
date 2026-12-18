<script lang="ts">
  import { onMount, untrack } from "svelte";
  import BulkDeleteBar from "../../../components/ui/BulkDeleteBar.svelte";
  import GridSizeControl from "../../../components/ui/GridSizeControl.svelte";
  import { propApi } from "../../../lib/propApi";
  import { PROP_PRESETS } from "../../../lib/propPresets";
  import { createBlankProp, type PropItem } from "../../../lib/propTypes";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../../lib/rangeSelect";
  import { fmtShiftMod } from "../../../lib/shortcuts";
  import { loadGridSize, saveStoredStr, type GridSize } from "../../../lib/split";
  import type { ProjectionSnapshot } from "../../../lib/types";
  import LibraryRail, { type RailFilterItem } from "../LibraryRail.svelte";
  import PropCard from "./PropCard.svelte";
  import PropEditorModal from "./PropEditorModal.svelte";
  import PropShowOnModal from "./PropShowOnModal.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    onSnapshot: (snap: ProjectionSnapshot) => void;
  }

  let { snapshot, onSnapshot }: Props = $props();

  let category = $state("All");
  let gridSize = $state<GridSize>(loadGridSize("lumina.propsGridSize", "m"));
  const PROP_GRID_MIN: Record<GridSize, number> = { xs: 145, s: 180, m: 220, l: 280 };
  const setGridSize = (sz: GridSize) => { gridSize = sz; saveStoredStr("lumina.propsGridSize", sz); };
  let showPresetMenu = $state(false);
  let editingProp = $state<PropItem | null>(null);
  let routingProp = $state<PropItem | null>(null);
  let nowMs = $state(Date.now());
  let selectedIds = $state<string[]>([]);
  let anchorId = $state<string | null>(null);
  let bulkBar = $state<{ triggerDelete: () => void } | null>(null);

  const CATEGORIES = ["All", "Branding", "Countdown", "Notice", "Composition"];
  let propsList = $derived(snapshot.props ?? []);
  let activeProps = $derived(snapshot.activeProps ?? []);
  let activeById = $derived(new Map(activeProps.map((a) => [a.propId, a])));
  let railItems = $derived<RailFilterItem[]>(
    CATEGORIES.map((cat) => ({
      id: cat,
      label: cat,
      icon: cat === "Branding" ? "image" : cat === "Countdown" ? "timer" : cat === "Composition" ? "layers" : "sparkles",
      count: cat === "All" ? propsList.length : propsList.filter((p) => (p.category || "Notice").toLowerCase() === cat.toLowerCase()).length,
    })),
  );
  let filteredProps = $derived(
    category === "All"
      ? propsList
      : propsList.filter((p) => (p.category || "Notice").toLowerCase() === category.toLowerCase()),
  );
  $effect(() => {
    const next = pruneSelection(untrack(() => selectedIds), propsList.map((p) => p.id));
    if (next) selectedIds = next;
  });

  function handlePropClick(prop: PropItem, e: MouseEvent) {
    const res = applyRangeClick(filteredProps.map((p) => p.id), selectedIds, anchorId, prop.id, e);
    selectedIds = res.selected;
    anchorId = res.anchorId;
    if (!res.handled) void run(() => propApi.toggleProp(prop.id));
  }
  function deleteSelected() {
    if (selectedIds.length === 0) return;
    const ids = [...selectedIds];
    selectedIds = [];
    void run(() => propApi.deletePropsMany(ids));
  }

  onMount(() => {
    const t = setInterval(() => { if (activeProps.length > 0) nowMs = Date.now(); }, 500);
    return () => clearInterval(t);
  });

  async function run(fn: () => Promise<ProjectionSnapshot>) {
    try { onSnapshot(await fn()); } catch {}
  }
</script>

<svelte:window onclick={() => (showPresetMenu = false)} />

<div class="props-split">
  <LibraryRail items={railItems} activeId={category} onSelect={(id) => (category = id)} />

  <div
    class="props-panel"
    use:libSelectionKeys={{
      hasSelection: selectedIds.length > 0,
      onSelectAll: () => (selectedIds = filteredProps.map((p) => p.id)),
      onTriggerDelete: () => bulkBar?.triggerDelete(),
    }}
  >
    <div class="p-toolbar">
      <span class="p-hint">{activeProps.length > 0 ? `${activeProps.length} prop(s) live on output` : "Overlay badges, timers, QR cards & camera PiP"}</span>
      <div class="p-actions">
        <GridSizeControl value={gridSize} onChange={setGridSize} title="Prop Card Size" />
        {#if activeProps.length > 0}
          <button type="button" class="btn-clear tabular" title="Clear All Active Props ({fmtShiftMod('P')})" onclick={() => void run(() => propApi.clearAllProps())}>
            Clear ({activeProps.length})
          </button>
        {/if}

        <div class="new-wrap">
          <button type="button" class="btn btn-compact" onclick={(e) => { e.stopPropagation(); showPresetMenu = !showPresetMenu; }}>
            + Prop
          </button>
          {#if showPresetMenu}
            <div class="preset-menu" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") showPresetMenu = false; }}>
              <button type="button" class="pm-item" onclick={() => { showPresetMenu = false; editingProp = createBlankProp("New Prop"); }}>
                <strong>Blank Prop</strong>
                <span>Start with empty 1280×720 overlay</span>
              </button>
              <div class="pm-sep"></div>
              {#each PROP_PRESETS as pre (pre.id)}
                <button type="button" class="pm-item" onclick={() => { showPresetMenu = false; editingProp = pre.build(); }}>
                  <strong>{pre.name}</strong>
                  <span>{pre.description}</span>
                </button>
              {/each}
            </div>
          {/if}
        </div>
      </div>
    </div>

    <BulkDeleteBar
      bind:this={bulkBar}
      count={selectedIds.length}
      totalCount={filteredProps.length}
      onSelectAll={() => (selectedIds = filteredProps.map((p) => p.id))}
      onClear={() => (selectedIds = [])}
      onDelete={deleteSelected}
    />

    <div class="scroll-area p-grid-wrap">
      {#if filteredProps.length === 0}
        <div class="empty-props">
          No props in this category. Click <strong>+ Prop</strong> to create a logo bug, countdown, QR card, or camera PiP composition.
        </div>
      {:else}
        <div class="p-grid" style:--prop-min="{PROP_GRID_MIN[gridSize]}px">
          {#each filteredProps as prop (prop.id)}
            <PropCard
              {prop}
              activeState={activeById.get(prop.id) ?? null}
              screens={snapshot.screens}
              {snapshot}
              {nowMs}
              selected={selectedIds.includes(prop.id)}
              onToggle={(e) => handlePropClick(prop, e)}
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
        if (target) onSnapshot(await propApi.toggleProp(target.id, true));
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
  .props-split { display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .props-panel { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .p-toolbar { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); }
  .p-hint { flex: 1; min-width: 0; font-size: 11px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .p-actions { display: flex; align-items: center; gap: 5px; flex-shrink: 0; }
  .btn-clear { height: 22px; padding: 0 8px; border-radius: 4px; border: 1px solid var(--accent-live); background: rgba(220, 38, 38, 0.22); color: #fecaca; font-size: 10px; font-weight: 700; cursor: pointer; }
  .new-wrap { position: relative; }
  .preset-menu { position: absolute; top: 26px; right: 0; width: 240px; max-height: 320px; overflow-y: auto; z-index: 60; border-radius: 8px; border: 1px solid var(--border-strong); background: var(--bg-panel); box-shadow: 0 14px 36px rgba(0, 0, 0, 0.55); padding: 4px; display: flex; flex-direction: column; gap: 2px; }
  .pm-item { display: flex; flex-direction: column; align-items: flex-start; gap: 1px; padding: 6px 8px; border: none; border-radius: 5px; background: transparent; text-align: left; cursor: pointer; }
  .pm-item:hover { background: var(--bg-row-hover); }
  .pm-item strong { font-size: 11px; color: var(--text-primary); }
  .pm-item span { font-size: 9.5px; color: var(--text-secondary); line-height: 1.25; }
  .pm-sep { height: 1px; background: var(--border-hairline); margin: 2px 4px; }
  .p-grid-wrap { flex: 1; padding: 9px 10px; }
  .p-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--prop-min, 220px), 1fr)); gap: 8px; }
  .empty-props { padding: 24px 14px; text-align: center; font-size: 11.5px; color: var(--text-secondary); line-height: 1.45; }
</style>
