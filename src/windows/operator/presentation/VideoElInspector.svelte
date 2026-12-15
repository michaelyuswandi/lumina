<script lang="ts">
  import type { BgFitMode, MediaAsset, SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    media: MediaAsset[];
    onUpdateElement: (patch: Partial<SlideElement>) => void;
  }

  let { element, media, onUpdateElement }: Props = $props();

  let videoAssets = $derived(
    media.filter((m) => m.kind !== "liveInput" && (m.kind === "clipVideo" || m.kind === "bgVideo" || m.mime.startsWith("video/"))),
  );
</script>

<label class="f"><span>Video Asset</span>
  <select value={element.mediaId ?? ""} onchange={(e) => onUpdateElement({ mediaId: e.currentTarget.value || null })}>
    <option value="">Select video…</option>
    {#each videoAssets as m (m.id)}<option value={m.id}>{m.name}</option>{/each}
  </select>
</label>

<div class="row-2">
  <label class="f"><span>Fit</span>
    <select value={element.fit} onchange={(e) => onUpdateElement({ fit: e.currentTarget.value as BgFitMode })}>
      <option value="cover">Cover</option>
      <option value="contain">Contain</option>
    </select>
  </label>
  <label class="f"><span>Radius (px)</span>
    <input type="number" min="0" max="64" value={element.borderRadiusPx} oninput={(e) => onUpdateElement({ borderRadiusPx: Number(e.currentTarget.value) || 0 })} />
  </label>
</div>

<div class="row-2">
  <label class="chk"><input type="checkbox" checked={element.videoLoop ?? true} onchange={(e) => onUpdateElement({ videoLoop: e.currentTarget.checked })} /><span>Loop</span></label>
  <label class="chk"><input type="checkbox" checked={element.videoMuted ?? true} onchange={(e) => onUpdateElement({ videoMuted: e.currentTarget.checked })} /><span>Muted</span></label>
</div>

<label class="f">
  <span class="tabular">Speed ({(element.videoPlaybackRate ?? 1).toFixed(2)}×)</span>
  <input type="range" min="0.5" max="2" step="0.05" value={element.videoPlaybackRate ?? 1} oninput={(e) => onUpdateElement({ videoPlaybackRate: Number(e.currentTarget.value) })} />
</label>

<style>
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .f select { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .chk { display: flex; align-items: center; gap: 5px; font-size: 11.5px; color: var(--text-primary); }
</style>
