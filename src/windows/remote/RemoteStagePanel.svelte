<script lang="ts">
  import { onMount } from "svelte";
  import type { StageControlState } from "../../lib/types";

  interface Props {
    stage: StageControlState;
    canEditAlert: boolean;
    canEditTimer: boolean;
    onAct: (payload: Record<string, unknown>, msg?: string) => void;
  }

  let { stage, canEditAlert, canEditTimer, onAct }: Props = $props();
  let alertDraft = $state("");
  let nowMs = $state(Date.now());

  onMount(() => {
    alertDraft = stage.alertText || "";
    const id = setInterval(() => { nowMs = Date.now(); }, 500);
    return () => clearInterval(id);
  });

  let remainingSec = $derived.by(() => {
    if (!stage.timerRunning || !stage.timerTargetEpochMs) return stage.timerRemainingSec;
    return Math.max(0, Math.ceil((stage.timerTargetEpochMs - nowMs) / 1000));
  });

  function fmtSec(sec: number): string {
    const s = Math.max(0, Math.floor(sec));
    const h = Math.floor(s / 3600);
    const m = Math.floor((s % 3600) / 60);
    const rem = s % 60;
    return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}` : `${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
  }
</script>

{#if stage.alertActive && stage.alertText}
  <div class="alert-banner">
    <span class="ab-tag">STAGE ALERT</span>
    <span class="ab-txt">{stage.alertText}</span>
  </div>
{/if}

<div class="st-card">
  <div class="st-top">
    <span class="st-lbl">STAGE TIMER</span>
    <span class="st-clock tabular" class:run={stage.timerRunning} class:zero={remainingSec === 0 && stage.timerDurationSec > 0}>
      {fmtSec(remainingSec)}
    </span>
    {#if canEditTimer}
      <div class="st-btns">
        <button class="st-btn primary" onclick={() => onAct({ type: "stageTimer", timerAction: stage.timerRunning ? "pause" : "start" })}>
          {stage.timerRunning ? "Pause" : "Start"}
        </button>
        <button class="st-btn" onclick={() => onAct({ type: "stageTimer", timerAction: "reset" })}>Reset</button>
      </div>
    {/if}
  </div>
  {#if canEditTimer}
    <div class="preset-row">
      {#each [3, 5, 10, 15, 30] as mins (mins)}
        <button class="p-btn tabular" onclick={() => onAct({ type: "stageTimer", timerDurationSec: mins * 60 }, `Timer ${mins}m`)}>{mins}m</button>
      {/each}
    </div>
  {/if}
</div>

{#if canEditAlert}
  <div class="alert-row">
    <input class="al-in" placeholder="Stage Alert message..." bind:value={alertDraft} />
    <button class="mini-btn" onclick={() => onAct({ type: "stageAlert", alertText: alertDraft, alertActive: true }, "Alert sent")}>Send</button>
    {#if stage.alertActive}
      <button class="mini-btn danger" onclick={() => onAct({ type: "stageAlert", alertActive: false }, "Alert cleared")}>Clear</button>
    {/if}
  </div>
{/if}

<style>
  .alert-banner { display: flex; align-items: center; gap: 8px; padding: 9px 12px; border-radius: 9px; border: 1px solid #f59e0b; background: rgba(180, 83, 9, 0.28); color: #fef3c7; }
  .ab-tag { font-size: 9.5px; font-weight: 800; padding: 2px 6px; border-radius: 4px; background: #d97706; color: #fff; flex-shrink: 0; }
  .ab-txt { font-size: 13px; font-weight: 600; }
  .st-card { display: flex; flex-direction: column; gap: 8px; padding: 10px 12px; border: 1px solid #262b36; border-radius: 10px; background: #141820; }
  .st-top { display: flex; align-items: center; gap: 8px; }
  .st-lbl { font-size: 10px; font-weight: 700; color: #94a3b8; letter-spacing: 0.05em; }
  .st-clock { font-size: 20px; font-weight: 800; color: #e2e8f0; margin-right: auto; }
  .st-clock.run { color: #4ade80; }
  .st-clock.zero { color: #f87171; }
  .st-btns { display: flex; gap: 6px; }
  .st-btn { height: 30px; padding: 0 11px; border-radius: 6px; border: 1px solid #334155; background: #1e293b; color: #f8fafc; font-size: 12px; font-weight: 700; cursor: pointer; }
  .st-btn.primary { background: #2563eb; border-color: #3b82f6; }
  .preset-row { display: grid; grid-template-columns: repeat(5, 1fr); gap: 5px; }
  .p-btn { height: 28px; border-radius: 6px; border: 1px solid #2d3340; background: #0f131a; color: #cbd5e1; font-size: 11.5px; font-weight: 600; cursor: pointer; }
  .alert-row { display: flex; gap: 6px; flex-wrap: wrap; }
  .al-in { flex: 1; min-width: 140px; height: 34px; padding: 0 10px; border-radius: 7px; border: 1px solid #334155; background: #0f131a; color: #f8fafc; font-size: 13px; }
  .mini-btn { height: 34px; padding: 0 12px; border-radius: 7px; border: 1px solid #334155; background: #1a202c; color: #e2e8f0; font-size: 12px; font-weight: 600; cursor: pointer; }
  .mini-btn.danger { border-color: #dc2626; color: #fecaca; }
</style>
