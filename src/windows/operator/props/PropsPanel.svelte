<script lang="ts">
  import { onMount, untrack } from "svelte";
  import BulkDeleteBar from "../../../components/ui/BulkDeleteBar.svelte";
  import { propApi } from "../../../lib/propApi";
  import { PROP_PRESETS } from "../../../lib/propPresets";
  import { createBlankProp, type PropItem } from "../../../lib/propTypes";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../../lib/rangeSelect";
  import { fmtShiftMod } from "../../../lib/shortcuts";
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
  let query = $state("");
  let routeFilter = $state<"all" | "projector" | "stream">("all");
  let showPresetMenu = $state(false);
  let menuPos = $state<{ bottom: number; right: number }>({ bottom: 80, right: 16 });
  let addBtnEl = $state<HTMLButtonElement | null>(null);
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

  let filteredProps = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return propsList.filter((p) => {
      if (category !== "All" && (p.category || "Notice").toLowerCase() !== category.toLowerCase()) return false;
      if (routeFilter === "projector" && p.routing.screenIds.length === 0 && !p.routing.showOnProjector) return false;
      if (routeFilter === "stream" && p.routing.screenIds.length === 0 && !p.routing.showOnStream) return false;
      if (q && !p.name.toLowerCase().includes(q) && !(p.mutexGroup ?? "").toLowerCase().includes(q) && !(p.hotkey ?? "").toLowerCase().includes(q)) return false;
      return true;
    });
  });

  $effect(() => {
    const next = pruneSelection(untrack(() => selectedIds), propsList.map((p) => p.id));
    if (next) selectedIds = next;
  });

  function togglePresetMenu(e: MouseEvent) {
    e.stopPropagation();
    if (!showPresetMenu && addBtnEl) {
      const r = addBtnEl.getBoundingClientRect();
      menuPos = {
        bottom: Math.max(8, window.innerHeight - r.top + 4),
        right: Math.max(8, window.innerWidth - r.right),
      };
    }
    showPresetMenu = !showPresetMenu;
  }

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

<div
  class="props-drawer"
  use:libSelectionKeys={{
    hasSelection: selectedIds.length > 0,
    onSelectAll: () => (selectedIds = filteredProps.map((p) => p.id)),
    onTriggerDelete: () => bulkBar?.triggerDelete(),
  }}
>
  <div class="p-toolbar">
    <input class="p-search" type="search" placeholder="Search…" bind:value={query} title="Live overlays shown above any slide" />
    <select class="p-sel" aria-label="Prop category" bind:value={category}>
      {#each CATEGORIES as cat (cat)}
        <option value={cat}>{cat}</option>
      {/each}
    </select>
    {#if activeProps.length > 0}
      <button type="button" class="btn-clear tabular" title="Clear All Active Props ({fmtShiftMod('P')})" onclick={() => void run(() => propApi.clearAllProps())}>
        Clear {activeProps.length}
      </button>
    {/if}
    <button bind:this={addBtnEl} type="button" class="btn btn-compact" onclick={togglePresetMenu}>+ Prop</button>
  </div>

  <div class="p-subbar">
    <div class="p-seg" role="group" aria-label="Prop routing filter">
      <button type="button" class="p-seg-btn" class:active={routeFilter === "all"} onclick={() => (routeFilter = "all")}>All</button>
      <button type="button" class="p-seg-btn" class:active={routeFilter === "projector"} title="Shown on Projector / Main" onclick={() => (routeFilter = "projector")}>Proj</button>
      <button type="button" class="p-seg-btn" class:active={routeFilter === "stream"} title="Shown on Stream / OBS / NDI" onclick={() => (routeFilter = "stream")}>Strm</button>
    </div>
    <span class="p-count tabular">{filteredProps.length}/{propsList.length} · click to toggle live</span>
  </div>

  <BulkDeleteBar
    bind:this={bulkBar}
    count={selectedIds.length}
    totalCount={filteredProps.length}
    onSelectAll={() => (selectedIds = filteredProps.map((p) => p.id))}
    onClear={() => (selectedIds = [])}
    onDelete={deleteSelected}
  />

  <div class="p-grid-wrap">
    {#if filteredProps.length === 0}
      <div class="empty-props">
        No matching props. Click <strong>+ Prop</strong> to add a logo bug, countdown, QR card, or PiP overlay.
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

{#if showPresetMenu}
  <div
    class="preset-menu"
    style:bottom="{menuPos.bottom}px"
    style:right="{menuPos.right}px"
    role="menu"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => { if (e.key === "Escape") showPresetMenu = false; }}
  >
    <button type="button" class="pm-item" onclick={() => { showPresetMenu = false; editingProp = createBlankProp("New Prop"); }}>
      <strong>Blank Prop</strong>
      <span>Empty 1280×720 overlay layer</span>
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
  .props-drawer { display: flex; flex-direction: column; min-width: 0; }
  .p-toolbar { display: flex; align-items: center; gap: 4px; padding: 6px 8px 4px; }
  .p-search { flex: 1; min-width: 60px; height: 22px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; outline: none; }
  .p-sel { height: 22px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 10px; outline: none; flex-shrink: 0; }
  .btn-clear { height: 22px; padding: 0 6px; border-radius: 4px; border: 1px solid var(--accent-live); background: rgba(220, 38, 38, 0.22); color: #fecaca; font-size: 9.5px; font-weight: 700; cursor: pointer; flex-shrink: 0; white-space: nowrap; }
  .p-subbar { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 0 8px 6px; border-bottom: 1px solid var(--border-hairline); }
  .p-seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .p-seg-btn { height: 18px; padding: 0 6px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 9.5px; font-weight: 600; cursor: pointer; }
  .p-seg-btn:last-child { border-right: none; }
  .p-seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .p-count { font-size: 9.5px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .p-grid-wrap { padding: 7px 8px 10px; }
  .p-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 6px; }
  .empty-props { padding: 18px 10px; text-align: center; font-size: 11px; color: var(--text-secondary); line-height: 1.4; }
  .preset-menu { position: fixed; width: 240px; max-height: 300px; overflow-y: auto; z-index: 95; border-radius: 8px; border: 1px solid var(--border-strong); background: var(--bg-panel); box-shadow: 0 14px 36px rgba(0, 0, 0, 0.58); padding: 4px; display: flex; flex-direction: column; gap: 2px; }
  .pm-item { display: flex; flex-direction: column; align-items: flex-start; gap: 1px; padding: 6px 8px; border: none; border-radius: 5px; background: transparent; text-align: left; cursor: pointer; }
  .pm-item:hover { background: var(--bg-row-hover); }
  .pm-item strong { font-size: 11px; color: var(--text-primary); }
  .pm-item span { font-size: 9.5px; color: var(--text-secondary); line-height: 1.25; }
  .pm-sep { height: 1px; background: var(--border-hairline); margin: 2px 4px; }
</style>
