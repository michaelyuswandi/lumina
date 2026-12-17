<script lang="ts">
  import { untrack } from "svelte";
  import {
    encodeShaderPreset,
    SHADER_SYMBOLS,
    shaderCssPreview,
    type ShaderConfig,
    type ShaderSymbolId,
  } from "../../lib/shaderCatalog";
  import { getCachedShaderThumb, renderShaderThumbSync } from "../../lib/shaderThumb";

  interface Props {
    value: ShaderSymbolId;
    cfg: ShaderConfig;
    compact?: boolean;
    onSelect: (symbol: ShaderSymbolId) => void;
  }

  let { value, cfg, compact = false, onSelect }: Props = $props();

  let open = $state(false);
  let thumbs = $state<Record<string, string>>({});

  let currentLabel = $derived(SHADER_SYMBOLS.find((s) => s.id === value)?.label ?? value);

  function presetFor(sym: ShaderSymbolId): string {
    return encodeShaderPreset({ ...cfg, symbol: sym });
  }

  let triggerPreset = $derived(presetFor(value));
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

  $effect(() => {
    if (!open) return;
    const list = SHADER_SYMBOLS.map((s) => presetFor(s.id));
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

  function pick(sym: ShaderSymbolId) {
    onSelect(sym);
    open = false;
  }
</script>

<button type="button" class="ssp-trigger" class:compact onclick={() => (open = true)}>
  <span
    class="ssp-mini"
    style:background={triggerThumb ? `url(${triggerThumb}) center/cover` : shaderCssPreview(triggerPreset)}
  ></span>
  <span class="ssp-lbl">{currentLabel}</span>
  <span class="ssp-chev" aria-hidden="true">▾</span>
</button>

{#if open}
  <div class="ssp-backdrop" role="presentation" onclick={() => (open = false)}>
    <div
      class="ssp-modal"
      role="dialog"
      aria-label="Choose Symbol"
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={(e) => { if (e.key === "Escape") open = false; }}
    >
      <header class="ssp-head">
        <div class="ssp-title">Symbol <span class="ssp-count">{SHADER_SYMBOLS.length}</span></div>
        <button type="button" class="btn btn-compact" onclick={() => (open = false)}>Close</button>
      </header>

      <div class="ssp-grid">
        {#each SHADER_SYMBOLS as sym (sym.id)}
          {@const p = presetFor(sym.id)}
          {@const thumb = thumbs[p] ?? getCachedShaderThumb(p)}
          <button
            type="button"
            class="ssp-card"
            class:active={sym.id === value}
            onclick={() => pick(sym.id)}
          >
            <div class="ssp-prev" style:background={shaderCssPreview(p)}>
              {#if thumb}
                <img class="ssp-img" src={thumb} alt={sym.label} />
              {/if}
              {#if sym.id === value}
                <span class="ssp-active-tag">✓</span>
              {/if}
            </div>
            <div class="ssp-name">{sym.label}</div>
          </button>
        {/each}
      </div>
    </div>
  </div>
{/if}

<style>
  .ssp-trigger {
    flex: 1; min-width: 0; height: 28px; padding: 2px 7px 2px 3px;
    display: flex; align-items: center; gap: 7px;
    border: 1px solid var(--border-strong); border-radius: 5px;
    background: var(--bg-well); color: var(--text-primary);
    font-size: 11.5px; cursor: pointer; text-align: left;
  }
  .ssp-trigger.compact { height: 24px; font-size: 11px; gap: 6px; }
  .ssp-trigger:hover { border-color: var(--accent-preview); }
  .ssp-mini { width: 36px; height: 20px; flex-shrink: 0; border-radius: 3px; border: 1px solid rgba(255, 255, 255, 0.14); }
  .ssp-trigger.compact .ssp-mini { width: 30px; height: 17px; }
  .ssp-lbl { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 500; }
  .ssp-chev { font-size: 10px; color: var(--text-muted); flex-shrink: 0; }

  .ssp-backdrop {
    position: fixed; inset: 0; z-index: 120;
    background: var(--backdrop-scrim); backdrop-filter: blur(4px);
    display: flex; align-items: center; justify-content: center;
  }
  .ssp-modal {
    width: min(600px, 90vw); max-height: 80vh;
    display: flex; flex-direction: column; overflow: hidden;
    border-radius: 10px; border: 1px solid var(--border-strong);
    background: var(--bg-modal); box-shadow: var(--shadow-modal);
  }
  .ssp-head {
    display: flex; align-items: center; justify-content: space-between;
    padding: 10px 14px; border-bottom: 1px solid var(--border-hairline);
    background: var(--bg-panel); flex-shrink: 0;
  }
  .ssp-title { display: flex; align-items: center; gap: 7px; font-size: 13px; font-weight: 700; color: var(--text-primary); }
  .ssp-count { font-family: var(--font-mono); font-size: 10px; padding: 1px 6px; border-radius: 99px; background: var(--bg-well); color: var(--text-muted); border: 1px solid var(--border-hairline); }
  .ssp-grid {
    padding: 12px 14px 16px; overflow-y: auto;
    display: grid; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 10px;
  }
  .ssp-card {
    display: flex; flex-direction: column; padding: 0; overflow: hidden;
    border-radius: 7px; border: 1.5px solid var(--border-hairline);
    background: var(--bg-panel); cursor: pointer; text-align: left;
    transition: border-color 0.12s, transform 0.12s;
  }
  .ssp-card:hover { border-color: var(--accent-preview); transform: translateY(-1px); }
  .ssp-card.active { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .ssp-prev { position: relative; width: 100%; aspect-ratio: 16 / 9; overflow: hidden; }
  .ssp-img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; display: block; }
  .ssp-active-tag {
    position: absolute; right: 5px; top: 5px; width: 18px; height: 18px;
    display: flex; align-items: center; justify-content: center; border-radius: 99px;
    background: var(--accent-preview); color: #fff; font-size: 10px; font-weight: 700;
  }
  .ssp-name {
    padding: 5px 7px; font-size: 11px; font-weight: 600; color: var(--text-primary);
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
</style>
