<script lang="ts">
  import { untrack } from "svelte";
  import { fontStack } from "../../lib/ipc";
  import type { SlideElement } from "../../lib/types";

  interface Props {
    element: SlideElement;
    animate?: boolean;
  }

  let { element, animate = true }: Props = $props();

  let nowMs = $state(Date.now());
  let startedAtMs = $state(untrack(() => Date.now()));

  $effect(() => {
    if (!animate) return;
    startedAtMs = Date.now();
    nowMs = Date.now();
    const timerId = setInterval(() => {
      nowMs = Date.now();
    }, 250);
    return () => clearInterval(timerId);
  });

  function formatTimerText(el: SlideElement, currentMs: number, startMs: number, liveTick: boolean): string {
    const mode = el.timerMode ?? "countdown";
    const fmt = el.timerFormat ?? "mm:ss";
    if (mode === "clock") {
      const d = new Date(currentMs);
      const h24 = d.getHours();
      const m = String(d.getMinutes()).padStart(2, "0");
      const s = String(d.getSeconds()).padStart(2, "0");
      if (fmt === "clock12") {
        const ampm = h24 >= 12 ? "PM" : "AM";
        const h12 = h24 % 12 || 12;
        return `${h12}:${m} ${ampm}`;
      }
      return fmt === "hh:mm:ss" ? `${String(h24).padStart(2, "0")}:${m}:${s}` : `${String(h24).padStart(2, "0")}:${m}`;
    }

    let remSec = el.timerDurationSec ?? 300;
    if (mode === "targetTime" && el.timerTargetHhmm) {
      const [hh, mm] = el.timerTargetHhmm.split(":").map(Number);
      if (!Number.isNaN(hh) && !Number.isNaN(mm)) {
        const target = new Date(currentMs);
        target.setHours(hh, mm, 0, 0);
        remSec = Math.max(0, Math.floor((target.getTime() - currentMs) / 1000));
      }
    } else if (liveTick) {
      const elapsed = Math.floor((currentMs - startMs) / 1000);
      remSec = Math.max(0, remSec - elapsed);
    }

    if (remSec <= 0 && el.timerEndText?.trim()) return el.timerEndText;
    const hrs = Math.floor(remSec / 3600);
    const mins = Math.floor((remSec % 3600) / 60);
    const secs = remSec % 60;
    if (fmt === "hh:mm:ss" || hrs > 0) {
      return `${String(hrs).padStart(2, "0")}:${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
    }
    return `${String(mins).padStart(2, "0")}:${String(secs).padStart(2, "0")}`;
  }

  let display = $derived(formatTimerText(element, nowMs, startedAtMs, animate));
  let shadowCss = $derived(
    element.textShadowEnabled === false
      ? "none"
      : `0 4px ${element.textShadowBlur ?? 18}px ${element.textShadowColor ?? "rgba(0, 0, 0, 0.85)"}`,
  );
  let boxShadowCss = $derived(
    element.boxShadow === "soft"
      ? "0 6px 18px rgba(0,0,0,0.35)"
      : element.boxShadow === "medium"
        ? "0 12px 28px rgba(0,0,0,0.55)"
        : element.boxShadow === "dramatic"
          ? "0 20px 48px rgba(0,0,0,0.78)"
          : undefined,
  );
</script>

<div
  class="timer-box tabular"
  style:font-family={fontStack(element.fontFamily)}
  style:font-size="{element.fontSizePx}px"
  style:font-weight={element.fontWeight}
  style:color={element.color}
  style:text-align={element.align}
  style:background={element.fillGradient ?? element.bgColor ?? "transparent"}
  style:backdrop-filter={element.backdropBlurPx ? `blur(${element.backdropBlurPx}px)` : undefined}
  style:box-shadow={boxShadowCss}
  style:border-radius="{element.borderRadiusPx ?? 10}px"
  style:padding="{element.paddingPx ?? 12}px"
  style:text-shadow={shadowCss}
  style:-webkit-text-stroke={element.textOutlinePx ? `${element.textOutlinePx}px ${element.textOutlineColor ?? "#000000"}` : undefined}
>
  {display}
</div>

<style>
  .timer-box {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    line-height: 1.05;
    overflow: hidden;
    paint-order: stroke fill;
  }
</style>
