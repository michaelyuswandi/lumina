<script lang="ts">
  import type { AudioDeckState, AudioPlaylist, MediaAsset } from "../../lib/types";

  interface Props {
    deck: AudioDeckState;
    media: MediaAsset[];
    playlists: AudioPlaylist[];
    disabled: boolean;
    onAct: (payload: Record<string, unknown>, msg?: string) => void;
  }

  let { deck, media, playlists, disabled, onAct }: Props = $props();
  let track = $derived(deck.trackId ? (media.find((m) => m.id === deck.trackId) ?? null) : null);
</script>

<div class="rm-aud">
  <div class="rm-aud-top">
    <span class="rm-aud-lbl">BGM</span>
    <span class="rm-aud-name">{track ? track.name : "No track loaded"}</span>
    <span class="rm-aud-cnt tabular">{deck.queue.length}</span>
  </div>

  <div class="rm-aud-row">
    <button class="r-btn" disabled={disabled || deck.queue.length <= 1} onclick={() => onAct({ type: "controlAudio", action: "prev" })}>Prev</button>
    <button class="r-btn primary" disabled={disabled || !track} onclick={() => onAct({ type: "controlAudio", playing: !deck.playing })}>
      {deck.playing ? "Pause" : "Play"}
    </button>
    <button class="r-btn" disabled={disabled || deck.queue.length <= 1} onclick={() => onAct({ type: "controlAudio", action: "next" })}>Next</button>
    <button class="r-btn" disabled={disabled || !track} onclick={() => onAct({ type: "controlAudio", triggerFadeOut: true }, "Fading out BGM")}>Fade</button>
  </div>

  <div class="rm-aud-btm">
    <label class="rm-vol">
      <span>Vol</span>
      <input type="range" min="0" max="1" step="0.05" value={deck.volume} {disabled} oninput={(e) => onAct({ type: "controlAudio", volume: Number(e.currentTarget.value) })} />
      <span class="tabular">{Math.round(deck.volume * 100)}%</span>
    </label>
    {#if playlists.length > 0}
      <select
        class="rm-pl"
        {disabled}
        value={deck.activePlaylistId ?? ""}
        onchange={(e) => { if (e.currentTarget.value) onAct({ type: "controlAudio", playlistId: e.currentTarget.value, playing: true }, "Loaded playlist"); }}
      >
        <option value="">Playlist…</option>
        {#each playlists as pl (pl.id)}
          <option value={pl.id}>{pl.name}</option>
        {/each}
      </select>
    {/if}
  </div>
</div>

<style>
  .rm-aud { display: flex; flex-direction: column; gap: 8px; padding: 10px 12px; border: 1px solid #262b36; border-radius: 10px; background: #141820; }
  .rm-aud-top { display: flex; align-items: center; gap: 8px; }
  .rm-aud-lbl { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: #1c3a57; color: #93c5fd; }
  .rm-aud-name { flex: 1; min-width: 0; font-size: 13px; font-weight: 600; color: #e2e8f0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .rm-aud-cnt { font-size: 11px; color: #94a3b8; }
  .rm-aud-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; }
  .r-btn { height: 34px; border-radius: 7px; border: 1px solid #334155; background: #1e293b; color: #f8fafc; font-size: 12px; font-weight: 600; cursor: pointer; }
  .r-btn.primary { background: #2563eb; border-color: #3b82f6; }
  .r-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .rm-aud-btm { display: flex; align-items: center; gap: 8px; }
  .rm-vol { flex: 1; display: flex; align-items: center; gap: 6px; font-size: 11px; color: #94a3b8; }
  .rm-vol input { flex: 1; accent-color: #3b82f6; }
  .rm-pl { height: 28px; border-radius: 6px; border: 1px solid #334155; background: #0f172a; color: #e2e8f0; font-size: 11px; padding: 0 6px; max-width: 135px; }
</style>
