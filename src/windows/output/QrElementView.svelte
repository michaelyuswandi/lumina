<script lang="ts">
  import { qrToSvgPath } from "../../lib/qrcode";
  import type { SlideElement } from "../../lib/types";

  interface Props {
    element: SlideElement;
  }

  let { element }: Props = $props();

  let qr = $derived(qrToSvgPath(element.qrValue?.trim() || "https://example.org"));
  let fg = $derived(element.qrFgColor || "#111827");
  let bg = $derived(element.qrBgColor || "#ffffff");
</script>

<div class="qr-card" style:background={bg} style:border-radius="{element.borderRadiusPx ?? 12}px" style:padding="{element.paddingPx ?? 10}px">
  {#if qr}
    <svg class="qr-svg" viewBox="0 0 {qr.size} {qr.size}" shape-rendering="crispEdges" aria-label="QR Code">
      <path d={qr.path} fill={fg} />
    </svg>
  {:else}
    <div class="qr-err" style:color={fg}>Text too long for QR</div>
  {/if}
  {#if element.qrCaption?.trim()}
    <div class="qr-cap" style:color={fg}>{element.qrCaption}</div>
  {/if}
</div>

<style>
  .qr-card {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.35);
    overflow: hidden;
  }
  .qr-svg {
    width: 100%;
    height: 100%;
    min-height: 0;
    flex: 1;
    object-fit: contain;
  }
  .qr-cap {
    font-size: 15px;
    font-weight: 700;
    line-height: 1.1;
    text-align: center;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  .qr-err {
    font-size: 13px;
    font-weight: 600;
    text-align: center;
  }
</style>
