<script lang="ts">
  import type { PropItem } from "../../lib/propTypes";
  import type { ProjectionSnapshot, TransitionSpec } from "../../lib/types";
  import SlideElementsLayer from "./SlideElementsLayer.svelte";

  interface Props {
    prop: PropItem;
    phase: "entering" | "active" | "exiting";
    snapshot: ProjectionSnapshot;
    nowMs: number;
  }

  let { prop, phase, snapshot, nowMs }: Props = $props();

  let activeSpec = $derived<TransitionSpec>(
    phase === "exiting"
      ? (prop.exitTransition ?? prop.enterTransition)
      : prop.enterTransition,
  );

  let durMs = $derived(activeSpec.kind === "cut" ? 0 : Math.max(80, activeSpec.durationMs || 320));
  let dir = $derived(activeSpec.direction ?? "left");
  let animClass = $derived.by(() => {
    if (phase === "active" || activeSpec.kind === "cut") return "";
    return `prop-${phase}-${activeSpec.kind} prop-dir-${dir}`;
  });
</script>

<div
  class="prop-layer-item {animClass}"
  style:--prop-ms="{durMs}ms"
  style:z-index={prop.zOrder}
>
  <SlideElementsLayer
    elements={prop.elements}
    revealStep={999}
    slideKey={`prop-${prop.id}`}
    animate={true}
    {snapshot}
    {nowMs}
    allowLiveCompositions={true}
  />
</div>

<style>
  .prop-layer-item {
    position: absolute;
    inset: 0;
    pointer-events: none;
  }

  .prop-entering-fade,
  .prop-entering-crossfade { animation: pFadeIn var(--prop-ms) ease both; }
  .prop-exiting-fade,
  .prop-exiting-crossfade { animation: pFadeOut var(--prop-ms) ease both; }

  .prop-entering-zoom { animation: pZoomIn var(--prop-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .prop-exiting-zoom { animation: pZoomOut var(--prop-ms) ease both; }

  .prop-entering-blurFade { animation: pBlurIn var(--prop-ms) ease both; }
  .prop-exiting-blurFade { animation: pBlurOut var(--prop-ms) ease both; }

  .prop-entering-push.prop-dir-left { animation: pPushInLeft var(--prop-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .prop-entering-push.prop-dir-right { animation: pPushInRight var(--prop-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .prop-entering-push.prop-dir-up { animation: pPushInUp var(--prop-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .prop-entering-push.prop-dir-down { animation: pPushInDown var(--prop-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }

  .prop-exiting-push.prop-dir-left { animation: pPushOutLeft var(--prop-ms) ease both; }
  .prop-exiting-push.prop-dir-right { animation: pPushOutRight var(--prop-ms) ease both; }
  .prop-exiting-push.prop-dir-up { animation: pPushOutUp var(--prop-ms) ease both; }
  .prop-exiting-push.prop-dir-down { animation: pPushOutDown var(--prop-ms) ease both; }

  .prop-entering-wipe,
  .prop-entering-door,
  .prop-entering-ripple { animation: pWipeIn var(--prop-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .prop-exiting-wipe,
  .prop-exiting-door,
  .prop-exiting-ripple { animation: pFadeOut var(--prop-ms) ease both; }

  @keyframes pFadeIn { from { opacity: 0; } to { opacity: 1; } }
  @keyframes pFadeOut { from { opacity: 1; } to { opacity: 0; } }
  @keyframes pZoomIn { from { opacity: 0; transform: scale(0.92); } to { opacity: 1; transform: scale(1); } }
  @keyframes pZoomOut { from { opacity: 1; transform: scale(1); } to { opacity: 0; transform: scale(0.92); } }
  @keyframes pBlurIn { from { opacity: 0; filter: blur(10px); } to { opacity: 1; filter: blur(0); } }
  @keyframes pBlurOut { from { opacity: 1; filter: blur(0); } to { opacity: 0; filter: blur(10px); } }
  @keyframes pPushInLeft { from { opacity: 0; transform: translateX(48px); } to { opacity: 1; transform: translateX(0); } }
  @keyframes pPushInRight { from { opacity: 0; transform: translateX(-48px); } to { opacity: 1; transform: translateX(0); } }
  @keyframes pPushInUp { from { opacity: 0; transform: translateY(38px); } to { opacity: 1; transform: translateY(0); } }
  @keyframes pPushInDown { from { opacity: 0; transform: translateY(-38px); } to { opacity: 1; transform: translateY(0); } }
  @keyframes pPushOutLeft { from { opacity: 1; transform: translateX(0); } to { opacity: 0; transform: translateX(-48px); } }
  @keyframes pPushOutRight { from { opacity: 1; transform: translateX(0); } to { opacity: 0; transform: translateX(48px); } }
  @keyframes pPushOutUp { from { opacity: 1; transform: translateY(0); } to { opacity: 0; transform: translateY(-38px); } }
  @keyframes pPushOutDown { from { opacity: 1; transform: translateY(0); } to { opacity: 0; transform: translateY(38px); } }
  @keyframes pWipeIn { from { clip-path: inset(0 100% 0 0); } to { clip-path: inset(0 0 0 0); } }
</style>
