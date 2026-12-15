<script lang="ts">
  import { buildEchoChars } from "../../lib/motionLyrics";

  interface Props {
    fullText: string;
    rowCount: number;
    textColor: string;
    depthShadows: string;
    strokeCss: string;
    isExiting?: boolean;
    exitItemMs?: number;
    exitStepMs?: number;
  }

  let {
    fullText,
    rowCount,
    textColor,
    depthShadows,
    strokeCss,
    isExiting = false,
    exitItemMs = 340,
    exitStepMs = 75,
  }: Props = $props();

  const ECHO_LAYERS = [
    { cls: "echo-far-top", off: 1, stroked: true },
    { cls: "echo-top", off: 2, stroked: false },
    { cls: "echo-bot", off: 3, stroked: false },
    { cls: "echo-far-bot", off: 4, stroked: true },
  ] as const;
</script>

<div
  class="echo-stack"
  class:is-exiting={isExiting}
  style:--echo-color={textColor}
  style:--echo-lines={rowCount}
  style:--echo-out-ms="{exitItemMs}ms"
  style:--echo-out-step="{exitStepMs}ms"
>
  {#each ECHO_LAYERS as layer (layer.cls)}
    {@const eChars = buildEchoChars(fullText, layer.off)}
    <div
      class="echo-ghost {layer.cls}"
      style:color={layer.stroked ? "transparent" : textColor}
      aria-hidden="true"
    >
      {#each eChars as ec, ci (ci)}
        {#if ec.ch === "\n"}
          <br />
        {:else}
          <span
            class="echo-ch"
            style:animation-delay="{ec.delayMs}ms"
            style:animation-duration="{ec.durMs}ms"
          >{ec.ch}</span>
        {/if}
      {/each}
    </div>
  {/each}
  <div
    class="echo-main"
    style:color={textColor}
    style:text-shadow={depthShadows}
    style:-webkit-text-stroke={strokeCss}
  >{fullText}</div>
</div>

<style>
  .echo-stack { position: relative; display: flex; flex-direction: column; align-items: center; }
  .echo-main {
    position: relative;
    z-index: 3;
    font-size: 1.24em;
    font-weight: 800;
    letter-spacing: 0.08em;
    white-space: pre-line;
    animation: kfEchoCenter calc(var(--k-ms) * 1.35) cubic-bezier(0.16, 1, 0.3, 1) var(--in-delay, 0ms) both;
  }
  .echo-ghost {
    position: absolute;
    left: 50%;
    font-size: 1.24em;
    font-weight: 800;
    letter-spacing: 0.08em;
    transform: translateX(-50%);
    white-space: pre;
    pointer-events: none;
  }
  .echo-ch { display: inline-block; animation: kfEchoCharShimmer 2.4s ease-in-out infinite alternate; }
  .echo-top { top: calc(-0.96em * var(--echo-lines, 1)); z-index: 2; animation: kfEchoBloom 900ms cubic-bezier(0.16, 1, 0.3, 1) var(--in-delay, 0ms) both, kfEchoUp 3.2s ease-in-out 1050ms infinite alternate; }
  .echo-bot { bottom: calc(-0.96em * var(--echo-lines, 1)); z-index: 2; animation: kfEchoBloom 900ms cubic-bezier(0.16, 1, 0.3, 1) var(--in-delay, 0ms) both, kfEchoDn 3.2s ease-in-out 1050ms infinite alternate; }
  .echo-far-top { top: calc(-1.92em * var(--echo-lines, 1)); z-index: 1; -webkit-text-stroke: 1.35px var(--echo-color, #ffffff); animation: kfEchoBloomFar 1050ms cubic-bezier(0.16, 1, 0.3, 1) calc(var(--in-delay, 0ms) + 120ms) both, kfEchoFarUp 3.2s ease-in-out 1300ms infinite alternate; }
  .echo-far-bot { bottom: calc(-1.92em * var(--echo-lines, 1)); z-index: 1; -webkit-text-stroke: 1.35px var(--echo-color, #ffffff); animation: kfEchoBloomFar 1050ms cubic-bezier(0.16, 1, 0.3, 1) calc(var(--in-delay, 0ms) + 120ms) both, kfEchoFarDn 3.2s ease-in-out 1300ms infinite alternate; }

  .is-exiting .echo-ch { animation: none; opacity: 0.9; }
  .is-exiting .echo-far-top, .is-exiting .echo-far-bot { animation: kfEchoGhostOut var(--echo-out-ms, 340ms) cubic-bezier(0.4, 0, 0.2, 1) 0ms both; }
  .is-exiting .echo-top, .is-exiting .echo-bot { animation: kfEchoInnerOut var(--echo-out-ms, 340ms) cubic-bezier(0.4, 0, 0.2, 1) var(--echo-out-step, 75ms) both; }
  .is-exiting .echo-main { animation: kfEchoMainOut var(--echo-out-ms, 340ms) cubic-bezier(0.4, 0, 0.2, 1) calc(var(--echo-out-step, 75ms) * 2) both; }

  @keyframes kfEchoGhostOut { from { opacity: 0.16; filter: blur(0); } to { opacity: 0; filter: blur(6px); transform: translate(-50%, 0) scale(1.04); } }
  @keyframes kfEchoInnerOut { from { opacity: 0.28; filter: blur(0); } to { opacity: 0; filter: blur(7px); transform: translate(-50%, 0) scale(1.03); } }
  @keyframes kfEchoMainOut { from { opacity: 1; filter: blur(0); letter-spacing: 0.08em; } to { opacity: 0; filter: blur(9px); letter-spacing: 0.16em; transform: scale(0.97); } }

  @keyframes kfEchoCenter { from { opacity: 0; letter-spacing: 0.32em; transform: scale(0.88); filter: blur(8px); } to { opacity: 1; letter-spacing: 0.08em; transform: scale(1); filter: blur(0); } }
  @keyframes kfEchoBloom { from { opacity: 0; transform: translate(-50%, 0) scale(0.92); } to { opacity: 0.28; transform: translate(-50%, 0) scale(1); } }
  @keyframes kfEchoBloomFar { from { opacity: 0; transform: translate(-50%, 0) scale(0.88); } to { opacity: 0.18; transform: translate(-50%, 0) scale(1); } }
  @keyframes kfEchoCharShimmer { 0%, 100% { opacity: 0.25; } 45% { opacity: 1; } 75% { opacity: 0.65; } }
  @keyframes kfEchoUp { from { opacity: 0.12; transform: translate(-50%, 0.24em); } to { opacity: 0.34; transform: translate(-50%, -0.04em); } }
  @keyframes kfEchoDn { from { opacity: 0.12; transform: translate(-50%, -0.24em); } to { opacity: 0.34; transform: translate(-50%, 0.04em); } }
  @keyframes kfEchoFarUp { from { opacity: 0.05; transform: translate(-50%, 0.42em); } to { opacity: 0.26; transform: translate(-50%, -0.08em); } }
  @keyframes kfEchoFarDn { from { opacity: 0.05; transform: translate(-50%, -0.42em); } to { opacity: 0.26; transform: translate(-50%, 0.08em); } }
</style>
