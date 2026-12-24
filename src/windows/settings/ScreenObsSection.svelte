<script lang="ts">
  import { resolveScreenLayout } from "../../lib/stagePresets";
  import type { ObsBgMode, OutputScreen } from "../../lib/types";

  interface Props {
    screen: OutputScreen;
    onUpdate: (patch: Partial<OutputScreen>) => void;
  }

  let { screen, onUpdate }: Props = $props();

  const obsBgs: Array<{ value: ObsBgMode; label: string }> = [
    { value: "transparent", label: "Transparent" },
    { value: "chromaGreen", label: "Chroma Green" },
    { value: "chromaBlue", label: "Chroma Blue" },
    { value: "solidBlack", label: "Black" },
  ];

  let layout = $derived(resolveScreenLayout(screen));

  function updateLayout(patch: Partial<typeof layout>) {
    onUpdate({ layout: { ...layout, ...patch } });
  }
</script>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">OBS Background</div>
  </div>
  <select
    class="stg-select"
    value={screen.obsBgMode}
    onchange={(e) => onUpdate({ obsBgMode: e.currentTarget.value as ObsBgMode })}
  >
    {#each obsBgs as bg (bg.value)}
      <option value={bg.value}>{bg.label}</option>
    {/each}
  </select>
</div>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">Lower-Third Bar</div>
  </div>
  <label class="stg-switch" aria-label="Lower-Third Bar">
    <input
      type="checkbox"
      checked={screen.obsLowerThird}
      onchange={(e) => onUpdate({ obsLowerThird: e.currentTarget.checked })}
    />
    <span class="stg-track"></span>
  </label>
</div>

{#if screen.obsLowerThird}
  <div class="stg-row">
    <div class="stg-info">
      <div class="stg-title">Clean Subtitle Style</div>
    </div>
    <label class="stg-switch" aria-label="Clean Subtitle Style">
      <input
        type="checkbox"
        checked={layout.lowerThirdCleanSubtitle ?? true}
        onchange={(e) => updateLayout({ lowerThirdCleanSubtitle: e.currentTarget.checked })}
      />
      <span class="stg-track"></span>
    </label>
  </div>

  <div class="stg-row">
    <div class="stg-info">
      <div class="stg-title">Auto-Fit Font Size</div>
    </div>
    <label class="stg-switch" aria-label="Auto-Fit Font Size">
      <input
        type="checkbox"
        checked={layout.lowerThirdAutoFit ?? true}
        onchange={(e) => updateLayout({ lowerThirdAutoFit: e.currentTarget.checked })}
      />
      <span class="stg-track"></span>
    </label>
  </div>

  <div class="stg-row">
    <div class="stg-info">
      <div class="stg-title">Bar Opacity ({Math.round((layout.lowerThirdBgOpacity ?? 0) * 100) === 0 ? "Off" : `${Math.round((layout.lowerThirdBgOpacity ?? 0) * 100)}%`})</div>
    </div>
    <input
      class="obs-range"
      type="range"
      min="0"
      max="100"
      step="5"
      value={Math.round((layout.lowerThirdBgOpacity ?? 0) * 100)}
      oninput={(e) => updateLayout({ lowerThirdBgOpacity: Number(e.currentTarget.value) / 100 })}
    />
  </div>

  <div class="stg-row">
    <div class="stg-info">
      <div class="stg-title">Text Outline ({Math.round(layout.lowerThirdOutlinePx ?? 4)}px)</div>
    </div>
    <input
      class="obs-range"
      type="range"
      min="0"
      max="10"
      step="1"
      value={Math.round(layout.lowerThirdOutlinePx ?? 4)}
      oninput={(e) => updateLayout({ lowerThirdOutlinePx: Number(e.currentTarget.value) })}
    />
  </div>

  <div class="stg-row">
    <div class="stg-info">
      <div class="stg-title">Lower-Third Box Height ({Math.round(layout.lowerThirdMaxHeightPct ?? 24)}%)</div>
    </div>
    <input
      class="obs-range"
      type="range"
      min="14"
      max="40"
      step="2"
      value={Math.round(layout.lowerThirdMaxHeightPct ?? 24)}
      onchange={(e) => updateLayout({ lowerThirdMaxHeightPct: Number(e.currentTarget.value) })}
    />
  </div>

  <div class="stg-row">
    <div class="stg-info">
      <div class="stg-title">Compact 2-Line Flow</div>
    </div>
    <label class="stg-switch" aria-label="Compact 2-Line Flow">
      <input
        type="checkbox"
        checked={layout.lowerThirdCompactLines ?? false}
        onchange={(e) => updateLayout({ lowerThirdCompactLines: e.currentTarget.checked })}
      />
      <span class="stg-track"></span>
    </label>
  </div>
{/if}

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">Show Clips &amp; Images Fullscreen</div>
  </div>
  <label class="stg-switch" aria-label="Show Clips Fullscreen">
    <input
      type="checkbox"
      checked={screen.obsShowMedia}
      onchange={(e) => onUpdate({ obsShowMedia: e.currentTarget.checked })}
    />
    <span class="stg-track"></span>
  </label>
</div>

<style>
  .obs-range { width: 136px; accent-color: #2563eb; }
</style>
