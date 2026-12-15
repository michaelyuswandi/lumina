<script lang="ts">
  import {
    isTemplateModified,
    resolveTemplatePreviewStyle,
    SAMPLE_PRESETS,
  } from "../../lib/templateEditorHelpers";
  import type { PresentationTemplate, ProjectionSnapshot } from "../../lib/types";
  import TemplateInspectorSidebar from "./TemplateInspectorSidebar.svelte";
  import TemplateStagePreview from "./TemplateStagePreview.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    initialTemplateId?: string | null;
    onClose: () => void;
    onSaveTemplate: (tpl: PresentationTemplate) => void;
    onDeleteTemplate: (id: string) => void;
    onSetActive: (id: string) => void;
  }

  let { snapshot, initialTemplateId = null, onClose, onSaveTemplate, onDeleteTemplate, onSetActive }: Props = $props();
  let selectedId = $state("");
  let loadedId = $state("");
  let draft = $state<PresentationTemplate | null>(null);
  let showGuides = $state(true);
  let sampleIdx = $state(0);
  let useCustomSample = $state(false);
  let customSample = $state(SAMPLE_PRESETS[0].text);
  let transitionPulse = $state(0);
  let pendingNewPrevIds = $state<Set<string> | null>(null);

  $effect(() => {
    if (pendingNewPrevIds) {
      const created = snapshot.templates.find((t) => !pendingNewPrevIds!.has(t.id));
      if (created) {
        pendingNewPrevIds = null;
        selectedId = created.id;
        loadedId = created.id;
        draft = { ...created };
        return;
      }
    }
    if (initialTemplateId && snapshot.templates.some((t) => t.id === initialTemplateId) && !selectedId) {
      selectedId = initialTemplateId;
    } else if (!selectedId || !snapshot.templates.some((t) => t.id === selectedId)) {
      selectedId = snapshot.activeTemplateId;
    }
    if (selectedId && (selectedId !== loadedId || !draft)) {
      const found = snapshot.templates.find((t) => t.id === selectedId);
      if (found) {
        draft = { ...found };
        loadedId = selectedId;
      }
    }
  });

  let savedSource = $derived(snapshot.templates.find((t) => t.id === selectedId) ?? null);
  let isDirty = $derived(Boolean(draft && savedSource && isTemplateModified(draft, savedSource)));
  let activeSampleText = $derived.by(() => {
    const base = useCustomSample ? customSample : SAMPLE_PRESETS[sampleIdx % SAMPLE_PRESETS.length].text;
    // Append zero-width space toggling on manual Test Transition so StageCanvas retriggers animation cleanly
    return transitionPulse % 2 === 1 ? `${base}\u200B` : base;
  });
  let previewStyle = $derived(draft ? resolveTemplatePreviewStyle(draft, snapshot) : null);

  function selectTemplate(t: PresentationTemplate) {
    selectedId = t.id;
    loadedId = t.id;
    draft = { ...t };
  }

  function createNew(fromCurrent: boolean) {
    const base = fromCurrent && draft ? draft : snapshot.templates[0];
    const next: PresentationTemplate = {
      ...base,
      id: "",
      name: fromCurrent && draft ? `${draft.name} Copy` : "New Template",
    };
    pendingNewPrevIds = new Set(snapshot.templates.map((t) => t.id));
    onSaveTemplate(next);
  }

  function handleSave() {
    if (draft) onSaveTemplate(draft);
  }

  function testTransition() {
    if (useCustomSample) transitionPulse += 1;
    else sampleIdx = (sampleIdx + 1) % SAMPLE_PRESETS.length;
  }
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div
    class="tpl-modal"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => {
      if (e.key === "Escape") onClose();
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        handleSave();
      }
    }}
  >
    <header class="head">
      <div class="head-left">
        <span>Presentation Templates Studio</span>
        {#if isDirty}<span class="dirty-pill">Unsaved</span>{/if}
      </div>
      <button class="btn-icon" onclick={onClose} aria-label="Close">×</button>
    </header>

    <div class="tpl-body">
      <aside class="tpl-list">
        <div class="list-actions">
          <button class="btn btn-compact" onclick={() => createNew(false)}>+ New</button>
          <button class="btn btn-compact" onclick={() => createNew(true)}>Duplicate</button>
        </div>
        <div class="scroll-area list-scroll">
          {#each snapshot.templates as t (t.id)}
            <button class="tpl-row" class:selected={selectedId === t.id} onclick={() => selectTemplate(t)}>
              <span class="tpl-name">{t.name}</span>
              {#if t.id === snapshot.activeTemplateId}<span class="global-badge">GLOBAL</span>{/if}
            </button>
          {/each}
        </div>
      </aside>

      {#if draft && previewStyle}
        <TemplateStagePreview
          bind:draft
          {previewStyle}
          transitions={snapshot.transitions ?? null}
          bind:showGuides
          {activeSampleText}
          bind:sampleIdx
          bind:useCustomSample
          bind:customSample
          onTestTransition={testTransition}
        />

        <TemplateInspectorSidebar
          bind:draft
          {snapshot}
          {isDirty}
          onSave={handleSave}
          {onSetActive}
          onDelete={onDeleteTemplate}
          onTestSlide={testTransition}
        />
      {/if}
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.72); display: flex; align-items: center; justify-content: center; z-index: 65; }
  .tpl-modal { width: min(1180px, 95vw); height: min(740px, 92vh); display: flex; flex-direction: column; background: var(--bg-panel); border: 1px solid var(--border-strong); border-radius: 9px; overflow: hidden; box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55); }
  .head { display: flex; align-items: center; justify-content: space-between; height: 40px; padding: 0 14px; flex-shrink: 0; border-bottom: 1px solid var(--border-hairline); font-weight: 600; font-size: 13px; }
  .head-left { display: flex; align-items: center; gap: 8px; }
  .dirty-pill { font-size: 10px; font-weight: 600; padding: 2px 6px; border-radius: 99px; background: rgba(245, 158, 11, 0.2); color: #fcd34d; border: 1px solid rgba(245, 158, 11, 0.45); }
  .tpl-body { flex: 1; min-height: 0; display: grid; grid-template-columns: 185px minmax(0, 1fr) 340px; }
  .tpl-list { display: flex; flex-direction: column; min-height: 0; background: var(--bg-well); border-right: 1px solid var(--border-hairline); }
  .list-actions { display: flex; gap: 6px; padding: 8px; border-bottom: 1px solid var(--border-hairline); flex-shrink: 0; }
  .list-scroll { flex: 1; min-height: 0; overflow-y: auto; }
  .tpl-row { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 8px 10px; border: none; border-left: 2px solid transparent; background: transparent; text-align: left; font-size: 12px; cursor: pointer; }
  .tpl-row:hover { background: var(--bg-row-hover); }
  .tpl-row.selected { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .tpl-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .global-badge { font-family: var(--font-mono); font-size: 9px; padding: 1px 4px; border-radius: 3px; background: rgba(16, 185, 129, 0.22); color: #a7f3d0; flex-shrink: 0; }
</style>
