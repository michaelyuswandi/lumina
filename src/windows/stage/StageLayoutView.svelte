<script lang="ts">
  import { onMount } from "svelte";
  import { resolveScreenLayout } from "../../lib/stagePresets";
  import type { OutputScreen, ProjectionSnapshot } from "../../lib/types";
  import PropsOverlayLayer from "../output/PropsOverlayLayer.svelte";
  import StageWidgetContent from "./StageWidgetContent.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    screen: OutputScreen;
  }

  let { snapshot, screen }: Props = $props();
  let hostEl = $state<HTMLElement | null>(null);
  let scale = $state(1);
  let nowMs = $state(Date.now());

  let layout = $derived(resolveScreenLayout(screen));

  let visibleWidgets = $derived(
    layout.widgets.filter((w) => {
      if (!w.visible) return false;
      if (w.kind === "alert" && !(snapshot.stageControl.alertActive && snapshot.stageControl.alertText.trim())) {
        return false;
      }
      if (w.hideOnBlackout && screen.followOverrides && snapshot.overrideMode === "blackout") {
        return false;
      }
      return true;
    }),
  );

  onMount(() => {
    const timer = setInterval(() => (nowMs = Date.now()), 250);
    if (!hostEl) return () => clearInterval(timer);
    const update = () => {
      if (!hostEl) return;
      const cw = hostEl.clientWidth;
      const ch = hostEl.clientHeight;
      if (cw > 0 && ch > 0) scale = Math.min(cw / 1280, ch / 720);
    };
    update();
    const ro = new ResizeObserver(update);
    ro.observe(hostEl);
    return () => {
      clearInterval(timer);
      ro.disconnect();
    };
  });
</script>

<main bind:this={hostEl} class="stage-host" style:background={layout.bgColor || "#07080b"}>
  <div class="viewport-center">
    <div class="virtual-1280" style:transform="scale({scale})">
      <div
        class="safe-zone"
        style:top="{layout.safeTopPct}%"
        style:right="{layout.safeRightPct}%"
        style:bottom="{layout.safeBottomPct}%"
        style:left="{layout.safeLeftPct}%"
      >
        {#each visibleWidgets as widget (widget.id)}
          <div
            class="w-slot"
            style:left="{widget.xPct}%"
            style:top="{widget.yPct}%"
            style:width="{widget.wPct}%"
            style:height="{widget.hPct}%"
          >
            <StageWidgetContent {widget} {snapshot} {screen} {nowMs} />
          </div>
        {/each}
      </div>
    </div>
  </div>
  <PropsOverlayLayer {snapshot} {screen} zIndex={30} />
</main>

<style>
  .stage-host {
    position: relative;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
    user-select: none;
  }
  .viewport-center {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
  }
  .virtual-1280 {
    position: relative;
    width: 1280px;
    height: 720px;
    flex-shrink: 0;
    transform-origin: center center;
  }
  .safe-zone { position: absolute; }
  .w-slot { position: absolute; }
</style>
