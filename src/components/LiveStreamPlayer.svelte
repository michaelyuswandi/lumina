<script lang="ts">
  import { attachFmp4Stream } from "../lib/msePlayer";
  import { resolveLiveHttpBase } from "../lib/split";

  interface Props {
    mediaId?: string;
    previewUri?: string | null;
    path: string;
    webPort?: number;
    muted?: boolean;
    objectFit?: string;
    filter?: string;
    transform?: string;
  }

  let {
    mediaId = "",
    previewUri = null,
    path,
    webPort = 4242,
    muted = true,
    objectFit = "cover",
    filter = undefined,
    transform = undefined,
  }: Props = $props();

  let videoEl = $state<HTMLVideoElement | null>(null);
  let failedKey = $state("");
  let hasAudio = $derived(
    !(path.startsWith("live://ndi/") || path.startsWith("live://window/") || path.startsWith("live://display/")),
  );
  let baseUrl = $derived(resolveLiveHttpBase(webPort));
  let streamKey = $derived(`${baseUrl}|${previewUri ?? mediaId}`);
  let useMjpegFallback = $derived(failedKey === streamKey);
  let fmp4Url = $derived(
    previewUri
      ? `${baseUrl}/api/live-preview-fmp4?uri=${encodeURIComponent(previewUri)}`
      : `${baseUrl}/api/live-stream-fmp4/${mediaId}`,
  );
  let mjpegUrl = $derived(
    previewUri
      ? `${baseUrl}/api/live-preview?uri=${encodeURIComponent(previewUri)}`
      : `${baseUrl}/api/live-stream/${mediaId}`,
  );

  $effect(() => {
    const url = fmp4Url;
    const key = streamKey;
    const el = videoEl;
    if (!el || !(previewUri || mediaId) || useMjpegFallback) return;
    return attachFmp4Stream(el, url, hasAudio, () => {
      failedKey = key;
    });
  });
</script>

{#if useMjpegFallback}
  <img
    class="live-media"
    src={mjpegUrl}
    alt=""
    style:object-fit={objectFit}
    style:filter={filter}
    style:transform={transform}
  />
{:else}
  <video
    bind:this={videoEl}
    class="live-media"
    autoplay
    {muted}
    playsinline
    style:object-fit={objectFit}
    style:filter={filter}
    style:transform={transform}
  ></video>
{/if}

<style>
  .live-media {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
