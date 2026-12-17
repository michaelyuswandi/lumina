<script lang="ts">
  import IconButton from "../../../components/ui/IconButton.svelte";
  import type { AlignMode, DistributeMode } from "../../../lib/canvasGeometry";
  import type { ExtendedShapeKind } from "../../../lib/shapeSvg";
  import { fmtMod } from "../../../lib/shortcuts";
  import type { CustomBackground, ElementKind, MediaAsset, Slide } from "../../../lib/types";
  import BgPickerPopover from "./BgPickerPopover.svelte";
  import ShapePickerPopover from "./ShapePickerPopover.svelte";

  interface Props {
    slide: Slide;
    media: MediaAsset[];
    customBackgrounds?: CustomBackground[];
    selectedCount: number;
    zoomPct: number;
    showSafeGuides: boolean;
    previewPlaying: boolean;
    onAddEl: (kind: ElementKind, shapeKind?: ExtendedShapeKind) => void;
    onOpenScripture: () => void;
    onUpdateSlide: (patch: Partial<Slide>) => void;
    onApplyBgToAll?: () => void;
    onAlign: (mode: AlignMode) => void;
    onDistribute: (mode: DistributeMode) => void;
    onZoomChange: (pct: number) => void;
    onToggleSafeGuides: () => void;
    onToggleMotionPreview: () => void;
  }

  let {
    slide, media, customBackgrounds = [], selectedCount, zoomPct, showSafeGuides, previewPlaying,
    onAddEl, onOpenScripture, onUpdateSlide, onApplyBgToAll, onAlign, onDistribute, onZoomChange,
    onToggleSafeGuides, onToggleMotionPreview,
  }: Props = $props();

  let showBgMenu = $state(false);
  let showShapeMenu = $state(false);
  let hasSlideBg = $derived(Boolean(slide.backgroundMediaId || slide.backgroundColor || slide.backgroundPreset));
</script>

<svelte:window onclick={() => { showBgMenu = false; showShapeMenu = false; }} />

<div class="canvas-bar">
  <div class="bar-pill">
    <IconButton icon="type" label="Text" tooltip="Insert Text Box" variant="ghost" onclick={() => onAddEl("text")} />
    <div class="pop-wrap">
      <IconButton
        icon="shapes"
        label="Shape"
        tooltip="Insert Shape (Visual Picker)"
        variant="ghost"
        active={showShapeMenu}
        onclick={(e) => { e.stopPropagation(); showBgMenu = false; showShapeMenu = !showShapeMenu; }}
      />
      {#if showShapeMenu}
        <div class="pop-anchor">
          <ShapePickerPopover
            onSelect={(kind) => onAddEl("shape", kind)}
            onClose={() => (showShapeMenu = false)}
          />
        </div>
      {/if}
    </div>
    <IconButton icon="image" label="Image" tooltip="Insert Image" variant="ghost" onclick={() => onAddEl("image")} />
    <IconButton icon="video" tooltip="Insert Video PiP" variant="ghost" onclick={() => onAddEl("video")} />
    <IconButton icon="qr-code" tooltip="Insert QR Code" variant="ghost" onclick={() => onAddEl("qrCode")} />
    <IconButton icon="timer" tooltip="Insert Countdown / Clock" variant="ghost" onclick={() => onAddEl("timer")} />
    <IconButton icon="book-open" tooltip="Insert Scripture Block" variant="ghost" onclick={onOpenScripture} />
  </div>

  <div class="bar-group">
    <div class="pop-wrap">
      <IconButton
        icon="wallpaper"
        label="BG"
        tooltip="Visual Slide Background Picker"
        active={hasSlideBg}
        onclick={(e) => { e.stopPropagation(); showShapeMenu = false; showBgMenu = !showBgMenu; }}
      />
      {#if showBgMenu}
        <div class="pop-anchor">
          <BgPickerPopover {slide} {media} {customBackgrounds} {onUpdateSlide} {onApplyBgToAll} onClose={() => (showBgMenu = false)} />
        </div>
      {/if}
    </div>
    {#if hasSlideBg}
      <IconButton icon="x" tooltip="Clear Slide Background" variant="ghost" onclick={() => onUpdateSlide({ backgroundMediaId: null, backgroundColor: null, backgroundPreset: null })} />
    {/if}
  </div>

  {#if selectedCount >= 1}
    <div class="bar-pill">
      <IconButton icon="align-left" tooltip="Align Left" variant="ghost" onclick={() => onAlign("left")} />
      <IconButton icon="align-center-h" tooltip="Align Center" variant="ghost" onclick={() => onAlign("centerH")} />
      <IconButton icon="align-right" tooltip="Align Right" variant="ghost" onclick={() => onAlign("right")} />
      <IconButton icon="align-top" tooltip="Align Top" variant="ghost" onclick={() => onAlign("top")} />
      <IconButton icon="align-center-v" tooltip="Align Middle" variant="ghost" onclick={() => onAlign("centerV")} />
      <IconButton icon="align-bottom" tooltip="Align Bottom" variant="ghost" onclick={() => onAlign("bottom")} />
      {#if selectedCount >= 3}
        <IconButton icon="distribute-h" tooltip="Distribute Horizontally" variant="ghost" onclick={() => onDistribute("horizontal")} />
        <IconButton icon="distribute-v" tooltip="Distribute Vertically" variant="ghost" onclick={() => onDistribute("vertical")} />
      {/if}
    </div>
  {/if}

  <div class="bar-group">
    <div class="zoom-ctl">
      <IconButton icon="zoom-out" tooltip="Zoom Out" variant="ghost" disabled={zoomPct <= 50} onclick={() => onZoomChange(zoomPct === 0 ? 75 : Math.max(50, zoomPct - 25))} />
      <select class="zoom-sel tabular" value={zoomPct} onchange={(e) => onZoomChange(Number(e.currentTarget.value))}>
        <option value={0}>Fit</option><option value={50}>50%</option><option value={75}>75%</option><option value={100}>100%</option><option value={125}>125%</option><option value={150}>150%</option>
      </select>
      <IconButton icon="zoom-in" tooltip="Zoom In" variant="ghost" disabled={zoomPct >= 150} onclick={() => onZoomChange(zoomPct === 0 ? 100 : Math.min(150, zoomPct + 25))} />
      <IconButton icon="maximize" tooltip="Fit Canvas ({fmtMod('0')})" variant="ghost" active={zoomPct === 0} onclick={() => onZoomChange(0)} />
    </div>

    <IconButton icon="frame" tooltip="Toggle Safe-Area Guides (90% / 80%)" active={showSafeGuides} onclick={onToggleSafeGuides} />
    <IconButton
      icon={previewPlaying ? "square" : "play"}
      label={previewPlaying ? "Stop" : "Preview"}
      tooltip="Preview Slide Motion & Steps"
      variant={previewPlaying ? "live" : "primary"}
      onclick={onToggleMotionPreview}
    />
  </div>
</div>

<style>
  .canvas-bar { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); flex-wrap: wrap; }
  .bar-group { display: flex; align-items: center; gap: 4px; }
  .bar-pill { display: inline-flex; align-items: center; gap: 2px; padding: 2px; border-radius: 7px; background: var(--bg-well); border: 1px solid var(--border-hairline); }
  .pop-wrap { position: relative; }
  .pop-anchor { position: absolute; top: 30px; left: 0; z-index: 65; }
  .zoom-ctl { display: inline-flex; align-items: center; border: 1px solid var(--border-hairline); border-radius: 7px; background: var(--bg-well); padding: 2px; }
  .zoom-sel { height: 22px; border: none; background: transparent; color: var(--text-primary); font-size: 11px; outline: none; cursor: pointer; }
</style>
