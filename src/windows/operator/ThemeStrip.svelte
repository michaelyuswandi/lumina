<script lang="ts">
  import type { BgFitMode, SlideTheme, TextAlignMode } from "../../lib/types";

  interface Props {
    theme: SlideTheme;
    onUpdateTheme: (theme: SlideTheme) => void;
    onOpenTemplates: () => void;
    onOpenSettings: () => void;
  }

  let { theme, onUpdateTheme, onOpenTemplates, onOpenSettings }: Props = $props();
  const bgRates = [0.5, 0.75, 1, 1.25];
</script>

<section class="theme-strip">
  <div class="pane-header">
    <span>Quick Display</span>
    <div class="hdr-acts">
      <button class="more-btn" onclick={onOpenTemplates}>Templates…</button>
      <button class="more-btn" onclick={onOpenSettings}>More…</button>
    </div>
  </div>
  <div class="theme-grid">
    <label class="ctrl">
      <span>Size</span>
      <input
        type="range"
        min="34"
        max="84"
        step="2"
        value={theme.fontSizePx}
        oninput={(e) => onUpdateTheme({ ...theme, fontSizePx: Number(e.currentTarget.value) })}
      />
      <span class="val tabular">{theme.fontSizePx}px</span>
    </label>
    <label class="ctrl">
      <span>Dim</span>
      <input
        type="range"
        min="0"
        max="0.85"
        step="0.05"
        value={theme.scrimOpacity}
        oninput={(e) => onUpdateTheme({ ...theme, scrimOpacity: Number(e.currentTarget.value) })}
      />
      <span class="val tabular">{Math.round(theme.scrimOpacity * 100)}%</span>
    </label>
    <label class="ctrl">
      <span>BG Blur</span>
      <input
        type="range"
        min="0"
        max="12"
        step="1"
        value={theme.bgBlurPx ?? 0}
        oninput={(e) => onUpdateTheme({ ...theme, bgBlurPx: Number(e.currentTarget.value) })}
      />
      <span class="val tabular">{theme.bgBlurPx ?? 0}px</span>
    </label>
    <div class="align-row">
      <span>Align</span>
      <div class="seg">
        {#each ["top", "center", "lower"] as pos (pos)}
          <button
            class="seg-btn"
            class:active={theme.textAlign === pos}
            onclick={() => onUpdateTheme({ ...theme, textAlign: pos as TextAlignMode })}
          >
            {pos === "top" ? "Top" : pos === "center" ? "Center" : "Lower"}
          </button>
        {/each}
      </div>
    </div>
    <div class="align-row">
      <span>Motion BG</span>
      <div class="row-right">
        <div class="seg" title="Background Fit Mode">
          {#each [
            { id: "cover", label: "Fill" },
            { id: "contain", label: "Fit" },
          ] as f (f.id)}
            <button
              class="seg-btn"
              class:active={(theme.bgFit ?? "cover") === f.id}
              onclick={() => onUpdateTheme({ ...theme, bgFit: f.id as BgFitMode })}
            >
              {f.label}
            </button>
          {/each}
        </div>
        <select
          class="rate-select tabular"
          title="Motion Background Loop Speed"
          value={String(theme.bgPlaybackRate ?? 1)}
          onchange={(e) =>
            onUpdateTheme({ ...theme, bgPlaybackRate: Number(e.currentTarget.value) })}
        >
          {#each bgRates as r (r)}
            <option value={String(r)}>{r}x</option>
          {/each}
        </select>
      </div>
    </div>
  </div>
</section>

<style>
  .theme-strip { border-top: 1px solid var(--border-hairline); }
  .hdr-acts { display: flex; gap: 10px; }
  .more-btn { border: none; background: transparent; color: var(--accent-preview); font-size: 11px; text-transform: none; cursor: pointer; padding: 0; }
  .more-btn:hover { text-decoration: underline; }
  .theme-grid { padding: 8px 12px 10px; display: flex; flex-direction: column; gap: 6px; }
  .ctrl, .align-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 11.5px; color: var(--text-secondary); }
  .ctrl input { flex: 1; min-width: 0; accent-color: var(--accent-preview); }
  .val { width: 34px; text-align: right; font-family: var(--font-mono); font-size: 10.5px; }
  .row-right { display: flex; align-items: center; gap: 5px; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .seg-btn { height: 22px; padding: 0 8px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .rate-select { height: 22px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 10.5px; outline: none; }
</style>
