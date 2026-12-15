<script lang="ts">
  import { mediaUrl, thumbUrl } from "../../lib/ipc";
  import type { ForegroundBlendMode } from "../../lib/types";

  interface Props {
    mediaId: string | null | undefined;
    blendMode?: ForegroundBlendMode | null;
    loop?: boolean | null;
    slideKey: string;
    animate?: boolean;
    hidden?: boolean;
  }

  let {
    mediaId,
    blendMode = "screen",
    loop = false,
    slideKey,
    animate = true,
    hidden = false,
  }: Props = $props();

  let videoEl = $state<HTMLVideoElement | null>(null);
  let url = $derived(mediaUrl(mediaId));
  let staticThumb = $derived(thumbUrl(mediaId));
  let cssBlend = $derived(
    blendMode === "screen" ? "screen" : blendMode === "lighten" ? "lighten" : undefined,
  );
  let thumbFailed = $state(false);

  $effect(() => {
    mediaId;
    thumbFailed = false;
  });

  $effect(() => {
    const el = videoEl;
    slideKey;
    if (!el || !animate) return;
    if (hidden) {
      el.pause();
      return;
    }
    try {
      el.currentTime = 0;
    } catch {}
    void el.play().catch(() => {});
  });
</script>

{#if mediaId && url}
  <div
    class="fg-motion-layer"
    class:hidden
    style:mix-blend-mode={cssBlend}
  >
    {#if animate}
      {#key `${slideKey}|${mediaId}`}
        <video
          bind:this={videoEl}
          class="fg-video"
          src={url}
          autoplay
          loop={Boolean(loop)}
          muted
          playsinline
          preload="auto"
          oncanplay={(e) => {
            if (!hidden) void e.currentTarget.play().catch(() => {});
          }}
        ></video>
      {/key}
    {:else if staticThumb && !thumbFailed}
      <img
        class="fg-video"
        src={staticThumb}
        alt=""
        onerror={() => { thumbFailed = true; }}
      />
    {:else}
      <video
        class="fg-video"
        src="{url}#t=0.8"
        muted
        playsinline
        preload="metadata"
      ></video>
    {/if}
  </div>
{/if}

<style>
  .fg-motion-layer {
    position: absolute;
    inset: 0;
    pointer-events: none;
    z-index: 4;
    opacity: 1;
    transition: opacity 220ms ease;
    animation: fgFadeIn 180ms ease-out both;
  }
  .fg-motion-layer.hidden {
    opacity: 0;
  }
  .fg-video {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: contain;
    display: block;
  }
  @keyframes fgFadeIn {
    from { opacity: 0; }
    to { opacity: 1; }
  }
</style>
