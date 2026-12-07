<script lang="ts">
  import type {
    BlendModeType,
    PresentationTemplate,
    SlideTransitionType,
    TextFinishStyle,
    TextRenderMode,
  } from "../../lib/types";

  interface Props {
    draft: PresentationTemplate;
    onChange: (patch: Partial<PresentationTemplate>) => void;
    onTestSlide: () => void;
  }

  let { draft, onChange, onTestSlide }: Props = $props();
  let mode = $derived<TextRenderMode>(draft.renderMode ?? "flat");
</script>

<div class="fx-box">
  <div class="fx-head">
    <span>Visual Render Engine &amp; Motion FX</span>
    {#if mode !== "flat"}
      <button type="button" class="btn-test" onclick={onTestSlide}>▶ Test Transition</button>
    {/if}
  </div>

  <div class="fx-grid">
    <label class="f">
      <span>Engine Mode</span>
      <select value={mode} onchange={(e) => onChange({ renderMode: e.currentTarget.value as TextRenderMode })}>
        <option value="flat">Flat Classic (Default)</option>
        <option value="kinetic">Kinetic Glow Motion</option>
        <option value="stage3d">3D Reflective Stage (Three.js)</option>
      </select>
    </label>

    <label class="f">
      <span>Slide Transition</span>
      <select
        value={draft.transitionType ?? "fade"}
        onchange={(e) => onChange({ transitionType: e.currentTarget.value as SlideTransitionType })}
      >
        <option value="fade">Smooth Fade</option>
        <option value="cinemaTracking">Cinema Letter Tracking</option>
        <option value="staggerLines">Stagger Per-Line</option>
        <option value="blurRise">Cinema Blur-Rise</option>
        <option value="zoomDepth">Zoom Depth Push</option>
        <option value="slideUp">Slide Up</option>
        <option value="sweepWipe">Light Sweep Wipe</option>
        <option value="cut">Instant Cut</option>
      </select>
    </label>

    {#if mode !== "flat"}
      <label class="f">
        <span>Duration ({draft.transitionMs ?? 380}ms)</span>
        <input
          type="range" min="120" max="900" step="20"
          value={draft.transitionMs ?? 380}
          oninput={(e) => onChange({ transitionMs: Number(e.currentTarget.value) })}
        />
      </label>

      <label class="f">
        <span>Line Stagger ({draft.lineStaggerMs ?? 45}ms)</span>
        <input
          type="range" min="0" max="100" step="5"
          value={draft.lineStaggerMs ?? 45}
          oninput={(e) => onChange({ lineStaggerMs: Number(e.currentTarget.value) })}
        />
      </label>
      <label class="f">
        <span>Text Surface / Finish</span>
        <select
          value={draft.textFinish ?? "solid"}
          onchange={(e) => onChange({ textFinish: e.currentTarget.value as TextFinishStyle })}
        >
          <option value="solid">Crisp Solid</option>
          <option value="glow">Ambient Bloom Glow</option>
          <option value="depth3d">3D Extruded Depth</option>
          <option value="reflectiveGlass">Reflective Video Glass</option>
          <option value="gradient">Gradient Luminous</option>
        </select>
      </label>

      <label class="f">
        <span>Blend Mode</span>
        <select
          value={draft.blendMode ?? "normal"}
          onchange={(e) => onChange({ blendMode: e.currentTarget.value as BlendModeType })}
        >
          <option value="normal">Normal (Best Legibility)</option>
          <option value="screen">Screen (Light Glow)</option>
          <option value="soft-light">Soft Light Blend</option>
        </select>
      </label>

      <label class="f">
        <span>Ambient Glow ({Math.round((draft.glowStrength ?? 0.35) * 100)}%)</span>
        <input
          type="range" min="0" max="1" step="0.05"
          value={draft.glowStrength ?? 0.35}
          oninput={(e) => onChange({ glowStrength: Number(e.currentTarget.value) })}
        />
      </label>

      <label class="f">
        <span>3D Extrude Depth ({draft.depth3dPx ?? 8}px)</span>
        <input
          type="range" min="0" max="24" step="1"
          value={draft.depth3dPx ?? 8}
          oninput={(e) => onChange({ depth3dPx: Number(e.currentTarget.value) })}
        />
      </label>

      <label class="f">
        <span>Camera Tilt ({Math.round((draft.perspectiveTilt ?? 0.25) * 100)}%)</span>
        <input
          type="range" min="0" max="1" step="0.05"
          value={draft.perspectiveTilt ?? 0.25}
          oninput={(e) => onChange({ perspectiveTilt: Number(e.currentTarget.value) })}
        />
      </label>

      <label class="f">
        <span>Depth Particles ({Math.round((draft.particleAmount ?? 0.45) * 100)}%)</span>
        <input
          type="range" min="0" max="1" step="0.05"
          value={draft.particleAmount ?? 0.45}
          oninput={(e) => onChange({ particleAmount: Number(e.currentTarget.value) })}
        />
      </label>

      <label class="chk-row">
        <input
          type="checkbox"
          checked={draft.videoReactive ?? true}
          onchange={(e) => onChange({ videoReactive: e.currentTarget.checked })}
        />
        <span>Video-Reactive Reflection (Sample active MP4 light)</span>
      </label>
    {/if}
  </div>
</div>

<style>
  .fx-box {
    border: 1px solid var(--border-strong); border-radius: 6px; padding: 9px 11px;
    background: rgba(15, 23, 42, 0.35); display: flex; flex-direction: column; gap: 8px;
  }
  .fx-head { display: flex; align-items: center; justify-content: space-between; font-size: 11px; font-weight: 700; color: #93c5fd; text-transform: uppercase; letter-spacing: 0.05em; }
  .btn-test {
    height: 22px; padding: 0 8px; border: 1px solid #3b82f6; border-radius: 4px;
    background: rgba(59, 130, 246, 0.2); color: #dbeafe; font-size: 10.5px; cursor: pointer;
  }
  .fx-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 12px; }
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f select { height: 25px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .f input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .chk-row { grid-column: 1 / -1; display: flex; align-items: center; gap: 6px; font-size: 11.5px; color: var(--text-primary); cursor: pointer; }
</style>
