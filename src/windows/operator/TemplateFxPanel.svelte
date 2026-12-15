<script lang="ts">
  import type {
    BlendModeType,
    PresentationTemplate,
    SlideTransitionType,
    TextExitStyle,
    TextFinishStyle,
    TextIdleMotion,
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
    <span>Motion &amp; Render FX</span>
    <button type="button" class="btn-test" onclick={onTestSlide}>▶ Test</button>
  </div>

  <div class="fx-grid">
    <label class="f full">
      <span>Engine Mode</span>
      <select value={mode} onchange={(e) => onChange({ renderMode: e.currentTarget.value as TextRenderMode })}>
        <option value="flat">Flat Classic (Default)</option>
        <option value="kinetic">Kinetic Glow Motion</option>
        <option value="stage3d">3D Reflective Stage (Three.js)</option>
      </select>
    </label>

    <label class="f full">
      <span>Slide Transition (In)</span>
      <select
        value={draft.transitionType ?? "fade"}
        onchange={(e) => onChange({ transitionType: e.currentTarget.value as SlideTransitionType })}
      >
        <option value="fade">Smooth Fade</option>
        <option value="autoSection">Motion: Auto Kinetic by Section (Verse/Chorus/Bridge)</option>
        <option value="letterCascade">Motion: Letter Cascade</option>
        <option value="kineticSplit">Motion: Kinetic Split (Light / Bold Italic)</option>
        <option value="chorusEcho">Motion: Chorus Echo Stack (5-Layer)</option>
        <option value="accentFrame">Motion: Accent Line Frame</option>
        <option value="wordRise">Motion: Word Rise</option>
        <option value="wordBlur">Motion: Word Blur</option>
        <option value="softTypewriter">Motion: Soft Typewriter</option>
        <option value="horizonSplit">Horizon Split Reveal</option>
        <option value="cinemaTracking">Cinema Letter Tracking</option>
        <option value="staggerLines">Stagger Per-Line</option>
        <option value="blurRise">Cinema Blur-Rise</option>
        <option value="zoomDepth">Zoom Depth Push</option>
        <option value="slideUp">Slide Up</option>
        <option value="sweepWipe">Light Sweep Wipe</option>
        <option value="cut">Instant Cut</option>
      </select>
    </label>

    <label class="f">
      <span>Exit Style (Out)</span>
      <select
        value={draft.exitStyle ?? "softFade"}
        onchange={(e) => onChange({ exitStyle: e.currentTarget.value as TextExitStyle })}
      >
        <option value="softFade">Soft Fade (Pure)</option>
        <option value="blurOut">Blur Dissolve</option>
        <option value="driftUp">Drift Up</option>
        <option value="driftDown">Drift Down</option>
        <option value="zoomOut">Zoom Out</option>
        <option value="cut">Instant Cut</option>
      </select>
    </label>

    <label class="f">
      <span>Idle Hold Motion</span>
      <select
        value={draft.idleMotion ?? "none"}
        onchange={(e) => onChange({ idleMotion: e.currentTarget.value as TextIdleMotion })}
      >
        <option value="none">Static (None)</option>
        <option value="breathe">Worship Breathe</option>
        <option value="float">Gentle Float</option>
      </select>
    </label>

    <label class="f">
      <span>Enter Dur ({draft.transitionMs ?? 380}ms)</span>
      <input
        type="range" min="120" max="1200" step="20"
        value={draft.transitionMs ?? 380}
        oninput={(e) => onChange({ transitionMs: Number(e.currentTarget.value) })}
      />
    </label>

    <label class="f">
      <span>Exit Dur ({draft.exitMs ?? 320}ms)</span>
      <input
        type="range" min="80" max="2000" step="40"
        value={draft.exitMs ?? 320}
        oninput={(e) => onChange({ exitMs: Number(e.currentTarget.value) })}
      />
    </label>

    <label class="f">
      <span>Stagger ({draft.lineStaggerMs ?? 45}ms)</span>
      <input
        type="range" min="0" max="100" step="5"
        value={draft.lineStaggerMs ?? 45}
        oninput={(e) => onChange({ lineStaggerMs: Number(e.currentTarget.value) })}
      />
    </label>

    <label class="f">
      <span>BG Fade ({draft.bgTransitionMs != null ? `${draft.bgTransitionMs}ms` : "Auto"})</span>
      <input
        type="range" min="0" max="2400" step="100"
        value={draft.bgTransitionMs ?? 1000}
        oninput={(e) => onChange({ bgTransitionMs: Number(e.currentTarget.value) })}
      />
    </label>

    <label class="f">
      <span>BG Speed ({(draft.bgPlaybackRate ?? 1.0).toFixed(2)}×)</span>
      <input
        type="range" min="0.25" max="2.0" step="0.05"
        value={draft.bgPlaybackRate ?? 1.0}
        oninput={(e) => onChange({ bgPlaybackRate: Number(e.currentTarget.value) })}
      />
    </label>

    <label class="f">
      <span>BG Blur ({draft.bgBlurPx ?? 0}px)</span>
      <input
        type="range" min="0" max="16" step="1"
        value={draft.bgBlurPx ?? 0}
        oninput={(e) => onChange({ bgBlurPx: Number(e.currentTarget.value) })}
      />
    </label>

    {#if mode !== "flat"}
      <label class="f">
        <span>Text Finish</span>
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
          <option value="normal">Normal</option>
          <option value="screen">Screen (Glow)</option>
          <option value="soft-light">Soft Light</option>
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
        <span>3D Depth ({draft.depth3dPx ?? 8}px)</span>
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
        <span>Particles ({Math.round((draft.particleAmount ?? 0.45) * 100)}%)</span>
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
        <span>Video-Reactive Reflection</span>
      </label>
    {/if}
  </div>
</div>

<style>
  .fx-box {
    border: 1px solid var(--border-strong); border-radius: 6px; padding: 9px 10px;
    background: rgba(15, 23, 42, 0.35); display: flex; flex-direction: column; gap: 8px;
  }
  .fx-head { display: flex; align-items: center; justify-content: space-between; font-size: 10.5px; font-weight: 700; color: #93c5fd; text-transform: uppercase; letter-spacing: 0.05em; }
  .btn-test {
    height: 22px; padding: 0 8px; border: 1px solid #3b82f6; border-radius: 4px;
    background: rgba(59, 130, 246, 0.2); color: #dbeafe; font-size: 10.5px; cursor: pointer;
  }
  .btn-test:hover { background: rgba(59, 130, 246, 0.35); }
  .fx-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px 10px; }
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 10.5px; color: var(--text-secondary); min-width: 0; }
  .f.full { grid-column: 1 / -1; }
  .f select { height: 26px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; width: 100%; }
  .f select option { background: var(--bg-panel); color: var(--text-primary); }
  .f input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .chk-row { grid-column: 1 / -1; display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--text-primary); cursor: pointer; }
</style>
