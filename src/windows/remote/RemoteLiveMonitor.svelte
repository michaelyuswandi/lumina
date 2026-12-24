<script lang="ts">
  import { onMount } from "svelte";
  import { mediaUrl, thumbUrl } from "../../lib/ipc";
  import { findLogoAsset } from "../../lib/mediaUrls";
  import { resolveItemStyle } from "../../lib/style";
  import type { ProjectionSnapshot } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
  }

  const STREAM_PREF_KEY = "lumina.remote.liveVideo";
  let { snapshot }: Props = $props();
  let expanded = $state(true);
  let streamLiveVideo = $state(false);
  let nowMs = $state(Date.now());
  let videoEl = $state<HTMLVideoElement | null>(null);
  let videoErr = $state(false);

  onMount(() => {
    try { streamLiveVideo = localStorage.getItem(STREAM_PREF_KEY) === "1"; } catch {}
    const id = setInterval(() => { nowMs = Date.now(); }, 500);
    return () => clearInterval(id);
  });

  function toggleStream() {
    streamLiveVideo = !streamLiveVideo;
    videoErr = false;
    try { localStorage.setItem(STREAM_PREF_KEY, streamLiveVideo ? "1" : "0"); } catch {}
  }

  let liveItem = $derived(snapshot.live.item);
  let liveIdx = $derived(snapshot.live.slideIndex);
  let liveSlide = $derived(liveItem?.slides[liveIdx] ?? null);
  let liveStyle = $derived(resolveItemStyle(liveItem, snapshot, liveSlide));
  let isLiveVideo = $derived(liveItem?.kind === "video" && Boolean(liveItem?.clipMediaId));
  let videoThumb = $derived(isLiveVideo ? thumbUrl(liveItem?.clipMediaId) : null);
  let videoSrc = $derived(isLiveVideo && streamLiveVideo ? mediaUrl(liveItem?.clipMediaId) : null);
  let activePropCount = $derived(snapshot.activeProps?.length ?? 0);

  let duration = $derived(snapshot.videoTransport.durationSeconds ?? 0);
  let estPos = $derived.by(() => {
    const vt = snapshot.videoTransport;
    const base = vt.positionUpdatedMs ? (vt.positionSeconds ?? 0) : (vt.seekSeconds ?? 0);
    if (!vt.playing || (snapshot.overrideMode !== "live" && snapshot.overrideMode !== "clearText") || !vt.positionUpdatedMs) return Math.max(0, base);
    const adv = base + Math.max(0, (nowMs - vt.positionUpdatedMs) / 1000) * (vt.playbackRate || 1);
    return duration > 0.1 ? Math.min(duration, Math.max(0, adv)) : Math.max(0, adv);
  });
  let progressPct = $derived(duration > 0.1 ? Math.min(100, Math.max(0, (estPos / duration) * 100)) : 0);

  $effect(() => {
    const el = videoEl;
    if (!el || !videoSrc) return;
    const vt = snapshot.videoTransport;
    const shouldPlay = vt.playing && (snapshot.overrideMode === "live" || snapshot.overrideMode === "clearText");
    el.muted = true;
    el.loop = vt.looping;
    el.playbackRate = vt.playbackRate || 1;
    if (Number.isFinite(estPos) && el.readyState >= 1 && Math.abs(el.currentTime - estPos) > 1.8) {
      try { el.currentTime = estPos; } catch {}
    }
    if (shouldPlay) {
      if (el.paused) void el.play().catch(() => {});
    } else if (!el.paused) {
      el.pause();
    }
  });

  function fmt(sec: number): string {
    if (!Number.isFinite(sec) || sec <= 0) return "00:00";
    const s = Math.floor(sec);
    return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
  }
</script>

<div class="mon-card">
  <div class="mon-hdr">
    <span class="mon-dot" class:on={snapshot.overrideMode !== "blackout" && Boolean(liveItem)}></span>
    <span class="mon-lbl">LIVE PREVIEW</span>
    {#if activePropCount > 0}
      <span class="mon-pill prop">{activePropCount} PROP{activePropCount > 1 ? "S" : ""}</span>
    {/if}
    {#if snapshot.overrideMode !== "live"}
      <span class="mon-pill ovr">{snapshot.overrideMode.toUpperCase()}</span>
    {/if}
    {#if isLiveVideo}
      <button class="mon-tog" class:active={streamLiveVideo} onclick={toggleStream} title="Stream video preview di HP/iPad (muted)">
        {streamLiveVideo ? "Video ON" : "Stream"}
      </button>
    {/if}
    <button class="mon-tog" onclick={() => (expanded = !expanded)}>{expanded ? "Hide" : "Show"}</button>
  </div>

  {#if expanded}
    <div class="mon-stage">
      {#if isLiveVideo && (snapshot.overrideMode === "live" || snapshot.overrideMode === "clearText")}
        {#if videoSrc && !videoErr}
          <video
            bind:this={videoEl}
            class="vid-live"
            src={videoSrc}
            poster={videoThumb ?? undefined}
            muted
            playsinline
            preload="auto"
            onerror={() => (videoErr = true)}
          ></video>
        {:else if videoThumb}
          <img class="vid-thumb" src={videoThumb} alt={liveItem?.title ?? "Live Video"} />
        {/if}
        <div class="vid-hud">
          <div class="vid-row">
            <span class="vid-badge">
              {snapshot.videoTransport.playing ? "▶ PLAYING" : "⏸ PAUSED"}
              {#if videoSrc && !videoErr} · STREAM{/if}
              {#if videoErr} · FALLBACK{/if}
            </span>
            <span class="vid-time tabular">{fmt(estPos)}{duration > 0 ? ` / ${fmt(duration)}` : ""}</span>
          </div>
          {#if duration > 0}
            <div class="vid-bar"><div class="vid-fill" style:width="{progressPct}%"></div></div>
          {/if}
        </div>
      {:else}
        <StageCanvas
          style={liveStyle}
          text={liveSlide?.lines ?? ""}
          mode={snapshot.overrideMode}
          logoMediaId={snapshot.logoMediaId}
          logoAsset={findLogoAsset(snapshot.media, snapshot.logoMediaId)}
          item={liveItem}
          slide={liveSlide}
          mediaMeta={snapshot.audioMeta ?? {}}
          revealStep={snapshot.live.revealStep ?? 0}
          playVideoBg={streamLiveVideo}
          animateMotion={false}
          allow3d={false}
          webPort={snapshot.webServer?.port ?? 4242}
          htmlNav={snapshot.htmlNav ?? null}
        />
      {/if}
    </div>
  {/if}
</div>

<style>
  .mon-card { border-radius: 10px; border: 1px solid #262b36; background: #141820; overflow: hidden; }
  .mon-hdr { display: flex; align-items: center; gap: 6px; padding: 7px 10px; border-bottom: 1px solid #222733; }
  .mon-dot { width: 7px; height: 7px; border-radius: 50%; background: #475569; flex-shrink: 0; }
  .mon-dot.on { background: #ef4444; box-shadow: 0 0 6px rgba(239, 68, 68, 0.75); }
  .mon-lbl { font-size: 10.5px; font-weight: 800; letter-spacing: 0.06em; color: #cbd5e1; margin-right: auto; }
  .mon-pill { font-size: 9.5px; font-weight: 700; padding: 2px 6px; border-radius: 4px; }
  .mon-pill.prop { background: rgba(229, 72, 77, 0.22); color: #fda4af; }
  .mon-pill.ovr { background: rgba(245, 158, 11, 0.22); color: #fde68a; }
  .mon-tog { height: 26px; padding: 0 9px; border-radius: 6px; border: 1px solid #334155; background: transparent; color: #94a3b8; font-size: 11px; font-weight: 600; cursor: pointer; }
  .mon-tog.active { border-color: #3b82f6; background: rgba(59, 130, 246, 0.22); color: #dbeafe; }
  .mon-stage { position: relative; aspect-ratio: 16 / 9; width: 100%; background: #050608; overflow: hidden; }
  .vid-thumb, .vid-live { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; background: #050608; }
  .vid-live { object-fit: contain; }
  .vid-hud { position: absolute; left: 0; right: 0; bottom: 0; padding: 14px 10px 8px; background: linear-gradient(transparent, rgba(5, 6, 8, 0.88)); display: flex; flex-direction: column; gap: 5px; }
  .vid-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .vid-badge { padding: 2px 7px; border-radius: 4px; background: rgba(9, 11, 16, 0.72); border: 1px solid rgba(255, 255, 255, 0.16); color: #f8fafc; font-size: 10px; font-weight: 700; letter-spacing: 0.04em; }
  .vid-time { font-size: 11px; font-weight: 700; color: #e2e8f0; }
  .vid-bar { height: 4px; border-radius: 99px; background: rgba(255, 255, 255, 0.2); overflow: hidden; }
  .vid-fill { height: 100%; background: #3b82f6; transition: width 250ms linear; }
</style>
