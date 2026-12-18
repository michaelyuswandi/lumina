<script lang="ts">
  import ColorPickerPopover from "../../../components/ui/ColorPickerPopover.svelte";
  import { SHAPE_CATALOG, SHAPE_STYLE_PRESETS, type ExtendedShapeKind } from "../../../lib/shapeSvg";
  import type { BgFitMode, MediaAsset, SlideElement } from "../../../lib/types";
  import ShapePickerPopover from "./ShapePickerPopover.svelte";

  interface Props {
    element: SlideElement;
    media: MediaAsset[];
    onUpdateElement: (patch: Partial<SlideElement>) => void;
  }

  let { element, media, onUpdateElement }: Props = $props();
  let showShapePop = $state(false);

  let imageAssets = $derived(
    media.filter((m) => !m.mime.startsWith("video/") && (m.kind === "bgImage" || m.kind === "logo" || m.mime.startsWith("image/"))),
  );
  let shapeLabel = $derived(SHAPE_CATALOG.find((s) => s.id === element.shapeKind)?.label ?? element.shapeKind);
  let crop = $derived<[number, number, number, number]>(element.cropInsetPct ?? [0, 0, 0, 0]);
  let hasCrop = $derived(crop.some((v) => v > 0));

  function setCrop(idx: 0 | 1 | 2 | 3, val: number) {
    const next: [number, number, number, number] = [...crop];
    next[idx] = Math.max(0, Math.min(45, val));
    onUpdateElement({ cropInsetPct: next.some((v) => v > 0) ? next : null });
  }
</script>

{#if element.kind === "shape"}
  <div class="f shape-pick-wrap">
    <span>Shape Style</span>
    <button type="button" class="sp-btn" onclick={(e) => { e.stopPropagation(); showShapePop = !showShapePop; }}>
      <span>{shapeLabel}</span>
      <span class="chev">▾</span>
    </button>
    {#if showShapePop}
      <div class="sp-anchor">
        <ShapePickerPopover
          selected={element.shapeKind}
          onSelect={(kind: ExtendedShapeKind) => onUpdateElement({ shapeKind: kind })}
          onClose={() => (showShapePop = false)}
        />
      </div>
    {/if}
  </div>

  <div class="f">
    <span>Quick Presets</span>
    <div class="preset-row">
      {#each SHAPE_STYLE_PRESETS as ps (ps.id)}
        <button
          type="button"
          class="ps-dot"
          title={ps.label}
          style:background={ps.swatch}
          onclick={() => onUpdateElement(ps.patch)}
        ></button>
      {/each}
    </div>
  </div>

  <div class="row-2">
    <div class="f"><span>Fill</span>
      <ColorPickerPopover value={element.fillColor} gradient={element.fillGradient} allowGradient={true} defaultHex="#1e293b" onChange={(c, g) => onUpdateElement({ fillColor: c ?? "transparent", fillGradient: g ?? null })} />
    </div>
    <div class="f"><span>Stroke</span>
      <ColorPickerPopover value={element.strokeColor} allowClear={true} defaultHex="#ffffff" onChange={(c) => onUpdateElement({ strokeColor: c, strokeWidthPx: c ? Math.max(1, element.strokeWidthPx || 2) : 0 })} />
    </div>
  </div>

  <div class="row-3">
    <label class="f"><span>Stroke W</span>
      <input type="number" min="0" max="20" value={element.strokeWidthPx} oninput={(e) => onUpdateElement({ strokeWidthPx: Number(e.currentTarget.value) || 0 })} />
    </label>
    <label class="f"><span>Line Style</span>
      <select value={element.strokeDash ?? "solid"} onchange={(e) => onUpdateElement({ strokeDash: e.currentTarget.value as "solid" | "dashed" | "dotted" })}>
        <option value="solid">Solid</option>
        <option value="dashed">Dashed</option>
        <option value="dotted">Dotted</option>
      </select>
    </label>
    <label class="f"><span>Radius</span>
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

  {#if element.shapeKind !== "line" && element.shapeKind !== "lineArrow"}
    <div class="sec-sep">Text Inside Shape</div>
    <input
      class="txt-in"
      type="text"
      placeholder="Optional label (or double-click shape)…"
      value={element.text ?? ""}
      oninput={(e) => onUpdateElement({ text: e.currentTarget.value })}
    />
    {#if (element.text ?? "").trim()}
      <div class="row-2">
        <label class="f"><span>Size (px)</span>
          <input type="number" min="12" max="120" value={element.fontSizePx} oninput={(e) => onUpdateElement({ fontSizePx: Number(e.currentTarget.value) || 28 })} />
        </label>
        <div class="f"><span>Text Color</span>
          <ColorPickerPopover value={element.color} defaultHex="#ffffff" onChange={(c) => onUpdateElement({ color: c ?? "#ffffff" })} />
        </div>
      </div>
    {/if}
  {/if}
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

  <div class="sec-sep row-between">
    <span>Image Crop (%)</span>
    {#if hasCrop}
      <button type="button" class="reset-btn" onclick={() => onUpdateElement({ cropInsetPct: null })}>Reset</button>
    {/if}
  </div>
  <div class="row-2">
    <label class="f"><span class="tabular">Top ({crop[0]}%)</span><input type="range" min="0" max="45" step="1" value={crop[0]} oninput={(e) => setCrop(0, Number(e.currentTarget.value))} /></label>
    <label class="f"><span class="tabular">Bottom ({crop[2]}%)</span><input type="range" min="0" max="45" step="1" value={crop[2]} oninput={(e) => setCrop(2, Number(e.currentTarget.value))} /></label>
    <label class="f"><span class="tabular">Left ({crop[3]}%)</span><input type="range" min="0" max="45" step="1" value={crop[3]} oninput={(e) => setCrop(3, Number(e.currentTarget.value))} /></label>
    <label class="f"><span class="tabular">Right ({crop[1]}%)</span><input type="range" min="0" max="45" step="1" value={crop[1]} oninput={(e) => setCrop(1, Number(e.currentTarget.value))} /></label>
  </div>
{/if}

<style>
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .f select, .txt-in { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .row-3 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 5px; }
  .shape-pick-wrap { position: relative; }
  .sp-btn { display: flex; align-items: center; justify-content: space-between; height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; cursor: pointer; }
  .sp-btn:hover { border-color: var(--accent-preview); }
  .chev { font-size: 10px; color: var(--text-muted); }
  .sp-anchor { position: absolute; top: 44px; right: 0; z-index: 95; }
  .preset-row { display: grid; grid-template-columns: repeat(6, 1fr); gap: 5px; }
  .ps-dot { height: 20px; border-radius: 4px; border: 1px solid var(--border-strong); cursor: pointer; padding: 0; }
  .ps-dot:hover { border-color: var(--accent-preview); transform: scale(1.06); }
  .sec-sep { margin-top: 2px; padding-top: 6px; border-top: 1px solid var(--border-hairline); font-size: 10px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); }
  .row-between { display: flex; align-items: center; justify-content: space-between; }
  .reset-btn { border: none; background: transparent; color: #93c5fd; font-size: 10px; cursor: pointer; padding: 0; }
</style>
