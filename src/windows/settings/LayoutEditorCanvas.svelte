<script lang="ts">
  import { onMount } from "svelte";
  import { stripSectionTag } from "../../lib/style";
  import type { OutputScreen, ProjectionSnapshot, ScreenLayout, StageWidget } from "../../lib/types";
  import StageWidgetContent from "../stage/StageWidgetContent.svelte";

  interface Props {
    screen: OutputScreen;
    layout: ScreenLayout;
    snapshot: ProjectionSnapshot;
    selectedWidgetId: string | null;
    sampleMode: boolean;
    cleanPreview?: boolean;
    testAlert?: boolean;
    onSelectWidget: (id: string | null) => void;
    onMoveResize: (id: string, patch: Partial<StageWidget>, commit: boolean) => void;
  }

  let {
    screen, layout, snapshot, selectedWidgetId, sampleMode, cleanPreview = false, testAlert = false, onSelectWidget, onMoveResize,
  }: Props = $props();

  let renderedWidgets = $derived(
    layout.widgets.filter((w) => {
      if (!w.visible) return false;
      if (w.kind === "alert") {
        const liveAlert = Boolean(snapshot.stageControl.alertActive && snapshot.stageControl.alertText.trim());
        return testAlert || liveAlert || (!cleanPreview && selectedWidgetId === w.id);
      }
      return true;
    }),
  );

  let frameEl = $state<HTMLDivElement | null>(null);
  let scale = $state(0.5);
  let nowMs = $state(Date.now());

  type DragState = {
    id: string;
    mode: "move" | "nw" | "ne" | "se" | "sw";
    startX: number;
    startY: number;
    orig: { x: number; y: number; w: number; h: number };
  };
  let drag = $state<DragState | null>(null);
  const snap = (v: number) => Math.round(v * 2) / 2;

  function beginDrag(e: PointerEvent, w: StageWidget, mode: DragState["mode"]) {
    e.stopPropagation();
    e.preventDefault();
    onSelectWidget(w.id);
    drag = {
      id: w.id,
      mode,
      startX: e.clientX,
      startY: e.clientY,
      orig: { x: w.xPct, y: w.yPct, w: w.wPct, h: w.hPct },
    };
  }

  onMount(() => {
    const t = setInterval(() => (nowMs = Date.now()), 500);
    const updateScale = () => {
      if (!frameEl) return;
      const cw = frameEl.clientWidth;
      const ch = frameEl.clientHeight;
      if (cw > 0 && ch > 0) scale = Math.min(cw / 1280, ch / 720);
    };
    updateScale();
    const ro = new ResizeObserver(updateScale);
    if (frameEl) ro.observe(frameEl);

    const onMove = (e: PointerEvent) => {
      if (!drag || !frameEl) return;
      const rect = frameEl.getBoundingClientRect();
      if (!rect.width || !rect.height) return;
      const dx = ((e.clientX - drag.startX) / rect.width) * 100;
      const dy = ((e.clientY - drag.startY) / rect.height) * 100;
      const o = drag.orig;
      let next = { x: o.x, y: o.y, w: o.w, h: o.h };
      if (drag.mode === "move") {
        next.x = Math.max(0, Math.min(100 - o.w, snap(o.x + dx)));
        next.y = Math.max(0, Math.min(100 - o.h, snap(o.y + dy)));
      } else {
        if (drag.mode.includes("e")) next.w = Math.max(8, Math.min(100 - o.x, snap(o.w + dx)));
        if (drag.mode.includes("s")) next.h = Math.max(4, Math.min(100 - o.y, snap(o.h + dy)));
        if (drag.mode.includes("w")) {
          const nx = Math.max(0, Math.min(o.x + o.w - 8, snap(o.x + dx)));
          next.w = o.x + o.w - nx;
          next.x = nx;
        }
        if (drag.mode.includes("n")) {
          const ny = Math.max(0, Math.min(o.y + o.h - 4, snap(o.y + dy)));
          next.h = o.y + o.h - ny;
          next.y = ny;
        }
      }
      onMoveResize(drag.id, { xPct: next.x, yPct: next.y, wPct: next.w, hPct: next.h }, false);
    };

    const onUp = () => {
      if (!drag) return;
      const curId = drag.id;
      drag = null;
      onMoveResize(curId, {}, true);
    };

    window.addEventListener("pointermove", onMove);
    window.addEventListener("pointerup", onUp);
    return () => {
      clearInterval(t);
      ro.disconnect();
      window.removeEventListener("pointermove", onMove);
      window.removeEventListener("pointerup", onUp);
    };
  });

  let canvasBg = $derived.by(() => {
    if (screen.role === "obs") {
      if (screen.obsBgMode === "chromaGreen") return "#00aa00";
      if (screen.obsBgMode === "chromaBlue") return "#0044cc";
      if (screen.obsBgMode === "solidBlack") return "#000000";
      return "repeating-conic-gradient(#1f2430 0% 25%, #151821 0% 50%) 0 0 / 20px 20px";
    }
    return layout.bgColor || "#07080b";
  });

  let liveText = $derived(
    stripSectionTag(snapshot.live.item?.slides[snapshot.live.slideIndex]?.lines ?? "") ||
      "Kau Tuhan yang setia\nMenopang hidupku s'lamanya",
  );
</script>

<div class="canvas-wrap" role="presentation" onclick={() => onSelectWidget(null)}>
  <div bind:this={frameEl} class="stage-frame" style:background={canvasBg}>
    <div class="virtual-1280" style:transform="scale({scale})">
      <div
        class="safe-guide"
        class:clean={cleanPreview}
        style:top="{layout.safeTopPct}%"
        style:right="{layout.safeRightPct}%"
        style:bottom="{layout.safeBottomPct}%"
        style:left="{layout.safeLeftPct}%"
      >
        {#if screen.role === "main"}
          <div class="main-prev" style:font-size="{Math.round(snapshot.theme.fontSizePx * (screen.fontScalePct / 100))}px">
            {liveText}
          </div>
        {:else if screen.role === "obs"}
          {@const cleanSub = Boolean(screen.obsLowerThird && (layout.lowerThirdCleanSubtitle ?? true))}
          <div class="obs-prev" class:lower={screen.obsLowerThird}>
            <div
              class="obs-bar"
              class:bar={screen.obsLowerThird}
              style:height={screen.obsLowerThird ? `${Math.round((720 * (layout.lowerThirdMaxHeightPct ?? 24)) / 100)}px` : undefined}
              style:background={screen.obsLowerThird ? `rgba(8, 10, 15, ${layout.lowerThirdBgOpacity})` : "transparent"}
              style:border-radius="{layout.lowerThirdRadiusPx}px"
              style:text-shadow={`0 3px ${Math.max(4, layout.obsShadowPx * 4)}px rgba(0,0,0,0.95)`}
              style:font-family={cleanSub ? '-apple-system, BlinkMacSystemFont, "Inter", "Segoe UI", sans-serif' : undefined}
              style:font-weight={cleanSub ? 600 : undefined}
              style:color={cleanSub ? "#f8fafc" : undefined}
              style:font-size="{Math.round((cleanSub ? 34 : snapshot.theme.fontSizePx * 0.72) * (screen.fontScalePct / 100))}px"
            >
              {liveText}
            </div>
          </div>
        {/if}

        {#each renderedWidgets as w (w.id)}
          <div
            class="ed-slot"
            class:clean={cleanPreview}
            class:sel={!cleanPreview && selectedWidgetId === w.id}
            role="button"
            tabindex="0"
            style:left="{w.xPct}%"
            style:top="{w.yPct}%"
            style:width="{w.wPct}%"
            style:height="{w.hPct}%"
            onpointerdown={(e) => { if (!cleanPreview) beginDrag(e, w, "move"); }}
            onclick={(e) => { e.stopPropagation(); if (!cleanPreview) onSelectWidget(w.id); }}
            onkeydown={(e) => { if (!cleanPreview && (e.key === "Enter" || e.key === " ")) { e.stopPropagation(); onSelectWidget(w.id); } }}
          >
            <StageWidgetContent widget={w} {snapshot} {screen} {nowMs} {sampleMode} />
            {#if !cleanPreview && selectedWidgetId === w.id}
              <span class="badge-pos tabular">{w.label} • {w.xPct}%, {w.yPct}% ({w.wPct}×{w.hPct}%)</span>
              <span class="hdl nw" role="presentation" onpointerdown={(e) => beginDrag(e, w, "nw")}></span>
              <span class="hdl ne" role="presentation" onpointerdown={(e) => beginDrag(e, w, "ne")}></span>
              <span class="hdl se" role="presentation" onpointerdown={(e) => beginDrag(e, w, "se")}></span>
              <span class="hdl sw" role="presentation" onpointerdown={(e) => beginDrag(e, w, "sw")}></span>
            {/if}
          </div>
        {/each}
      </div>
    </div>
  </div>
</div>

<style>
  .canvas-wrap {
    flex: 1; min-width: 0; min-height: 0; display: flex; align-items: center; justify-content: center;
    padding: 16px; background: #0f1116; overflow: hidden;
  }
  .stage-frame {
    position: relative; width: 100%; max-height: 100%; aspect-ratio: 16 / 9;
    border: 1px solid #353b48; border-radius: 6px; overflow: hidden;
    display: flex; align-items: center; justify-content: center;
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.6);
  }
  .virtual-1280 { position: relative; width: 1280px; height: 720px; flex-shrink: 0; transform-origin: center center; }
  .safe-guide { position: absolute; outline: 1px dashed rgba(148, 163, 184, 0.32); }
  .safe-guide.clean { outline: none; }
  .main-prev {
    width: 100%; height: 100%; display: flex; align-items: center; justify-content: center; text-align: center;
    white-space: pre-line; font-weight: 700; color: #f8fafc; padding: 36px; text-shadow: 0 3px 16px #000;
  }
  .obs-prev { width: 100%; height: 100%; display: flex; align-items: center; justify-content: center; padding: 24px; }
  .obs-prev.lower { align-items: flex-end; }
  .obs-bar { max-width: 92%; text-align: center; white-space: pre-line; font-weight: 700; color: #fff; }
  .obs-bar.bar {
    width: 92%; padding: 12px 28px; box-sizing: border-box;
    display: flex; align-items: center; justify-content: center; overflow: hidden;
    border: 1px solid rgba(255, 255, 255, 0.2);
  }
  .ed-slot { position: absolute; cursor: grab; outline: 1px dashed rgba(148, 163, 184, 0.35); }
  .ed-slot.clean { cursor: default; outline: none; }
  .ed-slot:active { cursor: grabbing; }
  .ed-slot.sel { outline: 2px solid #3b82f6; z-index: 20; }
  .badge-pos {
    position: absolute; top: -22px; left: 0; padding: 2px 7px; border-radius: 4px;
    background: #2563eb; color: #fff; font-size: 11px; font-weight: 600; white-space: nowrap; pointer-events: none;
  }
  .hdl {
    position: absolute; width: 14px; height: 14px; border-radius: 3px;
    background: #ffffff; border: 2px solid #2563eb; z-index: 30;
  }
  .nw { top: -7px; left: -7px; cursor: nwse-resize; }
  .ne { top: -7px; right: -7px; cursor: nesw-resize; }
  .se { bottom: -7px; right: -7px; cursor: nwse-resize; }
  .sw { bottom: -7px; left: -7px; cursor: nesw-resize; }
</style>
