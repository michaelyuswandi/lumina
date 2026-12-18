<script lang="ts">
  import { untrack } from "svelte";
  import { api, fontStack, pickMediaFiles } from "../../lib/ipc";
  import {
    BG_CATEGORIES, defaultShaderConfig, encodeShaderPreset, IMAGE_MOTIONS, MOOD_PALETTES,
    parseShaderPreset, SHADER_ENGINES, type BgCategoryId, type ImageMotionId, type ShaderConfig,
    type ShaderEngineId, type ShaderSymbolId, type StudioBgItem,
  } from "../../lib/shaderCatalog";
  import { BUILT_IN_PAINTINGS } from "../../lib/shaderPresets";
  import type { CustomBackground, MediaAsset, PresentationTemplate, ProjectionSnapshot, TextAlignMode } from "../../lib/types";
  import BgAudioBeatBox from "./BgAudioBeatBox.svelte";
  import BgStudioPreviewCol from "./BgStudioPreviewCol.svelte";
  import ShaderEnginePicker from "./ShaderEnginePicker.svelte";
  import ShaderSymbolPicker from "./ShaderSymbolPicker.svelte";

  interface Props {
    initial?: StudioBgItem | null;
    hasPreviewItem: boolean;
    media?: MediaAsset[];
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    onSave: (bg: CustomBackground) => void;
    onSaveWithStyle: (bg: CustomBackground, tpl: PresentationTemplate) => void;
    onApplyToSong: (preset: string) => void;
    onApplyGlobal: (preset: string) => void;
    onClose: () => void;
  }

  let { initial = null, hasPreviewItem, media = [], onSnapshot, onSave, onSaveWithStyle, onApplyToSong, onApplyGlobal, onClose }: Props = $props();

  const initCfg = untrack(() => (initial ? parseShaderPreset(initial.preset) : defaultShaderConfig("paintedHill")));
  let editId = $state(untrack(() => (initial?.isCustom ? initial.id : "")));
  let name = $state(untrack(() => (initial ? (initial.isCustom ? initial.name : `${initial.name} Custom`) : "Custom Worship BG")));
  let category = $state<BgCategoryId>(untrack(() => initial?.category ?? "scenic"));
  let cfg = $state<ShaderConfig>({ ...initCfg });

  let showText = $state(true);
  let liveSync = $state(false);
  let sampleText = $state("Besar Setia-Mu\nAllah Bapaku");
  let textColor = $state(untrack(() => initial?.textColor ?? "#ffffff"));
  let fontFamily = $state("system");
  let fontSizePx = $state(52);
  let textAlign = $state<TextAlignMode>("center");
  let scrimOpacity = $state(untrack(() => initial?.scrimOpacity ?? 0.2));

  let encodedPreset = $derived(encodeShaderPreset(cfg));
  let activeCss = $derived(fontStack(fontFamily));
  let engineMeta = $derived(SHADER_ENGINES.find((e) => e.id === cfg.engine));
  let imageAssets = $derived(media.filter((m) => m.kind === "bgImage"));
  let paletteOptions = $derived(initial?.palettes?.length ? initial.palettes : MOOD_PALETTES.slice(0, 4));

  async function pickAndImportImage() {
    const paths = await pickMediaFiles("bgImage");
    if (!paths || paths.length === 0) return;
    const prevIds = new Set(imageAssets.map((m) => m.id));
    const snap = await api.importMediaFiles(paths, "bgImage");
    onSnapshot?.(snap);
    const added = snap.media.find((m) => m.kind === "bgImage" && !prevIds.has(m.id)) ?? snap.media.find((m) => m.kind === "bgImage");
    if (added) cfg = { ...cfg, imageId: added.id };
  }

  $effect(() => {
    if (!liveSync) return;
    const p = encodedPreset;
    const t = setTimeout(() => {
      if (hasPreviewItem) onApplyToSong(p);
      else onApplyGlobal(p);
    }, 120);
    return () => clearTimeout(t);
  });

  function setEngine(eng: ShaderEngineId) {
    const meta = SHADER_ENGINES.find((e) => e.id === eng);
    cfg = { ...cfg, engine: eng };
    if (meta && !editId) category = meta.cat;
  }

  function buildCustomBg(): CustomBackground {
    return {
      id: editId,
      name: name.trim() || "Custom Worship BG",
      category,
      preset: encodedPreset,
      favorite: initial?.favorite ?? false,
      textColor,
      scrimOpacity,
    };
  }

  function saveAndCreateStyle() {
    const bg = buildCustomBg();
    const tpl: PresentationTemplate = {
      id: `tpl-bg-${Date.now().toString(36)}`,
      name: bg.name,
      fontFamily,
      fontSizePx,
      fontWeight: 700,
      textColor,
      uppercase: false,
      lineHeight: 1.28,
      horizontalAlign: "center",
      textAlign,
      outlinePx: 0,
      outlineColor: "#000000",
      shadowStrength: 0.85,
      scrimOpacity,
      safeMarginPct: 6,
      lowerThirdBg: textAlign === "lower",
      backgroundMediaId: null,
      backgroundPreset: encodedPreset,
      renderMode: "flat",
      transitionType: "fade",
      textFinish: "solid",
      transitionMs: 240,
    };
    onSaveWithStyle(bg, tpl);
    onClose();
  }
</script>

<div class="bs-backdrop" role="presentation" onclick={onClose}>
  <div class="bs-modal" role="dialog" aria-label="Background Studio" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <header class="bs-head">
      <div class="bs-title">Background Studio <span class="bs-badge">{SHADER_ENGINES.length} GPU ENGINES</span></div>
      <div class="bs-hacts">
        <button type="button" class="btn btn-compact" class:sync-on={liveSync} title="Otomatis kirim perubahan ke layar saat edit" onclick={() => (liveSync = !liveSync)}>
          {liveSync ? "Live Sync: On" : "Live Sync"}
        </button>
        <button type="button" class="btn btn-compact" onclick={() => { onApplyGlobal(encodedPreset); }}>Set Global</button>
        {#if hasPreviewItem}
          <button type="button" class="btn btn-compact" onclick={() => { onApplyToSong(encodedPreset); }}>Apply to Song</button>
        {/if}
        <button type="button" class="btn btn-compact" onclick={onClose}>Close</button>
      </div>
    </header>

    <div class="bs-body">
      <BgStudioPreviewCol
        {encodedPreset} {scrimOpacity} {showText} {textAlign} {textColor} {activeCss} {fontSizePx}
        {sampleText} {paletteOptions} c1={cfg.c1} c2={cfg.c2} ac={cfg.ac}
        onPickPalette={(m) => (cfg = { ...cfg, c1: m.c1, c2: m.c2, ac: m.ac })}
      />

      <div class="bs-ctrl-col scroll-area">
        <div class="sec">
          <div class="sec-t">Look &amp; Symbol</div>
          <div class="row2">
            <input class="inp" type="text" placeholder="Background Name" bind:value={name} />
            <select class="sel" bind:value={category}>
              {#each BG_CATEGORIES as c (c.id)}<option value={c.id}>{c.label}</option>{/each}
            </select>
          </div>
          <div class="f-row">
            <span>Style Engine</span>
            <ShaderEnginePicker
              value={cfg.engine}
              colors={{ c1: cfg.c1, c2: cfg.c2, ac: cfg.ac }}
              onSelect={setEngine}
            />
          </div>
          {#if cfg.engine === "livingImage"}
            <div class="f-row">
              <span>Image</span>
              <select class="sel grow" value={cfg.imageId} onchange={(e) => (cfg = { ...cfg, imageId: e.currentTarget.value })}>
                <option value="">-- Pilih Gambar --</option>
                <optgroup label="Built-in Paintings">
                  {#each BUILT_IN_PAINTINGS as pt (pt.path)}<option value={pt.path}>{pt.label}</option>{/each}
                </optgroup>
                {#if imageAssets.length > 0}
                  <optgroup label="Media Library">
                    {#each imageAssets as img (img.id)}<option value={img.id}>{img.name}</option>{/each}
                  </optgroup>
                {/if}
              </select>
              <button type="button" class="btn btn-compact" onclick={pickAndImportImage}>Import…</button>
            </div>
            <label class="f-row">
              <span>Motion</span>
              <select class="sel grow" value={cfg.imageMotion} onchange={(e) => (cfg = { ...cfg, imageMotion: e.currentTarget.value as ImageMotionId })}>
                {#each IMAGE_MOTIONS as m (m.id)}<option value={m.id}>{m.label}</option>{/each}
              </select>
            </label>
          {/if}
          {#if engineMeta?.hasSymbol}
            <div class="f-row">
              <span>Symbol</span>
              <ShaderSymbolPicker
                value={cfg.symbol}
                {cfg}
                onSelect={(sym: ShaderSymbolId) => (cfg = { ...cfg, symbol: sym })}
              />
            </div>
          {/if}
          <div class="f-row">
            <span>Variant</span>
            <div class="seg">
              {#each [0, 1, 2] as v (v)}
                <button type="button" class="seg-b" class:on={cfg.variant === v} onclick={() => (cfg = { ...cfg, variant: v })}>V{v + 1}</button>
              {/each}
            </div>
          </div>
        </div>

        <div class="sec">
          <div class="sec-t">Custom Colors</div>
          <div class="col3">
            <label><span>Base</span><input type="color" bind:value={cfg.c1} /></label>
            <label><span>Mid</span><input type="color" bind:value={cfg.c2} /></label>
            <label><span>Accent</span><input type="color" bind:value={cfg.ac} /></label>
          </div>
        </div>

        <div class="sec">
          <div class="sec-t">Motion &amp; Atmosphere</div>
          <label class="s-row"><span>Movement</span><input type="range" min="0.1" max="2.0" step="0.05" bind:value={cfg.speed} /><em class="tabular">{cfg.speed.toFixed(2)}x</em></label>
          <label class="s-row"><span>Intensity</span><input type="range" min="0.15" max="1.4" step="0.05" bind:value={cfg.intensity} /><em class="tabular">{Math.round(cfg.intensity * 100)}%</em></label>
          <label class="s-row"><span>Brightness</span><input type="range" min="0.4" max="1.8" step="0.05" bind:value={cfg.brightness} /><em class="tabular">{Math.round(cfg.brightness * 100)}%</em></label>
          <label class="s-row"><span>Contrast</span><input type="range" min="0.6" max="1.6" step="0.05" bind:value={cfg.contrast} /><em class="tabular">{Math.round(cfg.contrast * 100)}%</em></label>
          <label class="s-row"><span>Saturation</span><input type="range" min="0" max="1.8" step="0.05" bind:value={cfg.saturation} /><em class="tabular">{Math.round(cfg.saturation * 100)}%</em></label>
          <label class="s-row"><span>Scale</span><input type="range" min="0.5" max="2.2" step="0.05" bind:value={cfg.scale} /><em class="tabular">{cfg.scale.toFixed(2)}</em></label>
          <label class="s-row"><span>Angle</span><input type="range" min="0" max="360" step="5" bind:value={cfg.angle} /><em class="tabular">{cfg.angle}°</em></label>
          <label class="s-row"><span>Blur</span><input type="range" min="0" max="16" step="1" bind:value={cfg.blur} /><em class="tabular">{cfg.blur}px</em></label>
          <label class="s-row"><span>Vignette</span><input type="range" min="0" max="0.8" step="0.05" bind:value={cfg.dim} /><em class="tabular">{Math.round(cfg.dim * 100)}%</em></label>
          <label class="chk"><input type="checkbox" bind:checked={cfg.audioReactive} /><span>Audio Beat Sync (This BG)</span></label>
          {#if cfg.audioReactive}<BgAudioBeatBox />{/if}
        </div>

        <div class="sec">
          <div class="sec-t">Lyrics Readability &amp; Text</div>
          <label class="chk"><input type="checkbox" bind:checked={showText} /><span>Preview sample lyrics</span></label>
          <div class="row2">
            <label class="f-row"><span>Text</span><input type="color" bind:value={textColor} /></label>
            <select class="sel" bind:value={fontFamily}>
              <option value="system">System Sans</option>
              <option value="geometric">Montserrat</option>
              <option value="serif">Merriweather</option>
              <option value="classicSerif">Cinzel (Engraved)</option>
              <option value="condensed">Oswald</option>
            </select>
            <select class="sel" bind:value={textAlign}>
              <option value="center">Center</option>
              <option value="lower">Lower 3rd</option>
              <option value="top">Top</option>
            </select>
          </div>
          <label class="s-row"><span>Text Size</span><input type="range" min="32" max="80" step="2" bind:value={fontSizePx} /><em class="tabular">{fontSizePx}px</em></label>
          <label class="s-row"><span>Text Scrim</span><input type="range" min="0" max="0.8" step="0.05" bind:value={scrimOpacity} /><em class="tabular">{Math.round(scrimOpacity * 100)}%</em></label>
          <textarea class="txt-in" rows="2" bind:value={sampleText}></textarea>
        </div>
      </div>
    </div>

    <footer class="bs-foot">
      <button type="button" class="btn" onclick={saveAndCreateStyle}>Save + Create Style</button>
      <button type="button" class="btn primary" onclick={() => { onSave(buildCustomBg()); onClose(); }}>Save to Background Library</button>
    </footer>
  </div>
</div>

<style>
  .bs-backdrop { position: fixed; inset: 0; z-index: 90; background: var(--backdrop-scrim); backdrop-filter: blur(4px); display: flex; align-items: center; justify-content: center; }
  .bs-modal { width: min(1040px, 94vw); height: min(700px, 90vh); display: flex; flex-direction: column; border-radius: 10px; border: 1px solid var(--border-strong); background: var(--bg-modal); box-shadow: var(--shadow-modal); overflow: hidden; }
  .bs-head { display: flex; align-items: center; justify-content: space-between; flex-shrink: 0; height: 44px; padding: 0 14px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .bs-title { display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 700; color: var(--text-primary); }
  .bs-badge { font-family: var(--font-mono); font-size: 9px; padding: 2px 6px; border-radius: 4px; background: var(--badge-purple-bg); color: var(--badge-purple-fg); border: 1px solid var(--badge-purple-border); }
  .bs-hacts { display: flex; gap: 6px; }
  .btn.sync-on { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); font-weight: 600; }
  .bs-body { flex: 1; min-height: 0; overflow: hidden; display: grid; grid-template-columns: minmax(0, 1fr) 330px; grid-template-rows: minmax(0, 1fr); }
  .bs-ctrl-col { min-height: 0; overflow-y: auto; border-left: 1px solid var(--border-hairline); background: var(--bg-panel); padding: 12px 12px 20px; display: flex; flex-direction: column; gap: 12px; }
  .sec { display: flex; flex-direction: column; gap: 7px; padding-bottom: 10px; border-bottom: 1px solid var(--border-hairline); flex-shrink: 0; }
  .sec:last-child { border-bottom: none; }
  .sec-t { font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); }
  .row2 { display: flex; gap: 6px; align-items: center; }
  .f-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 11px; color: var(--text-secondary); }
  .inp, .sel, .txt-in { height: 26px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .inp { flex: 1; min-width: 0; }
  .grow { flex: 1; min-width: 0; }
  .txt-in { height: auto; padding: 6px 8px; resize: none; font-family: inherit; }
  .col3 { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; }
  .col3 label { display: flex; flex-direction: column; align-items: center; gap: 3px; font-size: 10.5px; color: var(--text-secondary); }
  .col3 input[type="color"] { width: 100%; height: 26px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); padding: 2px; cursor: pointer; }
  .s-row { display: grid; grid-template-columns: 78px 1fr 40px; align-items: center; gap: 6px; font-size: 11px; color: var(--text-secondary); }
  .s-row em { font-style: normal; text-align: right; font-size: 10.5px; color: var(--text-muted); }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); }
  .seg-b { height: 22px; padding: 0 9px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .seg-b:last-child { border-right: none; }
  .seg-b.on { background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-weight: 600; }
  .chk { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--text-primary); cursor: pointer; }
  .bs-foot { display: flex; justify-content: flex-end; flex-shrink: 0; gap: 8px; padding: 10px 14px; border-top: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .btn.primary { background: var(--accent-preview); border-color: var(--accent-preview); color: #fff; font-weight: 600; }
</style>
