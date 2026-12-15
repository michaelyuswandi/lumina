<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { luxoraApi } from "../../lib/luxoraApi";
  import type { LuxoraConfig, LuxoraCue, LuxoraSceneSummary, LuxoraStatus, ProjectionSnapshot } from "../../lib/types";

  interface Props {
    config: LuxoraConfig;
    status: LuxoraStatus | null;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    onOpenSettings?: () => void;
  }

  let { config, status, onSnapshot, onOpenSettings }: Props = $props();

  let busy = $state(false);
  let localErr = $state<string | null>(null);
  let activeChaserId = $state("");
  let activeShowFilename = $state("");
  let activeAtmos = $state("normal");

  const ATMOS = ["normal", "tense", "holy", "joy", "battle", "sorrow"];

  async function fire(cue: LuxoraCue) {
    localErr = null;
    try {
      await luxoraApi.triggerCue(cue);
    } catch (e) {
      localErr = e instanceof Error ? e.message : String(e);
    }
  }

  function fireScene(sc: LuxoraSceneSummary) {
    void fire({
      action: "triggerScene",
      sceneId: sc.id,
      sceneLabel: `${sc.code} ${sc.name}`.trim(),
      fadeSec: sc.fadeInSec || 1.0,
    });
  }

  async function refresh() {
    busy = true;
    localErr = null;
    try {
      await luxoraApi.refreshCatalog();
    } catch (e) {
      localErr = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function togglePause() {
    try {
      const snap = await luxoraApi.updateConfig({ ...config, paused: !config.paused });
      onSnapshot?.(snap);
    } catch (e) {
      localErr = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<div class="lux-panel">
  <div class="lp-top">
    <div class="lp-state">
      <span class="dot" class:ok={status?.connected && !config.paused} class:paused={config.paused}></span>
      <span class="st-txt">
        {#if config.paused}Paused
        {:else if status?.connected}{status.readOnlyMode ? "Read-Only" : status.authOk ? "Synced" : "Needs PIN"}
        {:else}Offline{/if}
      </span>
      {#if status?.activeCueCode}
        <span class="cue-badge tabular">{status.activeCueCode}</span>
      {/if}
    </div>
    <div class="lp-btns">
      <button type="button" class="btn btn-compact" disabled={!status?.connected || config.paused} onclick={() => void fire({ action: "releaseToStandby", fadeSec: 1.2 })}>
        Standby
      </button>
      <button type="button" class="btn btn-compact" class:paused-btn={config.paused} onclick={() => void togglePause()}>
        {config.paused ? "Resume" : "Pause"}
      </button>
      <button type="button" class="btn btn-compact icon-only" title="Refresh Luxora Scenes" disabled={busy} onclick={() => void refresh()}>
        <Icon name="rotate-cw" size={11} />
      </button>
      {#if onOpenSettings}
        <button type="button" class="btn btn-compact icon-only" title="Luxora Settings" onclick={onOpenSettings}>
          <Icon name="settings" size={11} />
        </button>
      {/if}
    </div>
  </div>

  {#if localErr || status?.lastError}
    <div class="lp-err">{localErr ?? status?.lastError}</div>
  {/if}

  {#if status && status.scenes.length > 0}
    <div class="lp-scenes">
      {#each status.scenes as sc (sc.id)}
        <button
          type="button"
          class="sc-btn"
          class:active={status.activeSceneId === sc.id}
          disabled={!status.connected || config.paused || status.readOnlyMode}
          onclick={() => fireScene(sc)}
        >
          <span class="sc-dot" style:background={sc.accentHex || "#3b82f6"}></span>
          {#if sc.code}<span class="sc-code tabular">{sc.code}</span>{/if}
          <span class="sc-name">{sc.name}</span>
        </button>
      {/each}
    </div>
  {:else}
    <div class="lp-empty">
      {status?.connected ? "No scenes loaded from Luxora yet." : "Connect Luxora in Settings to pick scenes here."}
    </div>
  {/if}

  {#if status?.connected && !config.paused}
    <div class="lp-extras">
      <label class="ex-field">
        <span>Atmos</span>
        <select
          class="ex-sel"
          value={activeAtmos}
          onchange={(e) => {
            activeAtmos = e.currentTarget.value;
            void fire({ action: "setDramaAtmosphere", atmosphere: activeAtmos, bpm: null });
          }}
        >
          {#each ATMOS as a (a)}<option value={a}>{a}</option>{/each}
        </select>
      </label>

      {#if status.chasers.length > 0}
        <label class="ex-field">
          <span>Chaser</span>
          <select
            class="ex-sel"
            value={activeChaserId}
            onchange={(e) => {
              activeChaserId = e.currentTarget.value;
              void fire({ action: "controlChaser", chaserId: activeChaserId || null, bpm: null });
            }}
          >
            <option value="">Off / Stop</option>
            {#each status.chasers as ch (ch.id)}
              <option value={ch.id}>{ch.name}</option>
            {/each}
          </select>
        </label>
      {/if}

      {#if (status.showfiles?.length ?? 0) > 0}
        <label class="ex-field">
          <span>Show</span>
          <select
            class="ex-sel"
            value={activeShowFilename}
            onchange={(e) => {
              const fname = e.currentTarget.value;
              activeShowFilename = fname;
              if (!fname) return;
              const sf = status?.showfiles?.find((x) => x.filename === fname);
              void fire({ action: "loadShowfile", showFilename: fname, showName: sf?.name ?? fname });
            }}
          >
            <option value="">Load Showfile…</option>
            {#each status.showfiles ?? [] as sf (sf.filename)}
              <option value={sf.filename}>{sf.name || sf.filename}</option>
            {/each}
          </select>
        </label>
      {/if}
    </div>
  {/if}
</div>

<style>
  .lux-panel { padding: 8px 10px 10px; display: flex; flex-direction: column; gap: 7px; }
  .lp-top { display: flex; align-items: center; justify-content: space-between; gap: 6px; flex-wrap: wrap; }
  .lp-state { display: inline-flex; align-items: center; gap: 5px; font-size: 11px; font-weight: 600; color: var(--text-primary); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: #ef4444; flex-shrink: 0; }
  .dot.ok { background: #22c55e; }
  .dot.paused { background: #f59e0b; }
  .cue-badge { font-family: var(--font-mono); font-size: 10px; padding: 1px 5px; border-radius: 3px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .lp-btns { display: inline-flex; align-items: center; gap: 4px; }
  .icon-only { width: 24px; padding: 0; justify-content: center; }
  .paused-btn { border-color: var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .lp-err { padding: 4px 7px; border-radius: 4px; background: rgba(220, 38, 38, 0.14); border: 1px solid rgba(220, 38, 38, 0.35); color: #fca5a5; font-size: 10.5px; }
  .lp-scenes { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 5px; }
  .sc-btn { display: flex; align-items: center; gap: 5px; height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; cursor: pointer; text-align: left; min-width: 0; }
  .sc-btn:hover:not(:disabled) { background: var(--bg-row-hover); }
  .sc-btn:disabled { opacity: 0.48; cursor: default; }
  .sc-btn.active { border-color: var(--accent-live); background: var(--bg-row-selected); }
  .sc-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .sc-code { font-family: var(--font-mono); font-size: 10px; font-weight: 700; color: var(--text-secondary); flex-shrink: 0; }
  .sc-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .lp-empty { padding: 10px 6px; text-align: center; font-size: 11px; color: var(--text-muted); }
  .lp-extras { display: flex; flex-wrap: wrap; gap: 6px; padding-top: 4px; border-top: 1px solid var(--border-hairline); }
  .ex-field { display: inline-flex; align-items: center; gap: 4px; flex: 1 1 92px; min-width: 0; font-size: 10px; color: var(--text-secondary); }
  .ex-sel { flex: 1; min-width: 0; height: 22px; padding: 0 5px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 10.5px; outline: none; }
</style>
