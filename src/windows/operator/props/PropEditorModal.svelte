<script lang="ts">
  import { alignElements, distributeElements, type AlignMode, type DistributeMode } from "../../../lib/canvasGeometry";
  import { clonePlain, createDefaultElement } from "../../../lib/presentationTypes";
  import { createBlankProp, type PropItem } from "../../../lib/propTypes";
  import type { ElementKind, PresentationItem, ProjectionSnapshot, Slide, SlideElement } from "../../../lib/types";
  import ElementInspector from "../ElementInspector.svelte";
  import PresentationCanvas from "../PresentationCanvas.svelte";
  import PropSettingsPane from "./PropSettingsPane.svelte";
  import PropShowOnModal from "./PropShowOnModal.svelte";

  interface Props {
    prop: PropItem;
    snapshot: ProjectionSnapshot;
    onSave: (next: PropItem, goLive: boolean) => void;
    onClose: () => void;
  }

  let { prop, snapshot, onSave, onClose }: Props = $props();

  let draft = $state<PropItem>(createBlankProp());
  let selectedElIds = $state<string[]>([]);
  let zoomPct = $state(0);
  let showSafeGuides = $state(true);
  let underlay = $state<"lyrics" | "lower" | "dark">("lyrics");
  let copiedTextStyle = $state<Partial<SlideElement> | null>(null);
  let showOnOpen = $state(false);

  $effect(() => {
    draft = clonePlain(prop);
    selectedElIds = [];
  });

  let synthSlide = $derived<Slide>({
    id: `prop-edit-${draft.id || "new"}`,
    label: "PROP",
    lines:
      underlay === "lyrics"
        ? "Besar setia-Mu, besar setia-Mu\nTiap pagi ku melihat kasih-Mu baru"
        : underlay === "lower"
          ? "Segala yang ku perlu t'lah Kau sediakan"
          : "",
    backgroundMediaId: null,
    backgroundColor: underlay === "dark" ? "#0b0e14" : null,
    backgroundPreset: underlay === "dark" ? null : "deep-ocean",
    styleOverride: underlay === "lower" ? { textAlign: "lower", lowerThirdBg: true } : null,
    elements: draft.elements,
  });

  let synthDeck = $derived<PresentationItem>({
    id: `prop-deck-${draft.id || "new"}`,
    title: draft.name,
    kind: "presentation",
    author: "Prop",
    backgroundPreset: "deep-ocean",
    backgroundMediaId: null,
    clipMediaId: null,
    templateId: null,
    styleOverride: null,
    isFavorite: false,
    collections: [],
    slides: [synthSlide],
  });

  let selectedElements = $derived(draft.elements.filter((e) => selectedElIds.includes(e.id)));

  function updateElements(updater: (els: SlideElement[]) => SlideElement[]) {
    draft = { ...draft, elements: updater(draft.elements) };
  }

  function addCompEl(kind: ElementKind) {
    const el = createDefaultElement(kind, draft.elements.length + 1);
    updateElements((els) => [...els, el]);
    selectedElIds = [el.id];
  }

  function handleAlign(mode: AlignMode) {
    updateElements((els) => alignElements(els, selectedElIds, mode));
  }

  function handleDistribute(mode: DistributeMode) {
    updateElements((els) => distributeElements(els, selectedElIds, mode));
  }

  function handleDuplicate() {
    if (!selectedElIds.length) return;
    const copies = selectedElements.map((el, i) => ({
      ...clonePlain(el),
      id: `el-${Date.now().toString(36)}-${i}`,
      xPct: Math.min(92, el.xPct + 2.5),
      yPct: Math.min(92, el.yPct + 2.5),
    }));
    updateElements((els) => [...els, ...copies]);
    selectedElIds = copies.map((c) => c.id);
  }

  function handleDelete() {
    if (!selectedElIds.length) return;
    const del = new Set(selectedElIds);
    updateElements((els) => els.filter((e) => !del.has(e.id)));
    selectedElIds = [];
  }
</script>

<div class="prop-ed-backdrop" role="dialog" tabindex="-1" aria-label="Prop Editor">
  <header class="ed-top">
    <div class="ed-left">
      <button type="button" class="btn" onclick={onClose}>Close</button>
      <input class="name-in" placeholder="Prop Name..." bind:value={draft.name} />
      <span class="sep"></span>
      <button type="button" class="btn btn-compact" onclick={() => addCompEl("liveInput")}>+ Live Cam</button>
      <button type="button" class="btn btn-compact" onclick={() => addCompEl("programPreview")}>+ Program Preview</button>
    </div>

    <div class="ed-right">
      <label class="underlay-lbl">
        <span>Preview BG</span>
        <select bind:value={underlay}>
          <option value="lyrics">Sample Lyrics</option>
          <option value="lower">Sample Lower-Third</option>
          <option value="dark">Clean Dark</option>
        </select>
      </label>
      <button type="button" class="btn" onclick={() => (showOnOpen = true)}>Show on…</button>
      <button type="button" class="btn" disabled={!draft.name.trim()} onclick={() => onSave(draft, false)}>Save</button>
      <button type="button" class="btn primary" disabled={!draft.name.trim()} onclick={() => onSave(draft, true)}>Save &amp; Go Live</button>
    </div>
  </header>

  <div class="ed-body">
    <PresentationCanvas
      {snapshot}
      deck={synthDeck}
      slide={synthSlide}
      {selectedElIds}
      {zoomPct}
      {showSafeGuides}
      onSelectEls={(ids) => (selectedElIds = ids)}
      onAddElement={(el) => updateElements((els) => [...els, el])}
      onUpdateElements={(fn) => updateElements(fn)}
      onCommitSnapshot={() => {}}
      onUpdateSlide={() => {}}
      onAlign={handleAlign}
      onDistribute={handleDistribute}
      onZoomChange={(p) => (zoomPct = p)}
      onToggleSafeGuides={() => (showSafeGuides = !showSafeGuides)}
    />

    {#if selectedElIds.length > 0}
      <ElementInspector
        slide={synthSlide}
        {selectedElements}
        {selectedElIds}
        bgAsset={null}
        media={snapshot.media}
        {copiedTextStyle}
        onSelectEls={(ids) => (selectedElIds = ids)}
        onUpdateSlide={() => {}}
        onUpdateElement={(patch) => {
          const id = selectedElIds[0];
          if (!id) return;
          updateElements((els) => els.map((e) => (e.id === id ? { ...e, ...patch } : e)));
        }}
        onUpdateElements={(fn) => updateElements(fn)}
        onDeleteElements={handleDelete}
        onDuplicateElements={handleDuplicate}
        onAlign={handleAlign}
        onDistribute={handleDistribute}
        onCopyStyle={() => {
          const el = selectedElements[0];
          if (el?.kind === "text") {
            copiedTextStyle = { fontFamily: el.fontFamily, fontSizePx: el.fontSizePx, fontWeight: el.fontWeight, color: el.color, align: el.align, bgColor: el.bgColor };
          }
        }}
        onPasteStyle={() => {
          if (!copiedTextStyle) return;
          const sel = new Set(selectedElIds);
          updateElements((els) => els.map((e) => (sel.has(e.id) && e.kind === "text" ? { ...e, ...copiedTextStyle } : e)));
        }}
        onOpenSlideTransition={() => {}}
      />
    {:else}
      <aside class="prop-settings-col">
        <div class="ps-head">PROP SETTINGS</div>
        <div class="scroll-area ps-body">
          <PropSettingsPane
            prop={draft}
            screens={snapshot.screens}
            onUpdate={(patch) => (draft = { ...draft, ...patch })}
            onOpenShowOn={() => (showOnOpen = true)}
          />
        </div>
      </aside>
    {/if}
  </div>
</div>

{#if showOnOpen}
  <PropShowOnModal
    prop={draft}
    screens={snapshot.screens}
    onSave={(routing) => { draft = { ...draft, routing }; showOnOpen = false; }}
    onClose={() => (showOnOpen = false)}
  />
{/if}

<style>
  .prop-ed-backdrop { position: fixed; inset: 0; z-index: 80; background: var(--bg-app); display: flex; flex-direction: column; }
  .ed-top { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 7px 12px; background: var(--bg-panel); border-bottom: 1px solid var(--border-hairline); }
  .ed-left, .ed-right { display: flex; align-items: center; gap: 7px; }
  .name-in { width: 210px; height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; font-weight: 600; }
  .sep { width: 1px; height: 18px; background: var(--border-hairline); }
  .underlay-lbl { display: inline-flex; align-items: center; gap: 5px; font-size: 11px; color: var(--text-secondary); }
  .underlay-lbl select { height: 25px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .ed-body { flex: 1; display: flex; min-height: 0; overflow: hidden; }
  .prop-settings-col { width: 268px; flex-shrink: 0; border-left: 1px solid var(--border-hairline); background: var(--bg-panel); display: flex; flex-direction: column; min-height: 0; }
  .ps-head { padding: 8px 10px; font-size: 10.5px; font-weight: 700; letter-spacing: 0.07em; color: var(--text-secondary); background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); }
  .ps-body { padding: 10px; }
  .btn.primary { background: rgba(220, 38, 38, 0.25); border-color: var(--accent-live); color: #ffe4e6; }
</style>
