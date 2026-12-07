<script lang="ts">
  import type { MediaAsset, PresentationTemplate } from "../../lib/types";

  interface Props {
    isSlideScope: boolean;
    templates: PresentationTemplate[];
    activeTemplateId: string;
    media: MediaAsset[];
    templateId: string | null;
    backgroundMediaId: string | null;
    backgroundPreset: string;
    onChangeTemplate: (id: string | null) => void;
    onChangeBackground: (id: string | null) => void;
    onChangePreset: (preset: string) => void;
    onManageTemplates: () => void;
  }

  let {
    isSlideScope,
    templates,
    activeTemplateId,
    media,
    templateId,
    backgroundMediaId,
    backgroundPreset,
    onChangeTemplate,
    onChangeBackground,
    onChangePreset,
    onManageTemplates,
  }: Props = $props();

  let globalName = $derived(templates.find((t) => t.id === activeTemplateId)?.name ?? "Default");
  let bgMedia = $derived(media.filter((m) => m.kind === "bgVideo" || m.kind === "bgImage"));
  let isCustomGrad = $derived(backgroundPreset.startsWith("grad:#"));
  let isSolid = $derived(backgroundPreset.startsWith("#"));
  let presetHex = $derived(isCustomGrad ? backgroundPreset.slice(5) : isSolid ? backgroundPreset : "#1e3a5f");
</script>

<div class="section-box">
  {#if !isSlideScope}
    <div class="ctrl-row">
      <span class="lbl">Template</span>
      <div class="inline-grow">
        <select
          class="sel"
          value={templateId ?? ""}
          onchange={(e) => onChangeTemplate(e.currentTarget.value || null)}
        >
          <option value="">Global ({globalName})</option>
          {#each templates as t (t.id)}
            <option value={t.id}>{t.name}</option>
          {/each}
        </select>
        <button type="button" class="btn btn-compact" onclick={onManageTemplates}>Manage</button>
      </div>
    </div>
  {/if}

  <div class="ctrl-row">
    <span class="lbl">{isSlideScope ? "Slide BG" : "Song BG"}</span>
    <select
      class="sel"
      value={backgroundMediaId ?? ""}
      onchange={(e) => onChangeBackground(e.currentTarget.value || null)}
    >
      <option value="">{isSlideScope ? "Inherit Song / Template" : "Inherit Template / Global"}</option>
      {#each bgMedia as m (m.id)}
        <option value={m.id}>{m.name} ({m.kind === "bgVideo" ? "Video" : "Img"})</option>
      {/each}
    </select>
  </div>

  {#if !isSlideScope && !backgroundMediaId}
    <div class="ctrl-row">
      <span class="lbl">Preset</span>
      <div class="inline-grow">
        <select
          class="sel"
          value={isCustomGrad ? "__grad" : isSolid ? "__solid" : backgroundPreset}
          onchange={(e) => {
            const v = e.currentTarget.value;
            if (v === "__grad") onChangePreset(`grad:${presetHex}`);
            else if (v === "__solid") onChangePreset(presetHex);
            else onChangePreset(v);
          }}
        >
          <option value="slate-amber">Slate Amber</option>
          <option value="deep-ocean">Deep Ocean</option>
          <option value="charcoal-emerald">Charcoal Emerald</option>
          <option value="obsidian-gold">Obsidian Gold</option>
          <option value="pure-black">Pure Black</option>
          <option value="shader:rays">Shader: Light Rays</option>
          <option value="shader:bokeh">Shader: Warm Bokeh</option>
          <option value="shader:clouds">Shader: Passing Clouds</option>
          <option value="shader:fluted">Shader: Fluted Glass</option>
          <option value="shader:nebula">Shader: Deep Nebula</option>
          <option value="shader:gold">Shader: Molten Gold</option>
          <option value="__grad">Custom Gradient…</option>
          <option value="__solid">Solid Color…</option>
        </select>
        {#if isCustomGrad || isSolid}
          <input
            type="color"
            class="preset-pick"
            value={presetHex}
            oninput={(e) =>
              onChangePreset(isCustomGrad ? `grad:${e.currentTarget.value}` : e.currentTarget.value)}
          />
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .section-box { display: flex; flex-direction: column; gap: 7px; padding: 9px 10px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); }
  .ctrl-row { display: grid; grid-template-columns: 74px minmax(0, 1fr); align-items: center; gap: 8px; }
  .lbl { font-size: 11px; color: var(--text-secondary); white-space: nowrap; }
  .inline-grow { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .sel { flex: 1; min-width: 0; height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; outline: none; }
  .preset-pick { width: 24px; height: 24px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: transparent; cursor: pointer; flex-shrink: 0; }
</style>
