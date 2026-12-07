<script lang="ts">
  import { onMount } from "svelte";
  import { api, pickBibleFile, pickDirectory, pickTxtSongFiles } from "../../lib/ipc";
  import type { BibleStatus, EwScanReport, ImportConflictMode, ImportResult, ProjectionSnapshot } from "../../lib/types";

  interface Props {
    onApplied: (snap: ProjectionSnapshot, msg: string) => void;
  }

  let { onApplied }: Props = $props();

  let conflictMode = $state<ImportConflictMode>("skipExisting");
  let scanReport = $state<EwScanReport | null>(null);
  let importResult = $state<ImportResult | null>(null);
  let bibleStatus = $state<BibleStatus | null>(null);
  let bibleVersion = $state("TB");
  let bibleMsg = $state<string | null>(null);
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);

  async function refreshBible() { bibleStatus = await api.getBibleStatus(); }

  async function handleImportBible() {
    errorMsg = null; bibleMsg = null;
    try {
      const path = await pickBibleFile();
      if (!path) return;
      busy = true;
      const ver = bibleVersion.trim() || "TB";
      bibleStatus = await api.importBibleFile(path, ver);
      bibleMsg = `Bible "${ver}" imported (${bibleStatus.totalVerses} total verses).`;
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
    finally { busy = false; }
  }

  onMount(() => { void refreshBible(); });

  async function handleScanEw() {
    errorMsg = null; importResult = null;
    try {
      const folder = await pickDirectory("Select EasyWorship Data Folder (containing Songs.db)");
      if (!folder) return;
      busy = true;
      scanReport = await api.scanEwFolder(folder);
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
      scanReport = null;
    } finally { busy = false; }
  }

  async function handleExecuteEw() {
    if (!scanReport) return;
    errorMsg = null; busy = true;
    try {
      const res = await api.importEwFolder(scanReport.folderPath, conflictMode);
      importResult = res;
      onApplied(res.snapshot, `EW Import: +${res.added} added, ${res.updated} updated, ${res.skipped} skipped`);
      scanReport = await api.scanEwFolder(scanReport.folderPath);
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
    finally { busy = false; }
  }

  async function handleImportTxt() {
    errorMsg = null; importResult = null;
    try {
      const files = await pickTxtSongFiles();
      if (files.length === 0) return;
      busy = true;
      const res = await api.importTxtFiles(files, conflictMode);
      importResult = res;
      onApplied(res.snapshot, `TXT Import: +${res.added} added, ${res.updated} updated, ${res.skipped} skipped`);
    } catch (err) { errorMsg = err instanceof Error ? err.message : String(err); }
    finally { busy = false; }
  }
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>Bible &amp; Song Import</h3>
    <p>Manage offline Bible translations and import songs from EasyWorship or text files.</p>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#6366f1"></span>Bible Translations</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Installed Offline Bibles</div>
          <div class="stg-sub tabular">
            {#if bibleStatus}
              {bibleStatus.versions.length > 0 ? bibleStatus.versions.join(", ") : "None"} • {bibleStatus.totalVerses.toLocaleString()} verses indexed
            {:else}
              Loading Bible index…
            {/if}
          </div>
        </div>
        <div class="stg-ctrl">
          <input class="ver-in" placeholder="Code (e.g. NIV)" bind:value={bibleVersion} />
          <button class="btn" disabled={busy} onclick={() => void handleImportBible()}>Import Bible…</button>
        </div>
      </div>
    </div>
    {#if bibleMsg}<div class="stg-banner-ok">{bibleMsg}</div>{/if}
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>Import Behavior</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">When a matching song already exists</div>
          <div class="stg-sub">Choose whether to skip duplicates or overwrite lyrics</div>
        </div>
        <div class="stg-seg">
          <button class="stg-seg-btn" class:active={conflictMode === "skipExisting"} onclick={() => (conflictMode = "skipExisting")}>Skip Duplicates</button>
          <button class="stg-seg-btn" class:active={conflictMode === "overwriteExisting"} onclick={() => (conflictMode = "overwriteExisting")}>Overwrite</button>
        </div>
      </div>
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>Sources</div>
    <div class="stg-group">
      <div class="stg-row col">
        <div class="stg-ctrl" style="justify-content: space-between; width: 100%;">
          <div class="stg-info">
            <div class="stg-title">EasyWorship 6 / 7 Database</div>
            <div class="stg-sub">Reads Songs.db &amp; SongWords.db safely (read-only)</div>
          </div>
          <button class="btn" disabled={busy} onclick={handleScanEw}>{busy ? "Scanning…" : "Choose Folder"}</button>
        </div>
        {#if scanReport}
          <div class="scan-card">
            <div class="stg-path">{scanReport.folderPath}</div>
            <div class="scan-meta tabular">
              <span>Found: <strong>{scanReport.totalFound}</strong></span>
              <span>New: <strong>{scanReport.newCount}</strong></span>
              <span>Existing: <strong>{scanReport.existingCount}</strong></span>
            </div>
            {#if scanReport.sampleTitles.length > 0}
              <div class="stg-sub">{scanReport.sampleTitles.join(" • ")}</div>
            {/if}
            <div style="display: flex; justify-content: flex-end;">
              <button class="btn stg-primary" disabled={busy} onclick={handleExecuteEw}>Import into Songs</button>
            </div>
          </div>
        {/if}
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Plain Text Batch (.txt)</div>
          <div class="stg-sub">Supports # Title, [Verse 1], [Chorus], and --- song dividers</div>
        </div>
        <button class="btn" disabled={busy} onclick={handleImportTxt}>Select .txt Files</button>
      </div>
    </div>
  </div>

  {#if importResult}
    <div class="stg-banner-ok tabular">Done: {importResult.added} added, {importResult.updated} updated, {importResult.skipped} skipped.</div>
  {/if}
  {#if errorMsg}<div class="stg-banner-err">{errorMsg}</div>{/if}
</div>

<style>
  .scan-card { padding: 10px; border-radius: 7px; border: 1px solid var(--border-strong); background: var(--bg-well); display: flex; flex-direction: column; gap: 7px; }
  .scan-meta { display: flex; gap: 16px; font-size: 11.5px; color: var(--text-secondary); }
  .scan-meta strong { color: var(--text-primary); }
  .ver-in { width: 90px; height: 28px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; }
</style>
