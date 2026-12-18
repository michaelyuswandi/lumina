<script lang="ts">
  import { thumbUrl } from "../../lib/ipc";
  import { findLogoAsset } from "../../lib/mediaUrls";
  import { resolveItemStyle } from "../../lib/style";
  import type { ProjectionSnapshot } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
  }

  let { snapshot }: Props = $props();
  let expanded = $state(true);

  let liveItem = $derived(snapshot.live.item);
  let liveIdx = $derived(snapshot.live.slideIndex);
  let liveSlide = $derived(liveItem?.slides[liveIdx] ?? null);
  let liveStyle = $derived(resolveItemStyle(liveItem, snapshot, liveSlide));
  let isLiveVideo = $derived(liveItem?.kind === "video");
  let videoThumb = $derived(isLiveVideo ? thumbUrl(liveItem?.clipMediaId) : null);
  let activePropCount = $derived(snapshot.activeProps?.length ?? 0);
</script>

<div class="mon-card">
  <div class="mon-hdr">
    <span class="mon-dot" class:on={snapshot.overrideMode === "live" && Boolean(liveItem)}></span>
    <span class="mon-lbl">LIVE PREVIEW</span>
    {#if activePropCount > 0}
      <span class="mon-pill prop">{activePropCount} PROP{activePropCount > 1 ? "S" : ""}</span>
    {/if}
    {#if snapshot.overrideMode !== "live"}
      <span class="mon-pill ovr">{snapshot.overrideMode.toUpperCase()}</span>
    {/if}
    <button class="mon-tog" onclick={() => (expanded = !expanded)}>{expanded ? "Hide" : "Show"}</button>
  </div>

  {#if expanded}
    <div class="mon-stage">
      {#if isLiveVideo && snapshot.overrideMode === "live"}
        {#if videoThumb}
          <img class="vid-thumb" src={videoThumb} alt={liveItem?.title ?? "Live Video"} />
        {/if}
        <div class="vid-badge">
          {snapshot.videoTransport.playing ? "▶ VIDEO PLAYING" : "⏸ VIDEO PAUSED"}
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
          playVideoBg={false}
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
  .mon-hdr { display: flex; align-items: center; gap: 7px; padding: 7px 10px; border-bottom: 1px solid #222733; }
  .mon-dot { width: 7px; height: 7px; border-radius: 50%; background: #475569; flex-shrink: 0; }
  .mon-dot.on { background: #ef4444; box-shadow: 0 0 6px rgba(239, 68, 68, 0.75); }
  .mon-lbl { font-size: 10.5px; font-weight: 800; letter-spacing: 0.06em; color: #cbd5e1; margin-right: auto; }
  .mon-pill { font-size: 9.5px; font-weight: 700; padding: 2px 6px; border-radius: 4px; }
  .mon-pill.prop { background: rgba(229, 72, 77, 0.22); color: #fda4af; }
  .mon-pill.ovr { background: rgba(245, 158, 11, 0.22); color: #fde68a; }
  .mon-tog { height: 22px; padding: 0 8px; border-radius: 5px; border: 1px solid #334155; background: transparent; color: #94a3b8; font-size: 11px; font-weight: 600; cursor: pointer; }
  .mon-stage { position: relative; aspect-ratio: 16 / 9; width: 100%; background: #050608; overflow: hidden; }
  .vid-thumb { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .vid-badge { position: absolute; left: 8px; bottom: 8px; padding: 3px 8px; border-radius: 5px; background: rgba(9, 11, 16, 0.82); border: 1px solid rgba(255, 255, 255, 0.18); color: #f8fafc; font-size: 10.5px; font-weight: 700; letter-spacing: 0.04em; }
</style>
