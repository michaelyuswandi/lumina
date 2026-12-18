<script lang="ts">
  import { buildDepthShadows, gradientBackgroundCss, lineDelayMs, resolveGlowRgb, strokeCssValue, tiltTransformCss, type StaggerExitMode } from "../../lib/kineticStyle";
  import { buildMotionLines, isKineticLyricTx, type MotionLine } from "../../lib/motionLyrics";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type { SlideTransitionType, TextExitStyle } from "../../lib/types";
  import KineticEchoStack from "./KineticEchoStack.svelte";

  interface Props {
    slotId: number;
    lines: string[];
    transition: SlideTransitionType;
    style: ResolvedRenderStyle;
    kineticDur: number;
    enterDelayMs: number;
    animate: boolean;
    isExiting?: boolean;
    exitStyle?: TextExitStyle;
    exitMode?: StaggerExitMode;
    exitItemMs?: number;
    exitStepMs?: number;
  }

  let {
    slotId,
    lines,
    transition,
    style,
    kineticDur,
    enterDelayMs,
    animate,
    isExiting = false,
    exitStyle = "blurOut",
    exitMode = "block",
    exitItemMs = 320,
    exitStepMs = 52,
  }: Props = $props();

  let depthShadows = $derived(buildDepthShadows(style));
  let strokeCss = $derived(strokeCssValue(style));
  let tiltTransform = $derived(tiltTransformCss(style));
  let glowRgb = $derived(resolveGlowRgb(style));
  let isGradientSurface = $derived(
    style.renderMode !== "flat" && (style.textFinish === "gradient" || style.textFinish === "reflectiveGlass"),
  );
  let gradientBg = $derived(isGradientSurface ? gradientBackgroundCss(style) : undefined);

  function wordGlobalIndices(mLines: MotionLine[]): number[][] {
    let seq = 0;
    return mLines.map((ml) =>
      ml.words.map((w) => (/^\s+$/.test(w.text) ? -1 : seq++)),
    );
  }

  function lastWordIndex(indices: number[] | undefined): number {
    if (!indices) return 0;
    for (let i = indices.length - 1; i >= 0; i--) {
      if (indices[i] >= 0) return indices[i];
    }
    return 0;
  }
</script>

<div
  class="lyric-box"
  class:is-out={isExiting}
  class:lower-bar={style.lowerThirdBg}
  style:--glow-rgb={glowRgb}
  style:--light-track={style.uppercase ? "0.14em" : "0.04em"}
  style:--base-track={style.fontFamily === "classicSerif" ? (style.uppercase ? "0.085em" : "0.04em") : (style.uppercase ? "-0.01em" : "0.025em")}
  style:--item-out-ms="{exitItemMs}ms"
  style:font-family={style.fontCss}
  style:font-size="{style.fontSizePx}px"
  style:font-weight={style.fontWeight}
  style:line-height={style.lineHeight}
  style:text-transform={style.uppercase ? "uppercase" : "none"}
  style:text-align={style.horizontalAlign}
  style:transform={tiltTransform}
>
  {#if transition === "chorusEcho"}
    {@const fullText = lines.join("\n")}
    {@const echoRows = Math.max(1, lines.filter((l) => l.trim().length > 0).length)}
    <KineticEchoStack
      {fullText}
      rowCount={echoRows}
      textColor={style.textColor}
      {depthShadows}
      {strokeCss}
      {isExiting}
      {exitItemMs}
      {exitStepMs}
    />
  {:else if isKineticLyricTx(transition) || transition === "wordRise" || transition === "wordBlur"}
    {@const mLines = buildMotionLines(lines, transition, isExiting ? 0 : kineticDur, isExiting ? 0 : enterDelayMs)}
    {@const wIndices = isExiting && exitMode === "word" ? wordGlobalIndices(mLines) : []}
    {@const isWordTx = transition === "wordRise" || transition === "wordBlur"}
    {@const hasFramed = mLines.some((l) => l.frameMode !== "none")}
    {#each mLines as ml, idx (`${slotId}-${idx}`)}
      {@const lineAnimExit = isExiting && exitMode === "line"}
      {@const wordAnimExit = isExiting && exitMode === "word"}
      <div
        class="line-wrap ml-line h-{style.horizontalAlign} {lineAnimExit ? `out-item-${exitStyle}` : ''}"
        class:ml-light={isWordTx ? (mLines.length >= 2 && ml.frameMode === "none" && hasFramed) : ((transition === "kineticSplit" || transition === "accentFrame") && mLines.length >= 2 && !ml.isEmphasis)}
        class:ml-bold={isWordTx ? (ml.isEmphasis || ml.frameMode !== "none") : ml.isEmphasis}
        class:ml-frame={ml.frameMode === "sideRules"}
        class:ml-under={ml.frameMode === "underline"}
        class:ml-rule-out={wordAnimExit}
        style:color={style.textColor}
        style:text-shadow={isWordTx && isGradientSurface && !isExiting ? undefined : depthShadows}
        style:-webkit-text-stroke={isWordTx && isGradientSurface && !isExiting ? undefined : strokeCss}
        style:animation-delay={lineAnimExit ? `${idx * exitStepMs}ms` : undefined}
        style:--rule-out-delay={wordAnimExit ? `${lastWordIndex(wIndices[idx]) * exitStepMs}ms` : undefined}
      >
        {#if isExiting && exitMode === "word"}
          <span class="ml-line-inner">
            {#each ml.words as w, wi (wi)}
              {@const gIdx = wIndices[idx]?.[wi] ?? -1}
              {#if /^\s+$/.test(w.text)}
                <span class="ml-space">{w.text}</span>
              {:else}
                <span class="ml-word out-item-{exitStyle}" style:animation-delay="{gIdx * exitStepMs}ms">{w.text}</span>
              {/if}
            {/each}
          </span>
        {:else if isExiting}
          {ml.text || "\u00a0"}
        {:else if isWordTx}
          <span class="ml-line-inner">
            {#each ml.words as w, wi (wi)}
              {#if /^\s+$/.test(w.text)}
                <span class="ml-space">{w.text}</span>
              {:else}
                <span class="ml-word {animate ? `tx-${transition}` : ''}" style:animation-delay="{w.delayMs}ms">
                  {#if isGradientSurface}
                    <span class="word-stack">
                      <span class="line-back" style:color={style.textColor} style:text-shadow={depthShadows} style:-webkit-text-stroke={strokeCss}>{w.text}</span>
                      <span class="line-front" style:background-image={gradientBg} aria-hidden="true">{w.text}</span>
                    </span>
                  {:else}{w.text}{/if}
                </span>
              {/if}
            {/each}
          </span>
        {:else}
          <span class="ml-line-inner">
            {#each ml.words as w, wi (wi)}
              <span class="ml-word-grp">
                {#each w.chars as c, ci (ci)}
                  <span
                    class="ml-char"
                    class:ml-type={transition === "softTypewriter"}
                    class:no-anim={!animate}
                    style:animation-delay="{c.delayMs}ms"
                  >{c.ch}</span>
                {/each}
              </span>
            {/each}
          </span>
        {/if}
      </div>
    {/each}
  {:else}
    {@const wIndices = isExiting && exitMode === "word" ? wordGlobalIndices(buildMotionLines(lines, transition, 0, 0)) : []}
    {#each lines as line, idx (`${slotId}-${idx}`)}
      {@const lineAnimExit = isExiting && exitMode === "line"}
      {@const wordAnimExit = isExiting && exitMode === "word"}
      <div
        class="line-wrap {!isExiting && animate ? `tx-${transition}` : ''} {lineAnimExit ? `out-item-${exitStyle}` : ''}"
        style:animation-delay={lineAnimExit ? `${idx * exitStepMs}ms` : isExiting ? undefined : `${lineDelayMs(idx, transition, enterDelayMs, style.lineStaggerMs)}ms`}
      >
        {#if wordAnimExit}
          {@const tokens = (line || "\u00a0").split(/(\s+)/).filter((w) => w.length > 0)}
          <span class="ml-line-inner">
            {#each tokens as tok, ti (ti)}
              {@const gIdx = wIndices[idx]?.[ti] ?? -1}
              {#if /^\s+$/.test(tok)}
                <span class="ml-space">{tok}</span>
              {:else}
                <span class="ml-word out-item-{exitStyle}" style:color={style.textColor} style:text-shadow={depthShadows} style:-webkit-text-stroke={strokeCss} style:animation-delay="{gIdx * exitStepMs}ms">{tok}</span>
              {/if}
            {/each}
          </span>
        {:else}
          <span class="line-back" style:color={style.textColor} style:text-shadow={depthShadows} style:-webkit-text-stroke={strokeCss}>
            {line || "\u00a0"}
          </span>
          {#if isGradientSurface}
            <span class="line-front" style:background-image={gradientBg} aria-hidden="true">{line || "\u00a0"}</span>
          {/if}
        {/if}
      </div>
    {/each}
  {/if}
</div>

<style>
  .lyric-box { max-width: 100%; letter-spacing: var(--base-track, -0.01em); }
  .lyric-box.lower-bar { width: 100%; padding: 22px 38px; border-radius: 10px; background: rgba(10, 11, 15, 0.78); border: 1px solid rgba(255, 255, 255, 0.16); }
  .line-wrap { position: relative; display: block; paint-order: stroke fill; }
  .line-back { position: relative; z-index: 1; display: block; paint-order: stroke fill; }
  .word-stack { position: relative; display: inline-block; paint-order: stroke fill; }
  .line-front { position: absolute; inset: 0; z-index: 2; pointer-events: none; text-shadow: none; -webkit-text-stroke: 0px transparent; background-image: linear-gradient(176deg, #ffffff 18%, rgba(var(--glow-rgb, 191, 219, 254), 0.92) 88%); -webkit-background-clip: text; background-clip: text; -webkit-text-fill-color: transparent; }

  .is-out .ml-frame::before, .is-out .ml-frame::after, .is-out .ml-under::after { animation: none; }
  .is-out .ml-rule-out.ml-frame::before, .is-out .ml-rule-out.ml-frame::after, .is-out .ml-rule-out.ml-under::after {
    animation: kfRuleOut var(--item-out-ms, 320ms) cubic-bezier(0.4, 0, 0.2, 1) var(--rule-out-delay, 0ms) forwards;
  }

  .out-item-softFade { animation: kfOutSoft var(--item-out-ms, 320ms) ease-in-out forwards; }
  .out-item-blurOut { animation: kfOutBlur var(--item-out-ms, 320ms) cubic-bezier(0.45, 0, 0.55, 1) forwards; }
  .out-item-driftUp { animation: kfOutDriftUp var(--item-out-ms, 320ms) cubic-bezier(0.4, 0, 0.2, 1) forwards; }
  .out-item-driftDown { animation: kfOutDriftDn var(--item-out-ms, 320ms) cubic-bezier(0.4, 0, 0.2, 1) forwards; }
  .out-item-zoomOut { animation: kfOutZoom var(--item-out-ms, 320ms) cubic-bezier(0.4, 0, 0.2, 1) forwards; }

  @keyframes kfRuleOut { from { opacity: 0.92; transform: scaleX(1); } to { opacity: 0; transform: scaleX(0); } }
  @keyframes kfOutSoft { from { opacity: 1; } to { opacity: 0; } }
  @keyframes kfOutBlur { 0% { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); } 45% { opacity: 0.62; filter: blur(4px); } 100% { opacity: 0; filter: blur(14px); transform: translateY(-6px) scale(0.985); } }
  @keyframes kfOutDriftUp { from { opacity: 1; filter: blur(0); transform: translateY(0); } to { opacity: 0; filter: blur(8px); transform: translateY(-14px); } }
  @keyframes kfOutDriftDn { from { opacity: 1; filter: blur(0); transform: translateY(0); } to { opacity: 0; filter: blur(7px); transform: translateY(14px); } }
  @keyframes kfOutZoom { from { opacity: 1; filter: blur(0); transform: scale(1); } to { opacity: 0; filter: blur(8px); transform: scale(0.92); } }

  .tx-fade { animation: kfFade var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-blurRise { animation: kfBlurRise var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) both; }
  .tx-cinemaTracking { animation: kfCinemaTrack var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) both; }
  .tx-staggerLines { animation: kfStaggerLine var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-zoomDepth { animation: kfZoomDepth var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-slideUp { animation: kfSlideUp var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-sweepWipe { animation: kfSweepWipe var(--tx-ms) cubic-bezier(0.22, 1, 0.36, 1) both; }
  .tx-horizonSplit { animation: kfHorizonSplit var(--tx-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-cut { animation: none; }

  @keyframes kfFade { 0% { opacity: 0; } 35% { opacity: 0.9; } 100% { opacity: 1; } }
  @keyframes kfBlurRise { 0% { opacity: 0; filter: blur(12px); transform: translateY(16px) scale(0.975); } 60% { opacity: 0.84; filter: blur(2px); } 100% { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); } }
  @keyframes kfCinemaTrack { 0% { opacity: 0; letter-spacing: 0.14em; filter: blur(12px); transform: scale(1.03); } 58% { opacity: 0.82; filter: blur(2.5px); } 100% { opacity: 1; letter-spacing: var(--base-track, -0.01em); filter: blur(0); transform: scale(1); } }
  @keyframes kfStaggerLine { 0% { opacity: 0; filter: blur(5px); transform: translateY(20px); } 38% { opacity: 0.92; } 100% { opacity: 1; filter: blur(0); transform: translateY(0); } }
  @keyframes kfZoomDepth { 0% { opacity: 0; filter: blur(8px); transform: scale(1.08); } 35% { opacity: 0.92; } 100% { opacity: 1; filter: blur(0); transform: scale(1); } }
  @keyframes kfSlideUp { 0% { opacity: 0; transform: translateY(24px); } 35% { opacity: 0.92; } 100% { opacity: 1; transform: translateY(0); } }
  @keyframes kfSweepWipe { 0% { opacity: 0; clip-path: inset(0 100% 0 0); transform: translateX(-10px); } 30% { opacity: 1; } 100% { opacity: 1; clip-path: inset(0 0% 0 0); transform: translateX(0); } }
  @keyframes kfHorizonSplit { 0% { opacity: 0; clip-path: inset(50% 0 50% 0); letter-spacing: 0.08em; } 35% { opacity: 1; } 100% { opacity: 1; clip-path: inset(0 0 0 0); letter-spacing: -0.01em; } }

  .ml-line { display: flex; flex-wrap: wrap; justify-content: center; align-items: center; }
  .ml-line.h-left { justify-content: flex-start; } .ml-line.h-right { justify-content: flex-end; }
  .ml-line-inner { display: inline-flex; flex-wrap: wrap; justify-content: inherit; align-items: center; }
  .ml-light { font-weight: 300; font-size: 0.78em; letter-spacing: var(--light-track, 0.14em); opacity: 0.92; }
  .ml-bold { font-weight: 800; font-style: italic; font-size: 1.08em; letter-spacing: 0.02em; }
  .ml-frame::before, .ml-frame::after {
    content: "";
    display: inline-block;
    width: 1.15em;
    height: 2.5px;
    margin: 0 0.44em;
    border-radius: 2px;
    background: rgb(var(--glow-rgb, 255, 255, 255));
    box-shadow: 0 0 12px rgba(var(--glow-rgb, 255, 255, 255), 0.55), 0 2px 6px rgba(0, 0, 0, 0.75);
    opacity: 0.92;
    animation: kfRule calc(var(--k-ms) * 1.1) cubic-bezier(0.16, 1, 0.3, 1) calc(var(--in-delay, 0ms) + var(--k-ms) * 0.18) both;
  }
  .ml-under { flex-direction: column; }
  .ml-under::after {
    content: "";
    display: block;
    width: 2.6em;
    height: 3.5px;
    margin-top: 0.24em;
    border-radius: 2px;
    background: linear-gradient(90deg, transparent, rgb(var(--glow-rgb, 255, 255, 255)) 20%, rgb(var(--glow-rgb, 255, 255, 255)) 80%, transparent);
    box-shadow: 0 0 14px rgba(var(--glow-rgb, 255, 255, 255), 0.55), 0 2px 6px rgba(0, 0, 0, 0.75);
    opacity: 0.95;
    animation: kfRule calc(var(--k-ms) * 1.1) cubic-bezier(0.16, 1, 0.3, 1) calc(var(--in-delay, 0ms) + var(--k-ms) * 0.25) both;
  }
  .ml-word-grp { display: inline-flex; white-space: pre; }
  .ml-space { white-space: pre; }
  .ml-word { display: inline-block; will-change: transform, opacity; }
  .tx-wordRise { opacity: 0; animation: kfWordRise var(--k-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .tx-wordBlur { opacity: 0; animation: kfWordBlur var(--k-ms) cubic-bezier(0.45, 0, 0.55, 1) both; }
  .ml-char { display: inline-block; opacity: 0; will-change: transform, opacity; animation: kfCharIn var(--k-ms) cubic-bezier(0.16, 1, 0.3, 1) both; }
  .ml-char.ml-type { animation: kfTypeChar calc(var(--k-ms) * 0.65) cubic-bezier(0.22, 1, 0.36, 1) both; }
  .ml-char.no-anim { opacity: 1; animation: none; }

  @keyframes kfCharIn { 0% { opacity: 0; transform: translateY(0.42em) scale(0.82); filter: blur(5px); } 68% { opacity: 1; transform: translateY(-0.04em) scale(1.035); filter: blur(0); } 100% { opacity: 1; transform: translateY(0) scale(1); filter: blur(0); } }
  @keyframes kfTypeChar { 0% { opacity: 0; filter: blur(4px); transform: translateX(-0.08em); } 100% { opacity: 1; filter: blur(0); transform: translateX(0); } }
  @keyframes kfWordRise { 0% { opacity: 0; transform: translateY(0.45em); } 50% { opacity: 0.95; } 100% { opacity: 1; transform: translateY(0); } }
  @keyframes kfWordBlur { 0% { opacity: 0; filter: blur(16px); transform: translateY(22px) scale(0.96); } 55% { opacity: 0.62; filter: blur(4px); } 100% { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); } }
  @keyframes kfRule { from { transform: scaleX(0); opacity: 0; } to { transform: scaleX(1); opacity: 0.92; } }
</style>
