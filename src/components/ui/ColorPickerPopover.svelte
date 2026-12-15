<script lang="ts">
  import IconButton from "./IconButton.svelte";

  interface Props {
    value: string | null | undefined;
    gradient?: string | null;
    allowClear?: boolean;
    allowGradient?: boolean;
    defaultHex?: string;
    onChange: (color: string | null, gradient?: string | null) => void;
  }

  let {
    value,
    gradient = null,
    allowClear = false,
    allowGradient = false,
    defaultHex = "#ffffff",
    onChange,
  }: Props = $props();

  let open = $state(false);
  let tab = $state<"solid" | "gradient">("solid");

  const SWATCHES = [
    "#ffffff", "#f8fafc", "#fef3c7", "#fbbf24",
    "#38bdf8", "#3b82f6", "#6366f1", "#10b981",
    "#e5484d", "#1e293b", "rgba(15, 23, 42, 0.72)", "rgba(0, 0, 0, 0.65)",
  ];

  const GRADIENTS = [
    "linear-gradient(135deg, #1e3a8a 0%, #0f172a 100%)",
    "linear-gradient(135deg, #0f172a 0%, #312e81 55%, #1e1b4b 100%)",
    "linear-gradient(135deg, #b45309 0%, #78350f 55%, #1c1917 100%)",
    "linear-gradient(135deg, #065f46 0%, #0f172a 100%)",
    "linear-gradient(135deg, #881337 0%, #1e1b4b 100%)",
    "linear-gradient(90deg, rgba(15,23,42,0.92) 0%, rgba(15,23,42,0.55) 100%)",
  ];

  function parseRgba(c: string | null | undefined): { hex: string; alpha: number } {
    if (!c) return { hex: defaultHex, alpha: 1 };
    const m = c.match(/rgba?\((\d+),\s*(\d+),\s*(\d+)(?:,\s*([\d.]+))?\)/i);
    if (m) {
      const toHex = (n: string) => Math.max(0, Math.min(255, Number(n))).toString(16).padStart(2, "0");
      return { hex: `#${toHex(m[1])}${toHex(m[2])}${toHex(m[3])}`, alpha: m[4] !== undefined ? Number(m[4]) : 1 };
    }
    if (c.startsWith("#") && c.length >= 7) return { hex: c.slice(0, 7), alpha: 1 };
    return { hex: defaultHex, alpha: 1 };
  }

  function formatColor(hex: string, alpha: number): string {
    if (alpha >= 0.99) return hex;
    const clean = hex.replace("#", "");
    const r = parseInt(clean.slice(0, 2), 16) || 0;
    const g = parseInt(clean.slice(2, 4), 16) || 0;
    const b = parseInt(clean.slice(4, 6), 16) || 0;
    return `rgba(${r}, ${g}, ${b}, ${Math.round(alpha * 100) / 100})`;
  }

  let parsed = $derived(parseRgba(value));
  let previewBg = $derived(gradient || value || "transparent");
</script>

<div class="cp-wrap">
  <div class="cp-row">
    <button type="button" class="cp-btn" title="Pick Color" onclick={() => (open = !open)}>
      <span class="cp-swatch" style:background={previewBg}></span>
      <span class="cp-txt">{gradient ? "Gradient" : (value ?? "None")}</span>
    </button>
    {#if allowClear && (value || gradient)}
      <IconButton icon="x" tooltip="Clear Color" variant="ghost" onclick={() => onChange(null, null)} />
    {/if}
  </div>

  {#if open}
    <div class="cp-pop" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") open = false; }}>
      {#if allowGradient}
        <div class="cp-tabs">
          <button type="button" class="cp-tab" class:active={tab === "solid"} onclick={() => (tab = "solid")}>Solid</button>
          <button type="button" class="cp-tab" class:active={tab === "gradient"} onclick={() => (tab = "gradient")}>Gradient</button>
        </div>
      {/if}

      {#if tab === "solid" || !allowGradient}
        <div class="cp-inputs">
          <input type="color" value={parsed.hex} oninput={(e) => onChange(formatColor(e.currentTarget.value, parsed.alpha), null)} />
          <input
            class="hex-in"
            type="text"
            value={value ?? ""}
            placeholder="#ffffff"
            onchange={(e) => onChange(e.currentTarget.value.trim() || null, null)}
          />
        </div>
        <label class="alpha-row">
          <span class="tabular">Opacity {Math.round(parsed.alpha * 100)}%</span>
          <input
            type="range" min="0" max="1" step="0.02"
            value={parsed.alpha}
            oninput={(e) => onChange(formatColor(parsed.hex, Number(e.currentTarget.value)), null)}
          />
        </label>
        <div class="swatches">
          {#each SWATCHES as sw (sw)}
            <button type="button" class="sw-dot" title={sw} onclick={() => onChange(sw, null)}>
              <span class="sw-fill" style:background={sw}></span>
            </button>
          {/each}
        </div>
      {:else}
        <div class="grad-grid">
          {#each GRADIENTS as g (g)}
            <button type="button" class="grad-dot" style:background={g} title="Apply Gradient" onclick={() => { onChange(value ?? defaultHex, g); open = false; }}></button>
          {/each}
        </div>
        {#if gradient}
          <button type="button" class="btn btn-compact" onclick={() => { onChange(value ?? defaultHex, null); tab = "solid"; }}>Remove Gradient</button>
        {/if}
      {/if}
      <button type="button" class="btn btn-compact cp-done" onclick={() => (open = false)}>Done</button>
    </div>
  {/if}
</div>

<style>
  .cp-wrap { position: relative; }
  .cp-row { display: flex; align-items: center; gap: 3px; }
  .cp-btn { flex: 1; min-width: 0; height: 26px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); display: flex; align-items: center; gap: 6px; cursor: pointer; font-size: 11px; }
  .cp-swatch { width: 14px; height: 14px; border-radius: 3px; border: 1px solid var(--border-strong); flex-shrink: 0; background-image: linear-gradient(45deg, #475569 25%, transparent 25%), linear-gradient(-45deg, #475569 25%, transparent 25%); background-size: 8px 8px; }
  .cp-txt { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-family: var(--font-mono); font-size: 10px; color: var(--text-secondary); }
  .cp-pop { position: absolute; top: 30px; right: 0; z-index: 95; width: 214px; padding: 8px; border-radius: 7px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: var(--shadow-modal); display: flex; flex-direction: column; gap: 7px; }
  .cp-tabs { display: grid; grid-template-columns: 1fr 1fr; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; }
  .cp-tab { height: 22px; border: none; background: var(--bg-well); color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .cp-tab.active { background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-weight: 600; }
  .cp-inputs { display: flex; gap: 6px; align-items: center; }
  .cp-inputs input[type="color"] { width: 32px; height: 24px; padding: 1px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); }
  .hex-in { flex: 1; min-width: 0; height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-family: var(--font-mono); font-size: 10.5px; }
  .alpha-row { display: flex; flex-direction: column; gap: 2px; font-size: 10px; color: var(--text-secondary); }
  .swatches { display: grid; grid-template-columns: repeat(6, 1fr); gap: 4px; }
  .sw-dot { height: 20px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); overflow: hidden; cursor: pointer; }
  .sw-fill { display: block; width: 100%; height: 100%; }
  .grad-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 5px; }
  .grad-dot { height: 28px; border: 1px solid var(--border-strong); border-radius: 4px; cursor: pointer; }
  .cp-done { align-self: flex-end; }
</style>
