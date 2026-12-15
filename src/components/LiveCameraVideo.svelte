<script lang="ts">
  import { connectPhoneCam } from "../lib/phoneCamPool";
  import { acquireLiveStream, isPhoneCamUri, parseCameraUri, releaseLiveStream } from "../lib/split";

  interface Props {
    uri: string;
    webPort?: number;
    muted?: boolean;
    objectFit?: string;
    filter?: string;
    transform?: string;
  }

  let { uri, webPort = 4242, muted = true, objectFit = "cover", filter = undefined, transform = undefined }: Props = $props();
  let videoEl = $state<HTMLVideoElement | null>(null);
  let phoneStatus = $state<"waiting" | "connecting" | "live" | "offline">("waiting");
  let isPhone = $derived(isPhoneCamUri(uri));
  let effectiveMuted = $derived(isPhone ? muted : (muted || !parseCameraUri(uri).audio));

  $effect(() => {
    const target = uri;
    const el = videoEl;
    if (!target || !el) return;

    if (isPhoneCamUri(target)) {
      return connectPhoneCam(target, webPort, {
        onStream: (stream) => {
          el.srcObject = stream;
          if (stream) void el.play().catch(() => {});
        },
        onStatus: (st) => { phoneStatus = st; },
      });
    }

    let cancelled = false;
    let acquired = false;
    void acquireLiveStream(target).then((stream) => {
      if (cancelled || !stream) {
        if (stream) releaseLiveStream(target);
        return;
      }
      acquired = true;
      el.srcObject = stream;
      void el.play().catch(() => {});
    });
    return () => {
      cancelled = true;
      el.srcObject = null;
      if (acquired) releaseLiveStream(target);
    };
  });
</script>

<video
  bind:this={videoEl}
  class="live-cam-media"
  autoplay
  muted={effectiveMuted}
  playsinline
  style:object-fit={objectFit}
  style:filter={filter}
  style:transform={transform}
></video>
{#if isPhone && phoneStatus !== "live"}
  <div class="phone-wait">
    <span>{phoneStatus === "connecting" ? "Menghubungkan Phone Cam…" : "Menunggu sinyal Phone Cam…"}</span>
  </div>
{/if}

<style>
  .live-cam-media {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
  .phone-wait {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    background: rgba(9, 11, 16, 0.72);
    color: #93c5fd;
    font-size: 12px;
    font-weight: 600;
    pointer-events: none;
  }
</style>
