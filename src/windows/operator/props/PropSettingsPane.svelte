<script lang="ts">
  import { formatPropRoutingSummary } from "../../../lib/propRouting";
  import type { PropItem } from "../../../lib/propTypes";
  import type { MotionTransitionKind, OutputScreen, TransitionDirection, TransitionSpec } from "../../../lib/types";

  interface Props {
    prop: PropItem;
    screens: OutputScreen[];
    onUpdate: (patch: Partial<PropItem>) => void;
    onOpenShowOn: () => void;
  }

  let { prop, screens, onUpdate, onOpenShowOn }: Props = $props();

  const TX_KINDS: MotionTransitionKind[] = ["cut", "fade", "crossfade", "zoom", "push", "wipe", "blurFade"];
  const TX_DIRS: TransitionDirection[] = ["left", "right", "up", "down"];
  const CATEGORIES = ["Branding", "Countdown", "Notice", "Composition"];
  const AUTO_PRESETS = [5, 10, 15, 30, 60];

  let autoClearOn = $derived((prop.autoClearSec ?? 0) > 0);
  let matchEnter = $derived(prop.exitTransition === null);

  function updateEnter(patch: Partial<TransitionSpec>) {
    onUpdate({ enterTransition: { ...prop.enterTransition, ...patch } });
  }

  function updateExit(patch: Partial<TransitionSpec>) {
    const base = prop.exitTransition ?? prop.enterTransition;
    onUpdate({ exitTransition: { ...base, ...patch } });
  }
</script>

<div class="p-pane">
  <div class="sec">
    <div class="sec-h">IDENTITY &amp; GROUP</div>
    <label class="fld">
      <span>Name</span>
      <input value={prop.name} oninput={(e) => onUpdate({ name: e.currentTarget.value })} />
    </label>
    <div class="row2">
      <label class="fld">
        <span>Category</span>
        <select value={prop.category || "Notice"} onchange={(e) => onUpdate({ category: e.currentTarget.value })}>
          {#each CATEGORIES as c (c)}<option value={c}>{c}</option>{/each}
        </select>
      </label>
      <label class="fld">
        <span>Hotkey</span>
        <select value={prop.hotkey ?? ""} onchange={(e) => onUpdate({ hotkey: e.currentTarget.value || null })}>
          <option value="">None</option>
          {#each [1,2,3,4,5,6,7,8,9] as n (n)}
            <option value={`Alt+${n}`}>Alt+{n}</option>
          {/each}
        </select>
      </label>
    </div>
    <div class="row2">
      <label class="fld">
        <span>Mutex Group</span>
        <input placeholder="e.g. lower-third" value={prop.mutexGroup ?? ""} oninput={(e) => onUpdate({ mutexGroup: e.currentTarget.value || null })} />
      </label>
      <label class="fld">
        <span>Z-Order</span>
        <input type="number" min="0" max="999" value={prop.zOrder} oninput={(e) => onUpdate({ zOrder: Number(e.currentTarget.value) || 0 })} />
      </label>
    </div>
  </div>

  <div class="sec">
    <div class="sec-h">AUTO-CLEAR TIMER</div>
    <label class="chk">
      <input
        type="checkbox"
        checked={autoClearOn}
        onchange={(e) => onUpdate({ autoClearSec: e.currentTarget.checked ? (prop.autoClearSec || 15) : null })}
      />
      <span>Auto-clear prop after seconds</span>
    </label>
    {#if autoClearOn}
      <div class="preset-row">
        {#each AUTO_PRESETS as sec (sec)}
          <button type="button" class="mini-pill" class:sel={prop.autoClearSec === sec} onclick={() => onUpdate({ autoClearSec: sec })}>{sec}s</button>
        {/each}
        <input
          class="sec-in tabular"
          type="number"
          min="1"
          max="3600"
          value={prop.autoClearSec ?? 15}
          oninput={(e) => onUpdate({ autoClearSec: Math.max(1, Number(e.currentTarget.value) || 1) })}
        />
      </div>
    {/if}
  </div>

  <div class="sec">
    <div class="sec-h">ENTER TRANSITION</div>
    <div class="row3">
      <select value={prop.enterTransition.kind} onchange={(e) => updateEnter({ kind: e.currentTarget.value as MotionTransitionKind })}>
        {#each TX_KINDS as k (k)}<option value={k}>{k}</option>{/each}
      </select>
      <input type="number" min="0" max="3000" step="40" value={prop.enterTransition.durationMs} oninput={(e) => updateEnter({ durationMs: Math.max(0, Number(e.currentTarget.value) || 0) })} />
      <select value={prop.enterTransition.direction} onchange={(e) => updateEnter({ direction: e.currentTarget.value as TransitionDirection })}>
        {#each TX_DIRS as d (d)}<option value={d}>{d}</option>{/each}
      </select>
    </div>

    <div class="sec-h mt">EXIT TRANSITION</div>
    <label class="chk">
      <input
        type="checkbox"
        checked={matchEnter}
        onchange={(e) => onUpdate({ exitTransition: e.currentTarget.checked ? null : { ...prop.enterTransition } })}
      />
      <span>Match enter transition</span>
    </label>
    {#if !matchEnter && prop.exitTransition}
      <div class="row3">
        <select value={prop.exitTransition.kind} onchange={(e) => updateExit({ kind: e.currentTarget.value as MotionTransitionKind })}>
          {#each TX_KINDS as k (k)}<option value={k}>{k}</option>{/each}
        </select>
        <input type="number" min="0" max="3000" step="40" value={prop.exitTransition.durationMs} oninput={(e) => updateExit({ durationMs: Math.max(0, Number(e.currentTarget.value) || 0) })} />
        <select value={prop.exitTransition.direction} onchange={(e) => updateExit({ direction: e.currentTarget.value as TransitionDirection })}>
          {#each TX_DIRS as d (d)}<option value={d}>{d}</option>{/each}
        </select>
      </div>
    {/if}
  </div>

  <div class="sec">
    <div class="sec-h">ROUTING &amp; SAFETY</div>
    <button type="button" class="route-btn" onclick={onOpenShowOn}>
      <span>Show on:</span>
      <strong>{formatPropRoutingSummary(prop, screens)}</strong>
    </button>
    <label class="chk">
      <input type="checkbox" checked={prop.overridePolicy.hideOnBlackout} onchange={(e) => onUpdate({ overridePolicy: { ...prop.overridePolicy, hideOnBlackout: e.currentTarget.checked } })} />
      <span>Hide on Blackout (F4 / Esc)</span>
    </label>
    <label class="chk">
      <input type="checkbox" checked={prop.overridePolicy.hideOnLogo} onchange={(e) => onUpdate({ overridePolicy: { ...prop.overridePolicy, hideOnLogo: e.currentTarget.checked } })} />
      <span>Hide on Logo Mode (F3)</span>
    </label>
    <label class="chk">
      <input type="checkbox" checked={prop.overridePolicy.hideOnClearText} onchange={(e) => onUpdate({ overridePolicy: { ...prop.overridePolicy, hideOnClearText: e.currentTarget.checked } })} />
      <span>Hide on Clear Text (F2)</span>
    </label>
  </div>
</div>

<style>
  .p-pane { display: flex; flex-direction: column; gap: 12px; }
  .sec { display: flex; flex-direction: column; gap: 6px; padding-bottom: 10px; border-bottom: 1px solid var(--border-hairline); }
  .sec:last-child { border-bottom: none; }
  .sec-h { font-size: 9.5px; font-weight: 700; letter-spacing: 0.08em; color: var(--text-muted); }
  .sec-h.mt { margin-top: 4px; }
  .fld { display: flex; flex-direction: column; gap: 3px; font-size: 10.5px; color: var(--text-secondary); }
  .fld input, .fld select, .row3 select, .row3 input, .sec-in {
    height: 25px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px;
    background: var(--bg-well); color: var(--text-primary); font-size: 11px; min-width: 0;
  }
  .row2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .row3 { display: grid; grid-template-columns: 1.2fr 0.9fr 0.9fr; gap: 5px; }
  .chk { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--text-primary); cursor: pointer; }
  .preset-row { display: flex; align-items: center; gap: 4px; }
  .mini-pill { height: 22px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; cursor: pointer; }
  .mini-pill.sel { border-color: var(--accent-preview); background: var(--bg-row-selected); color: var(--text-primary); }
  .sec-in { width: 52px; margin-left: auto; }
  .route-btn { display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 6px 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-secondary); font-size: 11px; cursor: pointer; }
  .route-btn strong { color: #93c5fd; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
