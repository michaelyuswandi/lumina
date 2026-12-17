<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import IconButton from "../../components/ui/IconButton.svelte";
  import type { AlignMode, DistributeMode } from "../../lib/canvasGeometry";
  import { fmtMod } from "../../lib/shortcuts";
  import type { MediaAsset, PresentationItem, ProjectionSnapshot, Slide, SlideElement } from "../../lib/types";
  import BuildOrderPanel from "./presentation/BuildOrderPanel.svelte";
  import LayersPanel from "./presentation/LayersPanel.svelte";
  import MotionTransformInspector from "./presentation/MotionTransformInspector.svelte";
  import MultiSelectInspector from "./presentation/MultiSelectInspector.svelte";
  import QrInspector from "./presentation/QrInspector.svelte";
  import ShapeImageInspector from "./presentation/ShapeImageInspector.svelte";
  import LiveCompInspector from "./presentation/LiveCompInspector.svelte";
  import SlideInspector from "./presentation/SlideInspector.svelte";
  import TextInspector from "./presentation/TextInspector.svelte";
  import TimerInspector from "./presentation/TimerInspector.svelte";
  import VideoElInspector from "./presentation/VideoElInspector.svelte";

  interface Props {
    slide: Slide;
    selectedElements: SlideElement[];
    selectedElIds: string[];
    bgAsset: MediaAsset | null;
    media: MediaAsset[];
    copiedTextStyle: Partial<SlideElement> | null;
    snapshot?: ProjectionSnapshot | null;
    deckItem?: PresentationItem | null;
    onSelectEls: (ids: string[]) => void;
    onUpdateSlide: (patch: Partial<Slide>) => void;
    onApplyBgToAll?: () => void;
    onUpdateElement: (patch: Partial<SlideElement>) => void;
    onUpdateElements: (updater: (els: SlideElement[]) => SlideElement[], recordHistory?: boolean) => void;
    onDeleteElements: () => void;
    onDuplicateElements: () => void;
    onGroup?: () => void;
    onUngroup?: () => void;
    onAlign: (mode: AlignMode) => void;
    onDistribute: (mode: DistributeMode) => void;
    onCopyStyle: () => void;
    onPasteStyle: () => void;
    onOpenSlideTransition: (kind: "slideIn" | "slideOut") => void;
    onStepPreview?: (step: number | null) => void;
  }

  let {
    slide, selectedElements, selectedElIds, bgAsset, media, copiedTextStyle, snapshot = null, deckItem = null,
    onSelectEls, onUpdateSlide, onApplyBgToAll, onUpdateElement, onUpdateElements, onDeleteElements,
    onDuplicateElements, onGroup, onUngroup, onAlign, onDistribute, onCopyStyle, onPasteStyle, onOpenSlideTransition, onStepPreview,
  }: Props = $props();

  let activeTab = $state<"style" | "layers" | "motion">("style");
  let element = $derived(selectedElements.length === 1 ? selectedElements[0] : null);
  let layerCount = $derived((slide.elements ?? []).length);

  function bringToEdge(toFront: boolean) {
    if (!element) return;
    const all = slide.elements ?? [];
    const maxZ = all.reduce((m, e) => Math.max(m, e.zIndex ?? 0), 1);
    const minZ = all.reduce((m, e) => Math.min(m, e.zIndex ?? 1), 1);
    onUpdateElement({ zIndex: toFront ? maxZ + 1 : Math.max(0, minZ - 1) });
  }
</script>

<aside class="inspector">
  <div class="ins-tabs">
    <button type="button" class="ins-tab" class:active={activeTab === "style"} onclick={() => (activeTab = "style")}>
      <Icon name="paintbrush" size={12} /> Style
    </button>
    <button type="button" class="ins-tab" class:active={activeTab === "layers"} onclick={() => (activeTab = "layers")}>
      <Icon name="layers" size={12} /> Layers ({layerCount})
    </button>
    <button type="button" class="ins-tab" class:active={activeTab === "motion"} onclick={() => (activeTab = "motion")}>
      <Icon name="zap" size={12} /> Motion
    </button>
  </div>

  {#if activeTab === "layers"}
    <div class="scroll-area ins-body">
      <LayersPanel elements={slide.elements ?? []} selectedIds={selectedElIds} onSelect={onSelectEls} {onUpdateElements} />
    </div>
  {:else if activeTab === "motion"}
    <div class="scroll-area ins-body">
      <BuildOrderPanel elements={slide.elements ?? []} selectedIds={selectedElIds} onSelect={onSelectEls} {onUpdateElements} {onStepPreview} />
    </div>
  {:else if selectedElements.length > 1}
    <div class="ins-head">
      <span class="ins-title tabular">{selectedElements.length} SELECTED</span>
      <div class="ins-acts">
        <IconButton icon="copy" tooltip="Duplicate Selected ({fmtMod('D')})" onclick={onDuplicateElements} />
        <IconButton icon="trash" tooltip="Delete Selected (Del)" variant="danger" onclick={onDeleteElements} />
      </div>
    </div>
    <div class="scroll-area ins-body">
      <MultiSelectInspector count={selectedElements.length} hasGrouped={selectedElements.some((e) => Boolean(e.groupId))} {onAlign} {onDistribute} {onGroup} {onUngroup} onDuplicate={onDuplicateElements} onDelete={onDeleteElements} />
    </div>
  {:else if element}
    <div class="ins-head">
      <span class="ins-title">{element.kind.toUpperCase()}</span>
      <div class="ins-acts">
        <IconButton icon="arrow-up-to-line" tooltip="Bring to Front" variant="ghost" onclick={() => bringToEdge(true)} />
        <IconButton icon="arrow-down-to-line" tooltip="Send to Back" variant="ghost" onclick={() => bringToEdge(false)} />
        <IconButton icon="copy" tooltip="Duplicate ({fmtMod('D')})" onclick={onDuplicateElements} />
        <IconButton icon="trash" tooltip="Delete (Del)" variant="danger" onclick={onDeleteElements} />
      </div>
    </div>
    <div class="scroll-area ins-body">
      {#if element.kind === "text"}
        <TextInspector {element} {copiedTextStyle} {onUpdateElement} {onCopyStyle} {onPasteStyle} />
      {:else if element.kind === "qrCode"}
        <QrInspector {element} {onUpdateElement} />
      {:else if element.kind === "timer"}
        <TimerInspector {element} {onUpdateElement} />
      {:else if element.kind === "video"}
        <VideoElInspector {element} {media} {onUpdateElement} />
      {:else if element.kind === "liveInput" || element.kind === "programPreview"}
        <LiveCompInspector {element} {media} {onUpdateElement} />
      {:else}
        <ShapeImageInspector {element} {media} {onUpdateElement} />
      {/if}
      <MotionTransformInspector {element} {onUpdateElement} />
    </div>
  {:else}
    <div class="ins-head"><span class="ins-title">SLIDE PROPERTIES</span></div>
    <div class="scroll-area ins-body">
      <SlideInspector {slide} {bgAsset} {media} {snapshot} {deckItem} {onUpdateSlide} {onApplyBgToAll} {onOpenSlideTransition} />
    </div>
  {/if}
</aside>

<style>
  .inspector { width: 268px; flex-shrink: 0; border-left: 1px solid var(--border-hairline); background: var(--bg-panel); display: flex; flex-direction: column; min-height: 0; }
  .ins-tabs { display: grid; grid-template-columns: repeat(3, 1fr); border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); }
  .ins-tab { height: 28px; display: inline-flex; align-items: center; justify-content: center; gap: 4px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; font-weight: 600; cursor: pointer; }
  .ins-tab:last-child { border-right: none; }
  .ins-tab.active { background: var(--bg-panel); color: var(--text-primary); box-shadow: inset 0 -2px 0 var(--accent-preview); }
  .ins-head { display: flex; align-items: center; justify-content: space-between; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); }
  .ins-title { font-size: 10.5px; font-weight: 700; letter-spacing: 0.06em; color: var(--text-secondary); }
  .ins-acts { display: flex; gap: 3px; }
  .ins-body { padding: 10px; display: flex; flex-direction: column; gap: 8px; }
</style>
