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
</script>

<div class="sec-sep">Element Motion &amp; Transform</div>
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
<div class="row-2">
  <label class="f"><span class="tabular">Opacity ({Math.round(element.opacity * 100)}%)</span>
    <input type="range" min="0.05" max="1" step="0.05" value={element.opacity} oninput={(e) => onUpdateElement({ opacity: Number(e.currentTarget.value) })} />
  </label>
  <label class="f"><span class="tabular">Rotate ({Math.round(element.rotationDeg ?? 0)}°)</span>
    <input type="number" min="-180" max="180" value={element.rotationDeg ?? 0} oninput={(e) => onUpdateElement({ rotationDeg: Number(e.currentTarget.value) || 0 })} />
  </label>
</div>

<style>
  .sec-sep { margin-top: 4px; padding-top: 6px; border-top: 1px solid var(--border-hairline); font-size: 10px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); }
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .f select { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .row-3 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 5px; }
</style>
