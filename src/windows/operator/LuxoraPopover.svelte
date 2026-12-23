<script lang="ts">
  import { luxoraApi } from "../../lib/luxoraApi";
  import type { LuxoraConfig, LuxoraSceneSummary, LuxoraStatus } from "../../lib/luxoraTypes";

  interface Props {
    config: LuxoraConfig;
    status: LuxoraStatus | null;
    anchorLeft?: number;
    onTogglePause: () => void;
    onOpenSettings: () => void;
    onClose: () => void;
  }

  let { config, status, anchorLeft = 260, onTogglePause, onOpenSettings, onClose }: Props = $props();

  async function fireScene(sc: LuxoraSceneSummary) {
    try {
      await luxoraApi.triggerCue({
        action: "triggerScene",
        sceneId: sc.id,
        sceneLabel: `${sc.code} ${sc.name}`.trim(),
        fadeSec: sc.fadeInSec || 1.0,
      });
    } catch {}
  }

  async function releaseStandby() {
    try {
      await luxoraApi.triggerCue({ action: "releaseToStandby", fadeSec: 1.2 });
    } catch {}
  }
</script>

<div class="lux-pop-back" role="presentation" onclick={onClose}>
  <div class="lux-pop" style:left="min({anchorLeft}px, calc(100vw - 322px))" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <div class="lp-hdr">
      <div class="lp-title">
        <span class="dot" class:ok={status?.connected && !config.paused && !status?.bridgeLocked} class:paused={config.paused || Boolean(status?.bridgeLocked)}></span>
        <span>Luxora Bridge</span>
      </div>
      <span class="lp-host mono">{config.host || "No IP"}:{config.port}</span>
    </div>

    <div class="lp-status">
      <div><strong>Status:</strong> {config.paused ? "Paused by Operator" : status?.connected ? (status.authOk ? (status.bridgeLocked ? "Connected (FOH Locked)" : status.readOnlyMode ? "Connected (Read-Only)" : "Connected") : "Connected (PIN required)") : "Offline"}</div>
      {#if status?.bridgeLocked}<div class="lp-warn">FOH Override aktif — trigger dari Lumina dikunci di Luxora</div>{:else if status?.readOnlyMode}<div class="lp-warn">Mode Read-Only aktif di Luxora</div>{/if}
      {#if status?.activeSceneName}<div><strong>Scene:</strong> {status.activeSceneName}</div>{/if}
      {#if status?.activeCueCode}<div><strong>Timeline Cue:</strong> {status.activeCueCode}{status.nextCueCode ? ` → Next ${status.nextCueCode}` : ""}</div>{/if}
      {#if status?.lastError}<div class="lp-err">{status.lastError}</div>{/if}
    </div>

    <div class="lp-actions">
      <button type="button" class="btn btn-compact" onclick={onTogglePause}>
        {config.paused ? "Resume Sync" : "Pause Sync"}
      </button>
      <button type="button" class="btn btn-compact" disabled={!status?.connected} onclick={() => void releaseStandby()}>
        Standby
      </button>
      <button type="button" class="btn btn-compact" onclick={() => { onClose(); onOpenSettings(); }}>
        Settings…
      </button>
    </div>

    {#if status && status.scenes.length > 0}
      <div class="lp-sec">Quick Scenes ({status.scenes.length})</div>
      <div class="lp-scenes">
        {#each status.scenes as sc (sc.id)}
          <button type="button" class="lp-sc" class:active={status.activeSceneId === sc.id} onclick={() => void fireScene(sc)}>
            <span class="sc-dot" style:background={sc.accentHex || "#3b82f6"}></span>
            <span class="mono">{sc.code}</span>
            <span class="sc-n">{sc.name}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .lux-pop-back { position: fixed; inset: 0; z-index: 55; }
  .lux-pop { position: fixed; top: 42px; width: 310px; max-width: calc(100vw - 24px); padding: 10px; border-radius: 8px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 12px 32px rgba(0,0,0,0.34); display: flex; flex-direction: column; gap: 8px; }
  .lp-hdr { display: flex; align-items: center; justify-content: space-between; font-size: 12px; font-weight: 600; color: var(--text-primary); }
  .lp-title { display: inline-flex; align-items: center; gap: 6px; }
  .lp-host { font-size: 10.5px; color: var(--text-muted); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: #ef4444; }
  .dot.ok { background: #22c55e; }
  .dot.paused { background: #f59e0b; }
  .lp-status { font-size: 11px; color: var(--text-secondary); display: flex; flex-direction: column; gap: 2px; padding: 6px 8px; border-radius: 5px; background: var(--bg-well); border: 1px solid var(--border-hairline); }
  .lp-err { color: #f87171; }
  .lp-warn { color: #fbbf24; }
  .lp-actions { display: flex; gap: 6px; }
  .lp-sec { font-size: 10px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: var(--text-muted); }
  .lp-scenes { display: grid; grid-template-columns: 1fr 1fr; gap: 4px; max-height: 196px; overflow-y: auto; }
  .lp-sc { display: flex; align-items: center; gap: 5px; padding: 4px 7px; border: 1px solid var(--border-hairline); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; cursor: pointer; text-align: left; }
  .lp-sc:hover { background: var(--bg-row-hover); }
  .lp-sc.active { border-color: var(--accent-live); background: var(--bg-row-selected); }
  .sc-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .sc-n { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mono { font-family: var(--font-mono); }
</style>
