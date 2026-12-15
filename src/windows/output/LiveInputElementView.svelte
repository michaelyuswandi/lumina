<script lang="ts">
  import { onDestroy } from "svelte";
  import LiveCameraVideo from "../../components/LiveCameraVideo.svelte";
  import LiveStreamPlayer from "../../components/LiveStreamPlayer.svelte";
  import { acquireCameraStream, extractCameraDeviceId, releaseCameraStream } from "../../lib/cameraPool";
  import { isTauriRuntime, mediaUrl } from "../../lib/ipc";
  import { isPhoneCamUri, isStreamBackedLiveInput, liveInputKindLabel } from "../../lib/split";
  import type { MediaAsset, SlideElement } from "../../lib/types";

  interface Props {
    element: SlideElement;
    media?: MediaAsset[];
    animate?: boolean;
    webPort?: number;
  }

  let { element, media = [], animate = true, webPort = 4242 }: Props = $props();
  let videoEl = $state<HTMLVideoElement | null>(null);
  let activeDeviceId = $state<string | null>(null);
  let streamFailed = $state(false);

  let targetMedia = $derived(
    element.liveInputMediaId ? media.find((m) => m.id === element.liveInputMediaId) ?? null : null,
  );
  let liveUri = $derived(targetMedia?.path ?? element.liveInputMediaId ?? "live://camera/default");
  let isPhoneLive = $derived(isPhoneCamUri(liveUri));
  let isStreamLive = $derived(isStreamBackedLiveInput(liveUri));
  let deviceId = $derived(isStreamLive ? null : extractCameraDeviceId(liveUri));
  let fallbackUrl = $derived(targetMedia ? mediaUrl(targetMedia.id) : null);

  let clipInsetCss = $derived.by(() => {
    const c = element.cropInsetPct;
    if (!c) return undefined;
    return `inset(${c[0]}% ${c[1]}% ${c[2]}% ${c[3]}%)`;
  });

  $effect(() => {
    const dev = deviceId;
    const el = videoEl;
    if (!animate || !isTauriRuntime || !dev || !el) return;
    let cancelled = false;
    streamFailed = false;
    void acquireCameraStream(dev).then((stream) => {
      if (cancelled) {
        releaseCameraStream(dev);
        return;
      }
      if (activeDeviceId && activeDeviceId !== dev) {
        releaseCameraStream(activeDeviceId);
      }
      activeDeviceId = dev;
      if (stream && videoEl) {
        videoEl.srcObject = stream;
        void videoEl.play().catch(() => {});
      } else {
        streamFailed = true;
      }
    });
    return () => {
      cancelled = true;
    };
  });

  onDestroy(() => {
    if (activeDeviceId) {
      releaseCameraStream(activeDeviceId);
      activeDeviceId = null;
    }
  });
</script>

<div
  class="live-cam-box"
  style:border-radius="{element.borderRadiusPx ?? 12}px"
  style:border={element.strokeColor && element.strokeWidthPx > 0
    ? `${element.strokeWidthPx}px solid ${element.strokeColor}`
    : "none"}
  style:clip-path={clipInsetCss}
>
  {#if isPhoneLive && animate}
    <LiveCameraVideo
      uri={liveUri}
      {webPort}
      muted={true}
      objectFit={element.fit ?? "cover"}
      transform={element.liveInputMirror ? "scaleX(-1)" : undefined}
    />
  {:else if targetMedia && isStreamLive && animate}
    <LiveStreamPlayer
      mediaId={targetMedia.id}
      path={liveUri}
      {webPort}
      muted={true}
      objectFit={element.fit ?? "cover"}
      transform={element.liveInputMirror ? "scaleX(-1)" : undefined}
    />
  {:else if isTauriRuntime && deviceId && animate && !streamFailed}
    <video
      bind:this={videoEl}
      class="live-cam-vid"
      autoplay
      muted
      playsinline
      style:object-fit={element.fit ?? "cover"}
      style:transform={element.liveInputMirror ? "scaleX(-1)" : undefined}
    ></video>
  {:else if fallbackUrl && !fallbackUrl.startsWith("live://")}
    <img
      class="live-cam-vid"
      src={fallbackUrl}
      alt=""
      style:object-fit={element.fit ?? "cover"}
    />
  {:else}
    <div class="live-cam-placeholder">
      <span class="cam-tag">{liveInputKindLabel(liveUri)}</span>
      {#if targetMedia}
        <span class="cam-name">{targetMedia.name}</span>
      {/if}
    </div>
  {/if}
</div>

<style>
  .live-cam-box {
    width: 100%;
    height: 100%;
    overflow: hidden;
    background: #0b1120;
    position: relative;
  }
  .live-cam-vid {
    width: 100%;
    height: 100%;
    display: block;
  }
  .live-cam-placeholder {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    background: radial-gradient(circle at center, #1e293b 0%, #090d16 100%);
    color: rgba(255, 255, 255, 0.7);
  }
  .cam-tag {
    font-size: 16px;
    font-weight: 700;
    letter-spacing: 0.14em;
    color: #93c5fd;
  }
  .cam-name {
    font-size: 13px;
    color: rgba(255, 255, 255, 0.55);
  }
</style>
