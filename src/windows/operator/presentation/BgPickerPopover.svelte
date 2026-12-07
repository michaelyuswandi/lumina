<script lang="ts">
  import { thumbUrl } from "../../../lib/ipc";
  import { presetBgStyle } from "../../../lib/style";
  import type { MediaAsset, Slide } from "../../../lib/types";

  interface Props {
    slide: Slide;
    media: MediaAsset[];
    onUpdateSlide: (patch: Partial<Slide>) => void;
    onClose: () => void;
  }

  let { slide, media, onUpdateSlide, onClose }: Props = $props();

  let tab = $state<"media" | "shaders" | "gradients" | "solid">("media");
  let query = $state("");

  const SHADERS = [
    { id: "shader:rays", label: "Light Rays", bg: "radial-gradient(circle at 30% 20%, #3b82f6, #0f172a)" },
    { id: "shader:bokeh", label: "Warm Bokeh", bg: "radial-gradient(circle at 60% 40%, #f59e0b, #1c1917)" },
    { id: "shader:clouds", label: "Clouds", bg: "linear-gradient(135deg, #1e293b, #334155)" },
    { id: "shader:fluted", label: "Fluted Glass", bg: "linear-gradient(90deg, #0f172a, #1e3a8a, #0f172a)" },
    { id: "shader:nebula", label: "Deep Nebula", bg: "radial-gradient(circle at 50% 50%, #6d28d9, #090d16)" },
    { id: "shader:gold", label: "Molten Gold", bg: "radial-gradient(circle at 40% 30%, #d97706, #111827)" },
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
          onclick={() => { onUpdateSlide({ backgroundMediaId: m.id, backgroundColor: null }); onClose(); }}
        >
          <img src={thumbUrl(m.id)} alt={m.name} loading="lazy" />
          <span class="bp-name">{m.name}</span>
        </button>
      {/each}
    </div>
  {:else if tab === "shaders"}
    <div class="bp-grid">
      {#each SHADERS as s (s.id)}
        <button
          type="button"
          class="bp-card"
          class:sel={slide.backgroundPreset === s.id && !slide.backgroundMediaId}
          style:background={s.bg}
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
          onclick={() => { onUpdateSlide({ backgroundMediaId: null, backgroundColor: g.id }); onClose(); }}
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
          oninput={(e) => onUpdateSlide({ backgroundMediaId: null, backgroundColor: e.currentTarget.value })}
        />
      </label>
      <button type="button" class="btn btn-compact" onclick={() => { onUpdateSlide({ backgroundMediaId: null, backgroundColor: null, backgroundPreset: null }); onClose(); }}>
        Reset to Deck Default
      </button>
    </div>
  {/if}
</div>

<style>
  .bg-picker { width: 258px; padding: 8px; border-radius: 7px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 16px 36px rgba(0,0,0,0.65); display: flex; flex-direction: column; gap: 7px; }
  .bp-tabs { display: grid; grid-template-columns: repeat(4, 1fr); border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; }
  .bp-tab { height: 22px; border: none; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; font-weight: 600; cursor: pointer; }
  .bp-tab.active { background: rgba(59,130,246,0.25); color: #dbeafe; }
  .bp-search { height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .bp-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 5px; max-height: 200px; overflow-y: auto; }
  .bp-card { position: relative; aspect-ratio: 16 / 9; border: 1px solid var(--border-hairline); border-radius: 4px; overflow: hidden; background: #0f172a; cursor: pointer; padding: 0; }
  .bp-card.sel { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .bp-card img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .none-card { display: flex; align-items: center; justify-content: center; font-size: 9.5px; color: var(--text-secondary); }
  .bp-name { position: absolute; left: 0; right: 0; bottom: 0; padding: 2px 3px; background: rgba(0,0,0,0.72); color: #f8fafc; font-size: 9px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; text-align: left; }
  .solid-box { display: flex; flex-direction: column; gap: 8px; padding: 4px 0; }
  .solid-row { display: flex; align-items: center; justify-content: space-between; font-size: 11px; color: var(--text-secondary); }
</style>
