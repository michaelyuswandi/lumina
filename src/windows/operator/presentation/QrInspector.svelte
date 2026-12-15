<script lang="ts">
  import ColorPickerPopover from "../../../components/ui/ColorPickerPopover.svelte";
  import type { SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    onUpdateElement: (patch: Partial<SlideElement>) => void;
  }

  let { element, onUpdateElement }: Props = $props();
  let wifiSsid = $state("");
  let wifiPass = $state("");
  let showWifi = $state(false);

  function applyWifi() {
    if (!wifiSsid.trim()) return;
    const val = `WIFI:T:WPA;S:${wifiSsid.trim()};P:${wifiPass};;`;
    onUpdateElement({ qrValue: val, qrCaption: `WiFi: ${wifiSsid.trim()}` });
    showWifi = false;
  }
</script>

<label class="f">
  <span>QR Content / URL (max ~75 chars)</span>
  <textarea class="txt-area" rows="2" value={element.qrValue ?? ""} oninput={(e) => onUpdateElement({ qrValue: e.currentTarget.value })}></textarea>
</label>

<label class="f">
  <span>Caption (optional)</span>
  <input value={element.qrCaption ?? ""} placeholder="Scan to Connect" oninput={(e) => onUpdateElement({ qrCaption: e.currentTarget.value })} />
</label>

<div class="row-2">
  <div class="f"><span>QR Color</span>
    <ColorPickerPopover value={element.qrFgColor ?? "#111827"} defaultHex="#111827" onChange={(c) => onUpdateElement({ qrFgColor: c ?? "#111827" })} />
  </div>
  <div class="f"><span>Card BG</span>
    <ColorPickerPopover value={element.qrBgColor ?? "#ffffff"} defaultHex="#ffffff" onChange={(c) => onUpdateElement({ qrBgColor: c ?? "#ffffff" })} />
  </div>
</div>

<div class="row-2">
  <label class="f"><span>Padding (px)</span>
    <input type="number" min="0" max="40" value={element.paddingPx ?? 10} oninput={(e) => onUpdateElement({ paddingPx: Number(e.currentTarget.value) || 0 })} />
  </label>
  <label class="f"><span>Radius (px)</span>
    <input type="number" min="0" max="48" value={element.borderRadiusPx ?? 12} oninput={(e) => onUpdateElement({ borderRadiusPx: Number(e.currentTarget.value) || 0 })} />
  </label>
</div>

<button type="button" class="btn btn-compact" onclick={() => (showWifi = !showWifi)}>
  {showWifi ? "Hide WiFi Helper" : "Generate Church WiFi QR"}
</button>

{#if showWifi}
  <div class="wifi-box">
    <input placeholder="WiFi SSID" bind:value={wifiSsid} />
    <input type="password" placeholder="WiFi Password" bind:value={wifiPass} />
    <button type="button" class="btn btn-compact wifi-apply" onclick={applyWifi}>Apply WiFi QR</button>
  </div>
{/if}

<style>
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .txt-area, .wifi-box input { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .wifi-box { display: flex; flex-direction: column; gap: 5px; padding: 7px; border: 1px solid var(--border-hairline); border-radius: 5px; background: var(--bg-well); }
  .wifi-apply { border-color: var(--accent-preview); background: rgba(59,130,246,0.22); color: #dbeafe; }
</style>
