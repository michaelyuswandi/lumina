<script lang="ts">
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type {
    HorizontalAlign,
    SlideTransitionType,
    SongStyleOverride,
    TextAlignMode,
    TextRenderMode,
  } from "../../lib/types";
  import StyleSliderRow from "./StyleSliderRow.svelte";
  import SongFxOverrideBox from "./SongFxOverrideBox.svelte";

  interface Props {
    scopeLabel: string;
    hasBgOverride: boolean;
    resolved: ResolvedRenderStyle;
    ov: SongStyleOverride;
    onChangeOverride: (next: SongStyleOverride) => void;
    onResetOverrides: () => void;
  }

  let {
    scopeLabel,
    hasBgOverride,
    resolved,
    ov,
    onChangeOverride,
    onResetOverrides,
  }: Props = $props();

  const swatches = ["#ffffff", "#f5efe6", "#fde68a", "#bae6fd", "#a7f3d0"];

  let hasOverrides = $derived(
    Object.values(ov).some((v) => v !== null && v !== undefined) || hasBgOverride,
  );
</script>

<div class="inspector">
  <div class="section-box">
    <div class="sec-head">
      <span>{scopeLabel}</span>
      {#if hasOverrides}
        <button type="button" class="reset-btn" onclick={onResetOverrides}>Reset All</button>
      {/if}
    </div>

    <div class="ctrl-row">
      <span class="lbl" class:overridden={ov.fontFamily != null || ov.fontWeight != null}>Font</span>
      <div class="inline-grow">
        <select class="sel" value={ov.fontFamily ?? ""} onchange={(e) => onChangeOverride({ ...ov, fontFamily: e.currentTarget.value || null })}>
          <option value="">Inherit ({resolved.fontFamily})</option>
          <option value="system">System Sans</option>
          <option value="geometric">Modern Geometric</option>
          <option value="serif">Classic Serif</option>
          <option value="classicSerif">Classic Engraved (Cinzel)</option>
          <option value="condensed">Bold Condensed</option>
        </select>
        <select class="sel-wt tabular" value={ov.fontWeight ? String(ov.fontWeight) : ""} onchange={(e) => onChangeOverride({ ...ov, fontWeight: e.currentTarget.value ? Number(e.currentTarget.value) : null })}>
          <option value="">Wt: {resolved.fontWeight}</option>
          <option value="500">500</option><option value="600">600</option><option value="700">700</option><option value="800">800</option>
        </select>
      </div>
    </div>

    <div class="ctrl-row">
      <span class="lbl" class:overridden={ov.renderMode != null}>Stage FX</span>
      <select class="sel" value={ov.renderMode ?? ""} onchange={(e) => onChangeOverride({ ...ov, renderMode: (e.currentTarget.value || null) as TextRenderMode | null })}>
        <option value="">Inherit ({resolved.renderMode})</option>
        <option value="flat">Flat Classic</option>
        <option value="kinetic">Kinetic Glow</option>
        <option value="stage3d">3D Stage (Three.js)</option>
      </select>
    </div>

    <div class="ctrl-row">
      <span class="lbl" class:overridden={ov.transitionType != null}>Motion Tx</span>
      <select class="sel" value={ov.transitionType ?? ""} onchange={(e) => onChangeOverride({ ...ov, transitionType: (e.currentTarget.value || null) as SlideTransitionType | null })}>
        <option value="">Inherit ({resolved.transitionType})</option>
        <option value="fade">Fade</option>
        <option value="autoSection">Motion: Auto by Section</option>
        <option value="letterCascade">Motion: Letter Cascade</option>
        <option value="kineticSplit">Motion: Kinetic Split</option>
        <option value="chorusEcho">Motion: Chorus Echo (5-Layer)</option>
        <option value="accentFrame">Motion: Accent Frame</option>
        <option value="wordRise">Motion: Word Rise</option>
        <option value="wordBlur">Motion: Word Blur</option>
        <option value="softTypewriter">Motion: Soft Typewriter</option>
        <option value="horizonSplit">Horizon Split</option>
        <option value="cinemaTracking">Cinema Track</option>
        <option value="staggerLines">Stagger Lines</option>
        <option value="blurRise">Blur-Rise</option>
        <option value="zoomDepth">Zoom Depth</option>
        <option value="slideUp">Slide Up</option>
        <option value="sweepWipe">Sweep Wipe</option>
        <option value="cut">Cut</option>
      </select>
    </div>

    <StyleSliderRow label="Motion" value={resolved.transitionMs} min={120} max={1200} step={20} display={`${resolved.transitionMs}ms`} isOverridden={ov.transitionMs != null} onChange={(v) => onChangeOverride({ ...ov, transitionMs: v })} onReset={() => onChangeOverride({ ...ov, transitionMs: null })} />

    <StyleSliderRow label="Size" value={resolved.fontSizePx} min={28} max={88} step={2} display={`${resolved.fontSizePx}px`} isOverridden={ov.fontSizePx != null} onChange={(v) => onChangeOverride({ ...ov, fontSizePx: v })} onReset={() => onChangeOverride({ ...ov, fontSizePx: null })} />

    <StyleSliderRow label="Line Height" value={resolved.lineHeight} min={1.05} max={1.65} step={0.05} display={resolved.lineHeight.toFixed(2)} isOverridden={ov.lineHeight != null} onChange={(v) => onChangeOverride({ ...ov, lineHeight: v })} onReset={() => onChangeOverride({ ...ov, lineHeight: null })} />

    <div class="ctrl-row">
      <span class="lbl">Color</span>
      <div class="color-bar">
        <div class="swatches">
          {#each swatches as hex (hex)}
            <button
              type="button"
              class="swatch"
              class:active={resolved.textColor.toLowerCase() === hex}
              style:background={hex}
              title={hex}
              onclick={() => onChangeOverride({ ...ov, textColor: hex })}
            ></button>
          {/each}
          <input
            class="color-pick"
            type="color"
            title="Custom Text Color"
            value={resolved.textColor}
            oninput={(e) => onChangeOverride({ ...ov, textColor: e.currentTarget.value })}
          />
        </div>
        <div class="toggle-pair">
          <button
            type="button"
            class="chip"
            class:active={resolved.uppercase}
            title="Uppercase"
            onclick={() => onChangeOverride({ ...ov, uppercase: !resolved.uppercase })}
          >
            AA
          </button>
          <button
            type="button"
            class="chip"
            class:active={resolved.lowerThirdBg}
            title="Lower-Third Backdrop Bar"
            onclick={() => onChangeOverride({ ...ov, lowerThirdBg: !resolved.lowerThirdBg })}
          >
            Bar
          </button>
        </div>
      </div>
    </div>

    <div class="ctrl-row">
      <span class="lbl">Align</span>
      <div class="align-groups">
        <div class="seg">
          {#each ["left", "center", "right"] as h (h)}
            <button
              type="button"
              class="seg-btn"
              class:active={resolved.horizontalAlign === h}
              onclick={() => onChangeOverride({ ...ov, horizontalAlign: h as HorizontalAlign })}
            >
              {h === "left" ? "L" : h === "center" ? "C" : "R"}
            </button>
          {/each}
        </div>
        <div class="seg">
          {#each ["top", "center", "lower"] as v (v)}
            <button
              type="button"
              class="seg-btn"
              class:active={resolved.textAlign === v}
              onclick={() => onChangeOverride({ ...ov, textAlign: v as TextAlignMode })}
            >
              {v === "top" ? "Top" : v === "center" ? "Mid" : "Low"}
            </button>
          {/each}
        </div>
      </div>
    </div>

    <StyleSliderRow
      label="Outline"
      value={resolved.outlinePx}
      min={0}
      max={3.5}
      step={0.5}
      display={`${resolved.outlinePx.toFixed(1)}px`}
      isOverridden={ov.outlinePx != null}
      onChange={(v) => onChangeOverride({ ...ov, outlinePx: v })}
      onReset={() => onChangeOverride({ ...ov, outlinePx: null })}
    />

    <StyleSliderRow
      label="Shadow"
      value={resolved.shadowStrength}
      min={0}
      max={1}
      step={0.05}
      display={`${Math.round(resolved.shadowStrength * 100)}%`}
      isOverridden={ov.shadowStrength != null}
      onChange={(v) => onChangeOverride({ ...ov, shadowStrength: v })}
      onReset={() => onChangeOverride({ ...ov, shadowStrength: null })}
    />

    <StyleSliderRow
      label="BG Dim"
      value={resolved.scrimOpacity}
      min={0}
      max={0.85}
      step={0.05}
      display={`${Math.round(resolved.scrimOpacity * 100)}%`}
      isOverridden={ov.scrimOpacity != null}
      onChange={(v) => onChangeOverride({ ...ov, scrimOpacity: v })}
      onReset={() => onChangeOverride({ ...ov, scrimOpacity: null })}
    />
  </div>
  <SongFxOverrideBox {resolved} {ov} {onChangeOverride} />
</div>

<style>
  .inspector { display: flex; flex-direction: column; gap: 8px; flex-shrink: 0; }
  .section-box { display: flex; flex-direction: column; gap: 7px; padding: 9px 10px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); }
  .sec-head { display: flex; align-items: center; justify-content: space-between; font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); padding-bottom: 2px; border-bottom: 1px solid var(--border-hairline); }
  .reset-btn { border: none; background: transparent; color: var(--accent-preview); font-size: 10.5px; text-transform: none; cursor: pointer; padding: 0; }
  .ctrl-row { display: grid; grid-template-columns: 74px minmax(0, 1fr); align-items: center; gap: 8px; }
  .lbl { font-size: 11px; color: var(--text-secondary); white-space: nowrap; }
  .lbl.overridden { color: var(--accent-preview); font-weight: 600; }
  .inline-grow { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .sel,
  .sel-wt { height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; outline: none; min-width: 0; }
  .sel { flex: 1; }
  .sel-wt { width: 78px; flex-shrink: 0; }
  .color-bar { display: flex; align-items: center; justify-content: space-between; gap: 6px; min-width: 0; }
  .swatches { display: flex; align-items: center; gap: 4px; }
  .swatch { width: 15px; height: 15px; padding: 0; border-radius: 3px; border: 1px solid rgba(255, 255, 255, 0.25); cursor: pointer; }
  .swatch.active { box-shadow: 0 0 0 1.5px var(--accent-preview); border-color: #ffffff; }
  .color-pick { width: 20px; height: 17px; padding: 0; border: 1px solid var(--border-strong); border-radius: 3px; background: transparent; cursor: pointer; }
  .toggle-pair,
  .align-groups { display: flex; align-items: center; gap: 5px; }
  .chip { height: 22px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-secondary); font-size: 10.5px; font-weight: 600; cursor: pointer; }
  .chip.active { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-panel); }
  .seg-btn { height: 22px; padding: 0 8px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; font-weight: 600; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
</style>
