<script lang="ts">
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type {
    BlendModeType,
    SongStyleOverride,
    TextExitStyle,
    TextFinishStyle,
    TextIdleMotion,
  } from "../../lib/types";
  import StyleSliderRow from "./StyleSliderRow.svelte";

  interface Props {
    resolved: ResolvedRenderStyle;
    ov: SongStyleOverride;
    onChangeOverride: (next: SongStyleOverride) => void;
  }

  let { resolved, ov, onChangeOverride }: Props = $props();
</script>

<div class="fx-box">
  <div class="fx-head">Exit, Idle &amp; Render FX Override</div>

  <div class="ctrl-row">
    <span class="lbl" class:overridden={ov.exitStyle != null || ov.idleMotion != null}>Exit / Idle</span>
    <div class="inline-grow">
      <select
        class="sel"
        value={ov.exitStyle ?? ""}
        onchange={(e) =>
          onChangeOverride({
            ...ov,
            exitStyle: (e.currentTarget.value || null) as TextExitStyle | null,
          })}
      >
        <option value="">Exit ({resolved.exitStyle})</option>
        <option value="softFade">Soft Fade</option>
        <option value="blurOut">Blur Dissolve</option>
        <option value="driftUp">Drift Up</option>
        <option value="driftDown">Drift Down</option>
        <option value="zoomOut">Zoom Out</option>
        <option value="cut">Instant Cut</option>
      </select>
      <select
        class="sel"
        value={ov.idleMotion ?? ""}
        onchange={(e) =>
          onChangeOverride({
            ...ov,
            idleMotion: (e.currentTarget.value || null) as TextIdleMotion | null,
          })}
      >
        <option value="">Idle ({resolved.idleMotion})</option>
        <option value="none">Static</option>
        <option value="breathe">Breathe</option>
        <option value="float">Float</option>
      </select>
    </div>
  </div>

  <StyleSliderRow
    label="Exit Dur"
    value={resolved.exitMs}
    min={80}
    max={2000}
    step={40}
    display={`${resolved.exitMs}ms`}
    isOverridden={ov.exitMs != null}
    onChange={(v) => onChangeOverride({ ...ov, exitMs: v })}
    onReset={() => onChangeOverride({ ...ov, exitMs: null })}
  />

  <div class="ctrl-row">
    <span class="lbl" class:overridden={ov.textFinish != null || ov.blendMode != null}>Finish</span>
    <div class="inline-grow">
      <select
        class="sel"
        value={ov.textFinish ?? ""}
        onchange={(e) =>
          onChangeOverride({
            ...ov,
            textFinish: (e.currentTarget.value || null) as TextFinishStyle | null,
          })}
      >
        <option value="">Inherit ({resolved.textFinish})</option>
        <option value="solid">Crisp Solid</option>
        <option value="glow">Ambient Glow</option>
        <option value="depth3d">3D Extruded</option>
        <option value="reflectiveGlass">Reflective Glass</option>
        <option value="gradient">Gradient Luminous</option>
      </select>
      <select
        class="sel"
        value={ov.blendMode ?? ""}
        onchange={(e) =>
          onChangeOverride({
            ...ov,
            blendMode: (e.currentTarget.value || null) as BlendModeType | null,
          })}
      >
        <option value="">Blend ({resolved.blendMode})</option>
        <option value="normal">Normal</option>
        <option value="screen">Screen</option>
        <option value="soft-light">Soft Light</option>
      </select>
    </div>
  </div>

  <StyleSliderRow
    label="Stagger"
    value={resolved.lineStaggerMs}
    min={0}
    max={100}
    step={5}
    display={`${resolved.lineStaggerMs}ms`}
    isOverridden={ov.lineStaggerMs != null}
    onChange={(v) => onChangeOverride({ ...ov, lineStaggerMs: v })}
    onReset={() => onChangeOverride({ ...ov, lineStaggerMs: null })}
  />

  <StyleSliderRow
    label="Glow"
    value={resolved.glowStrength}
    min={0}
    max={1}
    step={0.05}
    display={`${Math.round(resolved.glowStrength * 100)}%`}
    isOverridden={ov.glowStrength != null}
    onChange={(v) => onChangeOverride({ ...ov, glowStrength: v })}
    onReset={() => onChangeOverride({ ...ov, glowStrength: null })}
  />

  {#if resolved.renderMode !== "flat"}
    <StyleSliderRow
      label="3D Depth"
      value={resolved.depth3dPx}
      min={0}
      max={24}
      step={1}
      display={`${resolved.depth3dPx}px`}
      isOverridden={ov.depth3dPx != null}
      onChange={(v) => onChangeOverride({ ...ov, depth3dPx: v })}
      onReset={() => onChangeOverride({ ...ov, depth3dPx: null })}
    />

    <StyleSliderRow
      label="Tilt"
      value={resolved.perspectiveTilt}
      min={0}
      max={1}
      step={0.05}
      display={`${Math.round(resolved.perspectiveTilt * 100)}%`}
      isOverridden={ov.perspectiveTilt != null}
      onChange={(v) => onChangeOverride({ ...ov, perspectiveTilt: v })}
      onReset={() => onChangeOverride({ ...ov, perspectiveTilt: null })}
    />
  {/if}
</div>

<div class="fx-box">
  <div class="fx-head">Background Motion Override</div>

  <StyleSliderRow
    label="BG Speed"
    value={resolved.bgPlaybackRate}
    min={0.25}
    max={2.0}
    step={0.05}
    display={`${resolved.bgPlaybackRate.toFixed(2)}×`}
    isOverridden={ov.bgPlaybackRate != null}
    onChange={(v) => onChangeOverride({ ...ov, bgPlaybackRate: v })}
    onReset={() => onChangeOverride({ ...ov, bgPlaybackRate: null })}
  />

  <StyleSliderRow
    label="BG Blur"
    value={resolved.bgBlurPx}
    min={0}
    max={16}
    step={1}
    display={`${resolved.bgBlurPx}px`}
    isOverridden={ov.bgBlurPx != null}
    onChange={(v) => onChangeOverride({ ...ov, bgBlurPx: v })}
    onReset={() => onChangeOverride({ ...ov, bgBlurPx: null })}
  />

  <StyleSliderRow
    label="BG Fade"
    value={resolved.bgTransitionMs ?? 1000}
    min={0}
    max={2400}
    step={100}
    display={ov.bgTransitionMs != null ? `${ov.bgTransitionMs}ms` : "Auto"}
    isOverridden={ov.bgTransitionMs != null}
    onChange={(v) => onChangeOverride({ ...ov, bgTransitionMs: v })}
    onReset={() => onChangeOverride({ ...ov, bgTransitionMs: null })}
  />
</div>

<style>
  .fx-box { display: flex; flex-direction: column; gap: 7px; padding: 9px 10px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); }
  .fx-head { font-size: 10px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); padding-bottom: 2px; border-bottom: 1px solid var(--border-hairline); }
  .ctrl-row { display: grid; grid-template-columns: 74px minmax(0, 1fr); align-items: center; gap: 8px; }
  .lbl { font-size: 11px; color: var(--text-secondary); white-space: nowrap; }
  .lbl.overridden { color: var(--accent-preview); font-weight: 600; }
  .inline-grow { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .sel { flex: 1; min-width: 0; height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; outline: none; }
</style>
