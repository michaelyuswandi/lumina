<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { computeStaggeredExitPlan, mapSongChangeExit, resolveGlowRgb, type StaggerExitMode } from "../../lib/kineticStyle";
  import { isKineticLyricTx, resolveEffectiveKineticTx } from "../../lib/motionLyrics";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type { SlideTransitionType, TextExitStyle, TransitionSpec } from "../../lib/types";
  import KineticSlotContent from "./KineticSlotContent.svelte";

  interface Props {
    style: ResolvedRenderStyle;
    text: string;
    slideKey?: string;
    slideLabel?: string;
    groupLabel?: string;
    itemId?: string;
    songChangeSpec?: TransitionSpec | null;
    songChangeGapMs?: number;
    animate?: boolean;
  }

  interface RenderSlot {
    id: number;
    lines: string[];
    transition: SlideTransitionType;
    exitStyle: TextExitStyle;
    exitMs: number;
    exitMode: StaggerExitMode;
    exitItemMs: number;
    exitStepMs: number;
    styleSnap: ResolvedRenderStyle;
  }

  let {
    style,
    text,
    slideKey = "",
    slideLabel = "",
    groupLabel = "",
    itemId = "",
    songChangeSpec = null,
    songChangeGapMs = 180,
    animate = true,
  }: Props = $props();

  let seq = 1;
  let effectiveTx = $derived(resolveEffectiveKineticTx(style.transitionType, slideLabel, groupLabel, text));
  let active = $state<RenderSlot>({
    id: 1,
    lines: untrack(() => (text.trim().length > 0 ? text.split("\n") : [])),
    transition: untrack(() => resolveEffectiveKineticTx(style.transitionType, slideLabel, groupLabel, text)),
    exitStyle: untrack(() => style.exitStyle ?? "softFade"),
    exitMs: untrack(() => style.exitMs ?? 320),
    exitMode: "block",
    exitItemMs: 320,
    exitStepMs: 0,
    styleSnap: untrack(() => ({ ...style })),
  });
  let exiting = $state<RenderSlot | null>(null);
  let enterDelayMs = $state(0);
  let exitTimer: ReturnType<typeof setTimeout> | null = null;
  let lastTrigger = untrack(() => `${itemId}|${slideKey}|${text}|${effectiveTx}`);
  let lastItemId = untrack(() => itemId);
  let lastSwitchAt = 0;

  $effect(() => {
    const nextText = text;
    const tx = effectiveTx;
    const curItemId = itemId;
    const trigger = `${curItemId}|${slideKey}|${nextText}|${tx}`;
    if (trigger === untrack(() => lastTrigger)) {
      active = { ...untrack(() => active), styleSnap: { ...style } };
      return;
    }
    const prevItemId = untrack(() => lastItemId);
    lastTrigger = trigger;
    lastItemId = curItemId;

    const now = performance.now();
    const rapidTap = lastSwitchAt > 0 && now - lastSwitchAt < 420;
    lastSwitchAt = now;

    if (exitTimer) { clearTimeout(exitTimer); exitTimer = null; }
    const prev = untrack(() => active);
    const hasPrevText = prev.lines.some((l) => l.trim().length > 0);
    const isClear = nextText.trim().length === 0;
    const isSongChange = Boolean(curItemId && prevItemId && curItemId !== prevItemId);

    if (animate && hasPrevText) {
      let chosenExitStyle: TextExitStyle;
      let baseOutMs: number;
      if (isSongChange || isClear) {
        chosenExitStyle = mapSongChangeExit(songChangeSpec, prev.styleSnap.exitStyle ?? "softFade");
        baseOutMs = chosenExitStyle === "cut" ? 0 : Math.max(200, songChangeSpec?.durationMs ?? 800);
      } else {
        chosenExitStyle = tx === "cut" ? "cut" : (prev.styleSnap.exitStyle ?? style.exitStyle ?? "softFade");
        baseOutMs = chosenExitStyle === "cut" ? 0 : Math.max(120, prev.styleSnap.exitMs || style.exitMs || 320);
      }

      if (chosenExitStyle !== "cut" && baseOutMs > 0) {
        const isKineticPrev = isKineticLyricTx(prev.transition) || prev.styleSnap.renderMode !== "flat";
        const plan = isClear || isSongChange
          ? { mode: "block" as const, itemDurMs: baseOutMs, stepMs: 0, totalMs: baseOutMs, enterDelayMs: isClear ? 0 : Math.round(baseOutMs * 0.55) + Math.max(0, songChangeGapMs ?? 180) }
          : computeStaggeredExitPlan(prev.lines, prev.transition, isKineticPrev, baseOutMs, rapidTap);

        exiting = {
          ...prev,
          exitStyle: chosenExitStyle,
          exitMs: plan.totalMs,
          exitMode: plan.mode,
          exitItemMs: plan.itemDurMs,
          exitStepMs: plan.stepMs,
        };
        enterDelayMs = plan.enterDelayMs;
        exitTimer = setTimeout(() => { exiting = null; exitTimer = null; }, plan.totalMs + 60);
      } else {
        exiting = null;
        enterDelayMs = 0;
      }
    } else {
      exiting = null;
      enterDelayMs = 0;
    }

    seq += 1;
    active = {
      id: seq,
      lines: isClear ? [] : nextText.split("\n"),
      transition: tx,
      exitStyle: style.exitStyle ?? "softFade",
      exitMs: style.exitMs ?? 320,
      exitMode: "block",
      exitItemMs: style.exitMs ?? 320,
      exitStepMs: 0,
      styleSnap: { ...style },
    };
  });

  onDestroy(() => { if (exitTimer) clearTimeout(exitTimer); });

  let txDur = $derived(Math.max(120, style.transitionMs || 380));
  let kineticDur = $derived(isKineticLyricTx(active.transition) ? Math.max(540, txDur) : txDur);
  let hasActiveText = $derived(active.lines.some((l) => l.trim().length > 0));
  let auraRgb = $derived(resolveGlowRgb(style));
</script>

{#if style.renderMode !== "flat" && style.glowStrength > 0.15 && hasActiveText}
  {#key active.id}
    <div
      class="aura-halo v-{style.textAlign}"
      style:--aura-rgb={auraRgb}
      style:opacity={Math.min(0.62, style.glowStrength * 0.52)}
      style:--tx-ms="{txDur}ms"
      style:animation-delay="{enterDelayMs}ms"
    ></div>
  {/key}
{/if}

<div
  class="stage-overlap"
  style:--tx-ms="{txDur}ms"
  style:--k-ms="{kineticDur}ms"
  style:--in-delay="{enterDelayMs}ms"
  style:mix-blend-mode={style.blendMode !== "normal" ? style.blendMode : undefined}
>
  {#if exiting}
    {#key `out-${exiting.id}`}
      {@const es = exiting.styleSnap}
      {@const useContainerExit = exiting.exitMode === "block"}
      <div
        class="text-layer {useContainerExit ? `exit-${exiting.exitStyle}` : ''} v-{es.textAlign} h-{es.horizontalAlign}"
        style:--exit-ms="{exiting.exitMs}ms"
        style:padding="{es.safeMarginPct}%"
      >
        <KineticSlotContent
          slotId={exiting.id}
          lines={exiting.lines}
          transition={exiting.transition}
          style={es}
          {kineticDur}
          enterDelayMs={0}
          animate={false}
          isExiting={true}
          exitStyle={exiting.exitStyle}
          exitMode={exiting.exitMode}
          exitItemMs={exiting.exitItemMs}
          exitStepMs={exiting.exitStepMs}
        />
      </div>
    {/key}
  {/if}

  {#if hasActiveText}
    {#key `in-${active.id}`}
      <div class="text-layer v-{style.textAlign} h-{style.horizontalAlign}" style:padding="{style.safeMarginPct}%">
        <div
          class="idle-wrap"
          class:idle-breathe={animate && style.idleMotion === "breathe"}
          class:idle-float={animate && style.idleMotion === "float"}
        >
          <KineticSlotContent
            slotId={active.id}
            lines={active.lines}
            transition={active.transition}
            {style}
            {kineticDur}
            {enterDelayMs}
            {animate}
          />
        </div>
      </div>
    {/key}
  {/if}
</div>

<style>
  .stage-overlap { position: absolute; inset: 0; pointer-events: none; z-index: 5; }
  .text-layer { position: absolute; inset: 0; display: flex; flex-direction: column; }
  .idle-wrap { max-width: 100%; width: 100%; display: flex; flex-direction: column; align-items: inherit; }
  .idle-breathe { animation: kfIdleBreathe 6.5s ease-in-out infinite alternate; }
  .idle-float { animation: kfIdleFloat 7.2s ease-in-out infinite alternate; }
  .v-center { justify-content: center; } .v-top { justify-content: flex-start; } .v-lower { justify-content: flex-end; }
  .h-left { align-items: flex-start; } .h-center { align-items: center; } .h-right { align-items: flex-end; }

  .exit-softFade { animation: kfExitSoftFade var(--exit-ms) cubic-bezier(0.32, 0, 0.68, 1) forwards; }
  .exit-blurOut { animation: kfExitBlurOut var(--exit-ms) cubic-bezier(0.32, 0, 0.72, 1) forwards; }
  .exit-driftUp { animation: kfExitDriftUp var(--exit-ms) cubic-bezier(0.32, 0, 0.72, 1) forwards; }
  .exit-driftDown { animation: kfExitDriftDown var(--exit-ms) cubic-bezier(0.32, 0, 0.72, 1) forwards; }
  .exit-zoomOut { animation: kfExitZoomOut var(--exit-ms) cubic-bezier(0.32, 0, 0.72, 1) forwards; }
  .exit-cut { animation: none; opacity: 0; }

  @keyframes kfExitSoftFade { from { opacity: 1; } to { opacity: 0; } }
  @keyframes kfExitBlurOut { from { opacity: 1; filter: blur(0); } to { opacity: 0; filter: blur(11px); } }
  @keyframes kfExitDriftUp { from { opacity: 1; filter: blur(0); transform: translateY(0) scale(1); } to { opacity: 0; filter: blur(9px); transform: translateY(-14px) scale(0.96); } }
  @keyframes kfExitDriftDn { from { opacity: 1; filter: blur(0); transform: translateY(0); } to { opacity: 0; filter: blur(7px); transform: translateY(16px); } }
  @keyframes kfExitZoomOut { from { opacity: 1; filter: blur(0); transform: scale(1); } to { opacity: 0; filter: blur(8px); transform: scale(0.9); } }

  @keyframes kfIdleBreathe { from { transform: scale(1); } to { transform: scale(1.022); } }
  @keyframes kfIdleFloat { from { transform: translateY(0px); } to { transform: translateY(-7px); } }

  .aura-halo {
    position: absolute;
    left: 14%;
    right: 14%;
    height: 42%;
    top: 29%;
    pointer-events: none;
    background: radial-gradient(ellipse at center, rgba(var(--aura-rgb, 147, 197, 253), 0.24) 0%, transparent 70%);
    animation: auraCue var(--tx-ms) ease-out both;
  }
  .aura-halo.v-top { top: 4%; } .aura-halo.v-lower { top: auto; bottom: 4%; }
  @keyframes auraCue { 0% { transform: scale(0.82); opacity: 0; } 40% { opacity: 0.9; } 100% { transform: scale(1); } }
</style>
