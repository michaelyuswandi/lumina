<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { fontStack } from "../../lib/ipc";
  import { applyUiTheme, getUiThemePref, type UiThemePref } from "../../lib/uiTheme";
  import type { BgFitMode, SlideTheme, TextAlignMode } from "../../lib/types";

  interface Props {
    theme: SlideTheme;
    onUpdateTheme: (theme: SlideTheme) => void;
  }

  let { theme, onUpdateTheme }: Props = $props();
  let fontCss = $derived(fontStack(theme.fontFamily));
  let uiTheme = $state<UiThemePref>(getUiThemePref());

  const patch = (next: Partial<SlideTheme>) => onUpdateTheme({ ...theme, ...next });

  function selectUiTheme(next: UiThemePref) {
    uiTheme = next;
    applyUiTheme(next, false);
  }
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>Appearance &amp; Projection Theme</h3>
    <p>Choose operator interface theme (Light / Dark) and default stage typography.</p>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#8b5cf6"></span>Operator Interface Theme</div>
    <div class="theme-cards">
      <button type="button" class="theme-card" class:active={uiTheme === "dark"} onclick={() => selectUiTheme("dark")}>
        <div class="tc-prev dark">
          <span class="tc-bar"></span>
          <div class="tc-cols"><span class="tc-c"></span><span class="tc-c main"></span></div>
        </div>
        <span class="tc-lbl"><Icon name="moon" size={12} /> Dark Studio</span>
      </button>
      <button type="button" class="theme-card" class:active={uiTheme === "light"} onclick={() => selectUiTheme("light")}>
        <div class="tc-prev light">
          <span class="tc-bar"></span>
          <div class="tc-cols"><span class="tc-c"></span><span class="tc-c main"></span></div>
        </div>
        <span class="tc-lbl"><Icon name="sun" size={12} /> Light Daylight</span>
      </button>
      <button type="button" class="theme-card" class:active={uiTheme === "system"} onclick={() => selectUiTheme("system")}>
        <div class="tc-prev split">
          <div class="tc-half dark"><span class="tc-bar"></span></div>
          <div class="tc-half light"><span class="tc-bar"></span></div>
        </div>
        <span class="tc-lbl"><Icon name="monitor" size={12} /> Auto (System)</span>
      </button>
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>Text Layout &amp; Legibility</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Projection Font Family</div>
          <div class="stg-sub">Cross-platform font stacks tuned for macOS &amp; Windows</div>
        </div>
        <select class="stg-select" value={theme.fontFamily} onchange={(e) => patch({ fontFamily: e.currentTarget.value })}>
          <option value="system">System Sans (SF Pro / Segoe)</option>
          <option value="geometric">Modern Geometric</option>
          <option value="serif">Classic Serif</option>
          <option value="condensed">Bold Condensed</option>
        </select>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Default Font Size</div>
          <div class="stg-sub">Base point size on virtual 1280×720 stage</div>
        </div>
        <div class="stg-slider">
          <input type="range" min="36" max="84" step="2" value={theme.fontSizePx} oninput={(e) => patch({ fontSizePx: Number(e.currentTarget.value) })} />
          <span class="stg-val tabular">{theme.fontSizePx}px</span>
        </div>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Vertical Text Alignment</div>
          <div class="stg-sub">Default vertical placement on Audience screen</div>
        </div>
        <div class="stg-seg">
          {#each [["top", "Top"], ["center", "Center"], ["lower", "Lower"]] as [val, lbl] (val)}
            <button class="stg-seg-btn" class:active={theme.textAlign === val} onclick={() => patch({ textAlign: val as TextAlignMode })}>{lbl}</button>
          {/each}
        </div>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Safe-Area Edge Margin</div>
          <div class="stg-sub">Prevents lyrics from clipping on projector/TV overscan</div>
        </div>
        <div class="stg-slider">
          <input type="range" min="3" max="14" step="1" value={theme.safeMarginPct} oninput={(e) => patch({ safeMarginPct: Number(e.currentTarget.value) })} />
          <span class="stg-val tabular">{theme.safeMarginPct}%</span>
        </div>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Text Shadow Contrast</div>
          <div class="stg-sub">Drop-shadow intensity over bright video backgrounds</div>
        </div>
        <div class="stg-slider">
          <input type="range" min="0.2" max="1" step="0.05" value={theme.shadowStrength} oninput={(e) => patch({ shadowStrength: Number(e.currentTarget.value) })} />
          <span class="stg-val tabular">{Math.round(theme.shadowStrength * 100)}%</span>
        </div>
      </div>
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>Background &amp; Transitions</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Background Scrim Darkness</div>
          <div class="stg-sub">Darkening vignette behind lyrics for contrast</div>
        </div>
        <div class="stg-slider">
          <input type="range" min="0" max="0.85" step="0.05" value={theme.scrimOpacity} oninput={(e) => patch({ scrimOpacity: Number(e.currentTarget.value) })} />
          <span class="stg-val tabular">{Math.round(theme.scrimOpacity * 100)}%</span>
        </div>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Background Fit Mode</div>
          <div class="stg-sub">Cover fills 16:9 screen; Contain preserves full frame</div>
        </div>
        <div class="stg-seg">
          {#each [["cover", "Cover"], ["contain", "Contain"]] as [val, lbl] (val)}
            <button class="stg-seg-btn" class:active={theme.bgFit === val} onclick={() => patch({ bgFit: val as BgFitMode })}>{lbl}</button>
          {/each}
        </div>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Motion Background Blur &amp; Speed</div>
          <div class="stg-sub">Soften busy motion loops and adjust playback tempo</div>
        </div>
        <div class="stg-ctrl">
          <div class="stg-slider">
            <input type="range" min="0" max="16" step="1" value={theme.bgBlurPx} oninput={(e) => patch({ bgBlurPx: Number(e.currentTarget.value) })} />
            <span class="stg-val tabular">{theme.bgBlurPx}px</span>
          </div>
          <select class="stg-select tabular" style="min-width: 96px;" value={theme.bgPlaybackRate} onchange={(e) => patch({ bgPlaybackRate: Number(e.currentTarget.value) })}>
            <option value={0.5}>0.5×</option><option value={0.75}>0.75×</option><option value={1}>1.0×</option><option value={1.25}>1.25×</option><option value={1.5}>1.5×</option>
          </select>
        </div>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Slide &amp; Background Crossfade</div>
          <div class="stg-sub">Duration of opacity crossfade between slides</div>
        </div>
        <select class="stg-select tabular" value={theme.transitionMs} onchange={(e) => patch({ transitionMs: Number(e.currentTarget.value) })}>
          <option value={0}>Instant Cut (0ms)</option><option value={180}>Fast (180ms)</option><option value={240}>Balanced (240ms)</option><option value={360}>Smooth (360ms)</option><option value={500}>Slow Worship (500ms)</option>
        </select>
      </div>
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#f59e0b"></span>Stage Preview</div>
    <div class="sample-stage bg-preset-slate-amber" style:padding="{theme.safeMarginPct / 2}%">
      <div class="sample-scrim" style:opacity={theme.scrimOpacity}></div>
      <div
        class="sample-text"
        class:v-top={theme.textAlign === "top"}
        class:v-lower={theme.textAlign === "lower"}
        style:font-family={fontCss}
        style:font-size="{Math.round(theme.fontSizePx * 0.34)}px"
        style:text-shadow="0 3px 14px rgba(0,0,0,{theme.shadowStrength})"
      >
        Besar setia-Mu, Allah Bapaku<br />Besar kasih-Mu berlimpah-limpah
      </div>
    </div>
  </div>
</div>

<style>
  .theme-cards { display: grid; grid-template-columns: repeat(3, 1fr); gap: 10px; }
  .theme-card {
    display: flex; flex-direction: column; gap: 7px; padding: 8px;
    border: 1.5px solid var(--border-hairline); border-radius: 8px;
    background: var(--bg-elevated); cursor: pointer; text-align: left;
    transition: border-color 140ms ease, background 140ms ease;
  }
  .theme-card:hover { border-color: var(--border-strong); }
  .theme-card.active { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .tc-prev { height: 48px; border-radius: 5px; overflow: hidden; border: 1px solid rgba(128,128,128,0.22); display: flex; flex-direction: column; }
  .tc-prev.dark { background: #141518; }
  .tc-prev.light { background: #eef0f4; }
  .tc-prev.split { flex-direction: row; }
  .tc-half { flex: 1; display: flex; flex-direction: column; }
  .tc-half.dark { background: #141518; }
  .tc-half.light { background: #eef0f4; }
  .tc-bar { height: 10px; border-bottom: 1px solid rgba(128,128,128,0.2); background: rgba(59,130,246,0.22); }
  .tc-cols { flex: 1; display: grid; grid-template-columns: 1fr 2fr; gap: 4px; padding: 5px; }
  .tc-c { border-radius: 3px; background: rgba(128,128,128,0.2); }
  .tc-c.main { background: rgba(59,130,246,0.28); }
  .tc-lbl { display: inline-flex; align-items: center; gap: 5px; font-size: 11.5px; font-weight: 600; color: var(--text-primary); }
  .sample-stage {
    position: relative; aspect-ratio: 16 / 5.2; border: 1px solid var(--border-strong); border-radius: 8px;
    display: flex; align-items: center; justify-content: center; overflow: hidden;
  }
  .sample-scrim { position: absolute; inset: 0; background: radial-gradient(circle, rgba(0,0,0,0.45) 0%, #000 100%); }
  .sample-text {
    position: relative; z-index: 1; width: 100%; height: 100%;
    display: flex; align-items: center; justify-content: center;
    text-align: center; font-weight: 700; color: #ffffff; line-height: 1.32;
  }
  .sample-text.v-top { align-items: flex-start; }
  .sample-text.v-lower { align-items: flex-end; }
</style>
