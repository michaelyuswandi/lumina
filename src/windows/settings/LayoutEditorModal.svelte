<script lang="ts">
  import { untrack } from "svelte";
  import { buildPresetLayout, cloneLayout, createWidget, resolveScreenLayout, roleDefaultPresetId, WIDGET_CATALOG } from "../../lib/stagePresets";
  import type { OutputScreen, ProjectionSnapshot, ScreenLayout, StageWidget, WidgetKind } from "../../lib/types";
  import LayoutEditorCanvas from "./LayoutEditorCanvas.svelte";
  import WidgetInspector from "./WidgetInspector.svelte";

  interface Props {
    screen: OutputScreen;
    snapshot: ProjectionSnapshot;
    onSave: (next: OutputScreen) => void;
    onClose: () => void;
  }

  let { screen, snapshot, onSave, onClose }: Props = $props();

  let draft = $state<ScreenLayout>(untrack(() => resolveScreenLayout(screen)));
  let selectedWidgetId = $state<string | null>(untrack(() => draft.widgets[0]?.id ?? null));
  let sampleMode = $state(true);
  let cleanPreview = $state(false);
  let testAlert = $state(false);
  let showAddMenu = $state(false);

  const presets = [
    { id: "singer", label: "Singer / WL Stage" },
    { id: "preacher", label: "Preacher Timer" },
    { id: "backstage", label: "Backstage Rundown" },
    { id: "musician", label: "Musician / Chord Notes" },
    { id: "obs", label: "OBS Broadcast Overlays" },
    { id: "main", label: "Main Safe Area" },
  ];

  let selectedWidget = $derived(
    selectedWidgetId ? (draft.widgets.find((w) => w.id === selectedWidgetId) ?? null) : null,
  );

  function commit(nextLayout: ScreenLayout) {
    draft = nextLayout;
    onSave({ ...screen, layout: cloneLayout(nextLayout) });
  }

  function applyPreset(presetId: string) {
    const next = buildPresetLayout(presetId);
    selectedWidgetId = next.widgets[0]?.id ?? null;
    commit(next);
  }

  function updateLayout(patch: Partial<ScreenLayout>) {
    commit({ ...draft, ...patch });
  }

  function updateWidget(id: string, patch: Partial<StageWidget>, saveNow = true) {
    const next: ScreenLayout = {
      ...draft,
      widgets: draft.widgets.map((w) => (w.id === id ? { ...w, ...patch } : w)),
    };
    draft = next;
    if (saveNow) onSave({ ...screen, layout: cloneLayout(next) });
  }

  function addWidget(kind: WidgetKind) {
    const created = createWidget(kind, { xPct: 12, yPct: 12, wPct: 36, hPct: 18 });
    showAddMenu = false;
    selectedWidgetId = created.id;
    commit({ ...draft, widgets: [...draft.widgets, created] });
  }

  function removeWidget(id: string) {
    const remaining = draft.widgets.filter((w) => w.id !== id);
    selectedWidgetId = remaining[0]?.id ?? null;
    commit({ ...draft, widgets: remaining });
  }
</script>

<div class="le-backdrop" role="presentation" onclick={onClose}>
  <div
    class="le-modal"
    role="dialog"
    aria-label="Edit Screen Layout"
    tabindex="-1"
    onclick={(e) => { e.stopPropagation(); showAddMenu = false; }}
    onkeydown={(e) => {
      if (e.key === "Escape") {
        e.stopPropagation();
        onClose();
      }
    }}
  >
    <header class="le-bar">
      <div class="le-title-grp">
        <span class="le-title">Layout Studio: {screen.name}</span>
        <span class="le-role">{screen.role.toUpperCase()}</span>
      </div>
      <div class="le-tools">
        <select class="le-sel" value={draft.presetId} onchange={(e) => applyPreset(e.currentTarget.value)}>
          {#each presets as p (p.id)}
            <option value={p.id}>Preset: {p.label}</option>
          {/each}
        </select>
        {#if screen.role !== "main"}
          <div class="add-pop-wrap">
            <button class="btn" onclick={(e) => { e.stopPropagation(); showAddMenu = !showAddMenu; }}>+ Add Widget</button>
            {#if showAddMenu}
              <div class="add-pop">
                {#each WIDGET_CATALOG as item (item.kind)}
                  <button class="add-item" onclick={() => addWidget(item.kind)}>
                    <strong>{item.label}</strong><span>{item.desc}</span>
                  </button>
                {/each}
              </div>
            {/if}
          </div>
          <button class="btn" class:on={testAlert} onclick={() => (testAlert = !testAlert)}>
            {testAlert ? "Alert: On" : "Test Alert"}
          </button>
        {/if}
        <button class="btn" class:on={cleanPreview} onclick={() => (cleanPreview = !cleanPreview)}>
          {cleanPreview ? "Clean Preview" : "Edit Guides"}
        </button>
        <button class="btn" class:on={sampleMode} onclick={() => (sampleMode = !sampleMode)}>
          {sampleMode ? "Sample Text" : "Live Data"}
        </button>
        <button class="btn" onclick={() => applyPreset(roleDefaultPresetId(screen.role))}>Reset Default</button>
        <button class="btn primary" onclick={onClose}>Done</button>
      </div>
    </header>

    <div class="le-body">
      <aside class="le-layers">
        <button class="layer-scr" class:sel={selectedWidgetId === null} onclick={() => (selectedWidgetId = null)}>
          Screen BG &amp; Safe Area
        </button>
        <div class="layer-hdr">Widgets ({draft.widgets.length})</div>
        <div class="layer-list">
          {#each draft.widgets as w (w.id)}
            <div
              class="layer-row"
              class:sel={selectedWidgetId === w.id}
              role="button"
              tabindex="0"
              onclick={() => (selectedWidgetId = w.id)}
              onkeydown={(e) => { if (e.key === "Enter") selectedWidgetId = w.id; }}
            >
              <input
                type="checkbox"
                checked={w.visible}
                onclick={(e) => e.stopPropagation()}
                onchange={(e) => updateWidget(w.id, { visible: e.currentTarget.checked })}
              />
              <span class="l-name">{w.label}</span>
              <span class="l-kind">{w.kind}</span>
            </div>
          {/each}
        </div>
      </aside>

      <LayoutEditorCanvas
        {screen}
        layout={draft}
        {snapshot}
        {selectedWidgetId}
        {sampleMode}
        {cleanPreview}
        {testAlert}
        onSelectWidget={(id) => (selectedWidgetId = id)}
        onMoveResize={(id, patch, commitNow) => updateWidget(id, patch, commitNow)}
      />

      <WidgetInspector
        {screen}
        layout={draft}
        widget={selectedWidget}
        onUpdateLayout={updateLayout}
        onUpdateWidget={(id, patch) => updateWidget(id, patch, true)}
        onRemoveWidget={removeWidget}
      />
    </div>
  </div>
</div>

<style>
  .le-backdrop { position: fixed; inset: 0; z-index: 95; background: rgba(0, 0, 0, 0.72); display: flex; align-items: center; justify-content: center; }
  .le-modal {
    width: min(1180px, 95vw); height: min(760px, 92vh); display: flex; flex-direction: column;
    border-radius: 10px; border: 1px solid #353b48; background: #171a20; overflow: hidden; box-shadow: 0 24px 64px rgba(0, 0, 0, 0.7);
  }
  .le-bar {
    height: 48px; padding: 0 14px; border-bottom: 1px solid #2b2f38; background: #1e2128;
    display: flex; align-items: center; justify-content: space-between; gap: 10px; flex-shrink: 0;
  }
  .le-title-grp { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .le-title { font-size: 13.5px; font-weight: 700; color: #f1f5f9; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .le-role { font-family: var(--font-mono); font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: #262b36; color: #93c5fd; }
  .le-tools { display: flex; align-items: center; gap: 7px; flex-shrink: 0; }
  .le-sel { height: 27px; padding: 0 8px; border: 1px solid #353b48; border-radius: 5px; background: #111318; color: #e2e8f0; font-size: 11.5px; }
  .btn.on { border-color: #3b82f6; background: #1c3a57; color: #dbeafe; }
  .btn.primary { border-color: #2563eb; background: #2563eb; color: #fff; font-weight: 600; }
  .add-pop-wrap { position: relative; }
  .add-pop {
    position: absolute; top: 32px; right: 0; z-index: 60; width: 250px; padding: 5px;
    border-radius: 7px; border: 1px solid #3a404e; background: #1b1e25; box-shadow: 0 14px 36px rgba(0, 0, 0, 0.65);
    display: flex; flex-direction: column; gap: 2px;
  }
  .add-item {
    border: none; background: transparent; padding: 6px 8px; border-radius: 5px; text-align: left; cursor: pointer;
    display: flex; flex-direction: column; gap: 1px; color: #e2e8f0; font-size: 11.5px;
  }
  .add-item:hover { background: #262c38; }
  .add-item span { font-size: 10px; color: #8c95a6; }
  .le-body { flex: 1; min-height: 0; display: flex; }
  .le-layers { width: 205px; border-right: 1px solid #2b2f38; background: #191c22; padding: 10px; display: flex; flex-direction: column; gap: 8px; flex-shrink: 0; }
  .layer-scr {
    padding: 7px 9px; border-radius: 5px; border: 1px solid #2c313c; background: #14171d;
    color: #dbeafe; font-size: 11.5px; font-weight: 600; text-align: left; cursor: pointer;
  }
  .layer-scr.sel { border-color: #3b82f6; background: #1e3148; }
  .layer-hdr { font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: #8c95a6; }
  .layer-list { flex: 1; overflow-y: auto; display: flex; flex-direction: column; gap: 4px; }
  .layer-row {
    display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-radius: 5px;
    border: 1px solid #262a33; background: #15181e; cursor: pointer; font-size: 11.5px; color: #d8dee9;
  }
  .layer-row.sel { border-color: #3b82f6; background: #1e293b; }
  .l-name { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .l-kind { font-size: 9.5px; color: #7c8494; }
</style>
