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
  let editing = $state(false);
  let localErr = $state<string | null>(null);

  let pinnedIds = $derived(config.pinnedSceneIds ?? []);
  let allScenes = $derived(status?.scenes ?? []);
  let visibleScenes = $derived(
    pinnedIds.length === 0
      ? allScenes
      : allScenes.filter((s) => pinnedIds.includes(s.id)),
  );

  async function fire(cue: LuxoraCue) {
    localErr = null;
    try { await luxoraApi.triggerCue(cue); }
    catch (e) { localErr = e instanceof Error ? e.message : String(e); }
  }

  function fireScene(sc: LuxoraSceneSummary) {
    void fire({
      action: "triggerScene",
      sceneId: sc.id,
      sceneLabel: `${sc.code} ${sc.name}`.trim(),
      fadeSec: sc.fadeInSec || 1.0,
    });
  }

  async function saveConfig(next: LuxoraConfig) {
    localErr = null;
    try {
      const snap = await luxoraApi.updateConfig(next);
      onSnapshot?.(snap);
    } catch (e) {
      localErr = e instanceof Error ? e.message : String(e);
    }
  }

  function togglePin(sceneId: string) {
    const cur = new Set(pinnedIds);
    if (cur.has(sceneId)) cur.delete(sceneId);
    else cur.add(sceneId);
    void saveConfig({ ...config, pinnedSceneIds: [...cur] });
  }

  async function refresh() {
    busy = true; localErr = null;
    try { await luxoraApi.refreshCatalog(); }
    catch (e) { localErr = e instanceof Error ? e.message : String(e); }
    finally { busy = false; }
  }
</script>

<div class="lux-panel">
  <div class="lp-top">
    <div class="lp-state">
      <span class="dot" class:ok={status?.connected && !config.paused && !status?.bridgeLocked} class:paused={config.paused || Boolean(status?.bridgeLocked)}></span>
      <span class="st-txt">
        {#if config.paused}Paused
        {:else if status?.connected}{status.bridgeLocked ? "FOH Locked" : status.readOnlyMode ? "Read-Only" : status.authOk ? "Synced" : "Needs PIN"}
        {:else}Offline{/if}
      </span>
      {#if status?.activeCueCode}
        <span class="cue-badge tabular">{status.activeCueCode}</span>
      {/if}
    </div>
    <div class="lp-btns">
      <button
        type="button"
        class="btn btn-compact"
        class:tl-on={config.syncDramaTimecode}
        title="Toggle Timeline Timecode Sync to Luxora"
        aria-pressed={config.syncDramaTimecode}
        onclick={() => void saveConfig({ ...config, syncDramaTimecode: !config.syncDramaTimecode })}
      >
        Timeline
      </button>
      <button type="button" class="btn btn-compact" disabled={!status?.connected || config.paused} onclick={() => void fire({ action: "releaseToStandby", fadeSec: 1.2 })}>
        Standby
      </button>
      <button
        type="button"
        class="btn btn-compact icon-only"
        class:edit-on={editing}
        title="Customize visible lighting buttons"
        onclick={() => (editing = !editing)}
      >
        <Icon name="pencil" size={11} />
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

  {#if editing}
    <div class="pin-bar">
      <span>Pick buttons to show ({pinnedIds.length === 0 ? "all" : `${pinnedIds.length} pinned`})</span>
      <div class="pin-acts">
        {#if pinnedIds.length > 0}
          <button type="button" class="lnk" onclick={() => void saveConfig({ ...config, pinnedSceneIds: [] })}>Show All</button>
        {/if}
        <button type="button" class="lnk done" onclick={() => (editing = false)}>Done</button>
      </div>
    </div>
    {#if allScenes.length > 0}
      <div class="lp-scenes">
        {#each allScenes as sc (sc.id)}
          {@const pinned = pinnedIds.includes(sc.id)}
          <button type="button" class="sc-btn" class:pinned onclick={() => togglePin(sc.id)}>
            <span class="pin-check">{pinned ? "✓" : "+"}</span>
            <span class="sc-dot" style:background={sc.accentHex || "#3b82f6"}></span>
            <span class="sc-name">{sc.code ? `${sc.code} ` : ""}{sc.name}</span>
          </button>
        {/each}
      </div>
    {:else}
      <div class="lp-empty">Connect Luxora first to select buttons.</div>
    {/if}
  {:else if visibleScenes.length > 0}
    <div class="lp-scenes">
      {#each visibleScenes as sc (sc.id)}
        <button
          type="button"
          class="sc-btn"
          class:active={status?.activeSceneId === sc.id}
          disabled={!status?.connected || config.paused || status?.readOnlyMode || status?.bridgeLocked}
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
      {status?.connected ? "No buttons selected. Click the pencil icon to choose scenes." : "Connect Luxora in Settings to pick scenes here."}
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
  .tl-on { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .edit-on { border-color: var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .lp-err { padding: 4px 7px; border-radius: 4px; background: rgba(220, 38, 38, 0.14); border: 1px solid rgba(220, 38, 38, 0.35); color: #fca5a5; font-size: 10.5px; }
  .pin-bar { display: flex; align-items: center; justify-content: space-between; font-size: 10.5px; color: var(--text-secondary); padding: 2px 2px 0; }
  .pin-acts { display: inline-flex; gap: 8px; }
  .lnk { border: none; background: transparent; color: var(--text-muted); font-size: 10.5px; cursor: pointer; padding: 0; }
  .lnk.done { color: var(--accent-preview); font-weight: 600; }
  .lp-scenes { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 5px; }
  .sc-btn { display: flex; align-items: center; gap: 5px; height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; cursor: pointer; text-align: left; min-width: 0; }
  .sc-btn:hover:not(:disabled) { background: var(--bg-row-hover); }
  .sc-btn:disabled { opacity: 0.48; cursor: default; }
  .sc-btn.active { border-color: var(--accent-live); background: var(--bg-row-selected); }
  .sc-btn.pinned { border-color: var(--accent-preview); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .pin-check { font-family: var(--font-mono); font-size: 10px; font-weight: 700; width: 10px; flex-shrink: 0; }
  .sc-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .sc-code { font-family: var(--font-mono); font-size: 10px; font-weight: 700; color: var(--text-secondary); flex-shrink: 0; }
  .sc-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .lp-empty { padding: 10px 6px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
