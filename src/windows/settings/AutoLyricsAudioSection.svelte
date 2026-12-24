<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { AutoLyricsConfig, AutoLyricsRuntimeState, AutoLyricsStatus } from "../../lib/autoLyricsApi";

  interface Props {
    status: AutoLyricsStatus;
    runtime: AutoLyricsRuntimeState | null;
    devices: Array<{ deviceId: string; label: string }>;
    readyToRun: boolean;
    gatePct: number;
    vuPct: number;
    onSavePatch: (patch: Partial<AutoLyricsConfig>) => void;
    onRefreshDevices: () => void;
    onToggleTestMic: () => void;
  }

  let {
    status, runtime, devices, readyToRun, gatePct, vuPct,
    onSavePatch, onRefreshDevices, onToggleTestMic,
  }: Props = $props();
</script>

<div class="stg-section">
  <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>3. Input Audio &amp; Kalibrasi Mic WL</div>
  <div class="stg-group">
    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Sumber Audio (Mixer / Interface)</div>
        <div class="stg-sub">Pilih USB Mixer (mis. X32/WING) atau Audio Interface yang menerima jalur vokal WL pre-fader.</div>
      </div>
      <div class="stg-ctrl">
        <select
          class="al-select wide"
          value={status.config.deviceId}
          onchange={(e) => onSavePatch({ deviceId: e.currentTarget.value })}
        >
          <option value="">Default System Input</option>
          {#each devices as dev (dev.deviceId)}
            <option value={dev.deviceId}>{dev.label}</option>
          {/each}
        </select>
        <button class="btn btn-compact" onclick={onRefreshDevices}>Refresh</button>
      </div>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Channel &amp; High-Pass Filter</div>
        <div class="stg-sub">Pisahkan channel L/R jika mic WL dikirim mono ke 1 channel; HPF memotong suara kick/bass yang bocor.</div>
      </div>
      <div class="stg-ctrl">
        <select
          class="al-select"
          value={status.config.channelMode}
          onchange={(e) => onSavePatch({ channelMode: e.currentTarget.value })}
        >
          <option value="mix">Mono Mix (Semua)</option>
          <option value="ch1">Channel 1 (Left)</option>
          <option value="ch2">Channel 2 (Right)</option>
          <option value="ch3">Channel 3</option>
          <option value="ch4">Channel 4</option>
        </select>
        <select
          class="al-select"
          value={String(status.config.highpassHz)}
          onchange={(e) => onSavePatch({ highpassHz: Number(e.currentTarget.value) })}
        >
          <option value="80">HPF 80 Hz</option>
          <option value="110">HPF 110 Hz (Default)</option>
          <option value="150">HPF 150 Hz (Agresif)</option>
        </select>
      </div>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Noise Gate Threshold ({Math.round(status.config.gateThreshold * 1000) / 10}%)</div>
        <div class="stg-sub">AI hanya bekerja saat level suara WL melewati garis merah (hemat CPU saat interlude musik).</div>
      </div>
      <div class="stg-ctrl">
        <input
          type="range"
          min="0.008"
          max="0.18"
          step="0.004"
          value={status.config.gateThreshold}
          oninput={(e) => onSavePatch({ gateThreshold: Number(e.currentTarget.value) })}
        />
      </div>
    </div>

    <div class="test-box">
      <div class="test-top">
        <div class="vu-wrap">
          <div class="vu-track">
            <div class="vu-fill" class:hot={runtime?.voiceActive} style:width="{vuPct}%"></div>
            <div class="vu-gate" style:left="{gatePct}%" title="Gate Threshold"></div>
          </div>
          <span class="vu-lbl mono">{runtime?.testing ? (runtime.voiceActive ? "VOKAL MASUK" : "MENUNGGU SUARA") : "IDLE"}</span>
        </div>
        <button
          class="btn"
          class:btn-primary={!runtime?.testing}
          class:danger={runtime?.testing}
          disabled={!readyToRun}
          onclick={onToggleTestMic}
        >
          <Icon name={runtime?.testing ? "mic-off" : "mic"} size={12} />
          {runtime?.testing ? "Stop Tes" : "Mulai Tes Transkrip"}
        </button>
      </div>
      {#if !readyToRun}
        <div class="test-hint">Pasang Engine dan minimal 1 Model di atas untuk menjalankan tes transkrip live.</div>
      {:else if runtime?.testing || runtime?.lastTranscript}
        <div class="test-out">
          <span class="test-txt">"{runtime?.lastTranscript || "Silakan coba berbicara atau bernyanyi ke mic..."}"</span>
          {#if runtime?.lastLatencyMs}
            <span class="pill mono">{runtime.lastLatencyMs} ms</span>
          {/if}
        </div>
      {/if}
    </div>
  </div>
</div>
