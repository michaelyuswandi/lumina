<script lang="ts">
  import { onMount } from "svelte";
  import {
    checkForUpdates,
    initUpdaterVersion,
    installPendingUpdate,
    subscribeUpdater,
    type UpdaterSnapshot,
  } from "../../lib/updater";

  interface Props {
    outputOpen: boolean;
  }

  let { outputOpen }: Props = $props();
  let upd = $state<UpdaterSnapshot>({
    status: "idle",
    currentVersion: "0.1.8",
    availableVersion: null,
    releaseNotes: null,
    progressPct: null,
    message: null,
    lastCheckedAt: null,
  });

  let busy = $derived(upd.status === "checking" || upd.status === "downloading" || upd.status === "installing");

  onMount(() => {
    void initUpdaterVersion();
    return subscribeUpdater((next) => (upd = next));
  });
</script>

<div class="stg-section">
  <div class="stg-label"><span class="stg-label-dot" style="background:#06b6d4"></span>App Updates (GitHub Releases)</div>
  <div class="stg-group">
    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">
          Lumina <span class="ver-pill tabular">v{upd.currentVersion}</span>
          {#if upd.status === "available" && upd.availableVersion}
            <span class="ver-pill new tabular">v{upd.availableVersion} ready</span>
          {/if}
        </div>
        <div class="stg-sub">
          {#if upd.status === "checking"}Checking GitHub Releases…
          {:else if upd.status === "downloading"}Downloading update{upd.progressPct !== null ? ` (${upd.progressPct}%)` : "…"}
          {:else if upd.status === "installing"}{upd.message || "Installing & restarting…"}
          {:else if upd.status === "available"}A database backup (.db.bak) is created automatically before restarting.
          {:else if upd.status === "upToDate"}{upd.message || "Up to date."}
          {:else if upd.status === "error"}Update check failed: {upd.message}
          {:else}Manual install only — Lumina never restarts during worship.{/if}
        </div>
      </div>
      <div class="stg-ctrl">
        {#if upd.status === "available"}
          <button type="button" class="btn stg-primary" disabled={busy} onclick={() => void installPendingUpdate()}>
            Update &amp; Restart
          </button>
        {/if}
        <button type="button" class="btn" disabled={busy} onclick={() => void checkForUpdates(false)}>
          {upd.status === "checking" ? "Checking…" : "Check Now"}
        </button>
      </div>
    </div>

    {#if upd.status === "downloading" || upd.status === "installing"}
      <div class="stg-row col">
        <div class="upd-bar">
          <div class="upd-fill" style:width="{upd.progressPct ?? 45}%"></div>
        </div>
      </div>
    {/if}

    {#if upd.status === "available" && outputOpen}
      <div class="stg-row">
        <div class="stg-sub warn-txt">
          Output window is currently open. Close live output or finish your service before restarting.
        </div>
      </div>
    {/if}

    {#if upd.status === "available" && upd.releaseNotes}
      <div class="stg-row col">
        <div class="upd-notes">{upd.releaseNotes}</div>
      </div>
    {/if}
  </div>
</div>

<style>
  .stg-title { display: flex; align-items: center; gap: 7px; }
  .ver-pill {
    font-family: var(--font-mono); font-size: 9.5px; font-weight: 700;
    padding: 1px 6px; border-radius: 4px;
    background: var(--bg-well); border: 1px solid var(--border-strong); color: var(--text-secondary);
  }
  .ver-pill.new {
    background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg);
  }
  .upd-bar { width: 100%; height: 6px; border-radius: 99px; background: var(--bg-well); overflow: hidden; border: 1px solid var(--border-hairline); }
  .upd-fill { height: 100%; background: var(--accent-preview); transition: width 150ms ease; }
  .warn-txt { color: #fbbf24; }
  .upd-notes {
    width: 100%; max-height: 110px; overflow-y: auto; white-space: pre-wrap;
    font-size: 11px; line-height: 1.4; color: var(--text-secondary);
    padding: 6px 8px; border-radius: 5px; background: var(--bg-well); border: 1px solid var(--border-hairline);
  }
</style>
