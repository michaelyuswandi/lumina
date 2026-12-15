<script lang="ts">
  import type { ResolvedRenderStyle } from "../../lib/style";
  import { ALIGN_COLS, ALIGN_ROWS, hLabel, SAMPLE_PRESETS, vLabel } from "../../lib/templateEditorHelpers";
  import type { HorizontalAlign, PresentationTemplate, TextAlignMode, TransitionConfig } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";

  type DragMode = "none" | "move" | "margin-l" | "margin-r" | "margin-t" | "margin-b" | "font";

  interface Props {
    draft: PresentationTemplate;
    previewStyle: ResolvedRenderStyle;
    transitions: TransitionConfig | null;
    showGuides: boolean;
    activeSampleText: string;
    sampleIdx: number;
    useCustomSample: boolean;
    customSample: string;
    onTestTransition: () => void;
  }

  let {
    draft = $bindable(),
    previewStyle,
    transitions,
    showGuides = $bindable(),
    activeSampleText,
    sampleIdx = $bindable(),
    useCustomSample = $bindable(),
    customSample = $bindable(),
    onTestTransition,
  }: Props = $props();

  let stageEl = $state<HTMLDivElement | null>(null);
  let dragMode = $state<DragMode>("none");
  let dragStartY = 0;
  let dragStartFont = 52;
  let hudLabel = $state("");

  function beginDrag(mode: DragMode, e: PointerEvent) {
    if (!stageEl) return;
    e.preventDefault();
    e.stopPropagation();
    dragMode = mode;
    dragStartY = e.clientY;
    dragStartFont = draft.fontSizePx;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    updateDrag(e);
  }

  function updateDrag(e: PointerEvent) {
    if (dragMode === "none" || !stageEl) return;
    const rect = stageEl.getBoundingClientRect();
    const nx = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
    const ny = Math.min(1, Math.max(0, (e.clientY - rect.top) / rect.height));

    if (dragMode === "move") {
      const nextH: HorizontalAlign = nx < 0.34 ? "left" : nx > 0.66 ? "right" : "center";
      const nextV: TextAlignMode = ny < 0.34 ? "top" : ny > 0.66 ? "lower" : "center";
      if (draft.horizontalAlign !== nextH) draft.horizontalAlign = nextH;
      if (draft.textAlign !== nextV) draft.textAlign = nextV;
      hudLabel = `Snap: ${hLabel(nextH)} • ${vLabel(nextV)}`;
    } else if (dragMode === "font") {
      const snapped = Math.round(Math.min(88, Math.max(28, dragStartFont + Math.round((e.clientY - dragStartY) * 0.25))) / 2) * 2;
      draft.fontSizePx = snapped;
      hudLabel = `Font Size: ${snapped}px`;
    } else {
      const pct = dragMode === "margin-l" ? Math.round(nx * 100)
        : dragMode === "margin-r" ? Math.round((1 - nx) * 100)
        : dragMode === "margin-t" ? Math.round(ny * 100)
        : Math.round((1 - ny) * 100);
      draft.safeMarginPct = Math.min(14, Math.max(3, pct));
      hudLabel = `Safe Margin: ${draft.safeMarginPct}%`;
    }
  }

  function endDrag(e: PointerEvent) {
    if (dragMode === "none") return;
    try { (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId); } catch { /* released */ }
    dragMode = "none";
    hudLabel = "";
  }
</script>

<section class="stage-col">
  <div class="stage-toolbar">
    <span class="stage-hint">Drag text to snap (9 zones) • Drag dashed edges for margin • Drag corner for font size</span>
    <div class="stage-tools">
      <button type="button" class="tool-chip" class:active={showGuides} onclick={() => (showGuides = !showGuides)}>
        Guides {showGuides ? "ON" : "OFF"}
      </button>
      <button type="button" class="tool-chip primary" onclick={onTestTransition}>▶ Test Transition</button>
    </div>
  </div>

  <div class="stage-wrap">
    <div class="stage-preview" bind:this={stageEl}>
      <StageCanvas style={previewStyle} text={activeSampleText} allow3d={true} animateMotion={true} {transitions} />

      <div
        class="stage-overlay"
        role="presentation"
        class:dragging={dragMode !== "none"}
        class:guides-hidden={!showGuides && dragMode === "none"}
        onpointerdown={(e) => beginDrag("move", e)}
        onpointermove={updateDrag}
        onpointerup={endDrag}
        onpointercancel={endDrag}
      >
        {#if showGuides || dragMode === "move"}
          <div class="guide-v" class:snapped={draft.horizontalAlign === "center"}></div>
          <div class="guide-h" class:snapped={draft.textAlign === "center"}></div>
        {/if}

        {#if dragMode === "move"}
          <div class="snap-grid">
            {#each ALIGN_ROWS as v}
              {#each ALIGN_COLS as h}
                <div class="snap-cell" class:active={draft.horizontalAlign === h && draft.textAlign === v}>
                  <span>{hLabel(h)} · {vLabel(v)}</span>
                </div>
              {/each}
            {/each}
          </div>
        {/if}

        <div class="safe-frame" style={`inset: ${draft.safeMarginPct}%;`}>
          {#each [["margin-t", "edge-t"], ["margin-b", "edge-b"], ["margin-l", "edge-l"], ["margin-r", "edge-r"]] as [mode, cls] (cls)}
            <div
              class={`edge-handle ${cls}`}
              role="presentation"
              title="Drag to adjust Safe Margin"
              onpointerdown={(e) => beginDrag(mode as DragMode, e)}
              onpointermove={updateDrag}
              onpointerup={endDrag}
              onpointercancel={endDrag}
            ></div>
          {/each}

          <div
            class="font-handle"
            role="presentation"
            title="Drag up/down to resize font ({draft.fontSizePx}px)"
            onpointerdown={(e) => beginDrag("font", e)}
            onpointermove={updateDrag}
            onpointerup={endDrag}
            onpointercancel={endDrag}
          ><span>Aa</span></div>
        </div>

        {#if hudLabel}<div class="drag-hud">{hudLabel}</div>{/if}
      </div>
    </div>
  </div>

  <div class="sample-bar">
    <div class="sample-tabs">
      <span class="sample-lbl">Preview Text:</span>
      {#each SAMPLE_PRESETS as p, i}
        <button
          type="button"
          class="tool-chip"
          class:active={!useCustomSample && sampleIdx === i}
          onclick={() => { useCustomSample = false; sampleIdx = i; }}
        >{p.label}</button>
      {/each}
      <button type="button" class="tool-chip" class:active={useCustomSample} onclick={() => (useCustomSample = true)}>Custom</button>
      <span class="status-meta">
        {hLabel(draft.horizontalAlign)} · {vLabel(draft.textAlign)} | {draft.fontSizePx}px | Margin {draft.safeMarginPct}%
      </span>
    </div>
    {#if useCustomSample}
      <textarea
        class="sample-input"
        rows="2"
        bind:value={customSample}
        placeholder="Ketik contoh lirik di sini untuk menguji tata letak & animasi..."
      ></textarea>
    {/if}
  </div>
</section>

<style>
  .stage-col { display: flex; flex-direction: column; min-width: 0; min-height: 0; background: #090d14; padding: 12px 16px; gap: 10px; }
  .stage-toolbar { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap; }
  .stage-hint { font-size: 11px; color: var(--text-secondary); }
  .stage-tools { display: flex; align-items: center; gap: 6px; }
  .stage-wrap { flex: 1; min-height: 0; min-width: 0; container-type: size; display: flex; align-items: center; justify-content: center; }
  .stage-preview { position: relative; width: min(100cqw, calc(100cqh * 16 / 9)); height: min(100cqh, calc(100cqw * 9 / 16)); border: 1px solid var(--border-strong); border-radius: 7px; overflow: hidden; box-shadow: 0 12px 32px rgba(0, 0, 0, 0.48); user-select: none; }
  .stage-overlay { position: absolute; inset: 0; z-index: 12; cursor: grab; touch-action: none; }
  .stage-overlay.dragging { cursor: grabbing; }
  .stage-overlay.guides-hidden .safe-frame { opacity: 0; }
  .stage-overlay.guides-hidden:hover .safe-frame { opacity: 0.55; }
  .guide-v, .guide-h { position: absolute; pointer-events: none; transition: opacity 120ms ease; }
  .guide-v { top: 0; bottom: 0; left: 50%; width: 1px; background: rgba(148, 163, 184, 0.22); }
  .guide-h { left: 0; right: 0; top: 50%; height: 1px; background: rgba(148, 163, 184, 0.22); }
  .guide-v.snapped, .guide-h.snapped { background: rgba(56, 189, 248, 0.7); box-shadow: 0 0 6px rgba(56, 189, 248, 0.5); }
  .snap-grid { position: absolute; inset: 0; pointer-events: none; display: grid; grid-template-columns: repeat(3, 1fr); grid-template-rows: repeat(3, 1fr); padding: 4px; gap: 4px; }
  .snap-cell { border: 1px dashed rgba(148, 163, 184, 0.28); border-radius: 4px; display: flex; align-items: center; justify-content: center; background: rgba(15, 23, 42, 0.14); font-size: 10px; font-weight: 600; color: rgba(226, 232, 240, 0.55); }
  .snap-cell.active { border-color: #38bdf8; background: rgba(56, 189, 248, 0.18); color: #e0f2fe; }
  .safe-frame { position: absolute; border: 1px dashed rgba(96, 165, 250, 0.65); border-radius: 3px; pointer-events: none; transition: opacity 140ms ease; }
  .edge-handle { position: absolute; pointer-events: auto; background: transparent; }
  .edge-handle:hover { background: rgba(56, 189, 248, 0.35); }
  .edge-t { top: -5px; left: 10px; right: 10px; height: 10px; cursor: ns-resize; }
  .edge-b { bottom: -5px; left: 10px; right: 10px; height: 10px; cursor: ns-resize; }
  .edge-l { left: -5px; top: 10px; bottom: 10px; width: 10px; cursor: ew-resize; }
  .edge-r { right: -5px; top: 10px; bottom: 10px; width: 10px; cursor: ew-resize; }
  .font-handle { position: absolute; right: -10px; bottom: -10px; width: 22px; height: 22px; pointer-events: auto; cursor: nwse-resize; border-radius: 50%; background: #2563eb; border: 1.5px solid #e0f2fe; color: #fff; font-size: 9px; font-weight: 700; display: flex; align-items: center; justify-content: center; box-shadow: 0 2px 8px rgba(0, 0, 0, 0.5); }
  .font-handle:hover { background: #3b82f6; transform: scale(1.08); }
  .drag-hud { position: absolute; top: 10px; left: 50%; transform: translateX(-50%); padding: 4px 10px; border-radius: 99px; pointer-events: none; background: rgba(15, 23, 42, 0.88); border: 1px solid #38bdf8; color: #e0f2fe; font-size: 11px; font-weight: 600; white-space: nowrap; box-shadow: 0 4px 12px rgba(0, 0, 0, 0.45); }
  .sample-bar { display: flex; flex-direction: column; gap: 6px; padding-top: 8px; border-top: 1px solid var(--border-hairline); }
  .sample-tabs { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .sample-lbl { font-size: 11px; color: var(--text-secondary); }
  .status-meta { margin-left: auto; font-family: var(--font-mono); font-size: 10.5px; color: var(--text-secondary); }
  .sample-input { width: 100%; resize: none; padding: 6px 8px; border-radius: 5px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-primary); font-size: 12px; font-family: inherit; outline: none; }
  .sample-input:focus { border-color: var(--accent-preview); }
  .tool-chip { height: 24px; padding: 0 9px; border-radius: 4px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-secondary); font-size: 11px; cursor: pointer; }
  .tool-chip:hover { color: var(--text-primary); border-color: #64748b; }
  .tool-chip.active { background: rgba(59, 130, 246, 0.22); border-color: var(--accent-preview); color: #dbeafe; }
  .tool-chip.primary { background: rgba(59, 130, 246, 0.28); border-color: #3b82f6; color: #eff6ff; font-weight: 600; }
</style>
