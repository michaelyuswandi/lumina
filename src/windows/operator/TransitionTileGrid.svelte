<script lang="ts">
  import { TRANSITION_OPTIONS, directionVector, wipeClipFrom } from "../../lib/transitions";
  import type { MotionTransitionKind, TransitionDirection } from "../../lib/types";

  interface Props {
    selectedKind: MotionTransitionKind;
    direction: TransitionDirection;
    onPick: (kind: MotionTransitionKind) => void;
  }

  let { selectedKind, direction, onPick }: Props = $props();
  let hoveredKind = $state<MotionTransitionKind | null>(null);
</script>

<div class="tx-grid">
  {#each TRANSITION_OPTIONS as opt (opt.kind)}
    {@const isSel = selectedKind === opt.kind}
    {@const animOn = isSel || hoveredKind === opt.kind}
    {@const vec = directionVector(direction)}
    {@const clip = wipeClipFrom(direction)}
    <button
      type="button"
      class="tx-tile"
      class:selected={isSel}
      onmouseenter={() => (hoveredKind = opt.kind)}
      onmouseleave={() => { if (hoveredKind === opt.kind) hoveredKind = null; }}
      onclick={() => onPick(opt.kind)}
    >
      <div class="tile-stage">
        <span class="card-now">Now</span>
        <span
          class="card-next"
          class:animating={animOn}
          data-kind={opt.kind}
          style:--vx="{vec.x}%"
          style:--vy="{vec.y}%"
          style:--wclip={clip}
        >Next</span>
      </div>
      <span class="tile-name">{opt.label}</span>
    </button>
  {/each}
</div>

<style>
  .tx-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; padding: 12px 14px; }
  .tx-tile { display: flex; flex-direction: column; gap: 5px; padding: 6px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); cursor: pointer; text-align: left; }
  .tx-tile:hover { border-color: var(--border-strong); background: var(--bg-row-hover); }
  .tx-tile.selected { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .tile-stage { position: relative; height: 42px; border-radius: 4px; overflow: hidden; background: #101218; border: 1px solid var(--border-hairline); font-size: 10px; font-weight: 600; }
  .card-now, .card-next { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; }
  .card-now { background: #1c2230; color: #94a3b8; }
  .card-next { background: #1d4ed8; color: #fff; opacity: 0.92; }
  .card-next.animating[data-kind="fade"], .card-next.animating[data-kind="crossfade"] { animation: pvFade 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="zoom"] { animation: pvZoom 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="push"] { animation: pvPush 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="wipe"] { animation: pvWipe 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="door"] { animation: pvDoor 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="blurFade"] { animation: pvBlur 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="ripple"] { animation: pvRipple 1.1s ease infinite alternate; }
  .tile-name { font-size: 11px; font-weight: 500; color: var(--text-primary); }

  @keyframes pvFade { from { opacity: 0; } to { opacity: 1; } }
  @keyframes pvZoom { from { opacity: 0; transform: scale(1.22); } to { opacity: 1; transform: scale(1); } }
  @keyframes pvPush { from { transform: translate(var(--vx), var(--vy)); } to { transform: translate(0, 0); } }
  @keyframes pvWipe { from { clip-path: var(--wclip); } to { clip-path: inset(0 0 0 0); } }
  @keyframes pvDoor { from { opacity: 0.2; transform: scaleX(0.1); } to { opacity: 1; transform: scaleX(1); } }
  @keyframes pvBlur { from { opacity: 0; filter: blur(6px); } to { opacity: 1; filter: blur(0); } }
  @keyframes pvRipple { from { clip-path: circle(0% at 50% 50%); } to { clip-path: circle(85% at 50% 50%); } }
</style>
