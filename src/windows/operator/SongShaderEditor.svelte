<script lang="ts">
  import {
    encodeShaderPreset,
    parseShaderPreset,
    SHADER_ENGINES,
    type PaletteSwatch,
    type ShaderConfig,
  } from "../../lib/shaderCatalog";
  import ShaderEnginePicker from "./ShaderEnginePicker.svelte";
  import ShaderSymbolPicker from "./ShaderSymbolPicker.svelte";

  interface Props {
    preset: string;
    onChange: (nextPreset: string) => void;
  }

  let { preset, onChange }: Props = $props();
  let cfg = $derived(parseShaderPreset(preset));
  let engineMeta = $derived(SHADER_ENGINES.find((e) => e.id === cfg.engine));

  const QUICK_PALETTES: readonly PaletteSwatch[] = [
    { name: "Emerald Gold", c1: "#05190d", c2: "#0d3b1e", ac: "#eab308" },
    { name: "Royal Gold", c1: "#050b1c", c2: "#122b54", ac: "#fbbf24" },
    { name: "Crimson Gold", c1: "#180509", c2: "#4a101b", ac: "#fde68a" },
    { name: "Deep Ocean", c1: "#040814", c2: "#0e2a47", ac: "#38bdf8" },
    { name: "Royal Violet", c1: "#100821", c2: "#3b175c", ac: "#e8b4f8" },
  ];

  function patch(partial: Partial<ShaderConfig>) {
    onChange(encodeShaderPreset({ ...cfg, ...partial }));
  }
</script>

<div class="shader-ed">
  <div class="sh-row">
    <span class="lbl">Engine</span>
    <ShaderEnginePicker
      compact
      value={cfg.engine}
      colors={{ c1: cfg.c1, c2: cfg.c2, ac: cfg.ac }}
      onSelect={(engine) => patch({ engine })}
    />
  </div>
  {#if engineMeta?.hasSymbol}
    <div class="sh-row">
      <span class="lbl">Symbol</span>
      <ShaderSymbolPicker compact value={cfg.symbol} {cfg} onSelect={(symbol) => patch({ symbol })} />
    </div>
  {/if}

  <div class="sh-row">
    <span class="lbl">Colors</span>
    <div class="pal-bar">
      <div class="cols">
        <input type="color" class="cp" title="Base 1" value={cfg.c1} oninput={(e) => patch({ c1: e.currentTarget.value })} />
        <input type="color" class="cp" title="Base 2" value={cfg.c2} oninput={(e) => patch({ c2: e.currentTarget.value })} />
        <input type="color" class="cp" title="Accent" value={cfg.ac} oninput={(e) => patch({ ac: e.currentTarget.value })} />
      </div>
      <div class="moods">
        {#each QUICK_PALETTES as p (p.name)}
          <button
            type="button"
            class="mood-dot"
            title={p.name}
            style:background="linear-gradient(135deg, {p.c2} 50%, {p.ac} 50%)"
            onclick={() => patch({ c1: p.c1, c2: p.c2, ac: p.ac })}
          ></button>
        {/each}
      </div>
    </div>
  </div>

  <div class="sh-sliders">
    <label class="sl">
      <span>Speed <b>{cfg.speed.toFixed(2)}</b></span>
      <input type="range" min="0.15" max="1.8" step="0.05" value={cfg.speed} oninput={(e) => patch({ speed: Number(e.currentTarget.value) })} />
    </label>
    <label class="sl">
      <span>Glow <b>{Math.round(cfg.intensity * 100)}%</b></span>
      <input type="range" min="0.2" max="1.4" step="0.05" value={cfg.intensity} oninput={(e) => patch({ intensity: Number(e.currentTarget.value) })} />
    </label>
    <label class="sl">
      <span>Scale <b>{cfg.scale.toFixed(2)}</b></span>
      <input type="range" min="0.5" max="1.8" step="0.05" value={cfg.scale} oninput={(e) => patch({ scale: Number(e.currentTarget.value) })} />
    </label>
    <label class="sl">
      <span>Dim <b>{Math.round(cfg.dim * 100)}%</b></span>
      <input type="range" min="0" max="0.7" step="0.02" value={cfg.dim} oninput={(e) => patch({ dim: Number(e.currentTarget.value) })} />
    </label>
  </div>
</div>

<style>
  .shader-ed { display: flex; flex-direction: column; gap: 6px; padding-top: 6px; border-top: 1px solid var(--border-hairline); }
  .sh-row { display: grid; grid-template-columns: 74px minmax(0, 1fr); align-items: center; gap: 8px; }
  .lbl { font-size: 11px; color: var(--text-secondary); }
  .pal-bar { display: flex; align-items: center; justify-content: space-between; gap: 6px; min-width: 0; }
  .cols, .moods { display: flex; align-items: center; gap: 4px; }
  .cp { width: 22px; height: 20px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: transparent; cursor: pointer; }
  .mood-dot { width: 15px; height: 15px; padding: 0; border-radius: 50%; border: 1px solid var(--border-strong); cursor: pointer; }
  .mood-dot:hover { transform: scale(1.1); }
  .sh-sliders { display: grid; grid-template-columns: 1fr 1fr; gap: 6px 10px; }
  .sl { display: flex; flex-direction: column; gap: 2px; font-size: 10px; color: var(--text-secondary); }
  .sl span { display: flex; justify-content: space-between; }
  .sl b { font-family: var(--font-mono); font-weight: 600; color: var(--text-primary); }
  .sl input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
</style>
