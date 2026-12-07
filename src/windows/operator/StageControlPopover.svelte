<script lang="ts">
  import type { StageControlState } from "../../lib/types";

  interface Props {
    stageControl: StageControlState;
    onUpdate: (opts: {
      alertText?: string;
      alertActive?: boolean;
      timerDurationSec?: number;
      timerAction?: "start" | "pause" | "reset";
    }) => void;
    onClose: () => void;
  }

  let { stageControl, onUpdate, onClose }: Props = $props();
  let draftAlert = $state("");

  $effect(() => {
    draftAlert = stageControl.alertText;
  });

  const presets = [
    { label: "5m", sec: 300 },
    { label: "10m", sec: 600 },
    { label: "15m", sec: 900 },
    { label: "30m", sec: 1800 },
  ];
</script>

<div class="stage-pop-backdrop" role="presentation" onclick={onClose}>
  <div
    class="stage-pop"
    role="dialog"
    aria-label="Stage Monitor Controls"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
  >
    <div class="pop-head">
      <span>Stage Alert &amp; Timer</span>
      <button class="btn-icon" onclick={onClose}>×</button>
    </div>

    <div class="pop-section">
      <label class="lbl" for="stage-alert-input">Stage Alert Message (Musicians / WL only)</label>
      <div class="row-gap">
        <input
          id="stage-alert-input"
          class="txt-input"
          placeholder="e.g. Mic 2 battery low / 5m left"
          bind:value={draftAlert}
          onkeydown={(e) => {
            if (e.key === "Enter") onUpdate({ alertText: draftAlert, alertActive: true });
          }}
        />
        <button
          class="btn btn-compact"
          class:active-alert={stageControl.alertActive}
          onclick={() =>
            onUpdate({ alertText: draftAlert, alertActive: !stageControl.alertActive })}
        >
          {stageControl.alertActive ? "Hide" : "Show"}
        </button>
      </div>
    </div>

    <div class="pop-section">
      <div class="lbl">Countdown Timer</div>
      <div class="row-gap">
        {#each presets as p (p.sec)}
          <button
            class="btn btn-compact tabular"
            class:active-chip={stageControl.timerDurationSec === p.sec}
            onclick={() => onUpdate({ timerDurationSec: p.sec })}
          >
            {p.label}
          </button>
        {/each}
      </div>
      <div class="row-gap">
        <button
          class="btn btn-compact active-chip"
          onclick={() => onUpdate({ timerAction: stageControl.timerRunning ? "pause" : "start" })}
        >
          {stageControl.timerRunning ? "Pause Timer" : "Start Timer"}
        </button>
        <button class="btn btn-compact" onclick={() => onUpdate({ timerAction: "reset" })}>
          Reset
        </button>
      </div>
    </div>
  </div>
</div>

<style>
  .stage-pop-backdrop { position: fixed; inset: 0; z-index: 70; }
  .stage-pop {
    position: fixed;
    top: 42px;
    left: 140px;
    width: 310px;
    padding: 10px 12px;
    border-radius: 7px;
    background: var(--bg-panel);
    border: 1px solid var(--border-strong);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.55);
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .pop-head { display: flex; align-items: center; justify-content: space-between; font-size: 12px; font-weight: 600; }
  .pop-section { display: flex; flex-direction: column; gap: 6px; padding-top: 8px; border-top: 1px solid var(--border-hairline); }
  .lbl { font-size: 10.5px; color: var(--text-secondary); }
  .row-gap { display: flex; align-items: center; gap: 5px; }
  .txt-input { flex: 1; min-width: 0; height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; outline: none; }
  .active-chip { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .active-alert { border-color: var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); }
</style>
