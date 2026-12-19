<script lang="ts">
  import { clonePlain } from "../../../lib/presentationTypes";
  import { formatPropRoutingSummary } from "../../../lib/propRouting";
  import type { PropItem, PropRouting } from "../../../lib/propTypes";
  import type { OutputScreen } from "../../../lib/types";

  interface Props {
    prop: PropItem;
    screens: OutputScreen[];
    onSave: (routing: PropRouting) => void;
    onClose: () => void;
  }

  let { prop, screens, onSave, onClose }: Props = $props();

  let routing = $state<PropRouting>({ showOnProjector: true, showOnStream: true, showOnStage: false, screenIds: [] });
  let useSpecificScreens = $state(false);

  $effect(() => {
    routing = clonePlain(prop.routing);
    useSpecificScreens = prop.routing.screenIds.length > 0;
  });

  function toggleScreenId(id: string) {
    if (routing.screenIds.includes(id)) {
      routing = { ...routing, screenIds: routing.screenIds.filter((s) => s !== id) };
    } else {
      routing = { ...routing, screenIds: [...routing.screenIds, id] };
    }
  }

  let previewProp = $derived<PropItem>({
    ...prop,
    routing: useSpecificScreens ? routing : { ...routing, screenIds: [] },
  });
</script>

<div class="modal-backdrop" role="presentation" onclick={onClose}>
  <div
    class="showon-modal"
    role="dialog"
    tabindex="-1"
    aria-label="Show Prop On"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
  >
    <div class="m-hdr">
      <span>Show "{prop.name}" on</span>
      <button type="button" class="btn-icon" onclick={onClose}>×</button>
    </div>

    <div class="m-body">
      <label class="toggle-row">
        <div>
          <div class="t-title">Projector / In-Room (Main)</div>
          <div class="t-sub">Display on audience projector &amp; main LED screens</div>
        </div>
        <input type="checkbox" bind:checked={routing.showOnProjector} disabled={useSpecificScreens} />
      </label>

      <label class="toggle-row">
        <div>
          <div class="t-title">Stream / OBS / NDI</div>
          <div class="t-sub">Display on livestream browser source &amp; NDI feeds</div>
        </div>
        <input type="checkbox" bind:checked={routing.showOnStream} disabled={useSpecificScreens} />
      </label>

      <label class="toggle-row">
        <div>
          <div class="t-title">Stage / Confidence Monitor</div>
          <div class="t-sub">Opt-in for countdowns or alerts needed on stage</div>
        </div>
        <input type="checkbox" bind:checked={routing.showOnStage} disabled={useSpecificScreens} />
      </label>

      <div class="sep-line"></div>

      <label class="chk-head">
        <input
          type="checkbox"
          bind:checked={useSpecificScreens}
          onchange={() => {
            if (useSpecificScreens && routing.screenIds.length === 0) {
              const first = screens.find((s) => s.role === "main" || s.role === "obs");
              if (first) routing = { ...routing, screenIds: [first.id] };
            }
          }}
        />
        <span>Route to specific individual screens only</span>
      </label>

      {#if useSpecificScreens}
        <div class="scr-list">
          {#each screens as scr (scr.id)}
            <label class="scr-row">
              <input
                type="checkbox"
                checked={routing.screenIds.includes(scr.id)}
                onchange={() => toggleScreenId(scr.id)}
              />
              <span class="scr-name">{scr.name}</span>
              <span class="scr-pill">{scr.role.toUpperCase()}</span>
              <span class="scr-pill tr">{scr.transport.toUpperCase()}</span>
            </label>
          {/each}
        </div>
      {/if}

      <div class="summary-bar">
        Will appear on: <strong>{formatPropRoutingSummary(previewProp, screens)}</strong>
      </div>
    </div>

    <div class="m-ftr">
      <button type="button" class="btn" onclick={onClose}>Cancel</button>
      <button
        type="button"
        class="btn primary"
        onclick={() => onSave(useSpecificScreens ? routing : { ...routing, screenIds: [] })}
      >
        Save Routing
      </button>
    </div>
  </div>
</div>

<style>
  .modal-backdrop { position: fixed; inset: 0; z-index: 95; background: rgba(0, 0, 0, 0.65); display: flex; align-items: center; justify-content: center; }
  .showon-modal { width: 410px; max-width: 94vw; border-radius: 10px; border: 1px solid var(--border-strong); background: var(--bg-panel); box-shadow: 0 20px 50px rgba(0, 0, 0, 0.6); overflow: hidden; }
  .m-hdr, .m-ftr { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 10px 14px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); font-size: 13px; font-weight: 600; }
  .m-ftr { justify-content: flex-end; border-top: 1px solid var(--border-hairline); border-bottom: none; }
  .m-body { padding: 12px 14px; display: flex; flex-direction: column; gap: 10px; }
  .toggle-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 10px; border: 1px solid var(--border-hairline); border-radius: 7px; background: var(--bg-well); cursor: pointer; }
  .t-title { font-size: 12px; font-weight: 600; color: var(--text-primary); }
  .t-sub { font-size: 10.5px; color: var(--text-secondary); margin-top: 2px; }
  .sep-line { height: 1px; background: var(--border-hairline); }
  .chk-head { display: flex; align-items: center; gap: 7px; font-size: 11.5px; font-weight: 600; color: var(--text-primary); cursor: pointer; }
  .scr-list { display: flex; flex-direction: column; gap: 5px; max-height: 170px; overflow-y: auto; padding: 4px 0; }
  .scr-row { display: flex; align-items: center; gap: 7px; padding: 5px 8px; border-radius: 5px; background: var(--bg-well); border: 1px solid var(--border-hairline); font-size: 11.5px; cursor: pointer; }
  .scr-name { flex: 1; font-weight: 500; }
  .scr-pill { font-size: 9px; font-weight: 700; padding: 1px 5px; border-radius: 3px; background: rgba(59, 130, 246, 0.18); color: #93c5fd; }
  .scr-pill.tr { background: rgba(255, 255, 255, 0.08); color: var(--text-secondary); }
  .summary-bar { padding: 7px 10px; border-radius: 6px; background: rgba(255, 255, 255, 0.04); font-size: 11px; color: var(--text-secondary); }
  .summary-bar strong { color: var(--text-primary); }
  .btn.primary { background: rgba(59, 130, 246, 0.28); border-color: var(--accent-preview); color: #eff6ff; }
</style>
