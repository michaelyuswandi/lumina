<script lang="ts">
  import { beginLuminaDrag } from "../../lib/drag";
  import { thumbUrl } from "../../lib/ipc";
  import { liveInputKindLabel } from "../../lib/split";
  import type { MediaAsset, MediaIndexTag } from "../../lib/types";

  type MediaCat = "video" | "image" | "audio" | "live";

  interface Props {
    asset: MediaAsset;
    cat: MediaCat;
    viewMode: "list" | "grid";
    deckMode: boolean;
    picked: boolean;
    multiSelected?: boolean;
    isLiveBg: boolean;
    isAudioLoaded: boolean;
    hasPreviewItem: boolean;
    indexTag?: MediaIndexTag;
    onTogglePick: (id: string, e?: MouseEvent) => void;
    onCardClick?: (asset: MediaAsset, e: MouseEvent) => void;
    onProjectMedia: (id: string, target: "preview" | "live" | "schedule") => void;
    onLoadAudio: (id: string) => void;
    onQueueAudio: (id: string) => void;
    onToggleFavorite: (id: string) => void;
    onInspectMedia: (asset: MediaAsset) => void;
    onSetBgForItem: (id: string) => void;
    onSetBgGlobal: (id: string) => void;
    onContext: (asset: MediaAsset, x: number, y: number) => void;
  }

  let {
    asset, cat, viewMode, deckMode, picked, multiSelected = false, isLiveBg, isAudioLoaded, hasPreviewItem, indexTag,
    onTogglePick, onCardClick, onProjectMedia, onLoadAudio, onQueueAudio, onToggleFavorite,
    onInspectMedia, onSetBgForItem, onSetBgGlobal, onContext,
  }: Props = $props();

  let badge = $derived(cat === "live" ? liveInputKindLabel(asset.path) : cat === "video" ? "VID" : cat === "audio" ? "AUD" : "IMG");
  let catTag = $derived(indexTag?.category === "karaoke" ? "KAR" : indexTag?.category === "countdown" ? "CNT" : indexTag?.category === "sermonClip" ? "CLIP" : indexTag?.themes[0]?.toUpperCase().slice(0, 5) ?? "");
  let dragCat = $derived<"video" | "image" | "audio">(cat === "audio" ? "audio" : cat === "video" ? "video" : "image");
</script>

<div
  class={viewMode === "grid" ? "m-card" : "row"}
  class:is-live={isLiveBg}
  class:is-preview={isAudioLoaded || picked}
  class:is-multi-sel={multiSelected}
  class:missing={!asset.fileExists}
  role="button" tabindex="0"
  onpointerdown={(e) => { if (!deckMode) beginLuminaDrag(e, { kind: "media", mediaId: asset.id, category: dragCat }, `Media: ${asset.name}`); }}
  onclick={(e) => { if (onCardClick) onCardClick(asset, e); else if (deckMode) onTogglePick(asset.id, e); else if (cat === "audio") onLoadAudio(asset.id); else onProjectMedia(asset.id, "preview"); }}
  ondblclick={() => { if (!deckMode) { cat === "audio" ? onLoadAudio(asset.id) : onProjectMedia(asset.id, "live"); } }}
  oncontextmenu={(e) => { e.preventDefault(); onContext(asset, e.clientX, e.clientY); }}
  onkeydown={(e) => { if (e.key === "Enter" && !deckMode) { cat === "audio" ? onLoadAudio(asset.id) : onProjectMedia(asset.id, "live"); } }}
>
  {#if viewMode === "grid"}
    <div class="card-thumb">
      {#if cat !== "audio" && cat !== "live" && asset.hasThumbnail}<img class="thumb-img" src={thumbUrl(asset.id)} alt="" loading="lazy" />
      {:else}<span class="kind-pill" class:live-pill={cat === "live"}>{badge}</span>{/if}
      <div class="card-top">
        <span class="thumb-tag" class:live-tag={cat === "live"}>{badge}{#if catTag} · {catTag}{/if}</span>
        {#if deckMode}<input class="pick-box" type="checkbox" checked={picked} onclick={(e) => e.stopPropagation()} onchange={() => onTogglePick(asset.id)} />
        {:else}<button class="fav-btn" class:on={asset.isFavorite} onclick={(e) => { e.stopPropagation(); onToggleFavorite(asset.id); }}>{asset.isFavorite ? "★" : "☆"}</button>{/if}
      </div>
      {#if !deckMode}
        <div class="card-acts">
          {#if cat !== "live"}<button class="ov-btn" title="Inspect / Prepare Media" onclick={(e) => { e.stopPropagation(); onInspectMedia(asset); }}>⚙</button>{/if}
          {#if cat === "audio"}
            <button class="ov-btn" onclick={(e) => { e.stopPropagation(); onLoadAudio(asset.id); }}>Play</button>
            <button class="ov-btn" title="Add to Audio Queue" onclick={(e) => { e.stopPropagation(); onQueueAudio(asset.id); }}>+Q</button>
          {:else}
            <button class="ov-btn" title="Set Background (Shift: Global BG)" onclick={(e) => { e.stopPropagation(); (e.shiftKey || !hasPreviewItem) ? onSetBgGlobal(asset.id) : onSetBgForItem(asset.id); }}>BG</button>
            <button class="ov-btn" title="Add to Schedule" onclick={(e) => { e.stopPropagation(); onProjectMedia(asset.id, "schedule"); }}>+</button>
          {/if}
        </div>
      {/if}
    </div>
    <div class="card-name">{asset.name}</div>
  {:else}
    {#if deckMode}<input class="pick-box" type="checkbox" checked={picked} onclick={(e) => e.stopPropagation()} onchange={() => onTogglePick(asset.id)} />
    {:else}<button class="fav-btn" class:on={asset.isFavorite} onclick={(e) => { e.stopPropagation(); onToggleFavorite(asset.id); }}>{asset.isFavorite ? "★" : "☆"}</button>{/if}
    <div class="thumb-box">
      {#if cat !== "audio" && cat !== "live" && asset.hasThumbnail}<img class="thumb-img" src={thumbUrl(asset.id)} alt="" loading="lazy" />{#if cat === "video"}<span class="thumb-tag abs">VID</span>{/if}
      {:else}<span class="kind-pill" class:live-pill={cat === "live"}>{badge}</span>{/if}
    </div>
    <div class="meta">
      <div class="title">{asset.name}</div>
      <div class="sub">{cat === "live" ? badge : !asset.fileExists ? "Missing" : asset.managedCopy ? "Lumina" : "External"}{catTag ? ` • ${catTag}` : ""}{asset.collections.length ? ` • ${asset.collections.join(", ")}` : ""}</div>
    </div>
    {#if !deckMode}
      {#if cat !== "live"}<button class="btn-mini" title="Inspect / Prepare Media" onclick={(e) => { e.stopPropagation(); onInspectMedia(asset); }}>⚙</button>{/if}
      {#if cat === "audio"}
        <button class="btn-mini" onclick={(e) => { e.stopPropagation(); onLoadAudio(asset.id); }}>Play</button>
        <button class="btn-mini" title="Add to Audio Queue" onclick={(e) => { e.stopPropagation(); onQueueAudio(asset.id); }}>+Q</button>
      {:else}
        <button class="btn-mini" title="Set Background (Shift: Global BG)" onclick={(e) => { e.stopPropagation(); (e.shiftKey || !hasPreviewItem) ? onSetBgGlobal(asset.id) : onSetBgForItem(asset.id); }}>BG</button>
        <button class="btn-icon" title="Add to Schedule" onclick={(e) => { e.stopPropagation(); onProjectMedia(asset.id, "schedule"); }}>+</button>
      {/if}
    {/if}
  {/if}
</div>

<style>
  .m-card { display: flex; flex-direction: column; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; background: var(--bg-well); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .m-card:hover { border-color: var(--accent-preview); }
  .m-card.is-preview, .m-card.is-multi-sel { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .m-card.is-multi-sel { background: var(--bg-row-selected); }
  .m-card.is-live { border-color: var(--accent-live); box-shadow: 0 0 0 1px var(--accent-live); }
  .card-thumb { position: relative; aspect-ratio: 16 / 9; background: #0d0f14; display: flex; align-items: center; justify-content: center; overflow: hidden; }
  .card-top { position: absolute; top: 3px; left: 4px; right: 4px; display: flex; justify-content: space-between; align-items: center; }
  .card-acts { position: absolute; right: 4px; bottom: 4px; display: flex; gap: 3px; opacity: 0; transition: opacity 120ms ease; }
  .m-card:hover .card-acts { opacity: 1; }
  .ov-btn { height: 18px; padding: 0 5px; border: 1px solid rgba(255, 255, 255, 0.25); border-radius: 3px; background: rgba(12, 14, 18, 0.85); color: #f8fafc; font-size: 9.5px; cursor: pointer; }
  .ov-btn:hover { background: var(--accent-preview); border-color: var(--accent-preview); }
  .card-name { padding: 4px 6px; font-size: 11px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; pointer-events: none; }
  .row { display: flex; align-items: center; gap: 7px; min-width: 0; padding: 5px 10px; border-left: 2px solid transparent; border-bottom: 1px solid var(--border-hairline); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .row:hover { background: var(--bg-row-hover); }
  .row.is-preview, .row.is-multi-sel { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .row.is-live { border-left-color: var(--accent-live); }
  .missing { opacity: 0.6; }
  .fav-btn { width: 14px; height: 14px; padding: 0; border: none; background: transparent; color: var(--text-muted); font-size: 11px; cursor: pointer; flex-shrink: 0; opacity: 0.6; }
  .fav-btn.on { color: #fbbf24; opacity: 1; }
  .pick-box { width: 14px; height: 14px; accent-color: var(--accent-preview); flex-shrink: 0; }
  .thumb-box { position: relative; width: 44px; height: 25px; border-radius: 3px; background: #0d0f14; border: 1px solid var(--border-hairline); overflow: hidden; display: flex; align-items: center; justify-content: center; flex-shrink: 0; }
  .thumb-img { width: 100%; height: 100%; object-fit: cover; display: block; pointer-events: none; }
  .thumb-tag { padding: 0 3px; border-radius: 2px; background: rgba(0, 0, 0, 0.72); font-family: var(--font-mono); font-size: 8px; color: #f8fafc; }
  .thumb-tag.live-tag { background: rgba(229, 72, 77, 0.75); }
  .thumb-tag.abs { position: absolute; right: 1px; bottom: 1px; font-size: 7.5px; }
  .kind-pill { font-family: var(--font-mono); font-size: 9px; font-weight: 700; color: var(--text-secondary); }
  .kind-pill.live-pill { color: var(--badge-live-fg); }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 10px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
