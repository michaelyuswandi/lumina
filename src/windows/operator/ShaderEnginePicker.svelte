<script lang="ts">
  import { untrack } from "svelte";
  import {
    BG_CATEGORIES,
    defaultShaderConfig,
    encodeShaderPreset,
    SHADER_ENGINES,
    shaderCssPreview,
    type BgCategoryId,
    type ShaderEngineId,
  } from "../../lib/shaderCatalog";
  import { getCachedShaderThumb, renderShaderThumbSync } from "../../lib/shaderThumb";
  import ShaderBgCanvas from "../output/ShaderBgCanvas.svelte";

  interface Props {
    value: ShaderEngineId;
    colors?: { c1: string; c2: string; ac: string };
    compact?: boolean;
    labelOverride?: string;
    onSelect: (engine: ShaderEngineId) => void;
  }

  let { value, colors, compact = false, labelOverride, onSelect }: Props = $props();

  let open = $state(false);
  let activeCat = $state<"all" | BgCategoryId>("all");
  let query = $state("");
  let useCustomColors = $state(false);
  let hoveredId = $state<ShaderEngineId | null>(null);
  let thumbs = $state<Record<string, string>>({});

  let currentMeta = $derived(SHADER_ENGINES.find((e) => e.id === value));

  function presetFor(id: ShaderEngineId, custom: boolean): string {
    const base = defaultShaderConfig(id);
    if (custom && colors) return encodeShaderPreset({ ...base, c1: colors.c1, c2: colors.c2, ac: colors.ac });
    return encodeShaderPreset(base);
  }

  let triggerPreset = $derived(presetFor(value, Boolean(colors)));
  let triggerThumb = $derived(thumbs[triggerPreset] ?? getCachedShaderThumb(triggerPreset));

  $effect(() => {
    const p = triggerPreset;
    if (getCachedShaderThumb(p)) return;
    const raf = requestAnimationFrame(() => {
      const url = renderShaderThumbSync(p);
      if (url) thumbs = { ...thumbs, [p]: url };
    });
    return () => cancelAnimationFrame(raf);
  });

  let filtered = $derived(
    SHADER_ENGINES.filter((e) => {
      if (activeCat !== "all" && e.cat !== activeCat) return false;
      const q = query.trim().toLowerCase();
      return !q || e.label.toLowerCase().includes(q) || e.id.toLowerCase().includes(q);
    }),
  );

  $effect(() => {
    if (!open) return;
    const custom = useCustomColors;
    const list = filtered.map((e) => presetFor(e.id, custom));
    const missing = list.filter((p) => !untrack(() => thumbs[p]) && !getCachedShaderThumb(p));
    if (missing.length === 0) return;
    let dead = false;
    let i = 0;
    const step = () => {
      if (dead) return;
      const next: Record<string, string> = {};
      for (let k = 0; k < 4 && i < missing.length; k++, i++) {
        const url = renderShaderThumbSync(missing[i]);
        if (url) next[missing[i]] = url;
      }
      if (Object.keys(next).length > 0) thumbs = { ...thumbs, ...next };
      if (i < missing.length) requestAnimationFrame(step);
    };
    const raf = requestAnimationFrame(step);
    return () => {
      dead = true;
      cancelAnimationFrame(raf);
    };
  });

  function pick(id: ShaderEngineId) {
    onSelect(id);
    open = false;
    hoveredId = null;
  }

  function close() {
    open = false;
    hoveredId = null;
  }
</script>

<button
  type="button"
  class="sep-trigger"
  class:compact
  onclick={() => {
    open = true;
    activeCat = "all";
    query = "";
  }}
>
  <span
    class="sep-mini"
    style:background={triggerThumb ? `url(${triggerThumb}) center/cover` : shaderCssPreview(triggerPreset)}
  ></span>
  <span class="sep-lbl">{labelOverride ?? currentMeta?.label ?? value}</span>
  <span class="sep-chev" aria-hidden="true">▾</span>
</button>

{#if open}
  <div class="sep-backdrop" role="presentation" onclick={close}>
    <div
      class="sep-modal"
      role="dialog"
      aria-label="Choose Style Engine"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => { if (e.key === "Escape") close(); }}
    >
      <header class="sep-head">
        <div class="sep-title">
          Style Engine <span class="sep-count">{filtered.length}/{SHADER_ENGINES.length}</span>
        </div>
        <div class="sep-tools">
          {#if colors}
            <label class="sep-chk" title="Preview semua engine dengan warna yang sedang aktif">
              <input type="checkbox" bind:checked={useCustomColors} />
              <span>My Colors</span>
            </label>
          {/if}
          <input class="sep-search" type="search" placeholder="Search engine…" bind:value={query} />
          <button type="button" class="btn btn-compact" onclick={close}>Close</button>
        </div>
      </header>

      <div class="sep-cats">
        <button type="button" class="sep-pill" class:on={activeCat === "all"} onclick={() => (activeCat = "all")}>All</button>
        {#each BG_CATEGORIES as cat (cat.id)}
          <button type="button" class="sep-pill" class:on={activeCat === cat.id} onclick={() => (activeCat = cat.id)}>
            {cat.label}
          </button>
        {/each}
      </div>

      <div class="sep-grid scroll-area">
        {#each filtered as eng (eng.id)}
          {@const p = presetFor(eng.id, useCustomColors)}
          {@const thumb = thumbs[p] ?? getCachedShaderThumb(p)}
          <button
            type="button"
            class="sep-card"
            class:active={eng.id === value}
            onclick={() => pick(eng.id)}
            onmouseenter={() => (hoveredId = eng.id)}
            onmouseleave={() => { if (hoveredId === eng.id) hoveredId = null; }}
          >
            <div class="sep-prev" style:background={shaderCssPreview(p)}>
              {#if hoveredId === eng.id}
                <ShaderBgCanvas preset={p} />
              {:else if thumb}
                <img class="sep-img" src={thumb} alt={eng.label} />
              {/if}
              {#if eng.hasSymbol}
                <span class="sep-sym-tag" title="Mendukung Symbol">✦ Symbol</span>
              {/if}
              {#if eng.id === value}
                <span class="sep-active-tag">✓</span>
              {/if}
            </div>
            <div class="sep-name">{eng.label}</div>
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}

<style>
  .sep-trigger {
    flex: 1; min-width: 0; height: 28px; padding: 2px 7px 2px 3px;
    display: flex; align-items: center; gap: 7px;
    border: 1px solid var(--border-strong); border-radius: 5px;
    background: var(--bg-well); color: var(--text-primary);
    font-size: 11.5px; cursor: pointer; text-align: left;
  }
  .sep-trigger.compact { height: 24px; font-size: 11px; gap: 6px; }
  .sep-trigger:hover { border-color: var(--accent-preview); }
  .sep-mini { width: 36px; height: 20px; flex-shrink: 0; border-radius: 3px; border: 1px solid rgba(255, 255, 255, 0.14); }
  .sep-trigger.compact .sep-mini { width: 30px; height: 17px; }
  .sep-lbl { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 500; }
  .sep-chev { font-size: 10px; color: var(--text-muted); flex-shrink: 0; }

  .sep-backdrop {
    position: fixed; inset: 0; z-index: 120;
    background: var(--backdrop-scrim); backdrop-filter: blur(4px);
    display: flex; align-items: center; justify-content: center;
  }
  .sep-modal {
    width: min(860px, 92vw); height: min(620px, 86vh);
    display: flex; flex-direction: column; overflow: hidden;
    border-radius: 10px; border: 1px solid var(--border-strong);
    background: var(--bg-modal); box-shadow: var(--shadow-modal);
  }
  .sep-head {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 10px 14px; border-bottom: 1px solid var(--border-hairline);
    background: var(--bg-panel); flex-shrink: 0;
  }
  .sep-title { display: flex; align-items: center; gap: 7px; font-size: 13px; font-weight: 700; color: var(--text-primary); }
  .sep-count { font-family: var(--font-mono); font-size: 10px; padding: 1px 6px; border-radius: 99px; background: var(--bg-well); color: var(--text-muted); border: 1px solid var(--border-hairline); }
  .sep-tools { display: flex; align-items: center; gap: 8px; }
  .sep-chk { display: flex; align-items: center; gap: 4px; font-size: 11px; color: var(--text-secondary); cursor: pointer; white-space: nowrap; }
  .sep-search {
    width: 170px; height: 26px; padding: 0 8px;
    border: 1px solid var(--border-strong); border-radius: 5px;
    background: var(--bg-well); color: var(--text-primary); font-size: 11.5px;
  }
  .sep-cats {
    display: flex; align-items: center; gap: 5px; flex-wrap: wrap;
    padding: 8px 14px; border-bottom: 1px solid var(--border-hairline);
    background: var(--bg-panel); flex-shrink: 0;
  }
  .sep-pill {
    height: 23px; padding: 0 9px; border-radius: 99px;
    border: 1px solid var(--border-strong); background: var(--bg-well);
    color: var(--text-secondary); font-size: 10.5px; cursor: pointer;
  }
  .sep-pill:hover { color: var(--text-primary); border-color: var(--accent-preview); }
  .sep-pill.on { background: var(--accent-preview); border-color: var(--accent-preview); color: #fff; font-weight: 600; }

  .sep-grid {
    flex: 1; min-height: 0; overflow-y: auto; padding: 12px 14px 18px;
    display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 10px; align-content: start;
  }
  .sep-card {
    display: flex; flex-direction: column; padding: 0; overflow: hidden;
    border-radius: 7px; border: 1.5px solid var(--border-hairline);
    background: var(--bg-panel); cursor: pointer; text-align: left;
    transition: border-color 0.12s, transform 0.12s;
  }
  .sep-card:hover { border-color: var(--accent-preview); transform: translateY(-1px); }
  .sep-card.active { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .sep-prev { position: relative; width: 100%; aspect-ratio: 16 / 9; overflow: hidden; }
  .sep-img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; display: block; }
  .sep-sym-tag {
    position: absolute; left: 5px; top: 5px; padding: 1px 5px; border-radius: 4px;
    background: rgba(2, 6, 23, 0.72); color: #fde68a; font-size: 9px; font-weight: 600;
  }
  .sep-active-tag {
    position: absolute; right: 5px; top: 5px; width: 18px; height: 18px;
    display: flex; align-items: center; justify-content: center; border-radius: 99px;
    background: var(--accent-preview); color: #fff; font-size: 10px; font-weight: 700;
  }
  .sep-name {
    padding: 5px 7px; font-size: 11px; font-weight: 600; color: var(--text-primary);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
</style>
