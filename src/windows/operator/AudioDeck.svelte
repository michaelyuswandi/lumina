<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { audioApi } from "../../lib/audioApi";
  import { DualAudioEngine } from "../../lib/audioEngine";
  import { scanMissingAudioDurations, scanMissingAudioGain } from "../../lib/audioScanner";
  import { dropZone } from "../../lib/drag";
  import { api, mediaUrl } from "../../lib/ipc";
  import { emitDramaTimecode } from "../../lib/luxoraApi";
  import { pickMediaFiles } from "../../lib/pickers";
  import { fmtShiftMod } from "../../lib/shortcuts";
  import type { AudioDeckState, AudioEndMode, AudioPlaylist, AudioTrackMeta, MediaAsset, StatePayload } from "../../lib/types";
  import AudioIcon from "./AudioIcon.svelte";
  import AudioQueuePopover from "./AudioQueuePopover.svelte";
  import AudioTrackInspector from "./AudioTrackInspector.svelte";

  interface Props {
    deck: AudioDeckState; track: MediaAsset | null; media: MediaAsset[];
    playlists: AudioPlaylist[]; audioMeta: Record<string, AudioTrackMeta>; fadeMs?: number;
    videoLiveActive?: boolean;
    luxoraEnabled?: boolean;
    onRunAction: (promise: Promise<StatePayload>, notice?: string) => void;
  }

  let { deck, track, media, playlists, audioMeta, fadeMs = 1400, videoLiveActive = false, luxoraEnabled = false, onRunAction }: Props = $props();

  const onControlAudio = (opts: Parameters<typeof api.controlAudio>[0]) => onRunAction(api.controlAudio(opts));
  const onAudioQueue = (action: Parameters<typeof api.manageAudioQueue>[0], opts?: Parameters<typeof api.manageAudioQueue>[1]) =>
    onRunAction(api.manageAudioQueue(action, opts));
  const onSaveTrackMeta = (id: string, meta: AudioTrackMeta) => onRunAction(audioApi.setAudioTrackMeta(id, meta));

  let dragOver = $state(false);
  let showQueue = $state(false);
  let inspectingAsset = $state<MediaAsset | null>(null);
  let currentTime = $state(0);
  let duration = $state(0);
  let levelL = $state(0);
  let levelR = $state(0);
  let autoDuck = $state(typeof localStorage !== "undefined" ? localStorage.getItem("lumina.audioAutoDuck") !== "0" : true);
  let autoGain = $state(typeof localStorage !== "undefined" ? localStorage.getItem("lumina.audioAutoGain") !== "0" : true);
  let engine: DualAudioEngine | null = null;

  let src = $derived(mediaUrl(track?.id));
  let activeMeta = $derived(track ? audioMeta[track.id] : undefined);
  let activePlaylistName = $derived(deck.activePlaylistId ? (playlists.find((p) => p.id === deck.activePlaylistId)?.name ?? null) : null);
  let effectiveEndMode = $derived<AudioEndMode>(deck.looping ? "loop" : (deck.endMode ?? "next"));
  let isDucked = $derived(Boolean(autoDuck && videoLiveActive && deck.playing));

  function toggleAutoDuck() {
    autoDuck = !autoDuck;
    try { localStorage.setItem("lumina.audioAutoDuck", autoDuck ? "1" : "0"); } catch {}
  }

  function toggleAutoGain() {
    autoGain = !autoGain;
    try { localStorage.setItem("lumina.audioAutoGain", autoGain ? "1" : "0"); } catch {}
  }

  async function pickAndAddAudio() {
    const paths = await pickMediaFiles("audio");
    if (paths.length > 0) onRunAction(api.addAudioFilesToDeck(paths, true), `Added ${paths.length} audio track(s)`);
  }

  function formatSec(sec: number): string {
    if (!Number.isFinite(sec) || sec <= 0) return "0:00";
    return `${Math.floor(sec / 60)}:${String(Math.floor(sec % 60)).padStart(2, "0")}`;
  }

  function cycleEndMode() {
    const next: AudioEndMode = effectiveEndMode === "next" ? "loop" : effectiveEndMode === "loop" ? "stop" : "next";
    onRunAction(audioApi.setAudioDeckPrefs({ endMode: next }));
  }

  onMount(() => {
    engine = new DualAudioEngine({
      onTime: (t, d) => {
        currentTime = t;
        duration = d;
        const curTrack = untrack(() => track);
        const curMeta = untrack(() => activeMeta);
        if (untrack(() => luxoraEnabled) && curTrack && curMeta?.luxoraTimelineSync) {
          emitDramaTimecode({
            mediaId: curTrack.id,
            playing: untrack(() => deck.playing),
            posSec: t,
            durationSec: d || 0,
            filename: curTrack.name,
          });
        }
      },
      onLevels: (l, r) => { levelL = l; levelR = r; },
      onDuration: (id, d) => onSaveTrackMeta(id, { ...(untrack(() => audioMeta[id]) ?? {}), durationSec: Number(d.toFixed(2)) }),
      onNext: () => onAudioQueue("next"),
      onStop: () => onControlAudio({ playing: false }),
    });
  });

  onDestroy(() => { engine?.destroy(); engine = null; });

  $effect(() => { engine?.sync(deck, src, activeMeta, fadeMs, isDucked ? 0.15 : 1, autoGain); });
  $effect(() => {
    if (!luxoraEnabled || !track || !activeMeta?.luxoraTimelineSync) return;
    emitDramaTimecode({
      mediaId: track.id,
      playing: deck.playing,
      posSec: currentTime,
      durationSec: duration || 0,
      filename: track.name,
      force: true,
    });
  });
  $effect(() => {
    void scanMissingAudioDurations(media, untrack(() => audioMeta), (id, d) => {
      onSaveTrackMeta(id, { ...(untrack(() => audioMeta[id]) ?? {}), durationSec: d });
    });
  });
  $effect(() => {
    void scanMissingAudioGain(media, untrack(() => audioMeta), (id, db) => {
      onSaveTrackMeta(id, { ...(untrack(() => audioMeta[id]) ?? {}), autoGainDb: db });
    });
  });

  let trimInPct = $derived(duration > 0 && activeMeta?.trimStartSec ? Math.min(100, (activeMeta.trimStartSec / duration) * 100) : 0);
  let trimOutPct = $derived(duration > 0 && activeMeta?.trimEndSec ? Math.min(100, (activeMeta.trimEndSec / duration) * 100) : 100);
</script>

<section
  class="audio-deck" class:drag-over={dragOver} aria-label="Audio BGM Deck"
  use:dropZone={{
    onOver: (p) => { if (p.kind === "media" && p.category === "audio") { dragOver = true; return true; } return false; },
    onLeave: () => { dragOver = false; },
    onDrop: (p) => { dragOver = false; if (p.kind === "media" && p.category === "audio") onControlAudio({ trackId: p.mediaId, playing: true }); },
  }}
>
  {#if showQueue}
    <AudioQueuePopover
      {deck} {media} {playlists} {audioMeta} onQueueAction={onAudioQueue}
      onReorder={(from, to) => onRunAction(audioApi.reorderAudioQueue(from, to))}
      onShuffle={() => onRunAction(audioApi.shuffleAudioQueue(), "Audio queue shuffled")}
      onSetCrossfade={(ms) => onRunAction(audioApi.setAudioDeckPrefs({ crossfadeMs: ms }))}
      onLoadPlaylist={(pid) => onRunAction(audioApi.loadAudioPlaylist(pid, false), "Playlist loaded")}
      onSavePlaylist={(id, name) => onRunAction(audioApi.saveAudioPlaylist({ id, name, trackIds: deck.queue, fadeMs: deck.crossfadeMs ?? null }), `Playlist "${name}" saved`)}
      onDeletePlaylist={(pid) => onRunAction(audioApi.deleteAudioPlaylist(pid), "Playlist deleted")}
      onInspectTrack={(asset) => (inspectingAsset = asset)}
      onAddFiles={() => void pickAndAddAudio()}
      onClose={() => (showQueue = false)}
    />
  {/if}

  {#if inspectingAsset}
    <AudioTrackInspector
      asset={inspectingAsset} meta={audioMeta[inspectingAsset.id] ?? {}}
      activeCurrentTime={currentTime} isCurrentTrack={track?.id === inspectingAsset.id}
      onSeekPreview={(sec) => engine?.seek(sec, false)}
      onSave={(m) => inspectingAsset && onSaveTrackMeta(inspectingAsset.id, m)}
      onClose={() => (inspectingAsset = null)}
    />
  {/if}

  <div class="deck-left">
    <button class="btn btn-compact" title="Add MP3 / Audio files to deck" onclick={() => void pickAndAddAudio()}><Icon name="plus" size={11} /> MP3</button>
    <button class="track-btn" title={track ? "Click to open Playlists & Queue" : "Click to choose MP3 / Audio files"} onclick={() => (track ? (showQueue = !showQueue) : void pickAndAddAudio())}>
      {#if activePlaylistName}<span class="pl-tag">{activePlaylistName}</span>{/if}
      <span class="tr-lbl">{track ? track.name : "Click to add MP3 / Audio…"}</span>
      {#if track}<span class="tr-chev" class:open={showQueue}><Icon name="chevron-down" size={11} /></span>{/if}
    </button>
    {#if track}
      <button class="btn btn-compact icon-btn" title="Trim In/Out, Waveform & Cue Markers" onclick={() => (inspectingAsset = track)}><AudioIcon name="trim" /></button>
    {/if}
  </div>

  <div class="deck-controls">
    <button class="btn btn-compact icon-btn" title="Previous track" aria-label="Previous" disabled={deck.queue.length <= 1} onclick={() => onAudioQueue("prev")}><AudioIcon name="prev" /></button>
    <button class="btn btn-compact icon-btn play-btn" class:playing={deck.playing} title={deck.playing ? "Pause" : "Play"} aria-label={deck.playing ? "Pause" : "Play"} disabled={!track} onclick={() => onControlAudio({ playing: !deck.playing })}>
      <AudioIcon name={deck.playing ? "pause" : "play"} />
    </button>
    <button class="btn btn-compact icon-btn" title="Next track" aria-label="Next" disabled={deck.queue.length <= 1 && !deck.repeatAll} onclick={() => onAudioQueue("next")}><AudioIcon name="next" /></button>
    <button class="btn btn-compact icon-btn" title="Stop" aria-label="Stop" disabled={!track} onclick={() => { engine?.stopImmediate(); onControlAudio({ playing: false }); }}><AudioIcon name="stop" /></button>
    <button class="btn btn-compact" class:active-loop={effectiveEndMode !== "next"} title="End behavior: Next / Loop 1 / Stop" onclick={cycleEndMode} disabled={!track}>
      <Icon name="repeat" size={11} />
      <span>{effectiveEndMode === "loop" ? "Loop 1" : effectiveEndMode === "stop" ? "Stop" : "Next"}</span>
    </button>
    <button class="btn btn-compact" title="Fade out audio deck ({fmtShiftMod('F')})" disabled={!track || !deck.playing} onclick={() => onControlAudio({ triggerFadeOut: true })}><AudioIcon name="fade" size={12} /> Fade</button>
    <button class="btn btn-compact" class:active-duck={autoDuck} class:ducked={isDucked} title="Auto-duck BGM when unmuted video plays live" onclick={toggleAutoDuck}>
      {isDucked ? "Ducked" : "Duck"}
    </button>
    <button
      class="btn btn-compact"
      class:active-loop={autoGain}
      title={activeMeta?.autoGainDb != null
        ? `Auto-Gain Normalization (${activeMeta.autoGainDb >= 0 ? "+" : ""}${activeMeta.autoGainDb.toFixed(1)} dB)`
        : "Auto-Gain Normalization (analyzing loudness…)"}
      onclick={toggleAutoGain}
    >
      Norm{#if autoGain && activeMeta?.autoGainDb != null}
        <span class="tabular" style="font-size:10px;opacity:0.85">{activeMeta.autoGainDb >= 0 ? "+" : ""}{activeMeta.autoGainDb.toFixed(1)}</span>
      {/if}
    </button>
    {#if luxoraEnabled && track}
      <button
        class="btn btn-compact"
        class:active-loop={Boolean(activeMeta?.luxoraTimelineSync)}
        title="Sync audio track timecode to Luxora Drama Timeline"
        onclick={() => onSaveTrackMeta(track.id, { ...(activeMeta ?? {}), luxoraTimelineSync: !activeMeta?.luxoraTimelineSync })}
      >
        Drama
      </button>
    {/if}
    <button class="btn btn-compact" class:active-loop={showQueue || deck.repeatAll} title="Open Playlists & Queue" onclick={() => (showQueue = !showQueue)}>
      <AudioIcon name="queue" size={12} /> <span class="tabular">({deck.queue.length})</span>
    </button>
  </div>

  <div class="deck-seek">
    <span class="time tabular">{formatSec(currentTime)}</span>
    <div class="scrub-wrap">
      {#if trimInPct > 0 || trimOutPct < 100}<div class="trim-range" style:left="{trimInPct}%" style:width="{Math.max(0, trimOutPct - trimInPct)}%"></div>{/if}
      {#each activeMeta?.cueMarkers ?? [] as mk (mk.id)}
        {#if duration > 0}
          <button type="button" class="cue-pip" style:left="{Math.min(100, (mk.timeSec / duration) * 100)}%" style:background={mk.color} title="Cue: {mk.label} ({formatSec(mk.timeSec)})" onclick={() => engine?.seek(mk.timeSec, false)}></button>
        {/if}
      {/each}
      <input class="scrubber" type="range" min="0" max={duration || 100} step="0.2" value={currentTime} disabled={!track || !duration} oninput={(e) => engine?.seek(Number(e.currentTarget.value))} />
    </div>
    <span class="time tabular">{formatSec(duration)}</span>
  </div>

  <div class="deck-vol">
    <div class="vu-meters" title="Live Stereo Output Meter (L/R)">
      <div class="vu-track"><div class="vu-fill" style:width="{Math.round(levelL * 100)}%"></div></div>
      <div class="vu-track"><div class="vu-fill" style:width="{Math.round(levelR * 100)}%"></div></div>
    </div>
    <AudioIcon name="volume" size={12} />
    <span class="vol-label tabular">{Math.round(deck.volume * 100)}%</span>
    <input type="range" min="0" max="1" step="0.02" value={deck.volume} oninput={(e) => onControlAudio({ volume: Number(e.currentTarget.value) })} />
  </div>
</section>

<style>
  .audio-deck { position: relative; display: grid; grid-template-columns: minmax(160px, 240px) auto minmax(80px, 1fr) minmax(168px, 200px); align-items: center; gap: 10px; padding: 0 12px; min-width: 0; overflow: visible; background: var(--bg-panel); border-top: 1px solid var(--border-hairline); }
  .audio-deck.drag-over { outline: 1px dashed var(--accent-preview); background: rgba(59, 130, 246, 0.08); }
  .deck-left { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .track-btn { display: flex; align-items: center; gap: 5px; border: none; background: transparent; padding: 3px 5px; border-radius: 4px; font-size: 12px; color: var(--text-primary); text-align: left; cursor: pointer; min-width: 0; flex: 1; }
  .track-btn:hover { background: var(--bg-row-hover); }
  .tr-lbl { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; flex: 1; }
  .tr-chev { display: inline-flex; align-items: center; color: var(--text-secondary); flex-shrink: 0; transition: transform 120ms ease; }
  .tr-chev.open { transform: rotate(180deg); }
  .pl-tag { font-size: 10px; color: var(--badge-blue-fg); background: var(--badge-blue-bg); padding: 1px 5px; border-radius: 3px; flex-shrink: 0; }
  .deck-controls { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .icon-btn { width: 26px; padding: 0; }
  .play-btn.playing { border-color: var(--badge-green-border); background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .active-loop { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .active-duck { border-color: var(--border-strong); background: var(--bg-control-hover); color: var(--text-primary); }
  .ducked { border-color: var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .deck-seek { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .scrub-wrap { position: relative; flex: 1; min-width: 0; display: flex; align-items: center; }
  .trim-range { position: absolute; height: 3px; background: rgba(34, 197, 94, 0.45); pointer-events: none; border-radius: 2px; }
  .cue-pip { position: absolute; top: -5px; width: 6px; height: 6px; border-radius: 50%; border: 1px solid #0b0d12; padding: 0; cursor: pointer; z-index: 3; transform: translateX(-50%); }
  .scrubber { width: 100%; min-width: 0; accent-color: var(--accent-preview); position: relative; z-index: 1; }
  .time { font-family: var(--font-mono); font-size: 11px; color: var(--text-secondary); flex-shrink: 0; }
  .deck-vol { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .vu-meters { display: flex; flex-direction: column; gap: 2px; width: 34px; flex-shrink: 0; }
  .vu-track { height: 3px; background: #0d1016; border: 1px solid #242934; border-radius: 2px; overflow: hidden; }
  .vu-fill { height: 100%; background: linear-gradient(90deg, #22c55e 0%, #eab308 75%, #ef4444 100%); transition: width 40ms linear; }
  .deck-vol input { width: 100%; min-width: 48px; max-width: 74px; accent-color: var(--accent-preview); }
  .vol-label { font-size: 11px; color: var(--text-secondary); width: 32px; text-align: right; flex-shrink: 0; }
</style>
