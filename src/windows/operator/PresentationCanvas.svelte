<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { type AlignMode, type DistributeMode, type RectPct, type ResizeHandle } from "../../lib/canvasGeometry";
  import { runMarqueePointer, runMovePointer, runResizePointer, runRotatePointer } from "../../lib/canvasPointer";
  import { fontStack, mediaUrl } from "../../lib/ipc";
  import { createDefaultElement, maxRevealStep } from "../../lib/presentationTypes";
  import { observeResize } from "../../lib/resizePool";
  import { presetBgStyle, resolveItemStyle } from "../../lib/style";
  import type { ElementKind, PresentationItem, ProjectionSnapshot, Slide, SlideElement } from "../../lib/types";
  import ShaderBgCanvas from "../output/ShaderBgCanvas.svelte";
  import SlideElementsLayer from "../output/SlideElementsLayer.svelte";
  import StageCanvas from "../output/StageCanvas.svelte";
  import CanvasHandles from "./presentation/CanvasHandles.svelte";
  import CanvasToolbar from "./presentation/CanvasToolbar.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    deck: PresentationItem;
    slide: Slide;
    selectedElIds: string[];
    zoomPct: number;
    showSafeGuides: boolean;
    stepPreviewOverride?: number | null;
    onSelectEls: (ids: string[]) => void;
    onAddElement: (el: SlideElement) => void;
    onUpdateElements: (updater: (els: SlideElement[]) => SlideElement[], recordHistory?: boolean) => void;
    onCommitSnapshot: () => void;
    onUpdateSlide: (patch: Partial<Slide>) => void;
    onAlign: (mode: AlignMode) => void;
    onDistribute: (mode: DistributeMode) => void;
    onZoomChange: (pct: number) => void;
    onToggleSafeGuides: () => void;
    onDropFiles?: (paths: string[]) => void;
  }

  let {
    snapshot, deck, slide, selectedElIds, zoomPct, showSafeGuides, stepPreviewOverride = null,
    onSelectEls, onAddElement, onUpdateElements, onCommitSnapshot,
    onUpdateSlide, onAlign, onDistribute, onZoomChange, onToggleSafeGuides, onDropFiles,
  }: Props = $props();

  let centerPane = $state<HTMLDivElement | null>(null);
  let stageBox = $state<HTMLDivElement | null>(null);
  let fitWidth = $state(800);
  let stageScale = $state(1);
  let previewPlaying = $state(false);
  let previewStep = $state(999);
  let previewTimer: ReturnType<typeof setInterval> | null = null;
  let guideX = $state<number | null>(null);
  let guideY = $state<number | null>(null);
  let rotatingDeg = $state<number | null>(null);
  let marquee = $state<RectPct | null>(null);
  let editingElId = $state<string | null>(null);
  let editingText = $state("");
  let spacePanning = $state(false);
  let isPanning = $state(false);
  let showScriptureModal = $state(false);

  let slideStyle = $derived(resolveItemStyle(deck, snapshot, slide));
  let bgUrl = $derived(mediaUrl(slideStyle.bgAsset?.id));
  let bgIsVideo = $derived(Boolean(slideStyle.bgAsset && (slideStyle.bgAsset.kind === "bgVideo" || slideStyle.bgAsset.kind === "clipVideo" || slideStyle.bgAsset.mime.startsWith("video/"))));
  let frameWidthPx = $derived(zoomPct === 0 ? fitWidth : Math.round((1280 * zoomPct) / 100));

  let unlistenDrop: (() => void) | null = null;
  onMount(() => {
    const updateSizes = () => {
      if (centerPane && centerPane.clientWidth > 0 && centerPane.clientHeight > 0) {
        const availW = Math.max(240, centerPane.clientWidth - 36);
        const availH = Math.max(135, centerPane.clientHeight - 36);
        fitWidth = Math.min(availW, Math.floor((availH * 16) / 9), 1120);
      }
      if (stageBox && stageBox.clientWidth > 0 && stageBox.clientHeight > 0) {
        stageScale = Math.min(stageBox.clientWidth / 1280, stageBox.clientHeight / 720);
      }
    };
    updateSizes();
    const stop1 = centerPane ? observeResize(centerPane, updateSizes) : () => {};
    const stop2 = stageBox ? observeResize(stageBox, updateSizes) : () => {};
    void getCurrentWebview().onDragDropEvent((ev) => {
      if (ev.payload.type === "drop" && ev.payload.paths.length > 0) onDropFiles?.(ev.payload.paths);
    }).then((fn) => { unlistenDrop = fn; }).catch(() => {});
    return () => { stop1(); stop2(); };
  });

  onDestroy(() => {
    if (previewTimer) clearInterval(previewTimer);
    unlistenDrop?.();
  });

  function addEl(kind: ElementKind) {
    const z = (slide.elements?.length ?? 0) + 1;
    const el = createDefaultElement(kind, z);
    if (kind === "image") {
      const firstImg = snapshot.media.find((m) => m.kind === "bgImage" || m.kind === "logo" || m.mime.startsWith("image/"));
      if (firstImg) el.mediaId = firstImg.id;
    } else if (kind === "video") {
      const firstVid = snapshot.media.find((m) => m.kind === "clipVideo" || m.kind === "bgVideo" || m.mime.startsWith("video/"));
      if (firstVid) el.mediaId = firstVid.id;
    }
    onAddElement(el);
    onSelectEls([el.id]);
  }

  function toggleMotionPreview() {
    if (previewTimer) { clearInterval(previewTimer); previewTimer = null; }
    if (previewPlaying) { previewPlaying = false; previewStep = 999; return; }
    const maxS = maxRevealStep(slide);
    previewPlaying = true;
    previewStep = 0;
    if (maxS === 0) {
      previewTimer = setTimeout(() => { previewPlaying = false; previewStep = 999; }, 1600) as unknown as ReturnType<typeof setInterval>;
      return;
    }
    let cur = 0;
    previewTimer = setInterval(() => {
      cur += 1;
      if (cur > maxS) {
        if (previewTimer) clearInterval(previewTimer);
        previewTimer = null; previewPlaying = false; previewStep = 999;
      } else previewStep = cur;
    }, 950);
  }

  function startInlineEdit(el: SlideElement) {
    if (el.kind !== "text") return;
    editingElId = el.id;
    editingText = el.text;
  }

  function commitInlineEdit() {
    if (!editingElId) return;
    const targetId = editingElId, nextTxt = editingText;
    editingElId = null;
    onUpdateElements((els) => els.map((e) => (e.id === targetId ? { ...e, text: nextTxt } : e)), true);
  }

  function handlePanePan(e: PointerEvent) {
    if (!spacePanning || zoomPct <= 0 || !centerPane || e.button !== 0) return false;
    e.preventDefault(); e.stopPropagation();
    isPanning = true;
    const sx = e.clientX, sy = e.clientY, sl = centerPane.scrollLeft, st = centerPane.scrollTop;
    const onMove = (mv: PointerEvent) => {
      if (!centerPane) return;
      centerPane.scrollLeft = sl - (mv.clientX - sx);
      centerPane.scrollTop = st - (mv.clientY - sy);
    };
    const onUp = () => { isPanning = false; window.removeEventListener("pointermove", onMove); window.removeEventListener("pointerup", onUp); };
    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    return true;
  }

  function handleMarquee(e: PointerEvent) {
    if (handlePanePan(e) || e.button !== 0 || previewPlaying) return;
    commitInlineEdit();
    const interactive = (slide.elements ?? []).filter((el) => !el.hidden && !el.locked);
    runMarqueePointer(e, stageBox, interactive, (b) => (marquee = b), onSelectEls);
  }

  function handleMove(e: PointerEvent, el: SlideElement) {
    if (handlePanePan(e) || editingElId === el.id || e.button !== 0) return;
    e.stopPropagation(); e.preventDefault();
    let activeIds = selectedElIds;
    if (e.shiftKey) {
      activeIds = activeIds.includes(el.id) ? activeIds.filter((id) => id !== el.id) : [...activeIds, el.id];
      onSelectEls(activeIds); return;
    }
    if (!activeIds.includes(el.id)) { activeIds = [el.id]; onSelectEls(activeIds); }
    runMovePointer(e, stageBox, el, activeIds, slide.elements ?? [], onCommitSnapshot, (gx, gy) => { guideX = gx; guideY = gy; }, onUpdateElements);
  }

  function handleResize(e: PointerEvent, el: SlideElement, handle: ResizeHandle) {
    e.stopPropagation(); e.preventDefault();
    runResizePointer(e, stageBox, el, handle, onCommitSnapshot, onUpdateElements);
  }

  function handleRotate(e: PointerEvent, el: SlideElement) {
    e.stopPropagation(); e.preventDefault();
    runRotatePointer(e, stageBox, el, onCommitSnapshot, (d) => (rotatingDeg = d), onUpdateElements);
  }

  function onWinKey(e: KeyboardEvent, down: boolean) {
    const tag = (e.target as HTMLElement | null)?.tagName;
    if (tag === "TEXTAREA" || tag === "INPUT" || tag === "SELECT") return;
    if (e.code === "Space" && zoomPct > 0) {
      if (down) e.preventDefault();
      spacePanning = down;
    }
  }
</script>

<svelte:window onkeydown={(e) => onWinKey(e, true)} onkeyup={(e) => onWinKey(e, false)} />

<div class="canvas-pane">
  <CanvasToolbar
    {slide} media={snapshot.media} selectedCount={selectedElIds.length} {zoomPct} {showSafeGuides} {previewPlaying}
    onAddEl={addEl} onOpenScripture={() => (showScriptureModal = true)}
    {onUpdateSlide} {onAlign} {onDistribute} {onZoomChange} {onToggleSafeGuides} onToggleMotionPreview={toggleMotionPreview}
  />

  <div bind:this={centerPane} class="canvas-center" class:scrollable={zoomPct > 0} class:pan-ready={spacePanning && zoomPct > 0} class:panning={isPanning}>
    <div bind:this={stageBox} class="stage-frame" style:width="{frameWidthPx}px" role="presentation" onpointerdown={handleMarquee}>
      {#if previewPlaying || stepPreviewOverride !== null}
        <StageCanvas style={slideStyle} text={slide.lines} item={deck} {slide} transitions={snapshot.transitions ?? null} revealStep={stepPreviewOverride ?? previewStep} animateMotion={true} />
      {:else}
        <div class="edit-bg bg-preset-{slideStyle.bgPreset}" style:background={presetBgStyle(slideStyle.bgPreset)}>
          {#if bgUrl && bgIsVideo}<video class="bg-el" src={bgUrl} autoplay loop muted playsinline style:object-fit={slideStyle.bgFit}></video>
          {:else if bgUrl}<img class="bg-el" src={bgUrl} alt="" style:object-fit={slideStyle.bgFit} />
          {:else if slideStyle.bgPreset.startsWith("shader:")}<ShaderBgCanvas preset={slideStyle.bgPreset} />{/if}
          {#if slideStyle.scrimOpacity > 0}<div class="edit-scrim" style:opacity={slideStyle.scrimOpacity}></div>{/if}
        </div>
        <div class="vport">
          <div class="v1280" style:transform="scale({stageScale})">
            <SlideElementsLayer elements={(slide.elements ?? []).filter((x) => x.id !== editingElId)} revealStep={999} slideKey={slide.id} animate={false} />
            {#if editingElId}
              {@const ed = (slide.elements ?? []).find((x) => x.id === editingElId)}
              {#if ed}
                <textarea
                  class="wysiwyg-ta"
                  style:left="{ed.xPct}%" style:top="{ed.yPct}%" style:width="{ed.wPct}%" style:height="{ed.hPct}%"
                  style:font-family={fontStack(ed.fontFamily)} style:font-size="{ed.fontSizePx}px" style:font-weight={ed.fontWeight}
                  style:color={ed.color} style:text-align={ed.align} style:background={ed.bgColor ?? "rgba(15,23,42,0.45)"}
                  style:border-radius="{ed.borderRadiusPx ?? 10}px" style:padding="{ed.paddingPx ?? 12}px"
                  bind:value={editingText}
                  onpointerdown={(e) => e.stopPropagation()} onclick={(e) => e.stopPropagation()} onblur={commitInlineEdit}
                  onkeydown={(e) => { if (e.key === "Escape" || ((e.metaKey || e.ctrlKey) && e.key === "Enter")) commitInlineEdit(); }}
                ></textarea>
              {/if}
            {/if}
          </div>
        </div>
        {#if showSafeGuides}<div class="safe-90"></div><div class="safe-80"></div><div class="safe-cx"></div><div class="safe-cy"></div>{/if}
        {#if guideX !== null}<div class="guide-v" style:left="{guideX}%"></div>{/if}
        {#if guideY !== null}<div class="guide-h" style:top="{guideY}%"></div>{/if}
        {#if marquee}<div class="marquee" style:left="{marquee.xPct}%" style:top="{marquee.yPct}%" style:width="{marquee.wPct}%" style:height="{marquee.hPct}%"></div>{/if}
        {#each (slide.elements ?? []).filter((x) => !x.hidden) as el (el.id)}
          {@const isSel = selectedElIds.includes(el.id)}
          <div
            class="hit-box" class:sel={isSel} class:locked={el.locked}
            style:left="{el.xPct}%" style:top="{el.yPct}%" style:width="{el.wPct}%"
            style:height="{el.kind === 'shape' && el.shapeKind === 'line' ? '12px' : `${el.hPct}%`}"
            style:transform={el.rotationDeg ? `rotate(${el.rotationDeg}deg)` : undefined}
            style:pointer-events={el.locked ? "none" : "auto"}
            role="button" tabindex="0"
            onpointerdown={(e) => { if (!el.locked) handleMove(e, el); }}
            ondblclick={(e) => { e.stopPropagation(); if (!el.locked) startInlineEdit(el); }}
            onkeydown={(e) => { if (e.key === "Enter" && !el.locked) onSelectEls([el.id]); }}
          >
            {#if (el.motion?.revealStep ?? 0) > 0}<span class="step-badge tabular">#{el.motion.revealStep}</span>{/if}
            {#if isSel && selectedElIds.length === 1 && editingElId !== el.id}
              <CanvasHandles element={el} {rotatingDeg} onStartResize={(ev, h) => handleResize(ev, el, h)} onStartRotate={(ev) => handleRotate(ev, el)} />
            {/if}
          </div>
        {/each}
      {/if}
    </div>
  </div>
</div>

{#if showScriptureModal}
  {#await import("./presentation/ScriptureInsertModal.svelte") then { default: ScriptureInsertModal }}
    <ScriptureInsertModal
      onInsertElements={(newEls) => {
        onUpdateElements((els) => [...els, ...newEls], true);
        onSelectEls(newEls.map((e) => e.id));
      }}
      onClose={() => (showScriptureModal = false)}
    />
  {/await}
{/if}

<style>
  .canvas-pane { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; background: var(--bg-app); }
  .canvas-center { flex: 1; display: flex; align-items: center; justify-content: center; padding: 18px; min-width: 0; min-height: 0; overflow: hidden; }
  .canvas-center.scrollable { overflow: auto; align-items: flex-start; justify-content: flex-start; }
  .canvas-center.pan-ready { cursor: grab; }
  .canvas-center.panning { cursor: grabbing; }
  .stage-frame { position: relative; flex-shrink: 0; aspect-ratio: 16 / 9; background: #000; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; box-shadow: 0 14px 36px rgba(0,0,0,0.45); user-select: none; }
  .edit-bg, .bg-el, .edit-scrim, .vport { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .edit-scrim { background: radial-gradient(circle at center, rgba(0,0,0,0.45) 0%, #000 100%); }
  .vport { display: flex; align-items: center; justify-content: center; }
  .v1280 { width: 1280px; height: 720px; flex-shrink: 0; transform-origin: center center; position: relative; }
  .wysiwyg-ta { position: absolute; pointer-events: auto; border: 1.5px solid var(--accent-preview); outline: none; resize: none; line-height: 1.24; overflow: hidden; z-index: 20; }
  .safe-90, .safe-80, .safe-cx, .safe-cy { position: absolute; pointer-events: none; z-index: 6; }
  .safe-90 { inset: 5%; border: 1px dashed rgba(56, 189, 248, 0.38); }
  .safe-80 { inset: 10%; border: 1px dashed rgba(251, 191, 36, 0.35); }
  .safe-cx { top: 50%; left: 48%; right: 48%; height: 1px; background: rgba(255,255,255,0.28); }
  .safe-cy { left: 50%; top: 47%; bottom: 47%; width: 1px; background: rgba(255,255,255,0.28); }
  .guide-v { position: absolute; top: 0; bottom: 0; width: 1px; background: #22d3ee; pointer-events: none; z-index: 8; }
  .guide-h { position: absolute; left: 0; right: 0; height: 1px; background: #22d3ee; pointer-events: none; z-index: 8; }
  .marquee { position: absolute; border: 1px solid #38bdf8; background: rgba(56, 189, 248, 0.14); pointer-events: none; z-index: 15; }
  .hit-box { position: absolute; border: 1px dashed rgba(255,255,255,0.16); cursor: move; }
  .hit-box:hover { border-color: rgba(59, 130, 246, 0.6); }
  .hit-box.sel { border: 1.5px solid var(--accent-preview); background: rgba(59, 130, 246, 0.06); }
  .step-badge { position: absolute; top: 3px; left: 3px; font-family: var(--font-mono); font-size: 9.5px; font-weight: 700; padding: 0 4px; border-radius: 3px; background: rgba(245, 158, 11, 0.85); color: #111; }
</style>
