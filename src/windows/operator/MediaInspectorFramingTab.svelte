<script lang="ts">
  import type { MediaAlignX, MediaAlignY, MediaScaleMode } from "../../lib/types";

  interface Props {
    mediaKind: "video" | "image" | "audio";
    scaleMode: MediaScaleMode;
    rotateDeg: number;
    flipH: boolean;
    flipV: boolean;
    alignX: MediaAlignX;
    alignY: MediaAlignY;
    cropEditMode: boolean;
    cropTop: number;
    cropBottom: number;
    cropLeft: number;
    cropRight: number;
    overlayColor: string;
    overlayOpacity: number;
    playbackRate: number;
  }

  let {
    mediaKind,
    scaleMode = $bindable(),
    rotateDeg = $bindable(),
    flipH = $bindable(),
    flipV = $bindable(),
    alignX = $bindable(),
    alignY = $bindable(),
    cropEditMode = $bindable(),
    cropTop = $bindable(),
    cropBottom = $bindable(),
    cropLeft = $bindable(),
    cropRight = $bindable(),
    overlayColor = $bindable(),
    overlayOpacity = $bindable(),
    playbackRate = $bindable(),
  }: Props = $props();
</script>

<div class="frm-grid">
  <label class="fld"><span>Scale Mode</span>
    <select bind:value={scaleMode}>
      <option value="cover">Cover (Fill Screen)</option>
      <option value="contain">Contain (Fit Inside)</option>
      <option value="fill">Stretch to Fill</option>
    </select>
  </label>
  <div class="fld">
    <span>Flip</span>
    <div class="row-in">
      <button type="button" class="mini-btn flex-1" class:active-b={flipH} onclick={() => (flipH = !flipH)}>Flip H</button>
      <button type="button" class="mini-btn flex-1" class:active-b={flipV} onclick={() => (flipV = !flipV)}>Flip V</button>
    </div>
  </div>

  <div class="fld">
    <span>Rotate ({Math.round(rotateDeg)}°)</span>
    <div class="row-in">
      {#each [0, 90, 180, 270] as deg (deg)}
        <button type="button" class="mini-btn" class:active-b={rotateDeg === deg} onclick={() => (rotateDeg = deg)}>{deg}°</button>
      {/each}
    </div>
  </div>
  <div class="fld">
    <span>9-Point Align</span>
    <div class="align-grid">
      {#each ["top", "center", "bottom"] as ay (ay)}
        {#each ["left", "center", "right"] as ax (ax)}
          <button
            type="button"
            class="al-cell"
            class:on={alignX === ax && alignY === ay}
            title="{ay} {ax}"
            onclick={() => { alignX = ax as MediaAlignX; alignY = ay as MediaAlignY; }}
          >•</button>
        {/each}
      {/each}
    </div>
  </div>

  <div class="fld span-2 crop-bar">
    <span>Crop</span>
    <div class="row-in">
      <button type="button" class="mini-btn" class:active-b={cropEditMode} onclick={() => (cropEditMode = !cropEditMode)}>
        {cropEditMode ? "Done Crop" : "Edit Crop on Preview"}
      </button>
      <button type="button" class="mini-btn" onclick={() => { cropTop = 0; cropRight = 0; cropBottom = 0; cropLeft = 0; }}>
        Reset Crop
      </button>
    </div>
  </div>

  <label class="fld"><span>Crop Top ({cropTop}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropTop} /></label>
  <label class="fld"><span>Crop Bottom ({cropBottom}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropBottom} /></label>
  <label class="fld"><span>Crop Left ({cropLeft}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropLeft} /></label>
  <label class="fld"><span>Crop Right ({cropRight}%)</span><input type="range" min="0" max="45" step="1" bind:value={cropRight} /></label>

  <label class="fld"><span>Overlay Color</span><input class="col-pick" type="color" bind:value={overlayColor} /></label>
  <label class="fld"><span>Overlay Opacity ({Math.round(overlayOpacity * 100)}%)</span><input type="range" min="0" max="0.9" step="0.05" bind:value={overlayOpacity} /></label>

  {#if mediaKind === "video"}
    <label class="fld span-2">
      <span>Play Rate ({Math.round(playbackRate * 100)}% / {playbackRate.toFixed(2)}×)</span>
      <input type="range" min="0.2" max="2" step="0.05" bind:value={playbackRate} />
    </label>
  {/if}
</div>

<style>
  .frm-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 10px; padding: 8px 12px; }
  .crop-bar { display: flex; flex-direction: column; gap: 4px; }
  .fld { display: flex; flex-direction: column; gap: 4px; font-size: 10.5px; color: var(--text-secondary); }
  .fld select { height: 24px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; padding: 0 6px; }
  .fld input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .col-pick { width: 100%; height: 24px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); padding: 1px 2px; }
  .span-2 { grid-column: span 2; }
  .row-in { display: flex; gap: 4px; }
  .flex-1 { flex: 1; }
  .mini-btn { border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-primary); border-radius: 4px; height: 24px; padding: 0 8px; font-size: 10.5px; cursor: pointer; flex-shrink: 0; }
  .mini-btn.active-b { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .align-grid { display: grid; grid-template-columns: repeat(3, 22px); gap: 2px; }
  .al-cell { height: 18px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-muted); border-radius: 3px; font-size: 10px; cursor: pointer; padding: 0; }
  .al-cell.on { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
</style>
