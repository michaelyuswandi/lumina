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
    <div class="stg-sub">Transparent for Browser Source, Chroma for capture</div>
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
    <div class="stg-sub">Pin lyrics &amp; scripture to bottom third with dark bar</div>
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
      <div class="stg-title">Auto-Fit Font Size</div>
      <div class="stg-sub">Automatically shrink long lyrics/verses so faces stay uncovered</div>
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

  {#if layout.lowerThirdAutoFit ?? true}
    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Max Lower-Third Height ({Math.round(layout.lowerThirdMaxHeightPct ?? 24)}%)</div>
        <div class="stg-sub">Shrink text automatically if bar exceeds this screen height</div>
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
  {/if}

  <div class="stg-row">
    <div class="stg-info">
      <div class="stg-title">Compact 2-Line Flow</div>
      <div class="stg-sub">Join 4-line slides into 2 sleek lines with " • " in lower-third</div>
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
    <div class="stg-sub">Switch from lower-third to full media during announcements/videos</div>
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
