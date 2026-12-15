<script lang="ts">
  import { onMount } from "svelte";
  import { api, pickHtmlFile } from "../../lib/ipc";
  import { presentationApi } from "../../lib/presentationApi";
  import type { NdiSourceInfo, NdiStatus, ProjectionSnapshot } from "../../lib/types";
  import LiveInputPreview from "./LiveInputPreview.svelte";
  import PhoneCamTab from "./PhoneCamTab.svelte";
  import WindowCaptureTab from "./WindowCaptureTab.svelte";

  interface Props {
    onAdded: (snap: ProjectionSnapshot) => void;
    onClose: () => void;
  }

  let { onAdded, onClose }: Props = $props();
  let tab = $state<"camera" | "phone" | "capture" | "html" | "stream" | "ndi">("camera");
  let devices = $state<MediaDeviceInfo[]>([]);
  let selectedCam = $state("default");
  let camName = $state("Kamera HDMI");
  let camRes = $state<"1080p" | "720p">("1080p");
  let camFps = $state<60 | 30>(60);
  let camAudio = $state(false);
  let streamPreset = $state<"1080p30" | "720p60" | "720p30">("1080p30");
  let htmlMode = $state<"url" | "file">("url");
  let htmlUrl = $state("");
  let htmlFile = $state("");
  let htmlName = $state("Web Slide");
  let htmlAsDeck = $state(true);
  let htmlBrowserWin = $state(false);
  let streamMode = $state<"pull" | "push">("pull");
  let streamUrl = $state("");
  let rtmpPort = $state(1935);
  let rtmpKey = $state("live/lumina");
  let streamName = $state("vMix Stream");
  let lanIp = $state("127.0.0.1");
  let ndiSources = $state<NdiSourceInfo[]>([]);
  let ndiStatus = $state<NdiStatus | null>(null);
  let ndiBusy = $state(false);
  let webPort = $state(4242);
  let manualPreview = $state<{ uri: string; label: string } | null>(null);
  let err = $state<string | null>(null);
  let busy = $state(false);

  function streamQuery(): string {
    if (streamPreset === "1080p30") return "?w=1920&fps=30&q=4";
    if (streamPreset === "720p60") return "?w=1280&fps=60&q=4";
    return "?w=1280&fps=30&q=4";
  }

  function cameraUri(): string {
    if (selectedCam === "__screen__") return "live://screen";
    const [w, h] = camRes === "1080p" ? [1920, 1080] : [1280, 720];
    const dev = devices.find((d) => d.deviceId === selectedCam);
    const lbl = dev?.label?.trim() ? `&label=${encodeURIComponent(dev.label.trim())}` : "";
    return `live://camera/${selectedCam}?w=${w}&h=${h}&fps=${camFps}&audio=${camAudio ? 1 : 0}${lbl}`;
  }

  async function scanCameras() {
    err = null;
    try {
      const md = navigator.mediaDevices;
      if (!md?.enumerateDevices) return;
      if (md.getUserMedia) {
        const s = await md.getUserMedia({ video: true, audio: false }).catch(() => null);
        s?.getTracks().forEach((t) => t.stop());
      }
      const all = await md.enumerateDevices();
      devices = all.filter((d) => d.kind === "videoinput");
      if (devices.length > 0 && selectedCam === "default") {
        selectedCam = devices[0].deviceId || "default";
        camName = devices[0].label?.replace(/\s*\([^)]*\)\s*$/, "") || "Kamera HDMI";
      }
    } catch { err = "Gagal membaca daftar kamera/capture card"; }
  }

  async function scanNdi() {
    ndiBusy = true;
    err = null;
    try { ndiSources = await api.listNdiSources(); }
    catch (e) { err = e instanceof Error ? e.message : String(e); }
    finally { ndiBusy = false; }
  }

  async function submit(name: string, path: string, mime: string) {
    busy = true;
    err = null;
    try {
      const snap = await api.addLiveInput(name, path, mime);
      onAdded(snap);
      onClose();
    } catch (e) { err = e instanceof Error ? e.message : String(e); }
    finally { busy = false; }
  }

  async function submitHtml() {
    busy = true;
    err = null;
    try {
      const src = htmlMode === "url" ? `live://html/url:${htmlUrl.trim()}` : `live://html/file:${htmlFile}`;
      const snap = htmlAsDeck
        ? await presentationApi.createHtmlSlideDeck(htmlName, src, true, htmlMode === "url" && htmlBrowserWin)
        : await api.addLiveInput(htmlName, src, "text/html");
      onAdded(snap);
      onClose();
    } catch (e) { err = e instanceof Error ? e.message : String(e); }
    finally { busy = false; }
  }

  let streamUri = $derived(
    (streamMode === "pull" ? `live://stream/${streamUrl.trim()}` : `live://rtmp-listen/${rtmpPort}/${rtmpKey.replace(/^\/+/, "")}`) + streamQuery(),
  );
  let activePreview = $derived.by(() => {
    if (tab === "camera") return { uri: cameraUri(), label: camName || "Kamera" };
    if (tab === "html") {
      if (htmlMode === "url" && htmlUrl.trim()) return { uri: `live://html/url:${htmlUrl.trim()}`, label: htmlName || "Web" };
      if (htmlMode === "file" && htmlFile) return { uri: `live://html/file:${htmlFile}`, label: htmlName || "HTML" };
      return null;
    }
    return manualPreview;
  });

  onMount(() => {
    void scanCameras();
    void api.ensureLiveServer().then((ws) => { webPort = ws.port; if (ws.lanIps[0]) lanIp = ws.lanIps[0]; }).catch(() => {});
    void api.getNdiStatus().then((st) => (ndiStatus = st)).catch(() => {});
  });
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div class="modal" role="dialog" tabindex="-1" aria-label="Add Live Input" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <div class="hdr">
      <span>+ Add Live Input Source</span>
      <button class="btn-icon" onclick={onClose}>×</button>
    </div>

    <div class="tabs">
      <button class="tab" class:active={tab === "camera"} onclick={() => { tab = "camera"; manualPreview = null; }}>HDMI / Cam</button>
      <button class="tab" class:active={tab === "phone"} onclick={() => { tab = "phone"; manualPreview = null; }}>Phone Cam</button>
      <button class="tab" class:active={tab === "capture"} onclick={() => { tab = "capture"; manualPreview = null; }}>Window / Screen</button>
      <button class="tab" class:active={tab === "html"} onclick={() => { tab = "html"; manualPreview = null; }}>HTML / Web</button>
      <button class="tab" class:active={tab === "stream"} onclick={() => { tab = "stream"; manualPreview = null; }}>RTMP / RTSP</button>
      <button class="tab" class:active={tab === "ndi"} onclick={() => { tab = "ndi"; manualPreview = null; if (ndiSources.length === 0) void scanNdi(); }}>NDI LAN</button>
    </div>

    <div class="body">
      {#if tab === "camera"}
        <label class="fld"><span>Device (HDMI Capture / Virtual Cam)</span>
          <div class="row-in">
            <select bind:value={selectedCam} onchange={() => { const d = devices.find((x) => x.deviceId === selectedCam); if (d?.label) camName = d.label.replace(/\s*\([^)]*\)\s*$/, ""); }}>
              {#if devices.length === 0}<option value="default">Default Camera / Capture Card</option>{/if}
              {#each devices as d (d.deviceId)}<option value={d.deviceId}>{d.label || `Camera ${d.deviceId.slice(0, 6)}`}</option>{/each}
              <option value="__screen__">Capture Screen / Window</option>
            </select>
            <button class="btn" onclick={() => void scanCameras()}>Refresh</button>
          </div>
        </label>
        {#if selectedCam !== "__screen__"}
          <div class="row-in">
            <label class="fld" style="flex:1"><span>Resolution</span>
              <select bind:value={camRes}><option value="1080p">1080p (Full HD)</option><option value="720p">720p (HD)</option></select>
            </label>
            <label class="fld" style="flex:1"><span>Frame Rate</span>
              <select bind:value={camFps}><option value={60}>60 fps</option><option value={30}>30 fps</option></select>
            </label>
          </div>
          <label class="chk"><input type="checkbox" bind:checked={camAudio} /><span>Include Camera / Capture Card Audio</span></label>
        {/if}
        <label class="fld"><span>Display Name</span><input bind:value={camName} placeholder="Kamera Panggung" /></label>
        <button class="btn primary" disabled={busy || !camName.trim()} onclick={() => void submit(camName, cameraUri(), "video/live-camera")}>
          Add Camera / Capture Input
        </button>
      {:else if tab === "phone"}
        <PhoneCamTab {busy} onSubmit={submit} onPreview={(uri, label) => (manualPreview = { uri, label })} />
      {:else if tab === "capture"}
        {#if ndiStatus && !ndiStatus.ffmpegAvailable}<div class="warn-bar">FFmpeg tidak ditemukan — dibutuhkan untuk streaming Window/Screen ke Output.</div>{/if}
        <WindowCaptureTab {busy} onSubmit={submit} onPreview={(uri, label) => (manualPreview = { uri, label })} />
      {:else if tab === "html"}
        <div class="seg">
          <button class="seg-b" class:active={htmlMode === "url"} onclick={() => (htmlMode = "url")}>Web / YouTube URL</button>
          <button class="seg-b" class:active={htmlMode === "file"} onclick={() => (htmlMode = "file")}>Local .html File</button>
        </div>
        {#if htmlMode === "url"}
          <label class="fld"><span>URL (Website / YouTube / Canva / Countdown)</span><input bind:value={htmlUrl} placeholder="https://..." /></label>
        {:else}
          <div class="row-in">
            <input readonly value={htmlFile || "Belum ada file dipilih..."} />
            <button class="btn" onclick={async () => { const p = await pickHtmlFile(); if (p) { htmlFile = p; htmlName = p.split(/[\\/]/).pop()?.replace(/\.html?$/i, "") || "HTML Overlay"; } }}>Browse…</button>
          </div>
        {/if}
        <label class="fld"><span>Display Name</span><input bind:value={htmlName} placeholder="Web Slide" /></label>
        <label class="chk"><input type="checkbox" bind:checked={htmlAsDeck} /><span>Add to Schedule as Controllable Slide Deck (Operator &amp; Remote)</span></label>
        {#if htmlMode === "url" && htmlAsDeck}
          <label class="chk"><input type="checkbox" bind:checked={htmlBrowserWin} /><span>Use Native Browser Window on Output (for sites blocking iframe)</span></label>
        {/if}
        <button class="btn primary" disabled={busy || !htmlName.trim() || (htmlMode === "url" ? !htmlUrl.trim() : !htmlFile)} onclick={() => void submitHtml()}>
          {htmlAsDeck ? "Add HTML / Web Slide Deck" : "Add HTML / Web Input"}
        </button>
      {:else if tab === "stream"}
        {#if ndiStatus && !ndiStatus.ffmpegAvailable}<div class="warn-bar">FFmpeg tidak ditemukan — dibutuhkan untuk stream RTMP/RTSP.</div>{/if}
        <div class="seg">
          <button class="seg-b" class:active={streamMode === "pull"} onclick={() => (streamMode = "pull")}>Pull URL (RTSP/RTMP/HLS)</button>
          <button class="seg-b" class:active={streamMode === "push"} onclick={() => (streamMode = "push")}>RTMP Push Server (vMix/OBS)</button>
        </div>
        {#if streamMode === "pull"}
          <label class="fld"><span>Stream URL</span><input bind:value={streamUrl} placeholder="rtsp://192.168.1.50:554/stream1 atau rtmp://..." /></label>
        {:else}
          <div class="row-in">
            <label class="fld" style="flex:1"><span>Port</span><input type="number" min="1024" max="65535" bind:value={rtmpPort} /></label>
            <label class="fld" style="flex:2"><span>Stream Key</span><input bind:value={rtmpKey} /></label>
          </div>
          <div class="hint">Arahkan vMix / OBS Stream ke: <code>rtmp://{lanIp}:{rtmpPort}/{rtmpKey.replace(/^\/+/, "")}</code></div>
        {/if}
        <label class="fld"><span>Stream Quality</span>
          <select bind:value={streamPreset}>
            <option value="1080p30">1080p · 30 fps (Sharp)</option>
            <option value="720p60">720p · 60 fps (Smooth)</option>
            <option value="720p30">720p · 30 fps (Low CPU)</option>
          </select>
        </label>
        <label class="fld"><span>Display Name</span><input bind:value={streamName} placeholder="vMix Stream" /></label>
        <div class="row-in">
          <button type="button" class="btn" disabled={busy || (streamMode === "pull" && !streamUrl.trim())} onclick={() => (manualPreview = { uri: streamUri, label: streamName || "Stream" })}>Preview Stream</button>
          <button class="btn primary" style="flex:1" disabled={busy || !streamName.trim() || (streamMode === "pull" && !streamUrl.trim())} onclick={() => void submit(streamName, streamUri, "video/live-stream")}>
            Add Stream Input
          </button>
        </div>
      {:else}
        {#if ndiStatus && (!ndiStatus.available || !ndiStatus.ffmpegAvailable)}
          <div class="warn-bar">{!ndiStatus.available ? (ndiStatus.error ?? "NDI Runtime belum terpasang di sistem.") : "FFmpeg tidak ditemukan — dibutuhkan untuk decode NDI."}</div>
        {/if}
        <div class="row-in" style="justify-content:space-between">
          <span class="hint">Sumber NDI aktif di jaringan LAN:</span>
          <button class="btn" disabled={ndiBusy} onclick={() => void scanNdi()}>{ndiBusy ? "Scanning..." : "Scan NDI"}</button>
        </div>
        <label class="fld"><span>Receive Quality</span>
          <select bind:value={streamPreset}>
            <option value="1080p30">1080p · 30 fps (Sharp)</option>
            <option value="720p60">720p · 60 fps (Smooth)</option>
            <option value="720p30">720p · 30 fps (Low CPU)</option>
          </select>
        </label>
        <div class="ndi-list">
          {#each ndiSources as src (src.name)}
            <div class="ndi-row">
              <div class="ndi-meta"><div class="ndi-n">{src.name}</div><div class="ndi-u">{src.url}</div></div>
              <button type="button" class="btn" onclick={() => (manualPreview = { uri: `live://ndi/${src.name}${streamQuery()}`, label: src.name })}>Preview</button>
              <button class="btn primary" disabled={busy} onclick={() => void submit(src.name, `live://ndi/${src.name}${streamQuery()}`, "video/live-ndi")}>+ Add</button>
            </div>
          {:else}
            <div class="hint">{ndiBusy ? "Mencari source NDI di LAN..." : "Tidak ada source NDI ditemukan. Pastikan vMix/OBS NDI Output aktif."}</div>
          {/each}
        </div>
      {/if}
      {#if activePreview}
        <LiveInputPreview uri={activePreview.uri} label={activePreview.label} {webPort} onStop={manualPreview ? () => (manualPreview = null) : undefined} />
      {/if}
      {#if err}<div class="err">{err}</div>{/if}
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: 95; background: rgba(0,0,0,0.65); display: flex; align-items: center; justify-content: center; }
  .modal { width: 490px; max-width: 94vw; border-radius: 10px; border: 1px solid var(--border-strong); background: var(--bg-panel); box-shadow: 0 22px 60px rgba(0,0,0,0.65); overflow: hidden; display: flex; flex-direction: column; }
  .hdr { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); font-weight: 600; font-size: 13px; }
  .tabs { display: grid; grid-template-columns: repeat(6, 1fr); background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); }
  .tab { height: 30px; border: none; border-bottom: 2px solid transparent; background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 600; cursor: pointer; }
  .tab.active { color: var(--text-primary); border-bottom-color: var(--accent-preview); background: rgba(255,255,255,0.03); }
  .body { padding: 14px; display: flex; flex-direction: column; gap: 10px; }
  .fld { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .fld input, .fld select, .row-in input, .row-in select { height: 30px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; width: 100%; min-width: 0; }
  .row-in { display: flex; gap: 6px; align-items: center; }
  .seg { display: grid; grid-template-columns: 1fr 1fr; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; }
  .seg-b { height: 26px; border: none; background: var(--bg-well); color: var(--text-secondary); font-size: 11px; font-weight: 600; cursor: pointer; }
  .seg-b.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .hint { font-size: 11px; color: var(--text-secondary); line-height: 1.4; }
  .hint code { padding: 1px 5px; border-radius: 4px; background: var(--bg-well); color: #93c5fd; font-family: var(--font-mono); user-select: all; }
  .ndi-list { display: flex; flex-direction: column; gap: 6px; max-height: 180px; overflow-y: auto; }
  .ndi-row { display: flex; align-items: center; gap: 8px; padding: 7px 9px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .ndi-meta { flex: 1; min-width: 0; }
  .ndi-n { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ndi-u { font-size: 10px; color: var(--text-muted); }
  .btn.primary { background: rgba(59, 130, 246, 0.28); border-color: var(--accent-preview); color: #eff6ff; font-weight: 600; }
  .err { font-size: 11px; color: var(--badge-live-fg); }
  .warn-bar { padding: 6px 9px; border-radius: 5px; font-size: 11px; background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg); }
  .chk { display: flex; align-items: center; gap: 7px; font-size: 11px; color: var(--text-secondary); cursor: pointer; }
  .chk input { width: auto; }
</style>
