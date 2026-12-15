<script lang="ts">
  import { api, isTauriRuntime } from "../../lib/ipc";
  import { isKeystoneActive, ZERO_KEYSTONE } from "../../lib/keystone";
  import type { KeystoneCorners, OutputScreen } from "../../lib/types";

  interface Props {
    screen: OutputScreen;
    onUpdate: (patch: Partial<OutputScreen>) => void;
  }

  type CornerKey = "tl" | "tr" | "br" | "bl";

  let { screen, onUpdate }: Props = $props();

  let draft = $state<KeystoneCorners>({ ...ZERO_KEYSTONE });
  let gridOn = $state(false);
  let dragging = $state<CornerKey | null>(null);
  let padEl = $state<SVGSVGElement | null>(null);
  let lastScreenId = $state("");
  let lastPushAt = 0;

  $effect(() => {
    const incoming = screen.keystone ?? ZERO_KEYSTONE;
    if (screen.id !== lastScreenId || !dragging) {
      lastScreenId = screen.id;
      draft = { ...incoming };
      gridOn = Boolean(screen.keystoneGrid);
    }
  });

  let hasWarp = $derived(isKeystoneActive(draft));

  const clampPct = (v: number) => Math.round(Math.max(-35, Math.min(35, v)) * 10) / 10;

  function pushCalibration(next: KeystoneCorners, nextGrid: boolean, persist: boolean) {
    const payload = isKeystoneActive(next) ? next : null;
    if (isTauriRuntime) {
      void api.calibrateScreen(screen.id, payload, nextGrid, persist).catch(() => {});
    } else if (persist) {
      onUpdate({ keystone: payload, keystoneGrid: nextGrid });
    }
  }

  // Pad SVG viewBox is 0..160 by 0..90 with 16px outer margin -> inner screen 16..144 x 9..81 (128x72)
  const PAD_X = 20;
  const PAD_Y = 12;
  const PAD_W = 120;
  const PAD_H = 66;

  let pts = $derived({
    tl: { x: PAD_X + (draft.tlX / 100) * PAD_W, y: PAD_Y + (draft.tlY / 100) * PAD_H },
    tr: { x: PAD_X + PAD_W + (draft.trX / 100) * PAD_W, y: PAD_Y + (draft.trY / 100) * PAD_H },
    br: { x: PAD_X + PAD_W + (draft.brX / 100) * PAD_W, y: PAD_Y + PAD_H + (draft.brY / 100) * PAD_H },
    bl: { x: PAD_X + (draft.blX / 100) * PAD_W, y: PAD_Y + PAD_H + (draft.blY / 100) * PAD_H },
  });

  let quadPoints = $derived(
    `${pts.tl.x},${pts.tl.y} ${pts.tr.x},${pts.tr.y} ${pts.br.x},${pts.br.y} ${pts.bl.x},${pts.bl.y}`,
  );

  function updateFromPointer(e: PointerEvent, persist: boolean) {
    if (!dragging || !padEl) return;
    const rect = padEl.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;
    const svgX = ((e.clientX - rect.left) / rect.width) * 160;
    const svgY = ((e.clientY - rect.top) / rect.height) * 90;

    const next = { ...draft };
    if (dragging === "tl") {
      next.tlX = clampPct(((svgX - PAD_X) / PAD_W) * 100);
      next.tlY = clampPct(((svgY - PAD_Y) / PAD_H) * 100);
    } else if (dragging === "tr") {
      next.trX = clampPct(((svgX - (PAD_X + PAD_W)) / PAD_W) * 100);
      next.trY = clampPct(((svgY - PAD_Y) / PAD_H) * 100);
    } else if (dragging === "br") {
      next.brX = clampPct(((svgX - (PAD_X + PAD_W)) / PAD_W) * 100);
      next.brY = clampPct(((svgY - (PAD_Y + PAD_H)) / PAD_H) * 100);
    } else {
      next.blX = clampPct(((svgX - PAD_X) / PAD_W) * 100);
      next.blY = clampPct(((svgY - (PAD_Y + PAD_H)) / PAD_H) * 100);
    }
    draft = next;

    const now = performance.now();
    if (persist || now - lastPushAt >= 40) {
      lastPushAt = now;
      pushCalibration(next, gridOn, persist);
    }
  }

  function startDrag(corner: CornerKey, e: PointerEvent) {
    e.preventDefault();
    dragging = corner;
    (e.currentTarget as Element).setPointerCapture?.(e.pointerId);
  }

  function endDrag(e: PointerEvent) {
    if (!dragging) return;
    updateFromPointer(e, true);
    dragging = null;
  }

  function resetCorner(corner: CornerKey) {
    const next = { ...draft };
    next[`${corner}X`] = 0;
    next[`${corner}Y`] = 0;
    draft = next;
    pushCalibration(next, gridOn, true);
  }

  function resetAll() {
    draft = { ...ZERO_KEYSTONE };
    pushCalibration(draft, gridOn, true);
  }

  function toggleGrid(checked: boolean) {
    gridOn = checked;
    pushCalibration(draft, checked, true);
  }

  function nudge(field: keyof KeystoneCorners, value: number) {
    const next = { ...draft, [field]: clampPct(Number.isFinite(value) ? value : 0) };
    draft = next;
    pushCalibration(next, gridOn, true);
  }

  const cornerMeta: Array<{ key: CornerKey; label: string; xKey: keyof KeystoneCorners; yKey: keyof KeystoneCorners }> = [
    { key: "tl", label: "Top-Left", xKey: "tlX", yKey: "tlY" },
    { key: "tr", label: "Top-Right", xKey: "trX", yKey: "trY" },
    { key: "bl", label: "Bottom-Left", xKey: "blX", yKey: "blY" },
    { key: "br", label: "Bottom-Right", xKey: "brX", yKey: "brY" },
  ];
</script>

<div class="stg-row col">
  <div class="cal-head">
    <div class="stg-info">
      <div class="stg-title">Keystone Calibration</div>
      <div class="stg-sub">Drag corners or fine-tune offsets (%) for projector alignment</div>
    </div>
    <div class="cal-actions">
      <label class="grid-toggle">
        <input type="checkbox" checked={gridOn} onchange={(e) => toggleGrid(e.currentTarget.checked)} />
        <span>Grid</span>
      </label>
      <button class="btn btn-compact" disabled={!hasWarp} onclick={resetAll}>Reset</button>
    </div>
  </div>

  <div class="cal-body">
    <svg
      bind:this={padEl}
      class="cal-pad"
      viewBox="0 0 160 90"
      role="application"
      aria-label="Keystone 4-corner pad"
      onpointermove={(e) => dragging && updateFromPointer(e, false)}
      onpointerup={endDrag}
      onpointercancel={endDrag}
    >
      <rect x={PAD_X} y={PAD_Y} width={PAD_W} height={PAD_H} fill="rgba(255,255,255,0.03)" stroke="rgba(148,163,184,0.3)" stroke-dasharray="3 2" stroke-width="0.7" />
      <polygon points={quadPoints} fill="rgba(34,197,94,0.12)" stroke="#22c55e" stroke-width="1.1" />
      <line x1={(pts.tl.x + pts.tr.x) / 2} y1={(pts.tl.y + pts.tr.y) / 2} x2={(pts.bl.x + pts.br.x) / 2} y2={(pts.bl.y + pts.br.y) / 2} stroke="rgba(34,197,94,0.35)" stroke-width="0.6" />
      <line x1={(pts.tl.x + pts.bl.x) / 2} y1={(pts.tl.y + pts.bl.y) / 2} x2={(pts.tr.x + pts.br.x) / 2} y2={(pts.tr.y + pts.br.y) / 2} stroke="rgba(34,197,94,0.35)" stroke-width="0.6" />

      {#each (["tl", "tr", "br", "bl"] as const) as key (key)}
        <g
          class="handle"
          class:active={dragging === key}
          role="slider"
          tabindex="0"
          aria-label={`${key.toUpperCase()} corner`}
          aria-valuenow={Math.round(draft[`${key}X`])}
          onpointerdown={(e) => startDrag(key, e)}
          ondblclick={() => resetCorner(key)}
        >
          <circle cx={pts[key].x} cy={pts[key].y} r="6" fill="transparent" />
          <circle cx={pts[key].x} cy={pts[key].y} r="2.8" fill={dragging === key ? "#4ade80" : "#0f172a"} stroke="#22c55e" stroke-width="1.2" />
        </g>
      {/each}
    </svg>

    <div class="cal-inputs tabular">
      {#each cornerMeta as c (c.key)}
        <div class="c-box">
          <span class="c-lbl">{c.label}</span>
          <div class="c-pair">
            <label><span>X</span><input type="number" min="-35" max="35" step="0.5" value={draft[c.xKey]} onchange={(e) => nudge(c.xKey, Number(e.currentTarget.value))} /></label>
            <label><span>Y</span><input type="number" min="-35" max="35" step="0.5" value={draft[c.yKey]} onchange={(e) => nudge(c.yKey, Number(e.currentTarget.value))} /></label>
          </div>
        </div>
      {/each}
    </div>
  </div>
</div>

<style>
  .cal-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; width: 100%; }
  .cal-actions { display: flex; align-items: center; gap: 8px; flex-shrink: 0; }
  .grid-toggle { display: inline-flex; align-items: center; gap: 5px; font-size: 11.5px; font-weight: 600; color: var(--text-secondary); cursor: pointer; user-select: none; }
  .grid-toggle input { accent-color: #22c55e; }
  .cal-body { display: grid; grid-template-columns: 168px 1fr; gap: 10px; width: 100%; align-items: center; }
  .cal-pad { width: 100%; aspect-ratio: 16 / 9; border-radius: 6px; background: var(--bg-well); border: 1px solid var(--border-hairline); touch-action: none; user-select: none; }
  .handle { cursor: grab; }
  .handle.active { cursor: grabbing; }
  .cal-inputs { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .c-box { display: flex; flex-direction: column; gap: 3px; padding: 5px 6px; border-radius: 5px; background: var(--bg-well); border: 1px solid var(--border-hairline); }
  .c-lbl { font-size: 10px; font-weight: 600; color: var(--text-muted); }
  .c-pair { display: flex; gap: 5px; }
  .c-pair label { flex: 1; display: flex; align-items: center; gap: 3px; font-size: 10px; color: var(--text-muted); }
  .c-pair input { width: 100%; min-width: 0; height: 22px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; text-align: right; }
</style>
