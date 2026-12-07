<script lang="ts">
  import type { AudioPlaylist } from "../../lib/types";

  interface Props {
    playlists: AudioPlaylist[];
    activePlaylistId: string | null | undefined;
    queueCount: number;
    onLoad: (playlistId: string) => void;
    onSave: (id: string | null, name: string) => void;
    onDelete: (playlistId: string) => void;
  }

  let { playlists, activePlaylistId, queueCount, onLoad, onSave, onDelete }: Props = $props();
  let creating = $state(false);
  let draftName = $state("");

  let activePlaylist = $derived(
    activePlaylistId ? (playlists.find((p) => p.id === activePlaylistId) ?? null) : null,
  );

  function submitSave() {
    const name = draftName.trim();
    if (!name) return;
    onSave(null, name);
    draftName = "";
    creating = false;
  }
</script>

<aside class="pl-side" aria-label="Saved Audio Playlists">
  <div class="pl-head">
    <span class="pl-hdr">PLAYLISTS</span>
    <button
      class="pl-add"
      title="Save current queue as a new named playlist"
      disabled={queueCount === 0}
      onclick={() => { draftName = ""; creating = true; }}
    >
      + Save
    </button>
  </div>

  {#if creating}
    <div class="pl-form">
      <input
        class="pl-input"
        placeholder="e.g. Pre-Service…"
        bind:value={draftName}
        onkeydown={(e) => {
          if (e.key === "Enter") submitSave();
          else if (e.key === "Escape") creating = false;
        }}
      />
      <div class="pl-form-acts">
        <button class="pl-btn ok" disabled={!draftName.trim()} onclick={submitSave}>Save</button>
        <button class="pl-btn" onclick={() => (creating = false)}>Cancel</button>
      </div>
    </div>
  {/if}

  <div class="pl-list">
    <div class="pl-row" class:active={!activePlaylist}>
      <span class="pl-name">Active Queue</span>
      <span class="pl-cnt tabular">{queueCount}</span>
    </div>

    {#each playlists as pl (pl.id)}
      {@const isActive = pl.id === activePlaylistId}
      <div class="pl-row" class:active={isActive}>
        <button class="pl-pick" onclick={() => onLoad(pl.id)} title="Load playlist '{pl.name}'">
          <span class="pl-name">{pl.name}</span>
          <span class="pl-cnt tabular">{pl.trackIds.length}</span>
        </button>
        {#if isActive}
          <button
            class="pl-ico"
            title="Update '{pl.name}' with current queue"
            disabled={queueCount === 0}
            onclick={() => onSave(pl.id, pl.name)}
          >↻</button>
        {/if}
        <button class="pl-ico del" title="Delete '{pl.name}'" onclick={() => onDelete(pl.id)}>✕</button>
      </div>
    {/each}

    {#if playlists.length === 0 && !creating}
      <div class="pl-hint">Add tracks to queue, then click <b>+ Save</b> to create Pre-Service or Prayer playlists.</div>
    {/if}
  </div>
</aside>

<style>
  .pl-side { display: flex; flex-direction: column; width: 205px; flex-shrink: 0; border-right: 1px solid var(--border-hairline); background: var(--bg-nav); min-height: 0; }
  .pl-head { display: flex; align-items: center; justify-content: space-between; padding: 9px 10px; border-bottom: 1px solid var(--border-hairline); }
  .pl-hdr { font-size: 10.5px; font-weight: 700; letter-spacing: 0.06em; color: var(--text-muted); }
  .pl-add { border: 1px solid var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-radius: 4px; padding: 2px 7px; font-size: 10.5px; font-weight: 600; cursor: pointer; }
  .pl-add:disabled { opacity: 0.35; cursor: default; }
  .pl-form { padding: 8px; border-bottom: 1px solid var(--border-hairline); display: flex; flex-direction: column; gap: 6px; background: var(--bg-panel); }
  .pl-input { width: 100%; height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; outline: none; }
  .pl-form-acts { display: flex; gap: 4px; justify-content: flex-end; }
  .pl-btn { border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-secondary); border-radius: 4px; padding: 2px 8px; font-size: 10.5px; cursor: pointer; }
  .pl-btn.ok { background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-color: var(--badge-blue-border); }
  .pl-list { flex: 1; overflow-y: auto; padding: 6px; display: flex; flex-direction: column; gap: 3px; }
  .pl-row { display: flex; align-items: center; gap: 3px; border-radius: 5px; padding: 4px 6px; color: var(--text-secondary); font-size: 12px; }
  .pl-row:hover { background: var(--bg-row-hover); color: var(--text-primary); }
  .pl-row.active { background: var(--bg-row-selected); color: var(--badge-blue-fg); font-weight: 600; }
  .pl-pick { flex: 1; min-width: 0; display: flex; align-items: center; justify-content: space-between; gap: 6px; border: none; background: transparent; color: inherit; font: inherit; cursor: pointer; text-align: left; padding: 0; }
  .pl-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .pl-cnt { font-size: 10.5px; color: var(--text-muted); font-family: var(--font-mono); flex-shrink: 0; }
  .pl-row.active .pl-cnt { color: var(--badge-blue-fg); }
  .pl-ico { border: none; background: transparent; color: var(--text-muted); font-size: 11px; padding: 1px 4px; border-radius: 3px; cursor: pointer; }
  .pl-ico:hover:not(:disabled) { color: var(--text-primary); background: var(--bg-row-hover); }
  .pl-ico.del:hover { color: var(--badge-live-fg); background: var(--badge-live-bg); }
  .pl-hint { padding: 10px 6px; font-size: 11px; color: var(--text-muted); line-height: 1.45; }
</style>
