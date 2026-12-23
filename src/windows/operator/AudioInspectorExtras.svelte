<script lang="ts">
  import type { AudioChannelMode, AudioCueMarker } from "../../lib/types";

  interface Props {
    markers: AudioCueMarker[];
    channelMode: AudioChannelMode;
    gainL: number;
    gainR: number;
    currentTime: number;
    canJump: boolean;
    showAudioMix?: boolean;
    onAddMarker: (label: string, color: string, timeSec: number) => void;
    onUpdateMarker: (id: string, patch: Partial<AudioCueMarker>) => void;
    onDuplicateMarker: (id: string) => void;
    onRemoveMarker: (id: string) => void;
    onJumpMarker: (timeSec: number) => void;
    onChannelChange: (mode: AudioChannelMode, gainL: number, gainR: number) => void;
  }

  let {
    markers, channelMode, gainL, gainR, currentTime, canJump, showAudioMix = true,
    onAddMarker, onUpdateMarker, onDuplicateMarker, onRemoveMarker, onJumpMarker, onChannelChange,
  }: Props = $props();

  const COLORS = ["#38bdf8", "#a855f7", "#22c55e", "#f59e0b", "#ef4444"];
  let label = $state("");
  let color = $state(COLORS[0]);
  let editingId = $state<string | null>(null);
  let editLabel = $state("");
  let editTime = $state("");

  function fmt(sec: number): string {
    const m = Math.floor(sec / 60);
    const s = Math.floor(sec % 60);
    const tenths = Math.floor((sec % 1) * 10);
    return `${m}:${String(s).padStart(2, "0")}.${tenths}`;
  }

  function add() {
    const clean = label.trim() || `Cue ${markers.length + 1}`;
    onAddMarker(clean, color, Number(currentTime.toFixed(1)));
    label = "";
  }

  function startEdit(m: AudioCueMarker) {
    if (editingId === m.id) {
      editingId = null;
      return;
    }
    editingId = m.id;
    editLabel = m.label;
    editTime = fmt(m.timeSec);
  }

  function parseTimeInput(raw: string): number | null {
    const s = raw.trim();
    if (!s) return null;
    if (s.includes(":")) {
      const [mPart, sPart] = s.split(":", 2);
      const mins = Number(mPart);
      const secs = Number(sPart);
      if (Number.isFinite(mins) && Number.isFinite(secs) && mins >= 0 && secs >= 0) {
        return Number((mins * 60 + secs).toFixed(1));
      }
      return null;
    }
    const n = Number(s);
    return Number.isFinite(n) && n >= 0 ? Number(n.toFixed(1)) : null;
  }

  function commitRename(id: string) {
    const clean = editLabel.trim();
    const parsedTime = parseTimeInput(editTime);
    const patch: Partial<AudioCueMarker> = {};
    if (clean) patch.label = clean;
    if (parsedTime !== null) patch.timeSec = parsedTime;
    if (Object.keys(patch).length > 0) onUpdateMarker(id, patch);
    editingId = null;
  }
</script>

<div class="extras">
  <div class="sec">
    <div class="sec-h">Bookmarks &amp; Cue Points <span class="hint">(klik untuk lompat, Edit untuk ubah nama/waktu)</span></div>
    <div class="mk-add">
      <input class="mk-in" placeholder="Bookmark label (e.g. Intro, WL Masuk)…" bind:value={label} onkeydown={(e) => { if (e.key === "Enter") add(); }} />
      <div class="cols">
        {#each COLORS as c (c)}
          <button type="button" class="dot" class:sel={color === c} style:background={c} onclick={() => (color = c)} aria-label="Marker color"></button>
        {/each}
      </div>
      <button type="button" class="mk-btn mk-add-btn" onclick={add}>+ Add Bookmark ({fmt(currentTime)})</button>
    </div>

    {#if markers.length > 0}
      <div class="mk-list">
        {#each markers as m (m.id)}
          <div class="mk-row" class:editing={editingId === m.id} style:border-left-color={m.color}>
            <div class="mk-top">
              <button type="button" class="mk-go" disabled={!canJump} title={canJump ? `Jump to ${fmt(m.timeSec)}` : "Play/load media to jump"} onclick={() => onJumpMarker(m.timeSec)}>
                <span class="mk-dot" style:background={m.color}></span>
                <span class="mk-lbl">{m.label}</span>
                <span class="mk-t tabular">{fmt(m.timeSec)}</span>
              </button>
              <div class="mk-acts">
                <button type="button" class="act-b" title="Move to current playhead" onclick={() => onUpdateMarker(m.id, { timeSec: Number(currentTime.toFixed(1)) })}>Here</button>
                <button type="button" class="act-b" title="Duplicate bookmark" onclick={() => onDuplicateMarker(m.id)}>Dup</button>
                <button type="button" class="act-b" title="Edit bookmark" onclick={() => startEdit(m)}>Edit</button>
                <button type="button" class="mk-rm" title="Delete bookmark" onclick={() => onRemoveMarker(m.id)}>✕</button>
              </div>
            </div>
            {#if editingId === m.id}
              <div class="mk-edit-bar">
                <input
                  class="mk-in sm"
                  bind:value={editLabel}
                  onkeydown={(e) => {
                    if (e.key === "Enter") commitRename(m.id);
                    else if (e.key === "Escape") editingId = null;
                  }}
                />
                <input
                  class="mk-in sm time-in"
                  bind:value={editTime}
                  placeholder="0:00.0"
                  title="Time (mm:ss.d or seconds)"
                  onkeydown={(e) => {
                    if (e.key === "Enter") commitRename(m.id);
                    else if (e.key === "Escape") editingId = null;
                  }}
                />
                <div class="cols">
                  {#each COLORS as c (c)}
                    <button type="button" class="dot" class:sel={m.color === c} style:background={c} onclick={() => onUpdateMarker(m.id, { color: c })} aria-label="Change color"></button>
                  {/each}
                </div>
                <button type="button" class="mk-btn sm" onclick={() => commitRename(m.id)}>Save</button>
                <button type="button" class="act-b" onclick={() => (editingId = null)}>Cancel</button>
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {:else}
      <div class="mk-empty">Belum ada bookmark. Geser playhead lalu klik "+ Add Bookmark".</div>
    {/if}
  </div>

  {#if showAudioMix}
    <div class="sec">
      <div class="sec-h">Channel Mix &amp; Routing</div>
      <div class="ch-row">
        <div class="seg">
          {#each [["stereo", "Stereo"], ["mono", "Mono"], ["leftOnly", "L Only"], ["rightOnly", "R Only"]] as [mode, lbl] (mode)}
            <button type="button" class="seg-b" class:on={channelMode === mode} onclick={() => onChannelChange(mode as AudioChannelMode, gainL, gainR)}>{lbl}</button>
          {/each}
        </div>
        <label class="ch-g">L <input type="range" min="0" max="1.5" step="0.05" value={gainL} oninput={(e) => onChannelChange(channelMode, Number(e.currentTarget.value), gainR)} /> <span class="tabular">{Math.round(gainL * 100)}%</span></label>
        <label class="ch-g">R <input type="range" min="0" max="1.5" step="0.05" value={gainR} oninput={(e) => onChannelChange(channelMode, gainL, Number(e.currentTarget.value))} /> <span class="tabular">{Math.round(gainR * 100)}%</span></label>
      </div>
    </div>
  {/if}
</div>

<style>
  .extras { display: flex; flex-direction: column; gap: 10px; }
  .sec { display: flex; flex-direction: column; gap: 6px; padding-top: 8px; border-top: 1px solid #242833; }
  .sec-h { font-size: 10.5px; font-weight: 600; color: #94a3b8; }
  .hint { font-weight: 400; color: #64748b; }
  .mk-add { display: flex; align-items: center; gap: 6px; }
  .mk-in { flex: 1; min-width: 0; height: 24px; padding: 0 7px; border: 1px solid #323744; border-radius: 4px; background: #111318; color: #e2e6ee; font-size: 11px; outline: none; }
  .mk-in.sm { height: 22px; font-size: 10.5px; }
  .mk-in.time-in { flex: 0 0 64px; font-family: var(--font-mono); text-align: center; }
  .cols { display: flex; gap: 4px; flex-shrink: 0; }
  .dot { width: 12px; height: 12px; border-radius: 50%; border: 1.5px solid transparent; cursor: pointer; padding: 0; }
  .dot.sel { border-color: #fff; transform: scale(1.1); }
  .mk-btn { border: 1px solid #323744; background: #252933; color: #cbd5e1; border-radius: 4px; height: 24px; padding: 0 8px; font-size: 10.5px; cursor: pointer; flex-shrink: 0; }
  .mk-add-btn { border-color: #2563eb; background: #1d4ed8; color: #eff6ff; font-weight: 600; }
  .mk-add-btn:hover { filter: brightness(1.08); }
  .mk-btn.sm { height: 22px; padding: 0 7px; font-size: 10px; }
  .mk-list { display: flex; flex-direction: column; gap: 4px; max-height: 180px; overflow-y: auto; }
  .mk-row { display: flex; flex-direction: column; gap: 5px; border: 1px solid #282e3d; border-left: 3px solid #38bdf8; background: #14171f; border-radius: 4px; padding: 4px 6px; }
  .mk-top { display: flex; align-items: center; justify-content: space-between; gap: 6px; }
  .mk-go { display: inline-flex; align-items: center; gap: 6px; flex: 1; min-width: 0; border: none; background: transparent; color: #e2e8f0; cursor: pointer; padding: 1px 2px; font-size: 11px; text-align: left; }
  .mk-go:disabled { opacity: 0.65; cursor: default; }
  .mk-dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; }
  .mk-lbl { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mk-t { color: #94a3b8; font-family: var(--font-mono); font-size: 10px; flex-shrink: 0; }
  .mk-acts { display: flex; align-items: center; gap: 3px; flex-shrink: 0; }
  .act-b { border: 1px solid #2e3442; background: #1c202a; color: #94a3b8; border-radius: 3px; height: 19px; padding: 0 5px; font-size: 9.5px; cursor: pointer; }
  .act-b:hover { color: #e2e8f0; border-color: #475569; }
  .mk-rm { border: none; background: transparent; color: #64748b; cursor: pointer; font-size: 11px; padding: 0 3px; }
  .mk-rm:hover { color: #fda4af; }
  .mk-edit-bar { display: flex; align-items: center; gap: 6px; padding-top: 4px; border-top: 1px dashed #282e3d; }
  .mk-empty { font-size: 10.5px; color: #64748b; padding: 4px 0; }
  .ch-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .seg { display: flex; border: 1px solid #2e3442; border-radius: 4px; overflow: hidden; background: #111318; }
  .seg-b { border: none; background: transparent; color: #94a3b8; font-size: 10px; padding: 3px 7px; cursor: pointer; }
  .seg-b.on { background: #1c3a57; color: #dbeafe; font-weight: 600; }
  .ch-g { display: flex; align-items: center; gap: 4px; font-size: 10.5px; color: #94a3b8; }
  .ch-g input { width: 56px; accent-color: var(--accent-preview); }
</style>
