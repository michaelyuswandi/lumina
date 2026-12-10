<script lang="ts">
  import { dropZone } from "../../lib/drag";
  import type { AudioDeckState, AudioPlaylist, AudioTrackMeta, MediaAsset } from "../../lib/types";
  import AudioIcon from "./AudioIcon.svelte";
  import AudioPlaylistBar from "./AudioPlaylistBar.svelte";

  type AudioQueueAction = "add" | "remove" | "clear" | "next" | "prev" | "playIndex" | "toggleRepeatAll";

  interface Props {
    deck: AudioDeckState;
    media: MediaAsset[];
    playlists: AudioPlaylist[];
    audioMeta: Record<string, AudioTrackMeta>;
    onQueueAction: (action: AudioQueueAction, opts?: { mediaId?: string; index?: number }) => void;
    onReorder: (fromIndex: number, toIndex: number) => void;
    onShuffle: () => void;
    onSetCrossfade: (ms: number) => void;
    onLoadPlaylist: (playlistId: string) => void;
    onSavePlaylist: (id: string | null, name: string) => void;
    onDeletePlaylist: (playlistId: string) => void;
    onInspectTrack: (asset: MediaAsset) => void;
    onAddFiles: () => void;
    onClose: () => void;
  }

  let {
    deck, media, playlists, audioMeta, onQueueAction, onReorder, onShuffle, onSetCrossfade,
    onLoadPlaylist, onSavePlaylist, onDeletePlaylist, onInspectTrack, onAddFiles, onClose,
  }: Props = $props();

  let search = $state("");
  let dragFromIdx = $state<number | null>(null);
  let dragOverIdx = $state<number | null>(null);
  let dropOver = $state(false);

  function startQueueDrag(e: PointerEvent, fromIdx: number) {
    if (e.button !== 0 || search.trim() || allTracks.length < 2) return;
    const t = e.target as HTMLElement | null;
    if (t?.closest(".q-mv, .q-trim, .q-rm")) return;
    const startX = e.clientX;
    const startY = e.clientY;
    let dragging = false;
    const onMove = (ev: PointerEvent) => {
      if (!dragging && Math.hypot(ev.clientX - startX, ev.clientY - startY) < 5) return;
      if (!dragging) { dragging = true; dragFromIdx = fromIdx; dragOverIdx = fromIdx; document.body.style.cursor = "grabbing"; }
      const hit = (document.elementFromPoint(ev.clientX, ev.clientY) as HTMLElement | null)?.closest<HTMLElement>("[data-q-idx]");
      dragOverIdx = hit ? Number(hit.dataset.qIdx) : dragOverIdx;
    };
    const cleanup = () => {
      window.removeEventListener("pointermove", onMove, true);
      window.removeEventListener("pointerup", onUp, true);
      window.removeEventListener("pointercancel", cleanup, true);
      document.body.style.cursor = "";
      dragFromIdx = null;
      dragOverIdx = null;
    };
    const onUp = () => {
      const to = dragOverIdx;
      const was = dragging;
      cleanup();
      if (was) {
        const block = (ev: MouseEvent) => { ev.preventDefault(); ev.stopPropagation(); };
        window.addEventListener("click", block, true);
        setTimeout(() => window.removeEventListener("click", block, true), 80);
        if (to !== null && to !== fromIdx) onReorder(fromIdx, to);
      }
    };
    window.addEventListener("pointermove", onMove, true);
    window.addEventListener("pointerup", onUp, true);
    window.addEventListener("pointercancel", cleanup, true);
  }

  let activePlaylistName = $derived(
    deck.activePlaylistId ? (playlists.find((p) => p.id === deck.activePlaylistId)?.name ?? "Audio Queue") : "Audio Queue",
  );

  function trackDurationSec(id: string): number {
    const m = audioMeta[id];
    if (!m?.durationSec || m.durationSec <= 0) return 0;
    const start = Math.max(0, m.trimStartSec ?? 0);
    const end = m.trimEndSec && m.trimEndSec > start ? Math.min(m.durationSec, m.trimEndSec) : m.durationSec;
    return Math.max(0, end - start);
  }

  function trimLabel(id: string): string | null {
    const m = audioMeta[id];
    if (!m) return null;
    const hasTrim = (m.trimStartSec ?? 0) > 0 || (m.trimEndSec ?? 0) > 0;
    const hasFade = (m.fadeInMs ?? 0) > 0 || (m.fadeOutMs ?? 0) > 0;
    if (hasTrim) {
      const s = fmtDur(m.trimStartSec ?? 0);
      const e = m.trimEndSec ? fmtDur(m.trimEndSec) : (m.durationSec ? fmtDur(m.durationSec) : "End");
      return `✂ ${s}–${e}`;
    }
    return hasFade ? "Fade" : null;
  }

  function fmtDur(sec: number): string {
    if (!Number.isFinite(sec) || sec < 0) return "—";
    if (sec === 0) return "0:00";
    const total = Math.round(sec);
    const h = Math.floor(total / 3600);
    const m = Math.floor((total % 3600) / 60);
    const s = total % 60;
    return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}` : `${m}:${String(s).padStart(2, "0")}`;
  }

  let allTracks = $derived(
    deck.queue.map((id, idx) => ({
      id, idx,
      asset: media.find((m) => m.id === id) ?? null,
      active: idx === deck.queueIndex && deck.trackId === id,
      dur: trackDurationSec(id),
      badge: trimLabel(id),
    })),
  );

  let totalSec = $derived(allTracks.reduce((acc, t) => acc + t.dur, 0));
  let filteredTracks = $derived.by(() => {
    const q = search.trim().toLowerCase();
    return q ? allTracks.filter((t) => (t.asset?.name ?? "").toLowerCase().includes(q)) : allTracks;
  });
</script>

<div
  class="q-pop"
  class:drop-over={dropOver}
  role="dialog"
  aria-label="Audio Playlists and Queue"
  use:dropZone={{
    onOver: (p) => { if (p.kind === "media" && p.category === "audio") { dropOver = true; return true; } return false; },
    onLeave: () => { dropOver = false; },
    onDrop: (p) => { dropOver = false; if (p.kind === "media" && p.category === "audio") onQueueAction("add", { mediaId: p.mediaId }); },
  }}
>
  <AudioPlaylistBar
    {playlists}
    activePlaylistId={deck.activePlaylistId}
    queueCount={deck.queue.length}
    onLoad={onLoadPlaylist}
    onSave={onSavePlaylist}
    onDelete={onDeletePlaylist}
  />

  <div class="q-main">
    <div class="q-head">
      <div class="q-title-wrap">
        <span class="q-title">{activePlaylistName}</span>
        <span class="q-meta tabular">{allTracks.length} track{allTracks.length === 1 ? "" : "s"}{totalSec > 0 ? ` • ${fmtDur(totalSec)}` : ""}</span>
      </div>
      <div class="q-acts">
        <button class="q-btn primary" title="Add MP3 / Audio files" onclick={onAddFiles}>+ Add MP3</button>
        <button class="q-btn ic" title="Shuffle queue order" disabled={allTracks.length < 2} onclick={onShuffle}><AudioIcon name="shuffle" size={11} /> Shuffle</button>
        <button class="q-btn ic" class:on={deck.repeatAll} title="Repeat entire playlist" onclick={() => onQueueAction("toggleRepeatAll")}><AudioIcon name="repeat" size={11} /> Repeat</button>
        {#if allTracks.length > 0}<button class="q-btn" onclick={() => onQueueAction("clear")}>Clear</button>{/if}
        <button class="q-btn" onclick={onClose} title="Close">✕</button>
      </div>
    </div>

    <div class="q-subbar">
      <input class="q-search" placeholder="Search tracks in queue…" bind:value={search} />
      <label class="xfade-lbl" title="Crossfade between queued tracks">
        Crossfade
        <select class="xfade-sel" value={deck.crossfadeMs ?? 0} onchange={(e) => onSetCrossfade(Number(e.currentTarget.value))}>
          <option value={0}>Off</option>
          <option value={1000}>1.0s</option>
          <option value={2000}>2.0s</option>
          <option value={3000}>3.0s</option>
        </select>
      </label>
    </div>

    {#if allTracks.length === 0}
      <div class="q-empty">
        <p>Playlist is empty. Add MP3 files or drag audio from the Media tab here.</p>
        <button class="q-pick" onclick={onAddFiles}>+ Choose MP3 / Audio Files…</button>
      </div>
    {:else}
      <div class="q-list" role="list">
        {#each filteredTracks as t (t.id + "-" + t.idx)}
          <div
            class="q-row"
            role="listitem"
            data-q-idx={t.idx}
            class:active={t.active}
            class:q-drag-over={dragFromIdx !== null && dragOverIdx === t.idx && dragFromIdx !== t.idx}
            onpointerdown={(e) => startQueueDrag(e, t.idx)}
          >
            <button class="q-play" onclick={() => onQueueAction("playIndex", { index: t.idx })} title="Play track">
              <span class="q-num tabular">{t.active ? "▶" : t.idx + 1}</span>
              <span class="q-name">{t.asset?.name ?? "Missing Audio"}</span>
            </button>
            {#if t.badge}<span class="q-badge tabular">{t.badge}</span>{/if}
            <span class="q-dur tabular">{t.dur > 0 ? fmtDur(t.dur) : "—"}</span>
            {#if !search.trim() && allTracks.length > 1}
              <button class="q-mv" disabled={t.idx === 0} title="Move up" onclick={() => onReorder(t.idx, t.idx - 1)}>↑</button>
              <button class="q-mv" disabled={t.idx === allTracks.length - 1} title="Move down" onclick={() => onReorder(t.idx, t.idx + 1)}>↓</button>
            {/if}
            {#if t.asset}
              <button class="q-trim" title="Trim In/Out & Fade" onclick={() => t.asset && onInspectTrack(t.asset)}>Trim</button>
            {/if}
            <button class="q-rm" title="Remove from queue" onclick={() => onQueueAction("remove", { index: t.idx })}>✕</button>
          </div>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .q-pop { position: absolute; bottom: 46px; left: 10px; width: min(720px, calc(100vw - 24px)); height: min(460px, calc(100vh - 110px)); display: flex; background: var(--bg-modal); border: 1px solid var(--border-strong); border-radius: 8px; box-shadow: var(--shadow-modal); z-index: 40; overflow: hidden; }
  .q-pop.drop-over { outline: 2px dashed var(--accent-preview); }
  .q-main { flex: 1; min-width: 0; display: flex; flex-direction: column; min-height: 0; }
  .q-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 9px 12px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .q-title-wrap { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
  .q-title { font-size: 13px; font-weight: 600; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .q-meta { font-size: 11px; color: var(--text-secondary); font-family: var(--font-mono); flex-shrink: 0; }
  .q-acts { display: flex; align-items: center; gap: 5px; flex-shrink: 0; }
  .q-btn { display: inline-flex; align-items: center; gap: 4px; border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-secondary); border-radius: 4px; padding: 3px 8px; font-size: 11px; cursor: pointer; }
  .q-btn:hover:not(:disabled) { color: var(--text-primary); background: var(--bg-control-hover); }
  .q-btn:disabled { opacity: 0.4; cursor: default; }
  .q-btn.primary, .q-btn.on { background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-color: var(--badge-blue-border); }
  .q-subbar { display: flex; align-items: center; gap: 8px; padding: 7px 12px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .q-search { flex: 1; min-width: 0; height: 25px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; outline: none; }
  .xfade-lbl { display: flex; align-items: center; gap: 5px; font-size: 11px; color: var(--text-secondary); }
  .xfade-sel { height: 25px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; padding: 0 6px; }
  .q-empty { flex: 1; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 10px; font-size: 12px; color: var(--text-secondary); padding: 20px; text-align: center; }
  .q-pick { border: 1px solid var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-radius: 5px; padding: 6px 12px; font-size: 12px; font-weight: 500; cursor: pointer; }
  .q-list { flex: 1; overflow-y: auto; padding: 6px 8px; display: flex; flex-direction: column; gap: 2px; }
  .q-row { display: flex; align-items: center; gap: 6px; min-height: 34px; border-radius: 5px; padding: 2px 6px; user-select: none; -webkit-user-select: none; touch-action: none; }
  .q-row.q-drag-over { border-top: 2px solid var(--accent-preview); background: var(--bg-row-hover); }
  .q-row:hover { background: var(--bg-row-hover); }
  .q-row.active { background: var(--bg-row-selected); }
  .q-play { flex: 1; min-width: 0; display: flex; align-items: center; gap: 8px; border: none; background: transparent; color: var(--text-primary); font-size: 12.5px; padding: 4px 2px; cursor: pointer; text-align: left; }
  .q-row.active .q-play, .q-row.active .q-num { color: var(--badge-blue-fg); font-weight: 600; }
  .q-num { width: 20px; text-align: center; font-size: 11px; color: var(--text-muted); flex-shrink: 0; }
  .q-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .q-badge { font-size: 10px; color: var(--badge-green-fg); background: var(--badge-green-bg); border: 1px solid var(--badge-green-border); padding: 1px 6px; border-radius: 4px; font-family: var(--font-mono); flex-shrink: 0; }
  .q-dur { font-size: 11px; color: var(--text-secondary); font-family: var(--font-mono); width: 46px; text-align: right; flex-shrink: 0; }
  .q-mv, .q-trim, .q-rm { border: 1px solid transparent; background: transparent; color: var(--text-secondary); font-size: 11px; padding: 2px 6px; cursor: pointer; border-radius: 4px; flex-shrink: 0; }
  .q-trim { border-color: var(--border-strong); background: var(--bg-control); color: var(--text-primary); font-size: 10.5px; }
  .q-trim:hover { background: var(--bg-control-hover); }
  .q-mv:hover:not(:disabled) { color: var(--text-primary); background: var(--bg-row-hover); }
  .q-mv:disabled { opacity: 0.25; cursor: default; }
  .q-rm:hover { color: var(--badge-live-fg); background: var(--badge-live-bg); }
</style>
