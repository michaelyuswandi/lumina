<script lang="ts">
  import { onMount } from "svelte";
  import { getAudioBeatState, listAudioInputs, subscribeAudioBeat, updateAudioBeatSettings, type AudioBeatState } from "../../lib/audioBeat";

  let audioState = $state<AudioBeatState>(getAudioBeatState());
  let audioDevices = $state<Array<{ deviceId: string; label: string }>>([]);

  onMount(() => {
    const unsub = subscribeAudioBeat((s) => (audioState = s));
    void listAudioInputs().then((list) => (audioDevices = list));
    return unsub;
  });
</script>

<div class="aud-box">
  <div class="aud-top">
    <button
      type="button"
      class="btn btn-compact"
      class:sync-on={audioState.active}
      onclick={async () => {
        await updateAudioBeatSettings({ enabled: !audioState.active });
        audioDevices = await listAudioInputs();
      }}
    >
      {audioState.active ? "Audio Input: On" : "Enable Audio Input"}
    </button>
    <div class="aud-meter" title="Live Bass / Beat Level">
      <div class="aud-fill" style:width="{Math.round(audioState.bass * 100)}%"></div>
    </div>
  </div>
  {#if audioState.error}
    <div class="aud-err">{audioState.error}</div>
  {/if}
  <label class="f-row">
    <span>Input</span>
    <select class="sel grow" value={audioState.deviceId} onchange={(e) => void updateAudioBeatSettings({ deviceId: e.currentTarget.value })}>
      <option value="">Default Mic / Line-In</option>
      {#each audioDevices as dev (dev.deviceId)}
        <option value={dev.deviceId}>{dev.label}</option>
      {/each}
    </select>
  </label>
  <label class="s-row">
    <span>Sensitivity</span>
    <input type="range" min="0.4" max="2.5" step="0.05" value={audioState.sensitivity} oninput={(e) => void updateAudioBeatSettings({ sensitivity: Number(e.currentTarget.value) })} />
    <em class="tabular">{Math.round(audioState.sensitivity * 100)}%</em>
  </label>
  <label class="s-row">
    <span>Smoothing</span>
    <input type="range" min="0.5" max="0.94" step="0.02" value={audioState.smoothing} oninput={(e) => void updateAudioBeatSettings({ smoothing: Number(e.currentTarget.value) })} />
    <em class="tabular">{Math.round(audioState.smoothing * 100)}%</em>
  </label>
</div>

<style>
  .btn.sync-on { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); font-weight: 600; }
  .aud-box { display: flex; flex-direction: column; gap: 6px; padding: 8px; border-radius: 6px; border: 1px solid var(--border-strong); background: var(--bg-well); }
  .aud-top { display: flex; align-items: center; gap: 8px; }
  .aud-meter { flex: 1; height: 6px; border-radius: 999px; background: var(--bg-app); overflow: hidden; border: 1px solid var(--border-hairline); }
  .aud-fill { height: 100%; background: linear-gradient(90deg, #10b981, #f59e0b); transition: width 40ms linear; }
  .aud-err { font-size: 10px; color: #f87171; }
  .f-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 11px; color: var(--text-secondary); }
  .sel { height: 26px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .grow { flex: 1; min-width: 0; }
  .s-row { display: grid; grid-template-columns: 78px 1fr 40px; align-items: center; gap: 6px; font-size: 11px; color: var(--text-secondary); }
  .s-row em { font-style: normal; text-align: right; font-size: 10.5px; color: var(--text-muted); }
</style>
