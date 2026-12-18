<script lang="ts">
  import { findLogoAsset } from "../../lib/ipc";
  import { resolveItemStyle } from "../../lib/style";
  import type { ProjectionSnapshot, SlideElement } from "../../lib/types";
  import StageCanvas from "./StageCanvas.svelte";

  interface Props {
    element: SlideElement;
    snapshot?: ProjectionSnapshot | null;
  }

  let { element, snapshot = null }: Props = $props();

  let liveItem = $derived(snapshot?.live.item ?? null);
  let liveSlide = $derived(
    liveItem ? (liveItem.slides[snapshot?.live.slideIndex ?? 0] ?? null) : null,
  );
  let resolved = $derived.by(() => {
    if (!snapshot) return null;
    const base = resolveItemStyle(liveItem, snapshot, liveSlide);
    if (element.programSourceMode === "cleanText") {
      return { ...base, bgAsset: null, bgPreset: "obsidian-gold", scrimOpacity: 0.15 };
    }
    return base;
  });
</script>

<div
  class="prog-preview-box"
  style:border-radius="{element.borderRadiusPx ?? 12}px"
  style:border={element.strokeColor && element.strokeWidthPx > 0
    ? `${element.strokeWidthPx}px solid ${element.strokeColor}`
    : "none"}
>
  {#if snapshot && resolved}
    <StageCanvas
      style={resolved}
      text={liveSlide?.lines ?? ""}
      mode={snapshot.overrideMode}
      logoMediaId={snapshot.logoMediaId}
      logoAsset={findLogoAsset(snapshot.media, snapshot.logoMediaId)}
      playVideoBg={true}
      allow3d={false}
      item={liveItem}
      slide={liveSlide}
      transitions={snapshot.transitions ?? null}
      revealStep={snapshot.live.revealStep ?? 0}
      animateMotion={false}
      pauseWhenHidden={false}
    />
  {:else}
    <div class="prog-empty">PROGRAM PREVIEW</div>
  {/if}
</div>

<style>
  .prog-preview-box {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: #090d16;
  }
  .prog-empty {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 16px;
    font-weight: 700;
    letter-spacing: 0.12em;
    color: rgba(255, 255, 255, 0.55);
  }
</style>
