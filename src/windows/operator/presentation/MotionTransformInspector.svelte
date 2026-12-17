<script lang="ts">
  import type { BuildTrigger, ElementAnimKind, ElementEmphasisKind, SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    onUpdateElement: (patch: Partial<SlideElement>) => void;
  }

  let { element, onUpdateElement }: Props = $props();

  function updateMotion(patch: Partial<SlideElement["motion"]>) {
    onUpdateElement({ motion: { ...element.motion, ...patch } });
  }

  const r1 = (n: number) => Math.round(n * 10) / 10;
</script>

<div class="sec-sep">Position &amp; Transform</div>
<div class="row-4">
  <label class="f"><span>X %</span>
    <input type="number" step="0.5" value={r1(element.xPct)} oninput={(e) => onUpdateElement({ xPct: Number(e.currentTarget.value) || 0 })} />
  </label>
  <label class="f"><span>Y %</span>
    <input type="number" step="0.5" value={r1(element.yPct)} oninput={(e) => onUpdateElement({ yPct: Number(e.currentTarget.value) || 0 })} />
  </label>
  <label class="f"><span>W %</span>
    <input type="number" min="1" max="100" step="0.5" value={r1(element.wPct)} oninput={(e) => onUpdateElement({ wPct: Math.max(1, Number(e.currentTarget.value) || 1) })} />
  </label>
  <label class="f"><span>H %</span>
    <input type="number" min="1" max="100" step="0.5" value={r1(element.hPct)} oninput={(e) => onUpdateElement({ hPct: Math.max(1, Number(e.currentTarget.value) || 1) })} />
  </label>
</div>

<div class="row-2">
  <label class="f"><span class="tabular">Opacity ({Math.round(element.opacity * 100)}%)</span>
    <input type="range" min="0.05" max="1" step="0.05" value={element.opacity} oninput={(e) => onUpdateElement({ opacity: Number(e.currentTarget.value) })} />
  </label>
  <label class="f"><span class="tabular">Rotate ({Math.round(element.rotationDeg ?? 0)}°)</span>
    <input type="number" min="-180" max="180" value={element.rotationDeg ?? 0} oninput={(e) => onUpdateElement({ rotationDeg: Number(e.currentTarget.value) || 0 })} />
  </label>
</div>

<div class="row-2">
  <button type="button" class="flip-btn" class:on={Boolean(element.flipX)} onclick={() => onUpdateElement({ flipX: !element.flipX })}>
    ⇄ Flip Horizontal
  </button>
  <button type="button" class="flip-btn" class:on={Boolean(element.flipY)} onclick={() => onUpdateElement({ flipY: !element.flipY })}>
    ⇅ Flip Vertical
  </button>
</div>

<div class="sec-sep">Element Motion</div>
<div class="row-2">
  <label class="f"><span>Entrance (In)</span>
    <select value={element.motion.entrance} onchange={(e) => updateMotion({ entrance: e.currentTarget.value as ElementAnimKind })}>
      <option value="none">None</option><option value="fadeIn">Fade In</option><option value="riseUp">Rise Up</option>
      <option value="slideLeft">Slide Left</option><option value="slideRight">Slide Right</option>
      <option value="zoomIn">Zoom In</option><option value="blurReveal">Blur Reveal</option><option value="typeReveal">Type Wipe</option>
    </select>
  </label>
  <label class="f"><span>Emphasis (Action)</span>
    <select value={element.motion.emphasis ?? "none"} onchange={(e) => updateMotion({ emphasis: e.currentTarget.value as ElementEmphasisKind })}>
      <option value="none">None</option><option value="pulse">Pulse</option><option value="float">Float</option>
      <option value="subtleZoom">Subtle Zoom</option><option value="shimmer">Shimmer</option>
    </select>
  </label>
</div>
<div class="row-2">
  <label class="f"><span>Exit (Out)</span>
    <select value={element.motion.exit ?? "none"} onchange={(e) => updateMotion({ exit: e.currentTarget.value as ElementAnimKind })}>
      <option value="none">None</option><option value="fadeIn">Fade Out</option><option value="riseUp">Rise Down</option>
      <option value="slideLeft">Slide Left</option><option value="slideRight">Slide Right</option>
      <option value="zoomIn">Zoom Out</option><option value="blurReveal">Blur Out</option>
    </select>
  </label>
  <label class="f"><span>Trigger</span>
    <select value={element.motion.trigger ?? "onClick"} onchange={(e) => updateMotion({ trigger: e.currentTarget.value as BuildTrigger })}>
      <option value="onClick">On Click</option><option value="withPrevious">With Previous</option><option value="afterPrevious">After Previous</option>
    </select>
  </label>
</div>
<div class="row-3">
  <label class="f"><span>Step</span>
    <input type="number" min="0" max="12" value={element.motion.revealStep} oninput={(e) => updateMotion({ revealStep: Math.max(0, Number(e.currentTarget.value) || 0) })} />
  </label>
  <label class="f"><span>Dur (ms)</span>
    <input type="number" min="100" max="3000" step="20" value={element.motion.durationMs} oninput={(e) => updateMotion({ durationMs: Number(e.currentTarget.value) || 380 })} />
  </label>
  <label class="f"><span>Delay</span>
    <input type="number" min="0" max="5000" step="20" value={element.motion.delayMs} oninput={(e) => updateMotion({ delayMs: Number(e.currentTarget.value) || 0 })} />
  </label>
</div>

<style>
  .sec-sep { margin-top: 4px; padding-top: 6px; border-top: 1px solid var(--border-hairline); font-size: 10px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); }
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); min-width: 0; }
  .f input, .f select { width: 100%; min-width: 0; padding: 4px 5px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .row-3 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 5px; }
  .row-4 { display: grid; grid-template-columns: repeat(4, 1fr); gap: 4px; }
  .flip-btn { height: 24px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .flip-btn:hover { border-color: var(--accent-preview); color: var(--text-primary); }
  .flip-btn.on { background: rgba(59, 130, 246, 0.24); border-color: var(--accent-preview); color: #dbeafe; font-weight: 600; }
</style>
