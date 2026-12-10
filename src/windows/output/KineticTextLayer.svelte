<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { buildMotionLines, isKineticLyricTx } from "../../lib/motionLyrics";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type { SlideTransitionType } from "../../lib/types";

  interface Props {
    style: ResolvedRenderStyle;
    text: string;
  }

  interface RenderSlot {
    id: number;
    lines: string[];
    transition: SlideTransitionType;
  }

  let { style, text }: Props = $props();
  let seq = 1;
  let active = $state<RenderSlot>({
    id: 1,
    lines: untrack(() => text.split("\n")),
    transition: untrack(() => style.transitionType),
  });
  let exiting = $state<RenderSlot | null>(null);
  let exitTimer: ReturnType<typeof setTimeout> | null = null;
  let lastText = untrack(() => text);

  $effect(() => {
    const nextText = text;
    const tx = style.transitionType;
    if (nextText === untrack(() => lastText)) return;
    lastText = nextText;

    if (exitTimer) {
      clearTimeout(exitTimer);
      exitTimer = null;
    }
    const prev = untrack(() => active);
    if (tx !== "cut" && prev.lines.some((l) => l.trim().length > 0)) {
      exiting = prev;
      const dur = Math.max(140, Math.round((style.transitionMs || 380) * 0.72));
      exitTimer = setTimeout(() => {
        exiting = null;
        exitTimer = null;
      }, dur);
    } else {
      exiting = null;
    }
    seq += 1;
    active = { id: seq, lines: nextText.split("\n"), transition: tx };
  });

  onDestroy(() => {
    if (exitTimer) clearTimeout(exitTimer);
  });

  let depthShadows = $derived.by(() => {
    const layers: string[] = [];
    if (style.textFinish === "depth3d" || style.textFinish === "reflectiveGlass") {
      const steps = Math.max(2, Math.min(8, Math.round(style.depth3dPx / 2.2)));
      for (let i = 1; i <= steps; i++) {
        const shade = Math.max(10, 44 - i * 4);
        layers.push(`${(i * 1.1).toFixed(1)}px ${(i * 1.3).toFixed(1)}px 0px rgb(${shade}, ${shade + 5}, ${shade + 14})`);
      }
    }
    if (style.textFinish === "glow" || style.glowStrength > 0.12) {
      const blur = Math.round(14 + style.glowStrength * 28);
      layers.push(`0 0 ${blur}px rgba(147, 197, 253, ${(style.glowStrength * 0.68).toFixed(2)})`);
    }
    layers.push(`0 4px 20px rgba(0, 0, 0, ${style.shadowStrength})`);
    return layers.join(", ");
  });

  let tiltTransform = $derived(
    style.perspectiveTilt > 0.02
      ? `perspective(950px) rotateX(${(style.perspectiveTilt * 3.2).toFixed(2)}deg)`
      : undefined,
  );
  let strokeCss = $derived(
    style.outlinePx > 0 ? `${style.outlinePx}px ${style.outlineColor}` : "0px transparent",
  );
  let isGradientSurface = $derived(
    style.textFinish === "gradient" || style.textFinish === "reflectiveGlass",
  );
  let txDur = $derived(Math.max(120, style.transitionMs || 380));
  let exitDur = $derived(Math.max(110, Math.round(txDur * 0.65)));

  function lineDelayMs(idx: number, tx: SlideTransitionType): number {
    if (tx === "cut") return 0;
    const step = tx === "staggerLines" ? Math.max(45, style.lineStaggerMs || 50) : Math.min(40, style.lineStaggerMs || 0);
    return Math.min(200, idx * step);
  }
</script>

{#if style.glowStrength > 0.15}
  {#key active.id}
    <div
      class="aura-halo v-{style.textAlign}"
      style:opacity={Math.min(0.65, style.glowStrength * 0.55)}
      style:--tx-ms="{txDur}ms"
    ></div>
  {/key}
{/if}

<div
  class="stage-overlap"
  style:--tx-ms="{txDur}ms"
  style:--exit-ms="{exitDur}ms"
  style:mix-blend-mode={style.blendMode !== "normal" ? style.blendMode : undefined}
>
  {#if exiting}
    {#key `out-${exiting.id}`}
      <div class="text-layer is-out v-{style.textAlign} h-{style.horizontalAlign}" style:padding="{style.safeMarginPct}%">
        <div
          class="lyric-box"
          class:lower-bar={style.lowerThirdBg}
          style:font-family={style.fontCss}
          style:font-size="{style.fontSizePx}px"
          style:font-weight={style.fontWeight}
          style:color={style.textColor}
          style:line-height={style.lineHeight}
          style:text-transform={style.uppercase ? "uppercase" : "none"}
          style:text-align={style.horizontalAlign}
          style:text-shadow={depthShadows}
          style:transform={tiltTransform}
        >
          {exiting.lines.join("\n")}
        </div>
      </div>
    {/key}
  {/if}

  {#key `in-${active.id}`}
    <div class="text-layer v-{style.textAlign} h-{style.horizontalAlign}" style:padding="{style.safeMarginPct}%">
      <div
        class="lyric-box"
        class:lower-bar={style.lowerThirdBg}
        style:font-family={style.fontCss}
        style:font-size="{style.fontSizePx}px"
        style:font-weight={style.fontWeight}
        style:line-height={style.lineHeight}
        style:text-transform={style.uppercase ? "uppercase" : "none"}
        style:text-align={style.horizontalAlign}
        style:transform={tiltTransform}
      >
        {#if active.transition === "chorusEcho"}
          {@const fullText = active.lines.join("\n")}
          <div class="echo-stack">
            <div class="echo-ghost echo-top" style:color={style.textColor} aria-hidden="true">{fullText}</div>
            <div class="echo-main" style:color={style.textColor} style:text-shadow={depthShadows} style:-webkit-text-stroke={strokeCss}>{fullText}</div>
            <div class="echo-ghost echo-bot" style:color={style.textColor} aria-hidden="true">{fullText}</div>
          </div>
        {:else if isKineticLyricTx(active.transition)}
          {@const mLines = buildMotionLines(active.lines, active.transition, txDur)}
          {#each mLines as ml, idx (`${active.id}-${idx}`)}
            <div
              class="line-wrap ml-line"
              class:ml-light={(active.transition === "kineticSplit" || active.transition === "accentFrame") && mLines.length >= 2 && !ml.isEmphasis}
              class:ml-bold={ml.isEmphasis}
              class:ml-frame={active.transition === "accentFrame" && idx === 0}
              style:color={style.textColor}
              style:text-shadow={depthShadows}
              style:-webkit-text-stroke={strokeCss}
            >
              {#each ml.words as w, wi (wi)}
                <span class="ml-word-grp">
                  {#each w.chars as c, ci (ci)}
                    <span class="ml-char" style:animation-delay="{c.delayMs}ms">{c.ch}</span>
                  {/each}
                </span>
              {/each}
            </div>
          {/each}
        {:else}
          {#each active.lines as line, idx (`${active.id}-${idx}`)}
            <div class="line-wrap tx-{active.transition}" style:animation-delay="{lineDelayMs(idx, active.transition)}ms">
              <span class="line-back" style:color={style.textColor} style:text-shadow={depthShadows} style:-webkit-text-stroke={strokeCss}>
                {line || "\u00a0"}
              </span>
              {#if isGradientSurface}
                <span class="line-front" aria-hidden="true">{line || "\u00a0"}</span>
              {/if}
            </div>
          {/each}
        {/if}
      </div>
    </div>
  {/key}
</div>

<style>
  .stage-overlap { position: absolute; inset: 0; pointer-events: none; }
  .text-layer { position: absolute; inset: 0; display: flex; flex-direction: column; }
  .v-center { justify-content: center; }
  .v-top { justify-content: flex-start; }
  .v-lower { justify-content: flex-end; }
  .h-left { align-items: flex-start; }
  .h-center { align-items: center; }
  .h-right { align-items: flex-end; }
  .lyric-box { max-width: 100%; letter-spacing: -0.01em; }
  .lyric-box.lower-bar {
    width: 100%; padding: 22px 38px; border-radius: 10px;
    background: rgba(10, 11, 15, 0.78); border: 1px solid rgba(255, 255, 255, 0.16);
  }
  .line-wrap { position: relative; display: block; paint-order: stroke fill; }
  .line-back { display: block; }
  .line-front {
    position: absolute; inset: 0; pointer-events: none;
    background-image: linear-gradient(176deg, #ffffff 18%, rgba(191, 219, 254, 0.92) 88%);
    -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent;
  }

  .is-out { animation: kfExit var(--exit-ms) cubic-bezier(0.4, 0, 0.8, 1) forwards; }
  .tx-fade { animation: kfFade var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-blurRise { animation: kfBlurRise var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-cinemaTracking { animation: kfCinemaTrack var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-staggerLines { animation: kfStaggerLine var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-zoomDepth { animation: kfZoomDepth var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-slideUp { animation: kfSlideUp var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-sweepWipe { animation: kfSweepWipe var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) both; }
  .tx-cut { animation: none; }

  @keyframes kfExit {
    from { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); }
    to { opacity: 0; filter: blur(7px); transform: translateY(-10px) scale(0.96); }
  }
  @keyframes kfFade { 0% { opacity: 0; } 35% { opacity: 0.9; } 100% { opacity: 1; } }
  @keyframes kfBlurRise {
    0% { opacity: 0; filter: blur(9px); transform: translateY(16px) scale(0.975); }
    35% { opacity: 0.9; }
    100% { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); }
  }
  @keyframes kfCinemaTrack {
    0% { opacity: 0; letter-spacing: 0.14em; filter: blur(8px); transform: scale(1.03); }
    32% { opacity: 0.92; }
    100% { opacity: 1; letter-spacing: -0.01em; filter: blur(0); transform: scale(1); }
  }
  @keyframes kfStaggerLine {
    0% { opacity: 0; filter: blur(5px); transform: translateY(20px); }
    38% { opacity: 0.92; }
    100% { opacity: 1; filter: blur(0); transform: translateY(0); }
  }
  @keyframes kfZoomDepth {
    0% { opacity: 0; filter: blur(8px); transform: scale(1.08); }
    35% { opacity: 0.92; }
    100% { opacity: 1; filter: blur(0); transform: scale(1); }
  }
  @keyframes kfSlideUp {
    0% { opacity: 0; transform: translateY(24px); }
    35% { opacity: 0.92; }
    100% { opacity: 1; transform: translateY(0); }
  }
  @keyframes kfSweepWipe {
    0% { opacity: 0; clip-path: inset(0 100% 0 0); transform: translateX(-10px); }
    30% { opacity: 1; }
    100% { opacity: 1; clip-path: inset(0 0% 0 0); transform: translateX(0); }
  }

  .aura-halo {
    position: absolute; left: 14%; right: 14%; height: 42%; top: 29%; pointer-events: none;
    background: radial-gradient(ellipse at center, rgba(147, 197, 253, 0.24) 0%, transparent 70%);
    animation: auraCue var(--tx-ms) ease-out both;
  }
  .aura-halo.v-top { top: 4%; }
  .aura-halo.v-lower { top: auto; bottom: 4%; }
  @keyframes auraCue {
    0% { transform: scale(0.82); opacity: 0.9; }
    100% { transform: scale(1); }
  }
  .ml-line { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; }
  .ml-light { font-weight: 400; letter-spacing: 0.04em; opacity: 0.94; }
  .ml-bold { font-weight: 800; letter-spacing: 0.015em; }
  .ml-frame::before, .ml-frame::after {
    content: ""; display: inline-block; width: 0.9em; height: 2px; margin: 0 0.35em;
    background: currentColor; opacity: 0.85; animation: kfRule var(--tx-ms) ease-out both;
  }
  .ml-word-grp { display: inline-flex; white-space: pre; }
  .ml-char {
    display: inline-block; opacity: 0; will-change: transform, opacity, filter;
    animation: kfCharIn var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) both;
  }
  .echo-stack { position: relative; display: flex; flex-direction: column; align-items: center; }
  .echo-main { position: relative; z-index: 2; white-space: pre-line; animation: kfEchoCenter 820ms ease-out both; }
  .echo-ghost { position: absolute; left: 50%; transform: translateX(-50%); white-space: pre-line; pointer-events: none; z-index: 1; }
  .echo-top { top: -0.98em; animation: kfEchoUp 3.2s ease-in-out infinite alternate; }
  .echo-bot { bottom: -0.98em; animation: kfEchoDn 3.2s ease-in-out infinite alternate; }
  @keyframes kfCharIn {
    from { opacity: 0; transform: translateY(0.22em) scale(1.12); filter: blur(6px); }
    to { opacity: 1; transform: translateY(0) scale(1); filter: blur(0); }
  }
  @keyframes kfRule {
    from { transform: scaleX(0); opacity: 0; }
    to { transform: scaleX(1); opacity: 0.85; }
  }
  @keyframes kfEchoCenter {
    from { opacity: 0; letter-spacing: 0.14em; transform: scale(0.95); }
    to { opacity: 1; letter-spacing: 0.03em; transform: scale(1); }
  }
  @keyframes kfEchoUp {
    from { opacity: 0.08; transform: translate(-50%, 0.22em); }
    to { opacity: 0.28; transform: translate(-50%, -0.05em); }
  }
  @keyframes kfEchoDn {
    from { opacity: 0.08; transform: translate(-50%, -0.22em); }
    to { opacity: 0.28; transform: translate(-50%, 0.05em); }
  }
</style>
