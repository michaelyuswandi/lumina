<script lang="ts">
  import { untrack } from "svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import IconButton from "../../components/ui/IconButton.svelte";
  import { alignElements, distributeElements, type AlignMode, type DistributeMode } from "../../lib/canvasGeometry";
  import { exportDeckAsPngPack } from "../../lib/deckExport";
  import { exportDeckAsPdf } from "../../lib/deckPdfExport";
  import { importPresentationFiles } from "../../lib/deckImport";
  import { api } from "../../lib/ipc";
  import { clonePlain, createBlankDeck, createBlankSlide, createDefaultElement } from "../../lib/presentationTypes";
  import type { SlideLayoutDef } from "../../lib/slideLayouts";
  import { resolveItemStyle } from "../../lib/style";
  import { DEFAULT_TRANSITION_CONFIG } from "../../lib/transitions";
  import type { MediaAsset, PresentationItem, ProjectionSnapshot, Slide, SlideElement, TransitionConfig, TransitionSpec } from "../../lib/types";
  import ElementInspector from "./ElementInspector.svelte";
  import PresentationCanvas from "./PresentationCanvas.svelte";
  import TransitionPicker, { type TransitionPickerMode } from "./TransitionPicker.svelte";
  import EditorTopBar from "./presentation/EditorTopBar.svelte";
  import SlideFilmstrip from "./presentation/SlideFilmstrip.svelte";
  import UnsavedModal from "./presentation/UnsavedModal.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    editingItem: PresentationItem | null;
    isCurrentlyLive: boolean;
    onBack: () => void;
    onSave: (item: PresentationItem, addToSchedule: boolean, applyToLive: boolean) => void;
    onSaveTransitionsConfig: (next: TransitionConfig) => void;
  }

  let { snapshot, editingItem, isCurrentlyLive, onBack, onSave, onSaveTransitionsConfig }: Props = $props();

  let initialSnap = untrack(() => clonePlain(editingItem ?? createBlankDeck()));
  let draft = $state<PresentationItem>(clonePlain(initialSnap));
  let savedHash = $state(JSON.stringify(initialSnap));
  let undoStack = $state<PresentationItem[]>([]);
  let redoStack = $state<PresentationItem[]>([]);
  let activeIdx = $state(0);
  let selectedElIds = $state<string[]>([]);
  let copiedElements = $state<SlideElement[]>([]);
  let copiedTextStyle = $state<Partial<SlideElement> | null>(null);
  let pickerMode = $state<TransitionPickerMode | null>(null);
  let zoomPct = $state(0);
  let showSafeGuides = $state(false);
  let showUnsavedModal = $state(false);
  let stepPreviewOverride = $state<number | null>(null);
  let autoPushOnSave = $state(false);
  let exporting = $state(false);
  let exportToast = $state<{ msg: string; revealPath?: string } | null>(null);

  let isDirty = $derived(JSON.stringify(draft) !== savedHash);
  let activeSlide = $derived(draft.slides[activeIdx] ?? draft.slides[0]);
  let selectedElements = $derived((activeSlide?.elements ?? []).filter((e) => selectedElIds.includes(e.id)));
  let activeBgAsset = $derived(resolveItemStyle(draft, snapshot, activeSlide).bgAsset);
  let visualMedia = $derived(snapshot.media.filter((m) => m.kind !== "audio" && m.kind !== "liveInput"));

  function pushHistory() { undoStack = [...undoStack.slice(-39), clonePlain(draft)]; redoStack = []; }
  function commitChange(mutator: (cur: PresentationItem) => void) { pushHistory(); const next = clonePlain(draft); mutator(next); draft = next; }

  function undo() {
    if (undoStack.length === 0) return;
    const prev = undoStack[undoStack.length - 1];
    undoStack = undoStack.slice(0, -1); redoStack = [...redoStack, clonePlain(draft)]; draft = prev;
    activeIdx = Math.min(activeIdx, draft.slides.length - 1); selectedElIds = [];
  }
  function redo() {
    if (redoStack.length === 0) return;
    const next = redoStack[redoStack.length - 1];
    redoStack = redoStack.slice(0, -1); undoStack = [...undoStack, clonePlain(draft)]; draft = next;
    activeIdx = Math.min(activeIdx, draft.slides.length - 1); selectedElIds = [];
  }

  function saveDeck(addToSchedule: boolean, applyToLive: boolean) {
    const clean = clonePlain(draft);
    savedHash = JSON.stringify(clean);
    onSave(clean, addToSchedule, applyToLive);
  }
  function handleBackClick() { if (isDirty) showUnsavedModal = true; else onBack(); }
  function updateSlide(patch: Partial<Slide>) { commitChange((d) => { d.slides = d.slides.map((s, i) => (i === activeIdx ? { ...s, ...patch } : s)); }); }

  function applyBgToAllSlides() {
    if (!activeSlide) return;
    const { backgroundMediaId, backgroundColor, backgroundPreset, scrimOpacity } = activeSlide;
    commitChange((d) => {
      d.slides = d.slides.map((s) => ({ ...s, backgroundMediaId, backgroundColor, backgroundPreset, scrimOpacity }));
    });
  }

  function updateElements(updater: (els: SlideElement[]) => SlideElement[], recordHistory = true) {
    if (!recordHistory) { draft.slides = draft.slides.map((s, i) => (i === activeIdx ? { ...s, elements: updater(s.elements ?? []) } : s)); return; }
    commitChange((d) => { const sl = d.slides[activeIdx]; if (sl) sl.elements = updater(sl.elements ?? []); });
  }

  function duplicateSelected() {
    if (selectedElements.length === 0) { duplicateSlide(activeIdx); return; }
    const copies = selectedElements.map((el, i) => ({ ...clonePlain(el), id: `el-${Date.now().toString(36)}-${i}`, xPct: Math.min(88, el.xPct + 2.5), yPct: Math.min(88, el.yPct + 2.5) }));
    updateElements((els) => [...els, ...copies], true);
    selectedElIds = copies.map((c) => c.id);
  }
  function deleteSelected() {
    if (selectedElIds.length === 0) return;
    const del = new Set(selectedElIds);
    updateElements((els) => els.filter((e) => !del.has(e.id)), true);
    selectedElIds = [];
  }
  function groupSelected() {
    if (selectedElIds.length < 2) return;
    const gid = `grp-${Date.now().toString(36)}`, sel = new Set(selectedElIds);
    updateElements((els) => els.map((e) => (sel.has(e.id) ? { ...e, groupId: gid } : e)), true);
  }
  function ungroupSelected() {
    if (selectedElIds.length === 0) return;
    const sel = new Set(selectedElIds);
    updateElements((els) => els.map((e) => (sel.has(e.id) ? { ...e, groupId: null } : e)), true);
  }

  function onKeydown(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement | null)?.tagName;
    if (tag === "TEXTAREA" || tag === "INPUT" || tag === "SELECT") return;
    const mod = e.metaKey || e.ctrlKey, k = e.key.toLowerCase();
    if (mod && k === "z") { e.preventDefault(); if (e.shiftKey) redo(); else undo(); }
    else if (mod && e.key === "Enter" && e.shiftKey) { e.preventDefault(); saveDeck(true, true); }
    else if (mod && k === "s") { e.preventDefault(); saveDeck(false, autoPushOnSave && isCurrentlyLive); }
    else if (mod && k === "d") { e.preventDefault(); duplicateSelected(); }
    else if (mod && k === "g") { e.preventDefault(); if (e.shiftKey) ungroupSelected(); else groupSelected(); }
    else if (mod && k === "c" && selectedElements.length > 0) { e.preventDefault(); copiedElements = clonePlain(selectedElements); }
    else if (mod && k === "v" && copiedElements.length > 0) {
      e.preventDefault();
      const pasted = copiedElements.map((el, i) => ({ ...clonePlain(el), id: `el-${Date.now().toString(36)}-${i}`, xPct: Math.min(88, el.xPct + 2), yPct: Math.min(88, el.yPct + 2) }));
      updateElements((els) => [...els, ...pasted], true); selectedElIds = pasted.map((p) => p.id);
    }
    else if (mod && k === "a") { e.preventDefault(); selectedElIds = (activeSlide?.elements ?? []).map((el) => el.id); }
    else if (mod && e.key === "0") { e.preventDefault(); zoomPct = 0; }
    else if ((e.key === "Delete" || e.key === "Backspace") && selectedElIds.length > 0) { e.preventDefault(); deleteSelected(); }
    else if (e.key === "Escape") { selectedElIds = []; }
    else if (e.key === "[" && activeIdx > 0) { activeIdx -= 1; selectedElIds = []; }
    else if (e.key === "]" && activeIdx < draft.slides.length - 1) { activeIdx += 1; selectedElIds = []; }
    else if (["ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight"].includes(e.key) && selectedElIds.length > 0) {
      e.preventDefault();
      const step = e.shiftKey ? 2 : 0.25, dx = e.key === "ArrowRight" ? step : e.key === "ArrowLeft" ? -step : 0, dy = e.key === "ArrowDown" ? step : e.key === "ArrowUp" ? -step : 0;
      const sel = new Set(selectedElIds);
      updateElements((els) => els.map((el) => (sel.has(el.id) ? { ...el, xPct: Math.round((el.xPct + dx) * 100) / 100, yPct: Math.round((el.yPct + dy) * 100) / 100 } : el)), true);
    }
  }

  function addSlide(layout?: SlideLayoutDef) {
    const next = layout ? layout.build(draft.slides.length + 1) : createBlankSlide(draft.slides.length + 1);
    commitChange((d) => { d.slides = [...d.slides, next]; });
    activeIdx = draft.slides.length - 1; selectedElIds = next.elements?.[0]?.id ? [next.elements[0].id] : [];
  }
  function addMediaSlide(asset: MediaAsset) {
    const isVid = asset.kind === "bgVideo" || asset.kind === "clipVideo" || asset.mime.startsWith("video/");
    const s = createBlankSlide(draft.slides.length + 1);
    s.elements = []; s.backgroundMediaId = asset.id; s.label = asset.name.slice(0, 14) || s.label;
    if (isVid) s.videoSettings = { loopVideo: true, startSec: null, endSec: null, playbackRate: null, muted: true };
    commitChange((d) => { d.slides = [...d.slides, s]; }); activeIdx = draft.slides.length - 1; selectedElIds = [];
  }
  function duplicateSlide(idx: number) {
    const src = draft.slides[idx]; if (!src) return;
    const copy: Slide = clonePlain(src); copy.id = `s-${Date.now().toString(36)}`; copy.label = `${src.label} Copy`;
    commitChange((d) => { d.slides.splice(idx + 1, 0, copy); }); activeIdx = idx + 1; selectedElIds = [];
  }
  function removeSlide(idx: number) {
    if (draft.slides.length <= 1) return;
    commitChange((d) => { d.slides = d.slides.filter((_, i) => i !== idx); }); activeIdx = Math.min(activeIdx, draft.slides.length - 1); selectedElIds = [];
  }
  function reorderSlide(fromIdx: number, toIdx: number) {
    if (fromIdx === toIdx) return;
    commitChange((d) => { const [moved] = d.slides.splice(fromIdx, 1); d.slides.splice(toIdx, 0, moved); }); activeIdx = toIdx;
  }
  function copySelectedStyle() {
    const el = selectedElements[0]; if (!el || el.kind !== "text") return;
    copiedTextStyle = { fontFamily: el.fontFamily, fontSizePx: el.fontSizePx, fontWeight: el.fontWeight, color: el.color, align: el.align, bgColor: el.bgColor, borderRadiusPx: el.borderRadiusPx, paddingPx: el.paddingPx, listStyle: el.listStyle };
  }
  function applyTransitionOverride(spec: TransitionSpec | null) {
    if (pickerMode === "item") commitChange((d) => { d.transition = spec; });
    else if (pickerMode === "slideIn") updateSlide({ transitionIn: spec });
    else if (pickerMode === "slideOut") updateSlide({ transitionOut: spec });
  }

  async function handleCanvasDropFiles(paths: string[]) {
    const mediaPaths = paths.filter((p) => /\.(png|jpe?g|webp|gif|mp4|mov|m4v|webm|mkv)$/i.test(p));
    const docPaths = paths.filter((p) => /\.(pdf|pptx|key)$/i.test(p));
    if (docPaths.length > 0) void importPresentationFiles(docPaths, false);
    if (mediaPaths.length === 0) return;
    try {
      const nextSnap = await api.importMediaFiles(mediaPaths, null);
      const added = mediaPaths.map((p) => nextSnap.media.find((m) => m.path === p || m.name === p.split(/[/\\]/).pop())).filter((m): m is MediaAsset => Boolean(m));
      if (added.length === 0) return;
      const newEls = added.map((asset, i) => {
        const isVid = asset.kind === "bgVideo" || asset.kind === "clipVideo" || asset.mime.startsWith("video/");
        const el = createDefaultElement(isVid ? "video" : "image", (activeSlide?.elements?.length ?? 0) + 1 + i);
        el.mediaId = asset.id; el.xPct = 18 + i * 3; el.yPct = 18 + i * 3; el.wPct = 42; el.hPct = 48;
        return el;
      });
      updateElements((els) => [...els, ...newEls], true);
      selectedElIds = newEls.map((e) => e.id);
    } catch {}
  }

  function showToast(msg: string, revealPath?: string) {
    exportToast = { msg, revealPath };
    setTimeout(() => { exportToast = null; }, 5500);
  }
  async function handleExportPng() {
    if (exporting) return; exporting = true; exportToast = null;
    try { const res = await exportDeckAsPngPack(draft, snapshot); if (res) showToast(`Exported ${res.count} PNG slides`, res.folder); }
    catch (err) { showToast(err instanceof Error ? err.message : String(err)); }
    finally { exporting = false; }
  }
  async function handleExportPdf(includeNotes: boolean) {
    if (exporting) return; exporting = true; exportToast = null;
    try { const res = await exportDeckAsPdf(draft, snapshot, includeNotes); if (res) showToast(`Exported PDF (${res.count} slides)`, res.filePath); }
    catch (err) { showToast(err instanceof Error ? err.message : String(err)); }
    finally { exporting = false; }
  }
</script>

<svelte:window onkeydown={onKeydown} />

<div class="editor-shell">
  <EditorTopBar
    {draft} canUndo={undoStack.length > 0} canRedo={redoStack.length > 0} {isDirty} {isCurrentlyLive} {autoPushOnSave} {exporting}
    onBack={handleBackClick} onTitleInput={(t) => commitChange((d) => { d.title = t; })} onUndo={undo} onRedo={redo}
    onToggleStream={() => commitChange((d) => { d.sendToStream = d.sendToStream === false; })}
    onChangeLoop={(v) => commitChange((d) => { d.loopEnabled = v > 0; if (v > 0) d.loopIntervalSec = v; })}
    onOpenDeckTx={() => (pickerMode = "item")} onToggleAutoPush={() => (autoPushOnSave = !autoPushOnSave)}
    onExportPng={() => void handleExportPng()} onExportPdf={(n) => void handleExportPdf(n)} onSave={saveDeck}
  />
  {#if exportToast}
    <div class="export-toast">
      <span>{exportToast.msg}</span>
      {#if exportToast.revealPath}
        <IconButton icon="folder-open" label="Reveal in Finder" variant="ghost" onclick={() => { if (exportToast?.revealPath) void revealItemInDir(exportToast.revealPath); }} />
      {/if}
    </div>
  {/if}

  <div class="ed-body">
    <SlideFilmstrip
      deck={draft} {snapshot} {activeIdx} {visualMedia}
      onSelectSlide={(idx) => { activeIdx = idx; selectedElIds = []; stepPreviewOverride = null; }}
      onAddSlide={addSlide} onAddMediaSlide={addMediaSlide} onDuplicateSlide={duplicateSlide} onRemoveSlide={removeSlide} onReorderSlide={reorderSlide}
      onSetSlideStream={(idx, val) => commitChange((d) => { if (d.slides[idx]) d.slides[idx].sendToStream = val; })}
      onToggleSlideDisabled={(idx) => commitChange((d) => { if (d.slides[idx]) d.slides[idx].disabled = !d.slides[idx].disabled; })}
    />

    {#if activeSlide}
      <PresentationCanvas
        {snapshot} deck={draft} slide={activeSlide} {selectedElIds} {zoomPct} {showSafeGuides} {stepPreviewOverride}
        onSelectEls={(ids) => (selectedElIds = ids)} onAddElement={(el) => updateElements((els) => [...els, el], true)}
        onUpdateElements={updateElements} onCommitSnapshot={pushHistory} onUpdateSlide={updateSlide} onApplyBgToAll={applyBgToAllSlides}
        onDuplicateElements={duplicateSelected} onDeleteElements={deleteSelected} onGroup={groupSelected} onUngroup={ungroupSelected}
        onAlign={(m: AlignMode) => updateElements((els) => alignElements(els, selectedElIds, m), true)}
        onDistribute={(m: DistributeMode) => updateElements((els) => distributeElements(els, selectedElIds, m), true)}
        onZoomChange={(p) => (zoomPct = p)} onToggleSafeGuides={() => (showSafeGuides = !showSafeGuides)}
        onDropFiles={(paths) => { void handleCanvasDropFiles(paths); }}
      />
      <ElementInspector
        slide={activeSlide} {selectedElements} {selectedElIds} bgAsset={activeBgAsset} media={snapshot.media} {copiedTextStyle} {snapshot} deckItem={draft}
        onSelectEls={(ids) => (selectedElIds = ids)} onUpdateSlide={updateSlide} onApplyBgToAll={applyBgToAllSlides}
        onUpdateElement={(patch) => { const id = selectedElIds[0]; if (id) updateElements((els) => els.map((e) => (e.id === id ? { ...e, ...patch } : e)), true); }}
        onUpdateElements={updateElements} onDeleteElements={deleteSelected} onDuplicateElements={duplicateSelected}
        onGroup={groupSelected} onUngroup={ungroupSelected}
        onAlign={(m: AlignMode) => updateElements((els) => alignElements(els, selectedElIds, m), true)}
        onDistribute={(m: DistributeMode) => updateElements((els) => distributeElements(els, selectedElIds, m), true)}
        onCopyStyle={copySelectedStyle}
        onPasteStyle={() => { const id = selectedElIds[0]; if (id && copiedTextStyle) updateElements((els) => els.map((e) => (e.id === id ? { ...e, ...copiedTextStyle } : e)), true); }}
        onOpenSlideTransition={(m) => (pickerMode = m)} onStepPreview={(s) => (stepPreviewOverride = s)}
      />
    {/if}
  </div>
</div>

{#if pickerMode}
  <TransitionPicker
    config={snapshot.transitions ?? DEFAULT_TRANSITION_CONFIG} mode={pickerMode} initialScope="presentations"
    currentOverride={pickerMode === "item" ? (draft.transition ?? null) : pickerMode === "slideIn" ? (activeSlide?.transitionIn ?? null) : (activeSlide?.transitionOut ?? null)}
    targetLabel={pickerMode === "item" ? `Deck: ${draft.title}` : `Slide ${activeIdx + 1} • ${pickerMode === "slideIn" ? "Entrance" : "Exit"}`}
    onSaveConfig={onSaveTransitionsConfig} onApplyOverride={applyTransitionOverride} onClose={() => (pickerMode = null)}
  />
{/if}

{#if showUnsavedModal}
  <UnsavedModal title={draft.title} onDiscard={() => { showUnsavedModal = false; onBack(); }} onCancel={() => (showUnsavedModal = false)} onSaveAndClose={() => { showUnsavedModal = false; saveDeck(false, false); onBack(); }} />
{/if}

<style>
  .editor-shell { display: flex; flex-direction: column; flex: 1; min-height: 0; background: var(--bg-app); position: relative; }
  .export-toast { position: absolute; top: 46px; right: 14px; z-index: 90; display: inline-flex; align-items: center; gap: 8px; padding: 4px 10px; border-radius: 6px; background: rgba(16, 185, 129, 0.22); border: 1px solid var(--accent-logo); color: #a7f3d0; font-size: 11px; font-weight: 600; box-shadow: 0 8px 20px rgba(0,0,0,0.45); }
  .ed-body { display: flex; flex: 1; min-height: 0; overflow: hidden; }
</style>
