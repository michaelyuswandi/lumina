<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { IconName } from "../../components/ui/IconPaths";
  import { thumbUrl } from "../../lib/ipc";
  import { presetBgStyle } from "../../lib/style";
  import type { MediaAsset, PresentationItem } from "../../lib/types";

  interface Props {
    item: PresentationItem;
    media: MediaAsset[];
  }

  let { item, media }: Props = $props();

  let targetMediaId = $derived.by(() => {
    if (item.kind === "video") return item.clipMediaId ?? item.backgroundMediaId ?? null;
    if (item.kind === "presentation" || item.kind === "image" || item.kind === "announcement") {
      return item.slides[0]?.backgroundMediaId ?? item.backgroundMediaId ?? item.clipMediaId ?? null;
    }
    return item.backgroundMediaId ?? item.slides[0]?.backgroundMediaId ?? null;
  });

  let imgSrc = $derived.by(() => {
    if (!targetMediaId) return null;
    const asset = media.find((m) => m.id === targetMediaId);
    if (asset?.hasThumbnail) return thumbUrl(asset.id);
    if (targetMediaId.startsWith("eph/") || targetMediaId.startsWith("deck/")) {
      return thumbUrl(targetMediaId);
    }
    return null;
  });

  let swatchBg = $derived.by(() => {
    if (imgSrc) return undefined;
    const p = item.backgroundPreset || item.slides[0]?.backgroundPreset || "";
    if (p.startsWith("shader:")) return "linear-gradient(135deg, #1e293b 0%, #312e81 55%, #0f172a 100%)";
    return presetBgStyle(p);
  });

  let fallbackIcon = $derived<IconName>(
    item.kind === "video" ? "video"
      : item.kind === "live" ? "cast"
        : item.kind === "scripture" ? "book-open"
          : item.kind === "presentation" || item.kind === "announcement" ? "layers"
            : item.kind === "image" ? "image"
              : "music",
  );
</script>

<div class="sch-thumb" class:is-live-kind={item.kind === "live"} style:background={swatchBg}>
  {#if imgSrc}
    <img src={imgSrc} alt="" loading="lazy" />
  {:else}
    <Icon name={item.backgroundPreset?.startsWith("shader:") ? "sparkles" : fallbackIcon} size={12} />
  {/if}
</div>

<style>
  .sch-thumb {
    width: 44px;
    height: 25px;
    border-radius: 3px;
    border: 1px solid var(--border-hairline);
    background: var(--bg-well);
    color: var(--text-muted);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    flex-shrink: 0;
    pointer-events: none;
  }
  .sch-thumb.is-live-kind {
    border-color: var(--badge-blue-border);
    color: var(--badge-blue-fg);
  }
  .sch-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
</style>
