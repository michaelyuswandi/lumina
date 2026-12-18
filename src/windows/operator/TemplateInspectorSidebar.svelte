<script lang="ts">
  import { parseShaderPreset, SHADER_ENGINES } from "../../lib/shaderCatalog";
  import { ALIGN_COLS, ALIGN_ROWS, CLASSIC_BG_PRESETS, hLabel, vLabel } from "../../lib/templateEditorHelpers";
  import type { PresentationTemplate, ProjectionSnapshot } from "../../lib/types";
  import ShaderEnginePicker from "./ShaderEnginePicker.svelte";
  import TemplateFxPanel from "./TemplateFxPanel.svelte";

  interface Props {
    draft: PresentationTemplate;
    snapshot: ProjectionSnapshot;
    isDirty: boolean;
    onSave: () => void;
    onSetActive: (id: string) => void;
    onDelete: (id: string) => void;
    onTestSlide: () => void;
  }

  let {
    draft = $bindable(),
    snapshot,
    isDirty,
    onSave,
    onSetActive,
    onDelete,
    onTestSlide,
  }: Props = $props();

  const shaderPresetIds = new Set(SHADER_ENGINES.map((e) => `shader:${e.id}`));
  let bgMedia = $derived(snapshot.media.filter((m) => m.kind !== "audio" && m.kind !== "logo"));
  let customBgs = $derived(snapshot.customBackgrounds ?? []);
  let isGrad = $derived(draft.backgroundPreset.startsWith("grad:#"));
  let isSolid = $derived(draft.backgroundPreset.startsWith("#"));
  let isShader = $derived(draft.backgroundPreset.startsWith("shader:"));
  let activeShaderEngine = $derived(isShader ? parseShaderPreset(draft.backgroundPreset).engine : "paintedHill");
  let isUnlistedPreset = $derived(
    !isGrad && !isSolid && !CLASSIC_BG_PRESETS.has(draft.backgroundPreset) &&
    !shaderPresetIds.has(draft.backgroundPreset) && !customBgs.some((cb) => cb.preset === draft.backgroundPreset),
  );
  let pHex = $derived(isGrad ? draft.backgroundPreset.slice(5) : isSolid ? draft.backgroundPreset : "#1e3a5f");
</script>

<aside class="inspector-col">
  <div class="inspector-scroll">
    <div class="sec">
      <div class="sec-title">Typography</div>
      <label class="f"><span>Template Name</span><input type="text" bind:value={draft.name} /></label>

      <label class="f">
        <span>Font Family &amp; Weight</span>
        <div class="inline">
          <select bind:value={draft.fontFamily}>
            <option value="system">System Sans</option>
            <option value="geometric">Modern Geometric</option>
            <option value="serif">Classic Serif</option>
            <option value="classicSerif">Classic Engraved (Cinzel)</option>
            <option value="condensed">Bold Condensed</option>
          </select>
          <select class="wt-sel" bind:value={draft.fontWeight}>
            <option value={500}>500</option><option value={600}>600</option>
            <option value={700}>700</option><option value={800}>800</option>
          </select>
        </div>
      </label>

      <div class="two-col">
        <label class="f"><span>Size ({draft.fontSizePx}px)</span><input type="range" min="28" max="88" step="2" bind:value={draft.fontSizePx} /></label>
        <label class="f"><span>Line Height ({draft.lineHeight.toFixed(2)})</span><input type="range" min="1.05" max="1.65" step="0.05" bind:value={draft.lineHeight} /></label>
      </div>

      <label class="f">
        <span>Color &amp; Style</span>
        <div class="inline">
          <input type="color" class="color-in" bind:value={draft.textColor} />
          <label class="chk"><input type="checkbox" bind:checked={draft.uppercase} /> CAPS</label>
          <label class="chk"><input type="checkbox" bind:checked={draft.lowerThirdBg} /> Lower Bar</label>
        </div>
      </label>
    </div>

    <div class="sec">
      <div class="sec-title">Position &amp; Readability</div>
      <div class="pos-row">
        <div class="align-matrix" role="group" aria-label="Text alignment grid">
          {#each ALIGN_ROWS as v}
            {#each ALIGN_COLS as h}
              <button
                type="button" class="align-dot"
                class:active={draft.horizontalAlign === h && draft.textAlign === v}
                title={`${hLabel(h)} · ${vLabel(v)}`}
                onclick={() => { draft.horizontalAlign = h; draft.textAlign = v; }}
              ></button>
            {/each}
          {/each}
        </div>
        <div class="pos-sliders">
          <label class="f"><span>Safe Margin ({draft.safeMarginPct}%)</span><input type="range" min="3" max="14" step="1" bind:value={draft.safeMarginPct} /></label>
          <label class="f"><span>Background Dim ({Math.round(draft.scrimOpacity * 100)}%)</span><input type="range" min="0" max="0.85" step="0.05" bind:value={draft.scrimOpacity} /></label>
        </div>
      </div>

      <label class="f">
        <span>Outline ({draft.outlinePx}px) &amp; Shadow ({Math.round(draft.shadowStrength * 100)}%)</span>
        <div class="inline">
          <input type="range" min="0" max="3.5" step="0.5" bind:value={draft.outlinePx} />
          <input type="color" class="color-in" bind:value={draft.outlineColor} />
          <input type="range" min="0" max="1" step="0.05" bind:value={draft.shadowStrength} />
        </div>
      </label>
    </div>

    <TemplateFxPanel {draft} onChange={(patch) => { draft = { ...draft, ...patch }; }} {onTestSlide} />

    <div class="sec">
      <div class="sec-title">Default Background</div>
      <label class="f">
        <span>Media Override (Video / Image)</span>
        <select value={draft.backgroundMediaId ?? ""} onchange={(e) => { draft.backgroundMediaId = e.currentTarget.value || null; }}>
          <option value="">Use Preset / Shader Below</option>
          {#each bgMedia as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
        </select>
      </label>

      <label class="f">
        <span>Preset / GPU Shader</span>
        <div class="inline">
          <select
            value={isGrad ? "__grad" : isSolid ? "__solid" : draft.backgroundPreset}
            onchange={(e) => {
              const v = e.currentTarget.value;
              draft.backgroundPreset = v === "__grad" ? `grad:${pHex}` : v === "__solid" ? pHex : v;
            }}
          >
            {#if isUnlistedPreset}
              <option value={draft.backgroundPreset}>Custom Shader ({draft.backgroundPreset.split("?")[0].replace("shader:", "")})</option>
            {/if}
            <optgroup label="Classic Gradients">
              <option value="slate-amber">Slate Amber</option>
              <option value="deep-ocean">Deep Ocean</option>
              <option value="charcoal-emerald">Charcoal Emerald</option>
              <option value="obsidian-gold">Obsidian Gold</option>
              <option value="pure-black">Pure Black</option>
            </optgroup>
            {#if customBgs.length > 0}
              <optgroup label="Background Studio (Custom)">
                {#each customBgs as cb (cb.id)}<option value={cb.preset}>{cb.name}</option>{/each}
              </optgroup>
            {/if}
            <optgroup label={`GPU Shaders (${SHADER_ENGINES.length} Engines)`}>
              {#each SHADER_ENGINES as eng (eng.id)}<option value={`shader:${eng.id}`}>Shader: {eng.label}</option>{/each}
            </optgroup>
            <optgroup label="Custom Color">
              <option value="__grad">Custom Gradient…</option>
              <option value="__solid">Solid Color…</option>
            </optgroup>
          </select>
          {#if isGrad || isSolid}
            <input type="color" class="color-in" value={pHex} oninput={(e) => { draft.backgroundPreset = isGrad ? `grad:${e.currentTarget.value}` : e.currentTarget.value; }} />
          {/if}
        </div>
      </label>
      <div class="f">
        <span>Visual Shader Picker</span>
        <ShaderEnginePicker
          compact
          value={activeShaderEngine}
          labelOverride={isShader ? undefined : "Browse GPU Shaders…"}
          onSelect={(eng) => { draft.backgroundPreset = `shader:${eng}`; }}
        />
      </div>
    </div>
  </div>

  <footer class="inspector-footer">
    <div class="left-acts">
      {#if draft.id !== snapshot.activeTemplateId}
        <button class="btn btn-compact" onclick={() => onSetActive(draft.id)}>Set Global</button>
      {/if}
      {#if snapshot.templates.length > 1}
        <button class="btn btn-compact danger" onclick={() => onDelete(draft.id)}>Delete</button>
      {/if}
    </div>
    <button class="btn save-btn" class:dirty={isDirty} onclick={onSave}>
      {isDirty ? "Save Changes" : "Save Template"}
    </button>
  </footer>
</aside>

<style>
  .inspector-col { display: flex; flex-direction: column; min-height: 0; border-left: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .inspector-scroll { flex: 1; min-height: 0; overflow-y: auto; padding: 12px 12px 20px; display: flex; flex-direction: column; gap: 12px; }
  .sec { display: flex; flex-direction: column; gap: 8px; padding: 9px 10px; border: 1px solid var(--border-hairline); border-radius: 6px; background: rgba(15, 23, 42, 0.24); }
  .sec-title { font-size: 10.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-secondary); }
  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .f { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); min-width: 0; }
  .f input[type="text"], .f select { height: 26px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; outline: none; width: 100%; }
  .f select option, .f select optgroup { background: var(--bg-panel); color: var(--text-primary); }
  .f input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .inline { display: flex; align-items: center; gap: 6px; }
  .inline select { flex: 1; min-width: 0; }
  .inline .wt-sel { flex: 0 0 64px; }
  .color-in { width: 28px; height: 24px; padding: 0; flex-shrink: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: transparent; cursor: pointer; }
  .chk { display: flex; align-items: center; gap: 4px; font-size: 11px; color: var(--text-primary); cursor: pointer; white-space: nowrap; }
  .pos-row { display: flex; align-items: center; gap: 10px; }
  .align-matrix { display: grid; grid-template-columns: repeat(3, 20px); grid-template-rows: repeat(3, 20px); gap: 4px; padding: 6px; border-radius: 6px; flex-shrink: 0; background: var(--bg-well); border: 1px solid var(--border-strong); }
  .align-dot { border-radius: 3px; border: 1px solid var(--border-strong); background: rgba(148, 163, 184, 0.14); cursor: pointer; padding: 0; }
  .align-dot:hover { border-color: #60a5fa; background: rgba(96, 165, 250, 0.25); }
  .align-dot.active { background: #3b82f6; border-color: #93c5fd; }
  .pos-sliders { flex: 1; display: flex; flex-direction: column; gap: 6px; min-width: 0; }
  .inspector-footer { flex-shrink: 0; display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 10px 12px; border-top: 1px solid var(--border-hairline); background: var(--bg-well); }
  .left-acts { display: flex; gap: 6px; }
  .save-btn { background: rgba(59, 130, 246, 0.24); border-color: var(--accent-preview); font-weight: 600; }
  .save-btn.dirty { background: #2563eb; border-color: #60a5fa; color: #fff; }
  .danger { border-color: var(--accent-live); background: var(--accent-live-soft); color: #ffe4e6; }
</style>
