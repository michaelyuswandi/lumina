<script lang="ts">
  import type { MediaAsset, SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    media: MediaAsset[];
    onUpdateElement: (patch: Partial<SlideElement>) => void;
  }

  let { element, media, onUpdateElement }: Props = $props();
  let liveInputs = $derived(media.filter((m) => m.kind === "liveInput"));
</script>

{#if element.kind === "liveInput"}
  <div class="comp-sec">
    <div class="sec-h">CAMERA / LIVE INPUT</div>
    <label class="fld">
      <span>Source</span>
      <select
        value={element.liveInputMediaId ?? "live://camera/default"}
        onchange={(e) => onUpdateElement({ liveInputMediaId: e.currentTarget.value })}
      >
        <option value="live://camera/default">Default System Camera</option>
        {#each liveInputs as m (m.id)}
          <option value={m.id}>{m.name}</option>
        {/each}
      </select>
    </label>
    <div class="row2">
      <label class="fld">
        <span>Fit</span>
        <select value={element.fit} onchange={(e) => onUpdateElement({ fit: e.currentTarget.value as "cover" | "contain" })}>
          <option value="cover">Cover (Fill)</option>
          <option value="contain">Contain</option>
        </select>
      </label>
      <label class="fld">
        <span>Corner Radius</span>
        <input type="number" min="0" max="200" value={element.borderRadiusPx} oninput={(e) => onUpdateElement({ borderRadiusPx: Number(e.currentTarget.value) || 0 })} />
      </label>
    </div>
    <label class="chk">
      <input type="checkbox" checked={Boolean(element.liveInputMirror)} onchange={(e) => onUpdateElement({ liveInputMirror: e.currentTarget.checked })} />
      <span>Mirror horizontally</span>
    </label>
  </div>
{:else if element.kind === "programPreview"}
  <div class="comp-sec">
    <div class="sec-h">PROGRAM SLIDE PREVIEW</div>
    <label class="fld">
      <span>Source Mode</span>
      <select
        value={element.programSourceMode ?? "main"}
        onchange={(e) => onUpdateElement({ programSourceMode: e.currentTarget.value as "main" | "cleanText" })}
      >
        <option value="main">Full Main Output</option>
        <option value="cleanText">Clean Slide Text Only</option>
      </select>
    </label>
    <label class="fld">
      <span>Corner Radius</span>
      <input type="number" min="0" max="200" value={element.borderRadiusPx} oninput={(e) => onUpdateElement({ borderRadiusPx: Number(e.currentTarget.value) || 0 })} />
    </label>
  </div>
{/if}

<style>
  .comp-sec { display: flex; flex-direction: column; gap: 7px; padding-bottom: 10px; border-bottom: 1px solid var(--border-hairline); }
  .sec-h { font-size: 9.5px; font-weight: 700; letter-spacing: 0.08em; color: var(--text-muted); }
  .fld { display: flex; flex-direction: column; gap: 3px; font-size: 10.5px; color: var(--text-secondary); }
  .fld select, .fld input { height: 25px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .row2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .chk { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--text-primary); cursor: pointer; }
</style>
