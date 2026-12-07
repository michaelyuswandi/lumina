<script lang="ts">
  import { fontStack } from "../../lib/ipc";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type {
    HorizontalAlign,
    PresentationTemplate,
    ProjectionSnapshot,
    TextAlignMode,
  } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";
  import TemplateFxPanel from "./TemplateFxPanel.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    initialTemplateId?: string | null;
    onClose: () => void;
    onSaveTemplate: (tpl: PresentationTemplate) => void;
    onDeleteTemplate: (id: string) => void;
    onSetActive: (id: string) => void;
  }

  let { snapshot, initialTemplateId = null, onClose, onSaveTemplate, onDeleteTemplate, onSetActive }: Props = $props();
  let selectedId = $state("");
  let draft = $state<PresentationTemplate | null>(null);
  let sampleIdx = $state(0);
  const sampleLyrics = [
    "Besar setia-Mu, Allah Bapaku\nBesar kasih-Mu berlimpah-limpah",
    "Tiada berubah kasih setia-Mu\nDari kekal sampai selamanya",
  ];

  $effect(() => {
    if (initialTemplateId && snapshot.templates.some((t) => t.id === initialTemplateId) && !selectedId) {
      selectedId = initialTemplateId;
    } else if (!selectedId || !snapshot.templates.some((t) => t.id === selectedId)) {
      selectedId = snapshot.activeTemplateId;
    }
    const found = snapshot.templates.find((t) => t.id === selectedId);
    if (found) draft = { ...found };
  });

  let bgMedia = $derived(
    snapshot.media.filter((m) => m.kind !== "audio" && m.kind !== "logo"),
  );
  let isGrad = $derived(Boolean(draft?.backgroundPreset.startsWith("grad:#")));
  let isSolid = $derived(Boolean(draft?.backgroundPreset.startsWith("#")));
  let pHex = $derived(
    draft && isGrad ? draft.backgroundPreset.slice(5) : draft && isSolid ? draft.backgroundPreset : "#1e3a5f",
  );

  let previewStyle = $derived.by<ResolvedRenderStyle | null>(() => {
    if (!draft) return null;
    const bgAsset = draft.backgroundMediaId
      ? (snapshot.media.find((m) => m.id === draft?.backgroundMediaId) ?? null)
      : null;
    return {
      templateName: draft.name,
      fontFamily: draft.fontFamily,
      fontCss: fontStack(draft.fontFamily),
      fontSizePx: draft.fontSizePx,
      fontWeight: draft.fontWeight,
      textColor: draft.textColor,
      uppercase: draft.uppercase,
      lineHeight: draft.lineHeight,
      horizontalAlign: draft.horizontalAlign,
      textAlign: draft.textAlign,
      outlinePx: draft.outlinePx,
      outlineColor: draft.outlineColor,
      shadowStrength: draft.shadowStrength,
      scrimOpacity: draft.scrimOpacity,
      safeMarginPct: draft.safeMarginPct,
      lowerThirdBg: draft.lowerThirdBg,
      bgAsset,
      bgPreset: draft.backgroundPreset,
      transitionMs: draft.transitionMs ?? snapshot.theme.transitionMs, bgFit: snapshot.theme.bgFit ?? "cover", bgBlurPx: snapshot.theme.bgBlurPx ?? 0, bgPlaybackRate: snapshot.theme.bgPlaybackRate ?? 1.0,
      renderMode: draft.renderMode ?? "flat",
      transitionType: draft.transitionType ?? "fade",
      textFinish: draft.textFinish ?? "solid",
      glowStrength: draft.glowStrength ?? 0.35,
      depth3dPx: draft.depth3dPx ?? 8,
      perspectiveTilt: draft.perspectiveTilt ?? 0.25,
      particleAmount: draft.particleAmount ?? 0.45,
      videoReactive: draft.videoReactive ?? true,
      blendMode: draft.blendMode ?? "normal",
      lineStaggerMs: draft.lineStaggerMs ?? 45,
    };
  });

  function createNew(fromCurrent: boolean) {
    const base = fromCurrent && draft ? draft : snapshot.templates[0];
    const next: PresentationTemplate = {
      ...base,
      id: "",
      name: fromCurrent && draft ? `${draft.name} Copy` : "New Template",
    };
    onSaveTemplate(next);
  }
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div
    class="tpl-modal"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => {
      if (e.key === "Escape") onClose();
    }}
  >
    <header class="head">
      <span>Presentation Templates</span>
      <button class="btn-icon" onclick={onClose}>×</button>
    </header>

    <div class="tpl-body">
      <aside class="tpl-list">
        <div class="list-actions">
          <button class="btn btn-compact" onclick={() => createNew(false)}>+ New</button>
          <button class="btn btn-compact" onclick={() => createNew(true)}>Duplicate</button>
        </div>
        <div class="scroll-area">
          {#each snapshot.templates as t (t.id)}
            <button
              class="tpl-row"
              class:selected={selectedId === t.id}
              onclick={() => {
                selectedId = t.id;
                draft = { ...t };
              }}
            >
              <span class="tpl-name">{t.name}</span>
              {#if t.id === snapshot.activeTemplateId}
                <span class="global-badge">GLOBAL</span>
              {/if}
            </button>
          {/each}
        </div>
      </aside>

      {#if draft && previewStyle}
        <div class="tpl-editor scroll-area">
          <div class="stage-preview">
            <StageCanvas style={previewStyle} text={sampleLyrics[sampleIdx]} allow3d={true} />
          </div>

          <TemplateFxPanel {draft} onChange={(patch) => { if (draft) draft = { ...draft, ...patch }; }} onTestSlide={() => (sampleIdx = (sampleIdx + 1) % sampleLyrics.length)} />

          <div class="form-grid">
            <label class="f">
              <span>Template Name</span>
              <input type="text" bind:value={draft.name} />
            </label>
            <label class="f">
              <span>Font Family &amp; Weight</span>
              <div class="inline">
                <select bind:value={draft.fontFamily}>
                  <option value="system">System Sans</option><option value="geometric">Modern Geometric</option>
                  <option value="serif">Classic Serif</option><option value="condensed">Bold Condensed</option>
                </select>
                <select class="wt-sel" bind:value={draft.fontWeight}>
                  <option value={500}>500</option><option value={600}>600</option><option value={700}>700</option><option value={800}>800</option>
                </select>
              </div>
            </label>
            <label class="f">
              <span>Size ({draft.fontSizePx}px)</span>
              <input type="range" min="28" max="88" step="2" bind:value={draft.fontSizePx} />
            </label>
            <label class="f">
              <span>Line Height ({draft.lineHeight.toFixed(2)})</span>
              <input type="range" min="1.05" max="1.65" step="0.05" bind:value={draft.lineHeight} />
            </label>
            <label class="f">
              <span>Text Color &amp; Case</span>
              <div class="inline">
                <input type="color" class="color-in" bind:value={draft.textColor} />
                <label class="chk"><input type="checkbox" bind:checked={draft.uppercase} /> CAPS</label>
                <label class="chk"><input type="checkbox" bind:checked={draft.lowerThirdBg} /> Bar</label>
              </div>
            </label>
            <label class="f">
              <span>Align (H / V)</span>
              <div class="inline">
                <select bind:value={draft.horizontalAlign as HorizontalAlign}>
                  <option value="left">Left</option><option value="center">Center</option><option value="right">Right</option>
                </select>
                <select bind:value={draft.textAlign as TextAlignMode}>
                  <option value="top">Top</option><option value="center">Middle</option><option value="lower">Lower</option>
                </select>
              </div>
            </label>
            <label class="f">
              <span>Outline ({draft.outlinePx}px) / Shadow</span>
              <div class="inline">
                <input type="range" min="0" max="3.5" step="0.5" bind:value={draft.outlinePx} />
                <input type="color" class="color-in" bind:value={draft.outlineColor} />
                <input type="range" min="0" max="1" step="0.05" title="Shadow {Math.round(draft.shadowStrength * 100)}%" bind:value={draft.shadowStrength} />
              </div>
            </label>
            <label class="f">
              <span>Dim ({Math.round(draft.scrimOpacity * 100)}%) &amp; Margin ({draft.safeMarginPct}%)</span>
              <div class="inline">
                <input type="range" min="0" max="0.85" step="0.05" bind:value={draft.scrimOpacity} />
                <input type="range" min="3" max="14" step="1" bind:value={draft.safeMarginPct} />
              </div>
            </label>
            <label class="f">
              <span>Default Background Media</span>
              <select
                value={draft.backgroundMediaId ?? ""}
                onchange={(e) => {
                  if (draft) draft.backgroundMediaId = e.currentTarget.value || null;
                }}
              >
                <option value="">Use Preset Gradient</option>
                {#each bgMedia as m (m.id)}
                  <option value={m.id}>{m.name}</option>
                {/each}
              </select>
            </label>
            <label class="f">
              <span>Preset Background</span>
              <div class="inline">
                <select
                  value={isGrad ? "__grad" : isSolid ? "__solid" : draft.backgroundPreset}
                  onchange={(e) => {
                    if (!draft) return;
                    const v = e.currentTarget.value;
                    draft.backgroundPreset = v === "__grad" ? `grad:${pHex}` : v === "__solid" ? pHex : v;
                  }}
                >
                  <option value="slate-amber">Slate Amber</option><option value="deep-ocean">Deep Ocean</option>
                  <option value="charcoal-emerald">Charcoal Emerald</option><option value="obsidian-gold">Obsidian Gold</option>
                  <option value="pure-black">Pure Black</option>
                  <option value="shader:rays">Shader: Light Rays</option><option value="shader:bokeh">Shader: Warm Bokeh</option>
                  <option value="shader:clouds">Shader: Passing Clouds</option><option value="shader:fluted">Shader: Fluted Glass</option>
                  <option value="shader:nebula">Shader: Deep Nebula</option><option value="shader:gold">Shader: Molten Gold</option>
                  <option value="__grad">Custom Gradient…</option>
                  <option value="__solid">Solid Color…</option>
                </select>
                {#if isGrad || isSolid}
                  <input type="color" class="color-in" value={pHex} oninput={(e) => { if (draft) draft.backgroundPreset = isGrad ? `grad:${e.currentTarget.value}` : e.currentTarget.value; }} />
                {/if}
              </div>
            </label>
          </div>

          <div class="editor-actions">
            <div class="left-acts">
              {#if draft.id !== snapshot.activeTemplateId}
                <button class="btn" onclick={() => draft && onSetActive(draft.id)}>Set as Global Default</button>
              {/if}
              {#if snapshot.templates.length > 1}
                <button class="btn danger" onclick={() => draft && onDeleteTemplate(draft.id)}>Delete</button>
              {/if}
            </div>
            <button class="btn save-btn" onclick={() => draft && onSaveTemplate(draft)}>Save Template</button>
          </div>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(0, 0, 0, 0.68); display: flex; align-items: center; justify-content: center; z-index: 65; }
  .tpl-modal { width: min(860px, 94vw); height: min(600px, 90vh); display: flex; flex-direction: column; background: var(--bg-panel); border: 1px solid var(--border-strong); border-radius: 8px; overflow: hidden; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 38px; padding: 0 14px; border-bottom: 1px solid var(--border-hairline); font-weight: 600; }
  .tpl-body { flex: 1; min-height: 0; display: grid; grid-template-columns: 205px minmax(0, 1fr); }
  .tpl-list { display: flex; flex-direction: column; min-height: 0; background: var(--bg-well); border-right: 1px solid var(--border-hairline); }
  .list-actions { display: flex; gap: 6px; padding: 8px; border-bottom: 1px solid var(--border-hairline); }
  .tpl-row { width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 8px 10px; border: none; border-left: 2px solid transparent; background: transparent; text-align: left; font-size: 12px; cursor: pointer; }
  .tpl-row:hover { background: var(--bg-row-hover); }
  .tpl-row.selected { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .tpl-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .global-badge { font-family: var(--font-mono); font-size: 9px; padding: 1px 4px; border-radius: 3px; background: rgba(16, 185, 129, 0.22); color: #a7f3d0; }
  .tpl-editor { padding: 12px 14px; display: flex; flex-direction: column; gap: 12px; }
  .stage-preview { position: relative; aspect-ratio: 16 / 9; max-height: 195px; margin: 0 auto; width: 100%; max-width: 350px; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; flex-shrink: 0; }
  .form-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px 12px; }
  .f { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .f input[type="text"],
  .f select { height: 26px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); font-size: 12px; outline: none; }
  .f input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .inline { display: flex; align-items: center; gap: 6px; }
  .inline select { flex: 1; }
  .inline .wt-sel { flex: 0 0 64px; }
  .color-in { width: 28px; height: 24px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: transparent; cursor: pointer; }
  .chk { display: flex; align-items: center; gap: 4px; font-size: 11.5px; color: var(--text-primary); cursor: pointer; }
  .editor-actions { display: flex; align-items: center; justify-content: space-between; padding-top: 8px; border-top: 1px solid var(--border-hairline); }
  .left-acts { display: flex; gap: 6px; }
  .save-btn { background: rgba(59, 130, 246, 0.24); border-color: var(--accent-preview); }
  .danger { border-color: var(--accent-live); background: var(--accent-live-soft); color: #ffe4e6; }
</style>
