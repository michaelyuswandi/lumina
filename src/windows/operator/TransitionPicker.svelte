<script lang="ts">
  import { untrack } from "svelte";
  import {
    DEFAULT_TRANSITION_CONFIG,
    DIRECTION_OPTIONS,
    TRANSITION_OPTIONS,
    directionVector,
    formatTransitionSummary,
    specForScope,
    wipeClipFrom,
  } from "../../lib/transitions";
  import {
    clonePlain,
    type MotionTransitionKind,
    type TransitionConfig,
    type TransitionDirection,
    type TransitionScope,
    type TransitionSpec,
  } from "../../lib/types";

  export type TransitionPickerMode = "workspace" | "item" | "slideIn" | "slideOut";

  interface Props {
    config: TransitionConfig;
    mode: TransitionPickerMode;
    initialScope?: TransitionScope;
    currentOverride?: TransitionSpec | null;
    targetLabel?: string;
    onSaveConfig: (next: TransitionConfig) => void;
    onApplyOverride?: (spec: TransitionSpec | null) => void;
    onClose: () => void;
  }

  let {
    config, mode, initialScope = "presentations", currentOverride = null,
    targetLabel = "", onSaveConfig, onApplyOverride, onClose,
  }: Props = $props();

  const SCOPES: Array<{ id: TransitionScope; label: string }> = [
    { id: "lyrics", label: "Lyrics" },
    { id: "scripture", label: "Scripture" },
    { id: "presentations", label: "Presentations" },
    { id: "media", label: "Media" },
    { id: "liveInput", label: "Inputs" },
  ];

  let draftCfg = $state<TransitionConfig>(clonePlain(untrack(() => config ?? DEFAULT_TRANSITION_CONFIG)));
  let activeScope = $state<TransitionScope>(untrack(() => initialScope));
  let hoveredKind = $state<MotionTransitionKind | null>(null);
  let favName = $state("");

  let activeSpec = $state<TransitionSpec>(
    untrack(() =>
      mode === "workspace"
        ? { ...specForScope(config, initialScope) }
        : { ...(currentOverride ?? specForScope(config, initialScope)) },
    ),
  );

  function selectScope(s: TransitionScope) {
    activeScope = s;
    activeSpec = { ...specForScope(draftCfg, s) };
  }

  function updateSpec(patch: Partial<TransitionSpec>) {
    activeSpec = { ...activeSpec, ...patch };
    if (mode === "workspace") {
      draftCfg = { ...draftCfg, [activeScope]: { ...activeSpec } };
    }
  }

  function pickKind(kind: MotionTransitionKind) {
    const meta = TRANSITION_OPTIONS.find((o) => o.kind === kind);
    updateSpec({ kind, durationMs: meta?.defaultMs ?? activeSpec.durationMs });
  }

  function resetCurrent() {
    const def = specForScope(DEFAULT_TRANSITION_CONFIG, activeScope);
    updateSpec({ ...def });
  }

  function saveFavorite() {
    const label = favName.trim() || formatTransitionSummary(activeSpec);
    const id = `fav-${Date.now().toString(36)}`;
    draftCfg = {
      ...draftCfg,
      favorites: [...draftCfg.favorites, { id, name: label, spec: { ...activeSpec } }],
    };
    favName = "";
    if (mode !== "workspace") onSaveConfig(draftCfg);
  }

  function removeFavorite(id: string) {
    draftCfg = { ...draftCfg, favorites: draftCfg.favorites.filter((f) => f.id !== id) };
    if (mode !== "workspace") onSaveConfig(draftCfg);
  }

  function applyAndClose() {
    if (mode === "workspace") {
      onSaveConfig(draftCfg);
    } else {
      onApplyOverride?.({ ...activeSpec });
    }
    onClose();
  }

  let selectedMeta = $derived(TRANSITION_OPTIONS.find((o) => o.kind === activeSpec.kind));
</script>

<div class="modal-backdrop" role="presentation" onclick={onClose}>
  <div class="tx-modal" role="dialog" aria-label="Transitions" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <header class="tx-head">
      <div class="tx-title-wrap">
        <span class="tx-title">Transitions</span>
        <span class="scope-badge">
          {#if mode === "workspace"}
            {SCOPES.find((s) => s.id === activeScope)?.label} default
          {:else}
            {targetLabel || (mode === "item" ? "Deck override" : mode === "slideIn" ? "Slide entrance" : "Slide exit")}
          {/if}
        </span>
      </div>
      <div class="tx-head-actions">
        {#if mode !== "workspace" && currentOverride}
          <button class="btn btn-compact" onclick={() => { onApplyOverride?.(null); onClose(); }}>Clear Override</button>
        {/if}
        <button class="btn-icon" aria-label="Close" onclick={onClose}>×</button>
      </div>
    </header>

    {#if mode === "workspace"}
      <div class="scope-tabs">
        {#each SCOPES as sc (sc.id)}
          <button class="scope-btn" class:active={activeScope === sc.id} onclick={() => selectScope(sc.id)}>
            {sc.label}
          </button>
        {/each}
      </div>
    {/if}

    <div class="tx-grid">
      {#each TRANSITION_OPTIONS as opt (opt.kind)}
        {@const isSel = activeSpec.kind === opt.kind}
        {@const animOn = isSel || hoveredKind === opt.kind}
        {@const vec = directionVector(activeSpec.direction)}
        {@const clip = wipeClipFrom(activeSpec.direction)}
        <button
          type="button"
          class="tx-tile"
          class:selected={isSel}
          onmouseenter={() => (hoveredKind = opt.kind)}
          onmouseleave={() => { if (hoveredKind === opt.kind) hoveredKind = null; }}
          onclick={() => pickKind(opt.kind)}
        >
          <div class="tile-stage">
            <span class="card-now">Now</span>
            <span
              class="card-next"
              class:animating={animOn}
              data-kind={opt.kind}
              style:--vx="{vec.x}%"
              style:--vy="{vec.y}%"
              style:--wclip={clip}
            >Next</span>
          </div>
          <span class="tile-name">{opt.label}</span>
        </button>
      {/each}
    </div>

    <div class="tuning-bar">
      <label class="dur-ctl">
        <span class="lbl">Duration</span>
        <input
          type="range" min="80" max="2400" step="20"
          value={activeSpec.durationMs}
          oninput={(e) => updateSpec({ durationMs: Number(e.currentTarget.value) })}
        />
        <span class="tabular val">{activeSpec.durationMs} ms</span>
      </label>

      {#if selectedMeta?.hasDirection}
        <div class="dir-pad">
          <span class="lbl">Direction</span>
          <div class="dir-btns">
            {#each DIRECTION_OPTIONS as d (d.dir)}
              <button
                type="button"
                class="dir-btn"
                class:active={activeSpec.direction === d.dir}
                title={d.label}
                onclick={() => updateSpec({ direction: d.dir as TransitionDirection })}
              >{d.glyph}</button>
            {/each}
          </div>
        </div>
      {/if}

      <button type="button" class="btn btn-compact" onclick={resetCurrent}>Reset</button>
    </div>

    <div class="fav-section">
      <div class="fav-head">
        <span class="lbl">Favorites</span>
        <div class="fav-add">
          <input class="fav-in" placeholder="Preset name…" bind:value={favName} />
          <button type="button" class="btn btn-compact" onclick={saveFavorite}>★ Save</button>
        </div>
      </div>
      <div class="fav-strip">
        {#each draftCfg.favorites as fav (fav.id)}
          <div class="fav-pill">
            <button type="button" class="fav-pick" onclick={() => updateSpec({ ...fav.spec })}>
              ★ {fav.name}
            </button>
            <button type="button" class="fav-del" title="Remove favorite" onclick={() => removeFavorite(fav.id)}>×</button>
          </div>
        {/each}
      </div>
    </div>

    <footer class="tx-foot">
      <span class="summary tabular">{formatTransitionSummary(activeSpec)}</span>
      <div class="foot-btns">
        <button type="button" class="btn" onclick={onClose}>Cancel</button>
        <button type="button" class="btn btn-primary" onclick={applyAndClose}>
          {mode === "workspace" ? "Save Transitions" : "Apply Transition"}
        </button>
      </div>
    </footer>
  </div>
</div>

<style>
  .modal-backdrop { position: fixed; inset: 0; z-index: 90; background: rgba(0, 0, 0, 0.62); display: flex; align-items: center; justify-content: center; }
  .tx-modal { width: min(560px, 94vw); background: var(--bg-panel); border: 1px solid var(--border-strong); border-radius: 8px; display: flex; flex-direction: column; overflow: hidden; box-shadow: 0 20px 50px rgba(0,0,0,0.6); }
  .tx-head { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); }
  .tx-title-wrap { display: flex; align-items: center; gap: 8px; }
  .tx-title { font-size: 13px; font-weight: 600; color: var(--text-primary); }
  .scope-badge { font-size: 10.5px; padding: 2px 7px; border-radius: 4px; background: rgba(59, 130, 246, 0.18); color: #93c5fd; border: 1px solid rgba(59, 130, 246, 0.35); }
  .tx-head-actions { display: flex; align-items: center; gap: 6px; }
  .scope-tabs { display: grid; grid-template-columns: repeat(5, 1fr); border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); }
  .scope-btn { height: 28px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 600; cursor: pointer; }
  .scope-btn:last-child { border-right: none; }
  .scope-btn.active { background: var(--bg-control); color: var(--text-primary); }
  .tx-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 8px; padding: 12px 14px; }
  .tx-tile { display: flex; flex-direction: column; gap: 5px; padding: 6px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); cursor: pointer; text-align: left; }
  .tx-tile:hover { border-color: var(--border-strong); background: var(--bg-row-hover); }
  .tx-tile.selected { border-color: var(--accent-preview); box-shadow: 0 0 0 1px var(--accent-preview); }
  .tile-stage { position: relative; height: 42px; border-radius: 4px; overflow: hidden; background: #101218; border: 1px solid var(--border-hairline); font-size: 10px; font-weight: 600; }
  .card-now, .card-next { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; }
  .card-now { background: #1c2230; color: #94a3b8; }
  .card-next { background: #1d4ed8; color: #fff; opacity: 0.92; }
  .card-next.animating[data-kind="fade"], .card-next.animating[data-kind="crossfade"] { animation: pvFade 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="zoom"] { animation: pvZoom 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="push"] { animation: pvPush 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="wipe"] { animation: pvWipe 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="door"] { animation: pvDoor 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="blurFade"] { animation: pvBlur 1.1s ease infinite alternate; }
  .card-next.animating[data-kind="ripple"] { animation: pvRipple 1.1s ease infinite alternate; }
  .tile-name { font-size: 11px; font-weight: 500; color: var(--text-primary); }
  .tuning-bar { display: flex; align-items: center; flex-wrap: wrap; gap: 10px; padding: 8px 14px; border-top: 1px solid var(--border-hairline); background: var(--bg-well); }
  .dur-ctl { display: flex; align-items: center; gap: 8px; flex: 1; min-width: 180px; }
  .dur-ctl input { flex: 1; accent-color: var(--accent-preview); }
  .lbl { font-size: 10.5px; color: var(--text-secondary); text-transform: uppercase; letter-spacing: 0.04em; }
  .val { font-size: 11px; color: var(--text-primary); min-width: 52px; text-align: right; }
  .dir-pad { display: flex; align-items: center; gap: 6px; }
  .dir-btns { display: flex; gap: 2px; }
  .dir-btn { width: 22px; height: 22px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-secondary); font-size: 11px; cursor: pointer; }
  .dir-btn.active { border-color: var(--accent-preview); color: #fff; background: rgba(59, 130, 246, 0.25); }
  .fav-section { padding: 8px 14px 10px; border-top: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 6px; }
  .fav-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .fav-add { display: flex; gap: 4px; }
  .fav-in { height: 22px; width: 130px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .fav-strip { display: flex; flex-wrap: wrap; gap: 5px; }
  .fav-pill { display: inline-flex; align-items: center; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); overflow: hidden; }
  .fav-pick { padding: 3px 7px; border: none; background: transparent; color: var(--text-primary); font-size: 10.5px; cursor: pointer; }
  .fav-pick:hover { background: var(--bg-row-hover); }
  .fav-del { padding: 3px 5px; border: none; border-left: 1px solid var(--border-hairline); background: transparent; color: var(--text-muted); font-size: 11px; cursor: pointer; }
  .tx-foot { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; border-top: 1px solid var(--border-hairline); background: var(--bg-well); }
  .summary { font-size: 11px; color: var(--text-secondary); }
  .foot-btns { display: flex; gap: 6px; }
  .btn-primary { background: rgba(59, 130, 246, 0.25); border-color: var(--accent-preview); color: #dbeafe; }

  @keyframes pvFade { from { opacity: 0; } to { opacity: 1; } }
  @keyframes pvZoom { from { opacity: 0; transform: scale(1.22); } to { opacity: 1; transform: scale(1); } }
  @keyframes pvPush { from { transform: translate(var(--vx), var(--vy)); } to { transform: translate(0, 0); } }
  @keyframes pvWipe { from { clip-path: var(--wclip); } to { clip-path: inset(0 0 0 0); } }
  @keyframes pvDoor { from { opacity: 0.2; transform: scaleX(0.1); } to { opacity: 1; transform: scaleX(1); } }
  @keyframes pvBlur { from { opacity: 0; filter: blur(6px); } to { opacity: 1; filter: blur(0); } }
  @keyframes pvRipple { from { clip-path: circle(0% at 50% 50%); } to { clip-path: circle(85% at 50% 50%); } }
</style>
