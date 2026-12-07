<script lang="ts">
  import { onMount } from "svelte";
  import { revealItemInDir } from "@tauri-apps/plugin-opener";
  import { api, pickBackupDbPath } from "../../lib/ipc";
  import type { ProjectionSnapshot, StorageStats } from "../../lib/types";

  interface Props {
    copyMediaOnImport: boolean;
    onUpdated: (snap: ProjectionSnapshot, msg: string) => void;
    onSetCopyMedia: (enabled: boolean) => void;
  }

  let { copyMediaOnImport, onUpdated, onSetCopyMedia }: Props = $props();

  let stats = $state<StorageStats | null>(null);
  let confirmClearAll = $state(false);
  let statusMsg = $state<string | null>(null);
  let errorMsg = $state<string | null>(null);

  function formatBytes(bytes: number): string {
    if (bytes < 1024) return `${bytes} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
    return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }

  async function refresh() { stats = await api.getStorageStats(); }

  async function handleBackup() {
    errorMsg = null; statusMsg = null;
    try {
      const dest = await pickBackupDbPath();
      if (!dest) return;
      await api.backupDatabase(dest);
      statusMsg = `Database backed up to ${dest}`;
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
  }

  async function handleConsolidate() {
    errorMsg = null;
    try {
      const res = await api.consolidateExternalMedia();
      await refresh();
      statusMsg = `Copied ${res.copied} external media file(s) into Lumina folder.`;
      onUpdated(res.snapshot, `Consolidated ${res.copied} media files`);
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
  }

  async function handleClearSamples() {
    errorMsg = null;
    try {
      const snap = await api.clearSampleSongs();
      await refresh();
      statusMsg = "Sample songs removed.";
      onUpdated(snap, "Removed sample songs");
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
  }

  async function handleClearAll() {
    errorMsg = null; confirmClearAll = false;
    try {
      const snap = await api.clearAllSongs();
      await refresh();
      statusMsg = "All songs cleared from library.";
      onUpdated(snap, "Cleared song library");
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
  }

  async function handleCleanTempCache() {
    errorMsg = null;
    try {
      const snap = await api.clearEphemeralCache();
      await refresh();
      statusMsg = "Temporary schedule cache cleaned.";
      onUpdated(snap, "Cleaned temp schedule cache");
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
  }

  onMount(() => { void refresh(); });
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>Media &amp; Storage</h3>
    <p>Control local media copying, disk usage, and SQLite database backups.</p>
  </div>

  {#if stats}
    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>Locations &amp; Footprint</div>
      <div class="stg-group">
        <div class="stg-row col">
          <div class="path-head">
            <div class="stg-title">SQLite Database &amp; Managed Media Folder</div>
            <div class="stg-ctrl">
              <button class="btn btn-compact" onclick={() => void revealItemInDir(stats!.dbPath)}>Reveal DB</button>
              <button class="btn btn-compact" onclick={() => void revealItemInDir(stats!.mediaDir)}>Open Media</button>
            </div>
          </div>
          <div class="stg-path" title={stats.dbPath}>{stats.dbPath}</div>
          <div class="stg-path" title={stats.mediaDir}>{stats.mediaDir}</div>
        </div>
        <div class="stg-metrics tabular">
          <div class="stg-metric"><span class="stg-k" style="color:#3b82f6">Database</span><span class="stg-v">{formatBytes(stats.dbSizeBytes)}</span></div>
          <div class="stg-metric"><span class="stg-k" style="color:#10b981">Media Folder</span><span class="stg-v">{formatBytes(stats.mediaSizeBytes)}</span></div>
          <div class="stg-metric"><span class="stg-k" style="color:#f59e0b">Temp Cache</span><span class="stg-v">{formatBytes(stats.ephemeralSizeBytes)}</span></div>
          <div class="stg-metric"><span class="stg-k" style="color:#8b5cf6">Songs / Media</span><span class="stg-v">{stats.songCount} / {stats.mediaCount}</span></div>
        </div>
      </div>
    </div>
  {/if}

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>Media Policy</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Copy imported media into Lumina folder</div>
          <div class="stg-sub">Recommended: prevents broken files if USB drives or source folders move</div>
        </div>
        <label class="stg-switch" aria-label="Copy imported media into Lumina folder">
          <input type="checkbox" checked={copyMediaOnImport} onchange={(e) => onSetCopyMedia(e.currentTarget.checked)} />
          <span class="stg-track"></span>
        </label>
      </div>
      {#if stats && stats.externalMediaCount > 0}
        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Consolidate External Media ({stats.externalMediaCount})</div>
            <div class="stg-sub">Copy previously linked external files into Lumina's managed folder</div>
          </div>
          <button class="btn stg-primary" onclick={() => void handleConsolidate()}>Copy All Now</button>
        </div>
      {/if}
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#f59e0b"></span>Database Maintenance</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Clean Temporary Schedule Cache ({stats ? `${stats.ephemeralCount} item • ${formatBytes(stats.ephemeralSizeBytes)}` : "…"})</div>
          <div class="stg-sub">Removes temporary PDF slides, guest videos, and images from Schedule &amp; disk</div>
        </div>
        <button class="btn" disabled={!stats || (stats.ephemeralSizeBytes === 0 && stats.ephemeralCount === 0)} onclick={() => void handleCleanTempCache()}>Clean Cache</button>
      </div>
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Export Backup</div>
          <div class="stg-sub">Create a compacted standalone SQLite copy via VACUUM INTO</div>
        </div>
        <button class="btn" onclick={() => void handleBackup()}>Export .db</button>
      </div>
      {#if stats && stats.sampleCount > 0}
        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Remove Sample Songs ({stats.sampleCount})</div>
            <div class="stg-sub">Deletes starter songs while keeping your imported library intact</div>
          </div>
          <button class="btn" onclick={() => void handleClearSamples()}>Remove Samples</button>
        </div>
      {/if}
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Clear All Songs</div>
          <div class="stg-sub">Deletes all songs from SQLite (keeps imported media files)</div>
        </div>
        {#if confirmClearAll}
          <div class="stg-ctrl">
            <button class="btn" onclick={() => (confirmClearAll = false)}>Cancel</button>
            <button class="btn stg-danger" onclick={() => void handleClearAll()}>Confirm Clear</button>
          </div>
        {:else}
          <button class="btn stg-danger" onclick={() => (confirmClearAll = true)}>Clear Songs</button>
        {/if}
      </div>
    </div>
  </div>

  {#if statusMsg}<div class="stg-banner-ok">{statusMsg}</div>{/if}
  {#if errorMsg}<div class="stg-banner-err">{errorMsg}</div>{/if}
</div>

<style>
  .path-head { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
</style>
