<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { open } from "@tauri-apps/plugin-dialog";
  import Icon from "../../components/ui/Icon.svelte";
  import {
    autoLyricsApi,
    listAutoLyricsAudioInputs,
    startAutoLyricsCapture,
    stopAutoLyricsCapture,
    subscribeAutoLyricsRuntime,
    updateLiveCaptureConfig,
    type AutoLyricsConfig,
    type AutoLyricsMode,
    type AutoLyricsRuntimeState,
    type AutoLyricsStatus,
    type DownloadProgress,
  } from "../../lib/autoLyricsApi";

  let status = $state<AutoLyricsStatus | null>(null);
  let progress = $state<DownloadProgress | null>(null);
  let runtime = $state<AutoLyricsRuntimeState | null>(null);
  let devices = $state<Array<{ deviceId: string; label: string }>>([]);
  let busyAction = $state<string | null>(null);
  let errMsg = $state<string | null>(null);
  let infoMsg = $state<string | null>(null);

  async function refresh() {
    try {
      status = await autoLyricsApi.getStatus();
      progress = status.activeDownload;
      errMsg = null;
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  async function refreshDevices() {
    devices = await listAutoLyricsAudioInputs();
  }

  onMount(() => {
    void refresh();
    void refreshDevices();
    const unsubRt = subscribeAutoLyricsRuntime((rt) => (runtime = rt));
    let unlistenProg: (() => void) | undefined;
    void autoLyricsApi.onDownloadProgress((p) => {
      progress = p;
      if (p === null) void refresh();
    }).then((fn) => (unlistenProg = fn));

    return () => {
      unsubRt();
      unlistenProg?.();
    };
  });

  onDestroy(() => {
    if (runtime?.testing) {
      stopAutoLyricsCapture(false);
    }
  });

  async function savePatch(patch: Partial<AutoLyricsConfig>) {
    if (!status) return;
    const nextCfg: AutoLyricsConfig = { ...status.config, ...patch };
    errMsg = null;
    try {
      status = await autoLyricsApi.updateConfig(nextCfg);
      updateLiveCaptureConfig(status.config);
      if (patch.mode === "off" && runtime?.listening) {
        stopAutoLyricsCapture(true);
      }
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  async function handleDownloadEngine() {
    busyAction = "engine";
    errMsg = null;
    infoMsg = null;
    try {
      status = await autoLyricsApi.downloadEngine();
      infoMsg = "Engine whisper.cpp lokal berhasil dipasang.";
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function handlePickCustomEngine() {
    try {
      const picked = await open({
        multiple: false,
        title: "Pilih Binary whisper-server atau whisper-cli",
      });
      if (typeof picked === "string" && picked.trim()) {
        await savePatch({ customEnginePath: picked.trim() });
        infoMsg = "Binary engine manual berhasil dipilih.";
      }
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    }
  }

  async function handleDeleteEngine() {
    busyAction = "engine-del";
    errMsg = null;
    try {
      stopAutoLyricsCapture(true);
      status = await autoLyricsApi.deleteEngine();
      if (status.config.customEnginePath) {
        status = await autoLyricsApi.updateConfig({ ...status.config, customEnginePath: "" });
      }
      infoMsg = "Engine lokal dihapus.";
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function handleDownloadModel(modelId: string) {
    busyAction = `model:${modelId}`;
    errMsg = null;
    infoMsg = null;
    try {
      status = await autoLyricsApi.downloadModel(modelId);
      if (!status.activeModelInstalled) {
        status = await autoLyricsApi.updateConfig({ ...status.config, modelId });
      }
      infoMsg = "Model Whisper berhasil diunduh dan siap dipakai offline.";
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function handleDeleteModel(modelId: string) {
    busyAction = `del:${modelId}`;
    errMsg = null;
    try {
      if (status?.config.modelId === modelId) stopAutoLyricsCapture(true);
      status = await autoLyricsApi.deleteModel(modelId);
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      busyAction = null;
    }
  }

  async function handleCancelDownload() {
    await autoLyricsApi.cancelDownload();
  }

  async function toggleTestMic() {
    if (!status) return;
    errMsg = null;
    if (runtime?.testing) {
      stopAutoLyricsCapture(false);
      return;
    }
    const ok = await startAutoLyricsCapture(status.config, { testMode: true });
    if (ok) void refreshDevices();
  }

  let readyToRun = $derived(Boolean(status?.engineInstalled && status?.activeModelInstalled));
  let gatePct = $derived(Math.min(100, Math.round(((status?.config.gateThreshold ?? 0.035) * 3.2) * 100)));
  let vuPct = $derived(Math.min(100, Math.round((runtime?.vuLevel ?? 0) * 100)));
</script>

<div class="stg-pane">
  <div class="stg-header">
    <div class="hdr-row">
      <h3>Auto Lyrics (Whisper Lokal)</h3>
      <span class="beta-pill">BETA</span>
    </div>
    <p class="hdr-desc">
      Fitur eksperimental 100% offline (Bahasa Indonesia). Ambil jalur vokal Worship Leader terpisah (Pre-Fader / Direct Out) dari mixer agar tidak terganggu suara drum/band, lalu mulai uji coba dari mode <strong>Co-Pilot</strong>.
    </p>
  </div>

  {#if errMsg || status?.lastError || runtime?.error}
    <div class="al-banner err">
      <Icon name="alert-triangle" size={14} />
      <span>{errMsg ?? runtime?.error ?? status?.lastError}</span>
    </div>
  {/if}

  {#if infoMsg}
    <div class="al-banner ok">
      <Icon name="check" size={14} />
      <span>{infoMsg}</span>
    </div>
  {/if}

  {#if status}
    <!-- 1. ENGINE LOKAL (OPSIONAL) -->
    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#06b6d4"></span>1. Engine Whisper Lokal (Opsional)</div>
      <div class="stg-group">
        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">
              Status Engine (<code class="mono">whisper.cpp</code>)
              {#if status.engineInstalled}
                <span class="pill on">TERPASANG • {status.engineKind.toUpperCase()}</span>
                <span class="pill">{status.engineSource === "system" ? "SISTEM" : status.engineSource === "manual" ? "MANUAL" : "LOKAL"}</span>
              {:else}
                <span class="pill">BELUM TERPASANG</span>
              {/if}
              {#if status.engineRunning}
                <span class="pill on">AKTIF{status.serverPort ? ` :${status.serverPort}` : ""}</span>
              {/if}
            </div>
            <div class="stg-sub mono">
              {status.enginePath ?? "Klik Pasang Engine untuk unduh otomatis (Windows) atau pasang via Homebrew (macOS), atau pilih binary manual."}
            </div>
          </div>
          <div class="stg-ctrl">
            {#if !status.engineInstalled}
              <button class="btn btn-primary" disabled={busyAction !== null || progress !== null} onclick={() => void handleDownloadEngine()}>
                <Icon name="download" size={12} /> {busyAction === "engine" ? "Memasang..." : "Pasang Engine"}
              </button>
            {/if}
            <button class="btn btn-compact" disabled={busyAction !== null} onclick={() => void handlePickCustomEngine()}>
              Pilih Manual
            </button>
            <button class="btn btn-compact" disabled={busyAction !== null} onclick={() => void refresh()}>
              Refresh
            </button>
            {#if status.engineInstalled && status.engineSource === "local"}
              <button class="btn btn-compact danger" disabled={busyAction !== null} onclick={() => void handleDeleteEngine()}>
                Hapus
              </button>
            {:else if status.engineInstalled && status.engineSource === "manual"}
              <button class="btn btn-compact danger" disabled={busyAction !== null} onclick={() => void savePatch({ customEnginePath: "" })}>
                Reset Path
              </button>
            {/if}
          </div>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Mode Komputasi</div>
            <div class="stg-sub">Gunakan <strong>Auto</strong> untuk Mac Apple Silicon (Metal) atau PC ber-GPU, atau <strong>CPU Only</strong> untuk PC gereja standar.</div>
          </div>
          <div class="stg-ctrl">
            <select
              class="al-select"
              value={status.config.computeMode}
              onchange={(e) => void savePatch({ computeMode: e.currentTarget.value as "auto" | "cpu" })}
            >
              <option value="auto">Auto (GPU / Metal / CPU)</option>
              <option value="cpu">CPU Only (Hemat / Aman)</option>
            </select>
          </div>
        </div>
      </div>
    </div>

    <!-- 2. MODEL DOWNLOAD MANAGER -->
    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>2. Model Bahasa Indonesia (Download Opsional)</div>

      {#if progress}
        <div class="dl-box">
          <div class="dl-top">
            <span class="dl-title">{progress.message}</span>
            <div class="dl-right">
              <span class="mono">{Math.round(progress.percent)}%</span>
              <button class="btn btn-compact danger" onclick={() => void handleCancelDownload()}>Batal</button>
            </div>
          </div>
          <div class="dl-bar"><div class="dl-fill" style:width="{progress.percent}%"></div></div>
        </div>
      {/if}

      <div class="stg-group">
        {#each status.models as m (m.id)}
          {@const isSelected = status.config.modelId === m.id}
          <div class="stg-row">
            <div class="stg-info">
              <div class="stg-title">
                {m.name}
                <span class="pill">~{m.sizeMb} MB</span>
                {#if m.recommended}<span class="pill rec">REKOMENDASI</span>{/if}
                {#if isSelected && m.installed}<span class="pill on">DIPAKAI</span>{/if}
              </div>
              <div class="stg-sub">{m.description} · <span class="hw-hint">{m.hardwareHint}</span></div>
            </div>
            <div class="stg-ctrl">
              {#if m.installed}
                {#if !isSelected}
                  <button class="btn btn-compact" onclick={() => void savePatch({ modelId: m.id })}>Pakai</button>
                {/if}
                <button class="btn btn-compact danger" disabled={busyAction !== null} onclick={() => void handleDeleteModel(m.id)}>
                  <Icon name="trash" size={11} />
                </button>
              {:else}
                <button
                  class="btn btn-compact"
                  class:btn-primary={m.recommended}
                  disabled={busyAction !== null || progress !== null}
                  onclick={() => void handleDownloadModel(m.id)}
                >
                  <Icon name="download" size={11} /> Unduh
                </button>
              {/if}
            </div>
          </div>
        {/each}
      </div>
    </div>

    <!-- 3. INPUT AUDIO & KALIBRASI WL -->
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
              onchange={(e) => void savePatch({ deviceId: e.currentTarget.value })}
            >
              <option value="">Default System Input</option>
              {#each devices as dev (dev.deviceId)}
                <option value={dev.deviceId}>{dev.label}</option>
              {/each}
            </select>
            <button class="btn btn-compact" onclick={() => void refreshDevices()}>Refresh</button>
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
              onchange={(e) => void savePatch({ channelMode: e.currentTarget.value })}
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
              onchange={(e) => void savePatch({ highpassHz: Number(e.currentTarget.value) })}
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
              oninput={(e) => void savePatch({ gateThreshold: Number(e.currentTarget.value) })}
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
              onclick={() => void toggleTestMic()}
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

    <!-- 4. PERILAKU PINDAH SLIDE -->
    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#f59e0b"></span>4. Perilaku Pindah Slide (State Machine)</div>
      <div class="stg-group">
        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Mode Operasi Default</div>
            <div class="stg-sub"><strong>Co-Pilot</strong> hanya menyorot prediksi slide berikutnya di layar operator; <strong>Auto</strong> langsung memindahkan slide.</div>
          </div>
          <div class="stg-ctrl">
            <select
              class="al-select"
              value={status.config.mode}
              onchange={(e) => void savePatch({ mode: e.currentTarget.value as AutoLyricsMode, enabled: e.currentTarget.value !== "off" })}
            >
              <option value="off">Off</option>
              <option value="copilot">Co-Pilot (Sorot Prediksi)</option>
              <option value="auto">Auto (Pindah Otomatis)</option>
            </select>
          </div>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Pre-emptive Trigger ({Math.round(status.config.preemptiveRatio * 100)}%)</div>
            <div class="stg-sub">Ambang kemiripan akhir baris slide aktif untuk memajukan slide lebih awal agar jemaat sempat membaca.</div>
          </div>
          <div class="stg-ctrl">
            <input
              type="range"
              min="0.55"
              max="0.88"
              step="0.02"
              value={status.config.preemptiveRatio}
              oninput={(e) => void savePatch({ preemptiveRatio: Number(e.currentTarget.value) })}
            />
          </div>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Ambang Lompat Bagian / Reff ({Math.round(status.config.jumpThreshold * 100)}%)</div>
            <div class="stg-sub">Skor ketat (butuh 2 deteksi berturut-turut) agar tahan improvisasi WL tapi tetap bisa menangkap lompat ke Chorus.</div>
          </div>
          <div class="stg-ctrl">
            <input
              type="range"
              min="0.70"
              max="0.94"
              step="0.02"
              value={status.config.jumpThreshold}
              oninput={(e) => void savePatch({ jumpThreshold: Number(e.currentTarget.value) })}
            />
          </div>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Cooldown Antar Pindah ({(status.config.cooldownMs / 1000).toFixed(1)} dtk)</div>
            <div class="stg-sub">Jeda kunci setelah pindah otomatis untuk mencegah double-jump. Klik manual operator selalu diprioritaskan.</div>
          </div>
          <div class="stg-ctrl">
            <input
              type="range"
              min="1000"
              max="3500"
              step="200"
              value={status.config.cooldownMs}
              oninput={(e) => void savePatch({ cooldownMs: Number(e.currentTarget.value) })}
            />
          </div>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .hdr-row { display: flex; align-items: center; gap: 8px; }
  .hdr-desc { margin: 6px 0 0; font-size: 12px; color: var(--text-secondary); line-height: 1.45; }
  .beta-pill {
    font-family: var(--font-mono); font-size: 9.5px; font-weight: 700; letter-spacing: 0.08em;
    padding: 2px 6px; border-radius: 4px;
    background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg);
  }
  .al-banner {
    display: flex; align-items: center; gap: 8px; padding: 9px 12px; border-radius: 7px;
    font-size: 12px; margin-bottom: 12px; line-height: 1.4;
  }
  .al-banner.err { background: rgba(239, 68, 68, 0.12); border: 1px solid rgba(239, 68, 68, 0.35); color: #fca5a5; }
  .al-banner.ok { background: rgba(16, 185, 129, 0.12); border: 1px solid rgba(16, 185, 129, 0.35); color: #6ee7b7; }
  .stg-title { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .pill {
    font-family: var(--font-mono); font-size: 9px; font-weight: 700; letter-spacing: 0.04em;
    padding: 1px 6px; border-radius: 4px; background: var(--bg-well); border: 1px solid var(--border-strong); color: var(--text-muted);
  }
  .pill.on { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .pill.rec { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .hw-hint { color: var(--text-muted); font-family: var(--font-mono); font-size: 10.5px; }
  .mono { font-family: var(--font-mono); }
  .al-select {
    height: 28px; padding: 0 8px; border-radius: 6px;
    border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-primary); font-size: 11.5px;
  }
  .al-select.wide { max-width: 220px; }
  .btn.danger { color: #fca5a5; border-color: rgba(239, 68, 68, 0.4); }
  .btn.danger:hover { background: rgba(239, 68, 68, 0.15); }
  .dl-box {
    padding: 10px 12px; margin-bottom: 8px; border-radius: 7px;
    background: var(--bg-elevated); border: 1px solid var(--badge-blue-border);
    display: flex; flex-direction: column; gap: 7px;
  }
  .dl-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 11.5px; }
  .dl-right { display: flex; align-items: center; gap: 8px; }
  .dl-bar { height: 6px; border-radius: 99px; background: var(--bg-well); overflow: hidden; }
  .dl-fill { height: 100%; background: #3b82f6; transition: width 180ms ease; }
  .test-box { padding: 10px 12px; display: flex; flex-direction: column; gap: 8px; border-top: 1px solid var(--border-hairline); }
  .test-top { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .vu-wrap { flex: 1; display: flex; align-items: center; gap: 10px; min-width: 0; }
  .vu-track { position: relative; flex: 1; height: 8px; border-radius: 99px; background: var(--bg-well); border: 1px solid var(--border-hairline); overflow: hidden; }
  .vu-fill { height: 100%; background: #3b82f6; transition: width 60ms linear; }
  .vu-fill.hot { background: #10b981; }
  .vu-gate { position: absolute; top: 0; bottom: 0; width: 2px; background: #ef4444; }
  .vu-lbl { font-size: 10px; color: var(--text-muted); width: 105px; text-align: right; flex-shrink: 0; }
  .test-hint { font-size: 11px; color: var(--text-muted); }
  .test-out {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 8px 10px; border-radius: 6px; background: var(--bg-well); border: 1px solid var(--border-hairline);
    font-size: 12px; color: var(--text-primary);
  }
  .test-txt { font-style: italic; overflow: hidden; text-overflow: ellipsis; }
</style>
