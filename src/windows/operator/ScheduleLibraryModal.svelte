<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import {
    scheduleLibraryApi,
    type ActiveScheduleMeta,
    type SavedScheduleMeta,
  } from "../../lib/scheduleLibraryApi";
  import type { ProjectionSnapshot } from "../../lib/types";

  interface Props {
    currentItemCount: number;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
    onActiveMetaChange?: (meta: ActiveScheduleMeta) => void;
    onClose: () => void;
  }

  let { currentItemCount, onSnapshot, onActiveMetaChange, onClose }: Props = $props();

  let items = $state<SavedScheduleMeta[]>([]);
  let active = $state<ActiveScheduleMeta>({ id: null, name: null, filePath: null });
  let newName = $state("");
  let editingId = $state<string | null>(null);
  let editingName = $state("");
  let confirmDeleteId = $state<string | null>(null);
  let busy = $state(false);
  let err = $state<string | null>(null);

  function fmtDate(ms: number): string {
    if (!ms) return "—";
    try {
      return new Date(ms).toLocaleString(undefined, {
        month: "short", day: "numeric", hour: "2-digit", minute: "2-digit",
      });
    } catch { return "—"; }
  }

  function applyState(nextActive: ActiveScheduleMeta, nextItems: SavedScheduleMeta[]) {
    active = nextActive;
    items = nextItems;
    onActiveMetaChange?.(nextActive);
  }

  async function run<T>(fn: () => Promise<T>, onOk: (val: T) => void) {
    busy = true; err = null;
    try { onOk(await fn()); }
    catch (e) { err = e instanceof Error ? e.message : String(e); }
    finally { busy = false; }
  }

  onMount(() => {
    void run(() => scheduleLibraryApi.getLibrary(), (st) => {
      applyState(st.active, st.items);
      if (st.active.name) newName = st.active.name;
    });
  });

  function saveCurrent(asNew: boolean) {
    const trimmed = newName.trim() || active.name || `Schedule ${items.length + 1}`;
    const targetId = asNew ? null : active.id;
    void run(
      () => scheduleLibraryApi.saveToLibrary(targetId, trimmed),
      (st) => { applyState(st.active, st.items); newName = trimmed; },
    );
  }

  function loadOne(item: SavedScheduleMeta) {
    void run(
      () => scheduleLibraryApi.loadSaved(item.id),
      (res) => {
        applyState(res.active, res.items);
        onSnapshot(res.snapshot, `Loaded schedule "${item.name}"`);
        onClose();
      },
    );
  }

  function commitRename(id: string) {
    const t = editingName.trim();
    editingId = null;
    if (!t) return;
    void run(() => scheduleLibraryApi.renameSaved(id, t), (st) => applyState(st.active, st.items));
  }

  function duplicateOne(id: string) {
    void run(() => scheduleLibraryApi.duplicateSaved(id), (st) => applyState(st.active, st.items));
  }

  function deleteOne(id: string) {
    if (confirmDeleteId !== id) { confirmDeleteId = id; return; }
    confirmDeleteId = null;
    void run(() => scheduleLibraryApi.deleteSaved(id), (st) => applyState(st.active, st.items));
  }

  function startBlank() {
    void run(
      () => scheduleLibraryApi.newBlank(),
      (res) => {
        applyState(res.active, res.items);
        newName = "";
        onSnapshot(res.snapshot, "New blank schedule ready");
        onClose();
      },
    );
  }
</script>

<div class="modal-backdrop" role="presentation" onclick={onClose}>
  <div class="schlib-modal" role="dialog" aria-label="Schedule Library" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <div class="hdr">
      <div class="hdr-title">
        <Icon name="book-open" size={14} />
        <span>Schedule Library</span>
        <span class="badge tabular">{items.length}</span>
      </div>
      <button type="button" class="btn-icon" aria-label="Close" onclick={onClose}><Icon name="x" size={14} /></button>
    </div>

    <div class="save-bar">
      <input
        class="name-in"
        placeholder="Name for current schedule ({currentItemCount} items)…"
        bind:value={newName}
        onkeydown={(e) => { if (e.key === "Enter") saveCurrent(!active.id); }}
      />
      {#if active.id}
        <button type="button" class="btn btn-compact primary" disabled={busy} onclick={() => saveCurrent(false)}>
          <Icon name="save" size={11} /> Save
        </button>
      {/if}
      <button type="button" class="btn btn-compact" disabled={busy} onclick={() => saveCurrent(true)}>
        <Icon name="plus" size={11} /> Save As New
      </button>
      <button type="button" class="btn btn-compact" disabled={busy} onclick={startBlank}>Blank</button>
    </div>

    {#if active.name || active.filePath}
      <div class="active-hint">
        {#if active.name}Active in Library: <strong>{active.name}</strong>{/if}
        {#if active.filePath}<span class="file-chip" title={active.filePath}>{active.filePath.split(/[\\/]/).pop()}</span>{/if}
      </div>
    {/if}

    {#if err}<div class="err-box">{err}</div>{/if}

    <div class="list scroll-area">
      {#each items as item (item.id)}
        <div class="row" class:is-active={active.id === item.id}>
          <div class="meta">
            {#if editingId === item.id}
              <input
                class="rename-in"
                bind:value={editingName}
                onkeydown={(e) => { if (e.key === "Enter") commitRename(item.id); else if (e.key === "Escape") editingId = null; }}
                onblur={() => commitRename(item.id)}
              />
            {:else}
              <button type="button" class="row-title" onclick={() => loadOne(item)} title="Load this schedule">
                {item.name}{#if active.id === item.id} <span class="cur-tag">ACTIVE</span>{/if}
              </button>
            {/if}
            <div class="sub tabular">{item.itemCount} item(s) • {fmtDate(item.updatedAtMs)}</div>
          </div>
          <div class="acts">
            <button type="button" class="btn btn-compact" disabled={busy} onclick={() => loadOne(item)}>Load</button>
            <button type="button" class="btn-icon" title="Rename" onclick={() => { editingId = item.id; editingName = item.name; }}><Icon name="pencil" size={12} /></button>
            <button type="button" class="btn-icon" title="Duplicate" onclick={() => duplicateOne(item.id)}><Icon name="copy" size={12} /></button>
            <button
              type="button"
              class="btn-icon"
              class:danger={confirmDeleteId === item.id}
              title={confirmDeleteId === item.id ? "Click again to delete" : "Delete"}
              onclick={() => deleteOne(item.id)}
            ><Icon name="trash" size={12} /></button>
          </div>
        </div>
      {:else}
        <div class="empty">No saved schedules yet. Enter a name above and save your current service order.</div>
      {/each}
    </div>

    <div class="foot">
      <span class="foot-note">For moving PCs or full media backup (.lumina), open Settings → Storage.</span>
      <button type="button" class="btn btn-compact" onclick={onClose}>Done</button>
    </div>
  </div>
</div>

<style>
  .modal-backdrop { position: fixed; inset: 0; z-index: 80; background: rgba(0, 0, 0, 0.56); display: flex; align-items: center; justify-content: center; padding: 16px; }
  .schlib-modal { width: 560px; max-width: 100%; max-height: 78vh; display: flex; flex-direction: column; background: var(--bg-panel); border: 1px solid var(--border-strong); border-radius: 9px; box-shadow: 0 20px 52px rgba(0, 0, 0, 0.55); overflow: hidden; }
  .hdr { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-header); }
  .hdr-title { display: inline-flex; align-items: center; gap: 7px; font-size: 13px; font-weight: 600; color: var(--text-primary); }
  .badge { font-size: 10px; padding: 1px 6px; border-radius: 4px; background: var(--bg-control); border: 1px solid var(--border-hairline); color: var(--text-secondary); }
  .save-bar { display: flex; align-items: center; gap: 6px; padding: 10px 14px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); }
  .name-in { flex: 1; min-width: 0; height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-panel); color: var(--text-primary); font-size: 12px; outline: none; }
  .primary { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-weight: 600; }
  .active-hint { display: flex; align-items: center; gap: 8px; padding: 5px 14px; font-size: 11px; color: var(--text-secondary); border-bottom: 1px solid var(--border-hairline); }
  .file-chip { font-family: var(--font-mono); font-size: 10px; padding: 1px 5px; border-radius: 3px; background: var(--bg-control); color: var(--text-muted); }
  .err-box { margin: 8px 14px 0; padding: 6px 9px; border-radius: 5px; border: 1px solid var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); font-size: 11px; }
  .list { flex: 1; min-height: 180px; overflow-y: auto; padding: 6px 10px; display: flex; flex-direction: column; gap: 4px; }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 7px 10px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); }
  .row.is-active { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .meta { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 2px; }
  .row-title { background: transparent; border: none; padding: 0; color: var(--text-primary); font-size: 12.5px; font-weight: 600; text-align: left; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cur-tag { font-family: var(--font-mono); font-size: 9px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); vertical-align: middle; margin-left: 4px; }
  .rename-in { height: 22px; padding: 0 6px; border: 1px solid var(--accent-preview); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 12px; outline: none; }
  .sub { font-size: 10.5px; color: var(--text-muted); }
  .acts { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .danger { color: #fca5a5 !important; background: rgba(220, 38, 38, 0.25) !important; }
  .empty { padding: 30px 16px; text-align: center; font-size: 12px; color: var(--text-muted); }
  .foot { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 8px 14px; border-top: 1px solid var(--border-hairline); background: var(--bg-header); }
  .foot-note { font-size: 10.5px; color: var(--text-muted); }
</style>
