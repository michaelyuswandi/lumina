<script lang="ts">
  import IconButton from "../../../components/ui/IconButton.svelte";
  import { formatTransitionSummary } from "../../../lib/transitions";
  import type { MediaAsset, PresentationItem, ProjectionSnapshot, Slide, SlideVideoSettings } from "../../../lib/types";
  import SongLuxoraBox from "../SongLuxoraBox.svelte";
  import BgPickerPopover from "./BgPickerPopover.svelte";

  interface Props {
    slide: Slide;
    bgAsset: MediaAsset | null;
    media: MediaAsset[];
    snapshot?: ProjectionSnapshot | null;
    deckItem?: PresentationItem | null;
    onUpdateSlide: (patch: Partial<Slide>) => void;
    onApplyBgToAll?: () => void;
    onOpenSlideTransition: (kind: "slideIn" | "slideOut") => void;
  }

  let { slide, bgAsset, media, snapshot = null, deckItem = null, onUpdateSlide, onApplyBgToAll, onOpenSlideTransition }: Props = $props();
  let showBgPicker = $state(false);

  let isVideoBg = $derived(
    Boolean(bgAsset && bgAsset.kind !== "liveInput" && (bgAsset.kind === "bgVideo" || bgAsset.kind === "clipVideo" || bgAsset.mime.startsWith("video/"))),
  );

  function updateVideo(patch: Partial<SlideVideoSettings>) {
    const cur: SlideVideoSettings = slide.videoSettings ?? {
      loopVideo: true, startSec: null, endSec: null, playbackRate: null, muted: true,
    };
    onUpdateSlide({ videoSettings: { ...cur, ...patch } });
  }
</script>

<div class="row-2">
  <label class="f"><span>Slide Label</span>
    <input value={slide.label} oninput={(e) => onUpdateSlide({ label: e.currentTarget.value })} />
  </label>
  <label class="f"><span>Loop Timer (s)</span>
    <input type="number" min="0" max="300" placeholder="Deck" value={slide.durationSec ?? ""} oninput={(e) => onUpdateSlide({ durationSec: e.currentTarget.value === "" ? null : Math.max(1, Number(e.currentTarget.value) || 1) })} />
  </label>
</div>

<div class="row-2">
  <label class="f"><span>Section Group</span>
    <input placeholder="e.g. Opening" value={slide.groupLabel ?? ""} oninput={(e) => onUpdateSlide({ groupLabel: e.currentTarget.value || null })} />
  </label>
  <label class="f"><span>Group Color</span>
    <input type="color" value={slide.groupColor ?? "#3b82f6"} oninput={(e) => onUpdateSlide({ groupColor: e.currentTarget.value })} />
  </label>
</div>

<label class="chk">
  <input type="checkbox" checked={Boolean(slide.disabled)} onchange={(e) => onUpdateSlide({ disabled: e.currentTarget.checked })} />
  <span>Skip Slide During Live Playback</span>
</label>

<div class="sec-sep">Slide Background</div>
<div class="bg-btn-wrap">
  <IconButton
    icon="wallpaper"
    label={bgAsset ? bgAsset.name : slide.backgroundColor ? "Custom Color/Gradient" : slide.backgroundPreset ? slide.backgroundPreset : "Choose Background…"}
    tooltip="Open Visual Background Picker"
    onclick={() => (showBgPicker = !showBgPicker)}
  />
  {#if showBgPicker}
    <div class="bg-pop-anchor">
      <BgPickerPopover {slide} {media} customBackgrounds={snapshot?.customBackgrounds ?? []} {onUpdateSlide} {onApplyBgToAll} onClose={() => (showBgPicker = false)} />
    </div>
  {/if}
</div>

<label class="f">
  <span class="tabular">Background Scrim ({Math.round((slide.scrimOpacity ?? 0) * 100)}%)</span>
  <input type="range" min="0" max="0.85" step="0.05" value={slide.scrimOpacity ?? 0} oninput={(e) => onUpdateSlide({ scrimOpacity: Number(e.currentTarget.value) })} />
</label>

<div class="sec-sep">Stream Routing</div>
<div class="seg-3">
  <button type="button" class="s-btn" class:active={slide.sendToStream == null} onclick={() => onUpdateSlide({ sendToStream: null })}>Inherit</button>
  <button type="button" class="s-btn" class:active={slide.sendToStream === true} onclick={() => onUpdateSlide({ sendToStream: true })}>Stream ON</button>
  <button type="button" class="s-btn" class:active={slide.sendToStream === false} onclick={() => onUpdateSlide({ sendToStream: false })}>Room Only</button>
</div>

<div class="sec-sep">Slide Transitions</div>
<button type="button" class="tx-btn" onclick={() => onOpenSlideTransition("slideIn")}>
  <span>Entrance</span><span class="tx-val">{formatTransitionSummary(slide.transitionIn)}</span>
</button>
<button type="button" class="tx-btn" onclick={() => onOpenSlideTransition("slideOut")}>
  <span>Exit</span><span class="tx-val">{formatTransitionSummary(slide.transitionOut)}</span>
</button>

{#if isVideoBg}
  <div class="sec-sep">Video Inspector</div>
  <div class="row-2">
    <label class="chk"><input type="checkbox" checked={slide.videoSettings?.loopVideo ?? true} onchange={(e) => updateVideo({ loopVideo: e.currentTarget.checked })} /><span>Loop</span></label>
    <label class="chk"><input type="checkbox" checked={slide.videoSettings?.muted ?? true} onchange={(e) => updateVideo({ muted: e.currentTarget.checked })} /><span>Muted</span></label>
  </div>
  <div class="row-2">
    <label class="f"><span>Trim Start (s)</span>
      <input type="number" min="0" step="0.5" placeholder="0" value={slide.videoSettings?.startSec ?? ""} oninput={(e) => updateVideo({ startSec: e.currentTarget.value === "" ? null : Number(e.currentTarget.value) })} />
    </label>
    <label class="f"><span>Trim End (s)</span>
      <input type="number" min="0" step="0.5" placeholder="End" value={slide.videoSettings?.endSec ?? ""} oninput={(e) => updateVideo({ endSec: e.currentTarget.value === "" ? null : Number(e.currentTarget.value) })} />
    </label>
  </div>
  <label class="f"><span class="tabular">Speed ({(slide.videoSettings?.playbackRate ?? 1).toFixed(2)}×)</span>
    <input type="range" min="0.5" max="2" step="0.05" value={slide.videoSettings?.playbackRate ?? 1} oninput={(e) => updateVideo({ playbackRate: Number(e.currentTarget.value) })} />
  </label>
{/if}

<label class="f"><span>Presenter Notes</span>
  <textarea class="txt-area" rows="3" value={slide.notes ?? ""} oninput={(e) => onUpdateSlide({ notes: e.currentTarget.value })}></textarea>
</label>

{#if snapshot?.luxoraConfig?.enabled && deckItem}
  <div class="sec-sep">Luxora Lighting Link</div>
  <SongLuxoraBox
    cueKey={`slide:${deckItem.id}:${slide.id}`}
    scopeLabel={`Slide: ${slide.label}`}
    item={deckItem}
    activeSlide={slide}
    {snapshot}
  />
{/if}

<style>
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .txt-area { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .sec-sep { margin-top: 4px; padding-top: 6px; border-top: 1px solid var(--border-hairline); font-size: 10px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); }
  .bg-btn-wrap { position: relative; display: flex; }
  .bg-btn-wrap :global(.ibtn) { width: 100%; justify-content: flex-start; overflow: hidden; }
  .bg-pop-anchor { position: absolute; top: 30px; right: 0; z-index: 95; }
  .seg-3 { display: grid; grid-template-columns: repeat(3, 1fr); border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; }
  .s-btn { height: 24px; border: none; border-right: 1px solid var(--border-hairline); background: var(--bg-well); color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .s-btn:last-child { border-right: none; }
  .s-btn.active { background: rgba(59, 130, 246, 0.25); color: #dbeafe; }
  .tx-btn { display: flex; align-items: center; justify-content: space-between; padding: 5px 8px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; cursor: pointer; }
  .tx-val { font-size: 10.5px; color: #93c5fd; }
  .chk { display: flex; align-items: center; gap: 5px; font-size: 11.5px; color: var(--text-primary); }
</style>
