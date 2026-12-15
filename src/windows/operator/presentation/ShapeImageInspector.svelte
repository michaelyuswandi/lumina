<script lang="ts">
  import ColorPickerPopover from "../../../components/ui/ColorPickerPopover.svelte";
  import type { BgFitMode, MediaAsset, SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    media: MediaAsset[];
    onUpdateElement: (patch: Partial<SlideElement>) => void;
  }

  let { element, media, onUpdateElement }: Props = $props();

  let imageAssets = $derived(
    media.filter((m) => m.kind === "bgImage" || m.kind === "logo" || m.mime.startsWith("image/")),
  );
</script>

{#if element.kind === "shape"}
  <label class="f"><span>Shape Style</span>
    <select value={element.shapeKind} onchange={(e) => onUpdateElement({ shapeKind: e.currentTarget.value as SlideElement["shapeKind"] })}>
      <option value="rounded">Rounded Rect</option>
      <option value="rect">Rectangle</option>
      <option value="pill">Pill</option>
      <option value="circle">Circle</option>
      <option value="line">Line</option>
      <option value="triangle">Triangle</option>
      <option value="diamond">Diamond</option>
      <option value="star">Star</option>
      <option value="arrowRight">Arrow Right</option>
      <option value="arrowLeft">Arrow Left</option>
      <option value="badge">Ribbon Badge</option>
    </select>
  </label>

  <div class="row-2">
    <div class="f"><span>Fill</span>
      <ColorPickerPopover value={element.fillColor} gradient={element.fillGradient} allowGradient={true} defaultHex="#1e293b" onChange={(c, g) => onUpdateElement({ fillColor: c ?? "transparent", fillGradient: g ?? null })} />
    </div>
    <div class="f"><span>Stroke</span>
      <ColorPickerPopover value={element.strokeColor} allowClear={true} defaultHex="#ffffff" onChange={(c) => onUpdateElement({ strokeColor: c, strokeWidthPx: c ? Math.max(1, element.strokeWidthPx || 2) : 0 })} />
    </div>
  </div>

  <div class="row-2">
    <label class="f"><span>Stroke W (px)</span>
      <input type="number" min="0" max="20" value={element.strokeWidthPx} oninput={(e) => onUpdateElement({ strokeWidthPx: Number(e.currentTarget.value) || 0 })} />
    </label>
    <label class="f"><span>Radius (px)</span>
      <input type="number" min="0" max="64" value={element.borderRadiusPx} oninput={(e) => onUpdateElement({ borderRadiusPx: Number(e.currentTarget.value) || 0 })} />
    </label>
  </div>

  <div class="row-2">
    <label class="f"><span class="tabular">Glass Blur ({Math.round(element.backdropBlurPx ?? 0)}px)</span>
      <input type="range" min="0" max="24" step="1" value={element.backdropBlurPx ?? 0} oninput={(e) => onUpdateElement({ backdropBlurPx: Number(e.currentTarget.value) })} />
    </label>
    <label class="f"><span>Drop Shadow</span>
      <select value={element.boxShadow ?? "none"} onchange={(e) => onUpdateElement({ boxShadow: e.currentTarget.value as SlideElement["boxShadow"] })}>
        <option value="none">None</option><option value="soft">Soft</option><option value="medium">Medium</option><option value="dramatic">Dramatic</option>
      </select>
    </label>
  </div>
{:else if element.kind === "image"}
  <label class="f"><span>Image Asset</span>
    <select value={element.mediaId ?? ""} onchange={(e) => onUpdateElement({ mediaId: e.currentTarget.value || null })}>
      <option value="">Select image…</option>
      {#each imageAssets as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
    </select>
  </label>
  <div class="row-2">
    <label class="f"><span>Fit</span>
      <select value={element.fit} onchange={(e) => onUpdateElement({ fit: e.currentTarget.value as BgFitMode })}>
        <option value="contain">Contain</option><option value="cover">Cover</option>
      </select>
    </label>
    <label class="f"><span>Radius (px)</span>
      <input type="number" min="0" max="64" value={element.borderRadiusPx} oninput={(e) => onUpdateElement({ borderRadiusPx: Number(e.currentTarget.value) || 0 })} />
    </label>
  </div>

  <div class="sec-sep">Image Adjustments</div>
  <div class="row-2">
    <label class="f"><span class="tabular">Bright ({Math.round((element.imgBrightness ?? 1) * 100)}%)</span>
      <input type="range" min="0.3" max="1.8" step="0.05" value={element.imgBrightness ?? 1} oninput={(e) => onUpdateElement({ imgBrightness: Number(e.currentTarget.value) })} />
    </label>
    <label class="f"><span class="tabular">Contrast ({Math.round((element.imgContrast ?? 1) * 100)}%)</span>
      <input type="range" min="0.4" max="1.8" step="0.05" value={element.imgContrast ?? 1} oninput={(e) => onUpdateElement({ imgContrast: Number(e.currentTarget.value) })} />
    </label>
  </div>
  <div class="row-2">
    <label class="f"><span class="tabular">Saturate ({Math.round((element.imgSaturate ?? 1) * 100)}%)</span>
      <input type="range" min="0" max="2" step="0.05" value={element.imgSaturate ?? 1} oninput={(e) => onUpdateElement({ imgSaturate: Number(e.currentTarget.value) })} />
    </label>
    <label class="f"><span class="tabular">Blur ({Math.round(element.imgBlurPx ?? 0)}px)</span>
      <input type="range" min="0" max="20" step="1" value={element.imgBlurPx ?? 0} oninput={(e) => onUpdateElement({ imgBlurPx: Number(e.currentTarget.value) })} />
    </label>
  </div>
  <label class="f"><span>Drop Shadow</span>
    <select value={element.boxShadow ?? "none"} onchange={(e) => onUpdateElement({ boxShadow: e.currentTarget.value as SlideElement["boxShadow"] })}>
      <option value="none">None</option><option value="soft">Soft</option><option value="medium">Medium</option><option value="dramatic">Dramatic</option>
    </select>
  </label>
{/if}

<style>
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .f select { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .sec-sep { margin-top: 2px; padding-top: 6px; border-top: 1px solid var(--border-hairline); font-size: 10px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); }
</style>
