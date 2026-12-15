<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type { PresentationItem } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";

  interface Props {
    item: PresentationItem;
    baseStyle: ResolvedRenderStyle;
    webPort: number;
    onGoLive: () => void;
    onAddToSchedule?: (() => void) | null;
  }

  let { item, baseStyle, webPort, onGoLive, onAddToSchedule = null }: Props = $props();
</script>

<div class="live-deck">
  <div class="live-stage">
    <StageCanvas style={baseStyle} text="" {item} slide={item.slides[0] ?? null} playVideoBg={true} animateMotion={false} {webPort} />
  </div>
  <div class="live-foot">
    <span class="live-src">{baseStyle.bgAsset?.path ?? "Live Input"}</span>
    <div class="live-acts">
      {#if onAddToSchedule}
        <button class="btn" onclick={onAddToSchedule}><Icon name="plus" size={12} /> Schedule</button>
      {/if}
      <button class="btn live-go" onclick={onGoLive}><Icon name="radio" size={12} /> Go Live</button>
    </div>
  </div>
</div>

<style>
  .live-deck { max-width: 640px; margin: 0 auto; display: flex; flex-direction: column; gap: 10px; }
  .live-stage { position: relative; width: 100%; aspect-ratio: 16 / 9; border-radius: 6px; overflow: hidden; border: 1px solid var(--border-strong); background: #000; }
  .live-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .live-src { font-size: 11px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; }
  .live-acts { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .live-go { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); font-weight: 600; }
</style>
