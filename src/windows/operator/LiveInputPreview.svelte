<script lang="ts">
  import { onDestroy } from "svelte";
  import LiveCameraVideo from "../../components/LiveCameraVideo.svelte";
  import LiveStreamPlayer from "../../components/LiveStreamPlayer.svelte";
  import { acquireLiveStream, isPhoneCamUri, isStreamBackedLiveInput, normalizeHtmlInputUrl, releaseLiveStream } from "../../lib/split";

  interface Props {
    uri: string | null;
    webPort?: number;
    label?: string;
    onStop?: () => void;
  }

  let { uri, webPort = 4242, label = "", onStop = undefined }: Props = $props();
  let videoEl = $state<HTMLVideoElement | null>(null);
  let camState = $state<"idle" | "loading" | "ready" | "error">("idle");
  let screenActive = $state(false);
  let activeUri = "";

  let isPhone = $derived(isPhoneCamUri(uri));
  let isCam = $derived(Boolean(uri && (uri.startsWith("live://camera/") || (uri === "live://screen" && screenActive))));
  let isScreenPrompt = $derived(uri === "live://screen" && !screenActive);
  let isHtmlUrl = $derived(Boolean(uri && uri.startsWith("live://html/url:")));
  let isHtmlFile = $derived(Boolean(uri && uri.startsWith("live://html/file:")));
  let isStream = $derived(Boolean(uri && isStreamBackedLiveInput(uri)));
  let htmlSrc = $derived(isHtmlUrl && uri ? normalizeHtmlInputUrl(uri.slice("live://html/url:".length)) : "");

  $effect(() => {
    if (uri !== "live://screen") screenActive = false;
  });

  $effect(() => {
    const target = isCam && uri ? uri : null;
    const el = videoEl;
    if (activeUri && activeUri !== target) {
      releaseLiveStream(activeUri);
      activeUri = "";
    }
    if (!target || !el) {
      camState = "idle";
      return;
    }
    let cancelled = false;
    camState = "loading";
    void acquireLiveStream(target).then((stream) => {
      if (cancelled) {
        if (stream) releaseLiveStream(target);
        return;
      }
      if (!stream || !videoEl) {
        camState = "error";
        return;
      }
      activeUri = target;
      videoEl.srcObject = stream;
      void videoEl.play().catch(() => {});
      camState = "ready";
    });
    return () => {
      cancelled = true;
      if (videoEl) videoEl.srcObject = null;
    };
  });

  onDestroy(() => {
    if (activeUri) {
      releaseLiveStream(activeUri);
      activeUri = "";
    }
  });
</script>

{#if uri}
  <div class="prev-box">
    <div class="prev-bar">
      <span class="prev-tag">PREVIEW {label ? `· ${label}` : ""}</span>
      {#if onStop}<button type="button" class="prev-x" onclick={onStop}>Tutup</button>{/if}
    </div>
    <div class="prev-stage">
      {#if isScreenPrompt}
        <button type="button" class="btn-test" onclick={() => (screenActive = true)}>Test Screen Share</button>
      {:else if isPhone && uri}
        <LiveCameraVideo {uri} {webPort} muted={true} objectFit="contain" />
      {:else if isCam}
        <video bind:this={videoEl} class="prev-media" autoplay muted playsinline></video>
        {#if camState === "loading"}<span class="prev-msg">Membuka kamera…</span>
        {:else if camState === "error"}<span class="prev-msg err">Kamera / izin tidak tersedia</span>{/if}
      {:else if isHtmlUrl && htmlSrc}
        <iframe class="prev-media frame" src={htmlSrc} sandbox="allow-scripts allow-same-origin allow-forms" title="HTML Preview"></iframe>
      {:else if isHtmlFile}
        <span class="prev-msg">File lokal siap: {uri.slice("live://html/file:".length).split(/[\\/]/).pop()}</span>
      {:else if isStream}
        <LiveStreamPlayer previewUri={uri} path={uri} {webPort} muted={true} objectFit="contain" />
      {/if}
    </div>
  </div>
{/if}

<style>
  .prev-box { border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; background: var(--bg-well); }
  .prev-bar { display: flex; align-items: center; justify-content: space-between; padding: 4px 8px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .prev-tag { font-family: var(--font-mono); font-size: 9.5px; font-weight: 700; color: var(--accent-preview); letter-spacing: 0.05em; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .prev-x { border: none; background: transparent; color: var(--text-secondary); font-size: 10px; cursor: pointer; padding: 1px 4px; }
  .prev-x:hover { color: var(--text-primary); }
  .prev-stage { position: relative; aspect-ratio: 16 / 9; max-height: 170px; width: 100%; background: #090b10; display: flex; align-items: center; justify-content: center; overflow: hidden; }
  .prev-media { width: 100%; height: 100%; object-fit: contain; display: block; border: none; }
  .frame { background: #fff; }
  .prev-msg { position: absolute; padding: 6px 10px; font-size: 11px; color: #cbd5e1; text-align: center; }
  .prev-msg.err { color: #fca5a5; }
  .btn-test { padding: 5px 11px; border-radius: 5px; border: 1px solid var(--accent-preview); background: rgba(59, 130, 246, 0.25); color: #eff6ff; font-size: 11px; font-weight: 600; cursor: pointer; }
</style>
