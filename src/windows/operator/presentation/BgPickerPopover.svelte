<script lang="ts">
  import { thumbUrl } from "../../../lib/ipc";
  import { parseShaderPreset, shaderCssPreview } from "../../../lib/shaderCatalog";
  import { getCachedShaderThumb } from "../../../lib/shaderThumb";
  import { presetBgStyle } from "../../../lib/style";
  import type { CustomBackground, MediaAsset, Slide } from "../../../lib/types";
  import ShaderEnginePicker from "../ShaderEnginePicker.svelte";

  interface Props {
    slide: Slide;
    media: MediaAsset[];
    customBackgrounds?: CustomBackground[];
    onUpdateSlide: (patch: Partial<Slide>) => void;
    onApplyBgToAll?: () => void;
    onClose: () => void;
  }

  let { slide, media, customBackgrounds = [], onUpdateSlide, onApplyBgToAll, onClose }: Props = $props();

  let tab = $state<"media" | "shaders" | "gradients" | "solid">("media");
  let query = $state("");

  const QUICK_SHADERS = [
    { id: "shader:celestialCathedral", label: "Cathedral" },
    { id: "shader:angelicVeil", label: "Angelic Veil" },
    { id: "shader:paintedHill", label: "Painted Hill" },
    { id: "shader:gloriaStarburst", label: "Starburst" },
    { id: "shader:fluted", label: "Fluted Glass" },
    { id: "shader:goldSparkle", label: "Gold Sparkle" },
  ];

  const GRADIENTS = [
    { id: "linear-gradient(135deg, #0f172a 0%, #1e3a8a 100%)", label: "Deep Ocean" },
    { id: "linear-gradient(135deg, #1c1917 0%, #78350f 100%)", label: "Obsidian Gold" },
    { id: "linear-gradient(135deg, #090d16 0%, #4c1d95 100%)", label: "Midnight Violet" },
    { id: "linear-gradient(135deg, #064e3b 0%, #0f172a 100%)", label: "Emerald Dusk" },
    { id: "linear-gradient(135deg, #450a0a 0%, #1e1b4b 100%)", label: "Crimson Night" },
    { id: "linear-gradient(135deg, #111827 0%, #374151 100%)", label: "Slate Charcoal" },
  ];

  let bgMedia = $derived(
    media
      .filter((m) => m.kind === "bgImage" || m.kind === "bgVideo" || m.kind === "clipVideo" || m.kind === "logo")
      .filter((m) => !query.trim() || m.name.toLowerCase().includes(query.trim().toLowerCase())),
  );
  let activeShaderEngine = $derived(
    slide.backgroundPreset?.startsWith("shader:") ? parseShaderPreset(slide.backgroundPreset).engine : "paintedHill",
  );
  let hasSlideBg = $derived(Boolean(slide.backgroundMediaId || slide.backgroundColor || slide.backgroundPreset));
</script>

<div class="bg-picker" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
  <div class="bp-tabs">
    <button type="button" class="bp-tab" class:active={tab === "media"} onclick={() => (tab = "media")}>Media</button>
    <button type="button" class="bp-tab" class:active={tab === "shaders"} onclick={() => (tab = "shaders")}>Shaders</button>
    <button type="button" class="bp-tab" class:active={tab === "gradients"} onclick={() => (tab = "gradients")}>Gradients</button>
    <button type="button" class="bp-tab" class:active={tab === "solid"} onclick={() => (tab = "solid")}>Solid</button>
  </div>

  {#if tab === "media"}
    <input class="bp-search" type="search" placeholder="Filter media…" bind:value={query} />
    <div class="bp-grid">
      <button type="button" class="bp-card none-card" onclick={() => { onUpdateSlide({ backgroundMediaId: null, backgroundColor: null, backgroundPreset: null }); onClose(); }}>
        <span>Inherit Deck</span>
      </button>
      {#each bgMedia as m (m.id)}
        <button
          type="button"
          class="bp-card"
          class:sel={slide.backgroundMediaId === m.id}
          title={m.name}
          onclick={() => { onUpdateSlide({ backgroundMediaId: m.id, backgroundColor: null, backgroundPreset: null }); onClose(); }}
        >
          <img src={thumbUrl(m.id)} alt={m.name} loading="lazy" />
          <span class="bp-name">{m.name}</span>
        </button>
      {/each}
    </div>
  {:else if tab === "shaders"}
    <ShaderEnginePicker
      compact
      value={activeShaderEngine}
      labelOverride={slide.backgroundPreset?.startsWith("shader:") ? undefined : "Browse All 56 GPU Shaders…"}
      onSelect={(eng) => { onUpdateSlide({ backgroundMediaId: null, backgroundColor: null, backgroundPreset: `shader:${eng}` }); onClose(); }}
    />
    {#if customBackgrounds.length > 0}
      <div class="bp-sub">Background Studio ({customBackgrounds.length})</div>
      <div class="bp-grid">
        {#each customBackgrounds as cb (cb.id)}
          {@const thumb = getCachedShaderThumb(cb.preset)}
          <button
            type="button"
            class="bp-card"
            class:sel={slide.backgroundPreset === cb.preset && !slide.backgroundMediaId}
            style:background={thumb ? `url(${thumb}) center/cover` : shaderCssPreview(cb.preset)}
            title={cb.name}
            onclick={() => { onUpdateSlide({ backgroundMediaId: null, backgroundColor: null, backgroundPreset: cb.preset }); onClose(); }}
          >
            <span class="bp-name">{cb.name}</span>
          </button>
        {/each}
      </div>
    {/if}
    <div class="bp-sub">Quick Picks</div>
    <div class="bp-grid">
      {#each QUICK_SHADERS as s (s.id)}
        {@const thumb = getCachedShaderThumb(s.id)}
        <button
          type="button"
          class="bp-card"
          class:sel={slide.backgroundPreset === s.id && !slide.backgroundMediaId}
          style:background={thumb ? `url(${thumb}) center/cover` : shaderCssPreview(s.id)}
          onclick={() => { onUpdateSlide({ backgroundMediaId: null, backgroundColor: null, backgroundPreset: s.id }); onClose(); }}
        >
          <span class="bp-name">{s.label}</span>
        </button>
      {/each}
    </div>
  {:else if tab === "gradients"}
    <div class="bp-grid">
      {#each GRADIENTS as g (g.id)}
        <button
          type="button"
          class="bp-card"
          class:sel={slide.backgroundColor === g.id && !slide.backgroundMediaId}
          style:background={presetBgStyle(g.id) ?? g.id}
          onclick={() => { onUpdateSlide({ backgroundMediaId: null, backgroundPreset: null, backgroundColor: g.id }); onClose(); }}
        >
          <span class="bp-name">{g.label}</span>
        </button>
      {/each}
    </div>
  {:else}
    <div class="solid-box">
      <label class="solid-row">
        <span>Slide Solid Color</span>
        <input
          type="color"
          value={slide.backgroundColor?.startsWith("#") ? slide.backgroundColor : "#0f172a"}
          oninput={(e) => onUpdateSlide({ backgroundMediaId: null, backgroundPreset: null, backgroundColor: e.currentTarget.value })}
        />
      </label>
      <button type="button" class="btn btn-compact" onclick={() => { onUpdateSlide({ backgroundMediaId: null, backgroundColor: null, backgroundPreset: null }); onClose(); }}>
        Reset to Deck Default
      </button>
    </div>
  {/if}

  {#if onApplyBgToAll && hasSlideBg}
    <div class="bp-foot">
      <button type="button" class="btn btn-compact bp-all-btn" onclick={() => { onApplyBgToAll(); onClose(); }}>
        Apply Background to All Slides
      </button>
    </div>
  {/if}
</div>

<style>
  .bg-picker { width: 274px; padding: 8px; border-radius: 7px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 16px 36px rgba(0,0,0,0.65); display: flex; flex-direction: column; gap: 7px; }
  .bp-tabs { display: grid; grid-template-columns: repeat(4, 1fr); border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; }
  .bp-tab { height: 22px; border: none; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; font-weight: 600; cursor: pointer; }
  .bp-tab.active { background: rgba(59,130,246,0.25); color: #dbeafe; }
  .bp-search { height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .bp-sub { font-size: 9.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); }
  .bp-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 5px; max-height: 165px; overflow-y: auto; }
  .bp-card { position: relative; aspect-ratio: 16 / 9; border: 1px solid var(--border-hairline); border-radius: 4px; overflow: hidden; background: #0f172a; cursor: pointer; padding: 0; }
  .bp-card.sel { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .bp-card img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .none-card { display: flex; align-items: center; justify-content: center; font-size: 9.5px; color: var(--text-secondary); }
  .bp-name { position: absolute; left: 0; right: 0; bottom: 0; padding: 2px 3px; background: rgba(0,0,0,0.72); color: #f8fafc; font-size: 9px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; text-align: left; }
  .solid-box { display: flex; flex-direction: column; gap: 8px; padding: 4px 0; }
  .solid-row { display: flex; align-items: center; justify-content: space-between; font-size: 11px; color: var(--text-secondary); }
  .bp-foot { padding-top: 6px; border-top: 1px solid var(--border-hairline); }
  .bp-all-btn { width: 100%; justify-content: center; }
</style>
