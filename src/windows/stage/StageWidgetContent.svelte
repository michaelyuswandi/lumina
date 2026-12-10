<script lang="ts">
  import { resolveScheduleItem, stripSectionTag } from "../../lib/style";
  import type { OutputScreen, ProjectionSnapshot, StageWidget } from "../../lib/types";

  interface Props {
    widget: StageWidget;
    snapshot: ProjectionSnapshot;
    screen: OutputScreen;
    nowMs: number;
    sampleMode?: boolean;
  }

  let { widget, snapshot, screen, nowMs, sampleMode = false }: Props = $props();

  function hexToRgba(hex: string, alpha: number): string {
    const clean = hex.replace("#", "").trim();
    const full = clean.length === 3 ? clean.split("").map((c) => c + c).join("") : clean;
    if (!/^[0-9a-fA-F]{6}$/.test(full)) return `rgba(14, 16, 21, ${alpha})`;
    const r = parseInt(full.slice(0, 2), 16);
    const g = parseInt(full.slice(2, 4), 16);
    const b = parseInt(full.slice(4, 6), 16);
    return `rgba(${r}, ${g}, ${b}, ${alpha})`;
  }

  let bodyEl = $state<HTMLDivElement | null>(null);
  let fittedPx = $state(48);

  let liveItem = $derived(snapshot.live.item);
  let liveIdx = $derived(snapshot.live.slideIndex);
  let currentSlide = $derived(liveItem?.slides[liveIdx] ?? null);
  let scale = $derived((screen.fontScalePct || 100) / 100);
  let fontPx = $derived(Math.max(10, Math.round(widget.fontSizePx * scale)));
  let stageCtrl = $derived(snapshot.stageControl);
  let currentText = $derived(
    currentSlide
      ? stripSectionTag(currentSlide.lines)
      : sampleMode
        ? "Kau Tuhan yang setia\nMenopang hidupku s'lamanya"
        : "Waiting for Go Live…",
  );

  let nextInfo = $derived.by(() => {
    if (!liveItem) {
      return sampleMode
        ? { tag: "C", text: "Sungguh besar setia-Mu\nNyata di sepanjang hidupku" }
        : { tag: "—", text: "No upcoming slide" };
    }
    const nxt = liveItem.slides[liveIdx + 1];
    if (nxt) return { tag: nxt.label, text: stripSectionTag(nxt.lines) };
    const idx = snapshot.schedule.findIndex((e) => e.itemId === liveItem.id);
    if (idx >= 0 && idx + 1 < snapshot.schedule.length) {
      const ni = resolveScheduleItem(snapshot, snapshot.schedule[idx + 1]);
      if (ni?.slides[0]) return { tag: `NEXT • ${ni.title}`, text: stripSectionTag(ni.slides[0].lines) };
    }
    return { tag: "END", text: "Last slide of active item" };
  });

  function fitBodyFont() {
    if (!bodyEl || !widget.autoFit) return;
    if (widget.kind !== "currentSlide" && widget.kind !== "nextSlide") return;
    if (bodyEl.clientHeight <= 0 || bodyEl.clientWidth <= 0) return;
    let lo = 16;
    let hi = Math.max(48, Math.round(136 * scale));
    let best = lo;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      bodyEl.style.fontSize = `${mid}px`;
      if (bodyEl.scrollHeight <= bodyEl.clientHeight + 1 && bodyEl.scrollWidth <= bodyEl.clientWidth + 1) {
        best = mid;
        lo = mid + 1;
      } else {
        hi = mid - 1;
      }
    }
    bodyEl.style.fontSize = `${best}px`;
    fittedPx = best;
  }

  $effect(() => {
    widget.autoFit; widget.kind; widget.wPct; widget.hPct; widget.paddingPx;
    widget.fontWeight; widget.maxLines; widget.showSectionTag;
    currentText; nextInfo.text; scale; snapshot.overrideMode;
    queueMicrotask(fitBodyFont);
  });

  $effect(() => {
    if (!bodyEl) return;
    const ro = new ResizeObserver(fitBodyFont);
    ro.observe(bodyEl);
    return () => ro.disconnect();
  });

  let clockParts = $derived.by(() => {
    const d = new Date(nowMs);
    const hh24 = d.getHours();
    const hh = widget.use24h ? hh24 : ((hh24 % 12) || 12);
    const mm = String(d.getMinutes()).padStart(2, "0");
    const ss = String(d.getSeconds()).padStart(2, "0");
    const ap = widget.use24h ? "" : (hh24 >= 12 ? " PM" : " AM");
    const time = `${String(hh).padStart(2, "0")}:${mm}${widget.showSeconds ? `:${ss}` : ""}${ap}`;
    const date = widget.showDate
      ? d.toLocaleDateString("id-ID", { weekday: "short", day: "numeric", month: "short" })
      : "";
    return { time, date };
  });

  let timerInfo = $derived.by(() => {
    const idle = stageCtrl.timerDurationSec === 0 && !stageCtrl.timerRunning && stageCtrl.timerRemainingSec === 0;
    const rem = idle
      ? (sampleMode ? 145 : 0)
      : stageCtrl.timerRunning && stageCtrl.timerTargetEpochMs != null
        ? Math.max(0, Math.ceil((stageCtrl.timerTargetEpochMs - nowMs) / 1000))
        : stageCtrl.timerRemainingSec;
    const m = Math.floor(rem / 60);
    const s = rem % 60;
    const text = idle && !sampleMode ? "--:--" : `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
    const expired = !idle && rem === 0;
    const low = !idle && !expired && rem <= widget.timerWarnSec;
    return { text, expired, low };
  });

  let scheduleRows = $derived.by(() => {
    const activeIdx = liveItem ? snapshot.schedule.findIndex((e) => e.itemId === liveItem.id) : -1;
    const list = snapshot.schedule
      .map((entry, idx) => ({ idx, item: resolveScheduleItem(snapshot, entry), isCur: idx === activeIdx }))
      .filter((r) => r.item && (activeIdx < 0 || r.idx >= activeIdx))
      .slice(0, widget.maxItems);
    if (list.length === 0 && sampleMode) {
      return [
        { idx: 0, item: { id: "s1", title: "1. Pujian Pembuka", kind: "song", slides: [1, 2, 3] }, isCur: true },
        { idx: 1, item: { id: "s2", title: "2. Firman Tuhan", kind: "presentation", slides: [1, 2] }, isCur: false },
      ];
    }
    return list;
  });

  let bgmTrack = $derived(
    snapshot.audioDeck.trackId ? (snapshot.media.find((m) => m.id === snapshot.audioDeck.trackId) ?? null) : null,
  );
  let flexJustify = $derived(
    widget.alignV === "center" ? "center" : widget.alignV === "lower" ? "flex-end" : "flex-start",
  );
  let clampStyle = $derived(
    widget.maxLines > 0
      ? `display:-webkit-box;-webkit-line-clamp:${widget.maxLines};-webkit-box-orient:vertical;overflow:hidden;`
      : "",
  );
  let activeFontPx = $derived(widget.autoFit ? fittedPx : fontPx);
</script>

<div
  class="wbox"
  style:background={hexToRgba(widget.bgColor, widget.bgOpacity)}
  style:border={widget.borderWidthPx > 0 ? `${widget.borderWidthPx}px solid ${widget.borderColor}` : "none"}
  style:border-radius="{widget.borderRadiusPx}px"
  style:padding="{widget.paddingPx}px"
  style:color={widget.textColor}
  style:text-align={widget.alignH}
>
  {#if widget.kind === "currentSlide"}
    {#if widget.showSectionTag}
      <div class="whead" style:color={widget.accentColor}>
        <span>{widget.label}</span>
        {#if currentSlide}<span class="pill">{currentSlide.label}</span>{:else if sampleMode}<span class="pill">V1</span>{/if}
      </div>
    {/if}
    <div bind:this={bodyEl} class="wbody" style:justify-content={flexJustify} style:font-size="{activeFontPx}px" style:font-weight={widget.fontWeight}>
      {#if screen.followOverrides && snapshot.overrideMode === "blackout"}
        <span style:color={widget.warnColor}>[ AUDIENCE: BLACKOUT ]</span>
      {:else if screen.followOverrides && snapshot.overrideMode === "logo"}
        <span style:color={widget.warnColor}>[ AUDIENCE: LOGO ]</span>
      {:else}
        <span class="lines" style={clampStyle}>{currentText}</span>
      {/if}
    </div>
  {:else if widget.kind === "nextSlide"}
    {#if widget.showSectionTag}
      <div class="whead" style:color={widget.accentColor}><span>NEXT • {nextInfo.tag}</span></div>
    {/if}
    <div bind:this={bodyEl} class="wbody" style:justify-content={flexJustify} style:font-size="{activeFontPx}px" style:font-weight={widget.fontWeight}>
      <span class="lines" style={clampStyle}>{nextInfo.text}</span>
    </div>
  {:else if widget.kind === "clock"}
    <div class="wbody tabular" style:justify-content={flexJustify}>
      <div style:font-size="{fontPx}px" style:font-weight={widget.fontWeight}>{clockParts.time}</div>
      {#if clockParts.date}<div class="sub-line" style:color={widget.accentColor}>{clockParts.date}</div>{/if}
    </div>
  {:else if widget.kind === "timer"}
    <div
      class="wbody tabular"
      class:pulse={timerInfo.expired}
      style:justify-content={flexJustify}
      style:font-size="{fontPx}px"
      style:font-weight={widget.fontWeight}
      style:color={timerInfo.expired ? widget.expiredColor : timerInfo.low ? widget.warnColor : widget.textColor}
    >
      {timerInfo.text}
    </div>
  {:else if widget.kind === "alert"}
    <div class="wbody" style:justify-content={flexJustify} style:font-size="{fontPx}px" style:font-weight={widget.fontWeight}>
      {stageCtrl.alertText.trim() || "STAGE ALERT: Sample cue banner"}
    </div>
  {:else if widget.kind === "schedule"}
    <div class="whead" style:color={widget.accentColor}><span>{widget.label}</span></div>
    <div class="sch-list" style:font-size="{fontPx}px">
      {#each scheduleRows as r (r.idx)}
        <div class="sch-row" class:cur={r.isCur} style:border-color={r.isCur ? widget.accentColor : "rgba(255,255,255,0.08)"}>
          <span class="sch-n tabular" style:color={widget.accentColor}>{r.idx + 1}</span>
          <span class="sch-t">{r.item?.title}</span>
          <span class="sch-c tabular">{r.item?.slides.length ?? 0}s</span>
        </div>
      {/each}
    </div>
  {:else if widget.kind === "status"}
    <div class="sts-row" style:font-size="{fontPx}px" style:justify-content={widget.alignH === "right" ? "flex-end" : widget.alignH === "center" ? "center" : "flex-start"}>
      <span class="pill" style:border-color={snapshot.overrideMode === "live" ? "#e5484d" : "#f59e0b"}>
        FOH: {snapshot.overrideMode.toUpperCase()}
      </span>
      {#if liveItem}<span class="sts-txt">{liveItem.title} ({liveIdx + 1}/{liveItem.slides.length})</span>{/if}
      {#if bgmTrack && snapshot.audioDeck.playing}<span class="pill">♪ {bgmTrack.name}</span>{/if}
    </div>
  {:else}
    <div class="whead" style:color={widget.accentColor}><span>{widget.label}</span></div>
    <div class="wbody" style:justify-content={flexJustify} style:font-size="{fontPx}px" style:font-weight={widget.fontWeight}>
      <span class="lines">{liveItem?.author?.trim() || (sampleMode ? "Key: G • Tempo 72 BPM\nBridge ulang 2x ke Reff" : "No notes on active item")}</span>
    </div>
  {/if}
</div>

<style>
  .wbox { width: 100%; height: 100%; display: flex; flex-direction: column; overflow: hidden; box-sizing: border-box; }
  .whead { display: flex; align-items: center; gap: 8px; font-size: 13px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; margin-bottom: 6px; flex-shrink: 0; }
  .wbody { flex: 1; min-height: 0; display: flex; flex-direction: column; line-height: 1.25; overflow: hidden; }
  .lines { white-space: pre-line; width: 100%; }
  .sub-line { font-size: 15px; font-weight: 500; margin-top: 2px; }
  .pill { padding: 2px 7px; border-radius: 4px; border: 1px solid rgba(255,255,255,0.18); background: rgba(255,255,255,0.08); font-size: 12px; font-weight: 700; }
  .pulse { animation: blink 1s ease-in-out infinite; }
  @keyframes blink { 0%, 100% { opacity: 1; } 50% { opacity: 0.45; } }
  .sch-list { display: flex; flex-direction: column; gap: 6px; overflow: hidden; }
  .sch-row { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border: 1px solid; border-radius: 5px; background: rgba(255,255,255,0.03); }
  .sch-row.cur { background: rgba(229, 72, 77, 0.14); }
  .sch-n { width: 22px; font-weight: 700; flex-shrink: 0; }
  .sch-t { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sch-c { font-size: 0.8em; opacity: 0.65; }
  .sts-row { display: flex; align-items: center; flex-wrap: wrap; gap: 8px; height: 100%; align-content: center; }
  .sts-txt { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; opacity: 0.88; }
</style>
