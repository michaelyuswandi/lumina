<script lang="ts">
  import { MOOD_PALETTES, type PaletteSwatch } from "../../lib/shaderCatalog";
  import type { TextAlignMode } from "../../lib/types";
  import ShaderBgCanvas from "../output/ShaderBgCanvas.svelte";

  interface Props {
    encodedPreset: string;
    scrimOpacity: number;
    showText: boolean;
    textAlign: TextAlignMode;
    textColor: string;
    activeCss: string;
    fontSizePx: number;
    sampleText: string;
    paletteOptions: readonly PaletteSwatch[];
    c1: string;
    c2: string;
    ac: string;
    onPickPalette: (m: PaletteSwatch) => void;
  }

  let {
    encodedPreset, scrimOpacity, showText, textAlign, textColor, activeCss, fontSizePx,
    sampleText, paletteOptions, c1, c2, ac, onPickPalette,
  }: Props = $props();
</script>

<div class="bs-preview-col">
  <div class="stage-box">
    <ShaderBgCanvas preset={encodedPreset} />
    <div class="scrim" style:opacity={scrimOpacity}></div>
    {#if showText}
      <div
        class="lyrics-prev"
        class:pos-top={textAlign === "top"}
        class:pos-lower={textAlign === "lower"}
        style:color={textColor}
        style:font-family={activeCss}
        style:font-size="{Math.round(fontSizePx * 0.56)}px"
      >
        {sampleText}
      </div>
    {/if}
  </div>

  <div class="mood-bar">
    <span class="lbl">Colours</span>
    <div class="moods">
      {#each paletteOptions as m (m.name)}
        {@const isCur = c1 === m.c1 && c2 === m.c2 && ac === m.ac}
        <button type="button" class="mood-chip" class:sel={isCur} onclick={() => onPickPalette(m)}>
          <span class="dots"><i style:background={m.c1}></i><i style:background={m.c2}></i><i style:background={m.ac}></i></span>
          <span>{m.name}</span>
        </button>
      {/each}
      {#each MOOD_PALETTES.filter((p) => !paletteOptions.some((o) => o.name === p.name)).slice(0, 4) as m (m.name)}
        <button type="button" class="mood-chip" onclick={() => onPickPalette(m)}>
          <span class="dots"><i style:background={m.c1}></i><i style:background={m.c2}></i><i style:background={m.ac}></i></span>
          <span>{m.name}</span>
        </button>
      {/each}
    </div>
  </div>
</div>

<style>
  .bs-preview-col { display: flex; flex-direction: column; gap: 10px; padding: 14px; background: var(--bg-app); min-width: 0; min-height: 0; overflow-y: auto; }
  .stage-box { position: relative; flex-shrink: 0; width: 100%; aspect-ratio: 16 / 9; border-radius: 8px; overflow: hidden; border: 1px solid var(--border-strong); background: #050608; isolation: isolate; }
  .scrim { position: absolute; inset: 0; z-index: 4; background: #000; pointer-events: none; }
  .lyrics-prev { position: absolute; inset: 0; z-index: 5; padding: 8%; display: flex; align-items: center; justify-content: center; text-align: center; font-weight: 700; line-height: 1.28; white-space: pre-line; text-shadow: 0 3px 16px rgba(0, 0, 0, 0.85); pointer-events: none; }
  .lyrics-prev.pos-top { align-items: flex-start; }
  .lyrics-prev.pos-lower { align-items: flex-end; }
  .mood-bar { display: flex; flex-direction: column; gap: 6px; flex-shrink: 0; }
  .lbl { font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-muted); }
  .moods { display: flex; flex-wrap: wrap; gap: 5px; }
  .mood-chip { display: inline-flex; align-items: center; gap: 6px; height: 26px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 999px; background: var(--bg-panel); color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .mood-chip:hover, .mood-chip.sel { color: var(--text-primary); border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .dots { display: inline-flex; gap: 2px; }
  .dots i { width: 9px; height: 9px; border-radius: 50%; display: block; border: 1px solid rgba(255, 255, 255, 0.25); }
</style>
