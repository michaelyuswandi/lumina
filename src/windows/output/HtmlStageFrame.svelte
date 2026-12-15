<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { htmlIframeSrc, postHtmlCmd, type HtmlNavState } from "../../lib/htmlBridge";
  import { observeResize } from "../../lib/resizePool";
  import type { MediaAsset } from "../../lib/types";

  interface Props {
    asset: MediaAsset;
    webPort?: number;
    htmlNav?: HtmlNavState | null;
    interactive?: boolean;
    mirrorClicks?: boolean;
    onMirrorClick?: (xPct: number, yPct: number) => void;
    blurPx?: number;
    canvasWidth?: number;
    canvasHeight?: number;
  }

  let {
    asset,
    webPort = 4242,
    htmlNav = null,
    interactive = false,
    mirrorClicks = false,
    onMirrorClick,
    blurPx = 0,
    canvasWidth = 1280,
    canvasHeight = 720,
  }: Props = $props();

  let hostEl = $state<HTMLDivElement | null>(null);
  let iframeEl = $state<HTMLIFrameElement | null>(null);
  let scale = $state(1);
  let lastSeq = $state(untrack(() => htmlNav?.seq ?? 0));

  let isLocalHtml = $derived(asset.path.startsWith("live://html/file:"));
  let src = $derived(htmlIframeSrc(asset, webPort, isLocalHtml ? null : htmlNav?.url));

  onMount(() => {
    if (!hostEl) return;
    const update = () => {
      if (!hostEl) return;
      const w = hostEl.clientWidth;
      const h = hostEl.clientHeight;
      if (w > 0 && h > 0) scale = Math.min(w / canvasWidth, h / canvasHeight);
    };
    update();
    return observeResize(hostEl, update);
  });

  $effect(() => {
    if (!htmlNav || htmlNav.seq <= 0) return;
    if (htmlNav.seq === untrack(() => lastSeq)) return;
    if (htmlNav.activeMediaId && htmlNav.activeMediaId !== asset.id) return;
    lastSeq = htmlNav.seq;
    if (htmlNav.action === "navigate" && !isLocalHtml) return;
    postHtmlCmd(iframeEl, htmlNav);
  });

  function handleMirrorClick(e: MouseEvent) {
    if (!mirrorClicks || !onMirrorClick || !hostEl) return;
    const rect = hostEl.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const xPct = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
    const yPct = Math.max(0, Math.min(1, (e.clientY - rect.top) / rect.height));
    onMirrorClick(xPct, yPct);
  }
</script>

<div bind:this={hostEl} class="html-host" class:interactive>
  <div
    class="html-virtual"
    style:width="{canvasWidth}px"
    style:height="{canvasHeight}px"
    style:transform="scale({scale})"
    style:filter={blurPx > 0 ? `blur(${blurPx}px)` : undefined}
  >
    <iframe
      bind:this={iframeEl}
      class="html-frame"
      class:interactive={interactive && !mirrorClicks}
      {src}
      sandbox="allow-scripts allow-same-origin allow-forms allow-popups allow-presentation"
      allow="autoplay; fullscreen"
      title={asset.name}
    ></iframe>
  </div>
  {#if mirrorClicks}
    <button
      type="button"
      class="mirror-overlay"
      aria-label="Mirror click to Live output"
      onclick={handleMirrorClick}
    ></button>
  {/if}
</div>

<style>
  .html-host {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    pointer-events: none;
  }
  .html-host.interactive {
    pointer-events: auto;
  }
  .html-virtual {
    flex-shrink: 0;
    position: relative;
    transform-origin: center center;
  }
  .html-frame {
    width: 100%;
    height: 100%;
    border: none;
    background: transparent;
    pointer-events: none;
  }
  .html-frame.interactive {
    pointer-events: auto;
  }
  .mirror-overlay {
    position: absolute;
    inset: 0;
    background: transparent;
    border: none;
    cursor: crosshair;
    z-index: 4;
  }
</style>
