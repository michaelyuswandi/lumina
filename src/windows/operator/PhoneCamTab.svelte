<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { api } from "../../lib/ipc";
  import { qrToSvgPath } from "../../lib/qrcode";
  import type { PhoneCamStatus } from "../../lib/types";

  interface Props {
    busy: boolean;
    onSubmit: (name: string, path: string, mime: string) => void;
    onPreview: (uri: string, label: string) => void;
  }

  let { busy, onSubmit, onPreview }: Props = $props();
  let status = $state<PhoneCamStatus | null>(null);
  let camName = $state("Kamera HP 1");
  let slot = $state("cam1");
  let pin = $state(String(Math.floor(1000 + Math.random() * 9000)));
  let selectedIp = $state("");
  let showCert = $state(false);
  let copied = $state("");
  let pollTimer: ReturnType<typeof setInterval> | null = null;

  let activeIp = $derived(selectedIp || status?.lanIps?.[0] || "127.0.0.1");
  let httpsPort = $derived(status?.httpsPort ?? 4244);
  let httpPort = $derived(status?.httpPort ?? 4242);
  let camUrl = $derived(
    `https://${activeIp}:${httpsPort}/phone-cam?slot=${encodeURIComponent(slot.trim() || "cam1")}&pin=${encodeURIComponent(pin)}&name=${encodeURIComponent(camName.trim() || "Phone Cam")}`,
  );
  let caUrl = $derived(`http://${activeIp}:${httpPort}/api/phone-cam/ca.crt`);
  let phoneUri = $derived(`live://phone/${slot.trim() || "cam1"}?pin=${encodeURIComponent(pin)}`);
  let camQr = $derived(qrToSvgPath(camUrl));
  let caQr = $derived(qrToSvgPath(caUrl));
  let slotInfo = $derived(status?.slots.find((s) => s.slot === (slot.trim() || "cam1")) ?? null);

  async function initServer() {
    try {
      const st = await api.ensurePhoneCamServer();
      status = st;
      if (!selectedIp && st.lanIps[0]) selectedIp = st.lanIps[0];
    } catch {}
  }

  async function refreshStatus() {
    try { status = await api.getPhoneCamStatus(); } catch {}
  }

  function copyText(val: string, tag: string) {
    void navigator.clipboard?.writeText(val).catch(() => {});
    copied = tag;
    setTimeout(() => { if (copied === tag) copied = ""; }, 1600);
  }

  onMount(() => {
    void initServer();
    pollTimer = setInterval(() => void refreshStatus(), 1500);
  });
  onDestroy(() => { if (pollTimer) clearInterval(pollTimer); });
</script>

{#if status?.error}
  <div class="warn-bar">{status.error}</div>
{/if}

<div class="row-in">
  <label class="fld" style="flex:2"><span>Display Name</span><input bind:value={camName} placeholder="Kamera HP 1" /></label>
  <label class="fld" style="flex:1"><span>Slot ID</span>
    <select bind:value={slot}>
      <option value="cam1">cam1</option>
      <option value="cam2">cam2</option>
      <option value="cam3">cam3</option>
      <option value="cam4">cam4</option>
    </select>
  </label>
</div>

{#if (status?.lanIps.length ?? 0) > 1}
  <label class="fld"><span>Wi-Fi / LAN IP</span>
    <select bind:value={selectedIp}>
      {#each status?.lanIps ?? [] as ip (ip)}<option value={ip}>{ip}</option>{/each}
    </select>
  </label>
{/if}

<div class="qr-card">
  <div class="qr-box">
    {#if camQr}
      <svg viewBox="0 0 {camQr.size} {camQr.size}" width="118" height="118" shape-rendering="crispEdges">
        <rect width="100%" height="100%" fill="#ffffff" />
        <path d={camQr.path} fill="#0b0f19" />
      </svg>
    {/if}
  </div>
  <div class="qr-info">
    <div class="st-row">
      <span class="dot" class:on={slotInfo?.connected}></span>
      <span>
        {#if slotInfo?.connected}
          Terhubung ({slotInfo.width || 1280}×{slotInfo.height || 720} · {slotInfo.fps}fps)
        {:else}
          Scan QR dari HP di Wi-Fi lokal
        {/if}
      </span>
    </div>
    <div class="url-line">{camUrl}</div>
    <div class="row-in">
      <button type="button" class="btn" onclick={() => copyText(camUrl, "cam")}>{copied === "cam" ? "Copied" : "Copy Link"}</button>
      <button type="button" class="btn" onclick={() => (showCert = !showCert)}>{showCert ? "Tutup Cert" : "Setup Sertifikat CA"}</button>
    </div>
  </div>
</div>

{#if showCert}
  <div class="cert-box">
    <div class="qr-box sm">
      {#if caQr}
        <svg viewBox="0 0 {caQr.size} {caQr.size}" width="76" height="76" shape-rendering="crispEdges">
          <rect width="100%" height="100%" fill="#ffffff" />
          <path d={caQr.path} fill="#0b0f19" />
        </svg>
      {/if}
    </div>
    <div class="cert-txt">
      <div class="cert-title">Bebas Peringatan HTTPS (Opsional, 1× per HP)</div>
      <div class="hint">1. Scan QR ini untuk unduh <code>lumina-local-ca.crt</code> lewat HTTP.</div>
      <div class="hint">2. iOS: Settings → Profile Downloaded → Install → Certificate Trust Settings. Android: Settings → Security → Install CA Certificate.</div>
      <button type="button" class="btn" onclick={() => copyText(caUrl, "ca")}>{copied === "ca" ? "Copied" : "Copy CA Link"}</button>
    </div>
  </div>
{/if}

<div class="row-in">
  <button type="button" class="btn" disabled={busy} onclick={() => onPreview(phoneUri, camName || "Phone Cam")}>Preview</button>
  <button class="btn primary" style="flex:1" disabled={busy || !camName.trim()} onclick={() => onSubmit(camName, phoneUri, "video/live-phone")}>
    Add Phone Camera Input
  </button>
</div>

<style>
  .fld { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .fld input, .fld select { height: 30px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; width: 100%; min-width: 0; }
  .row-in { display: flex; gap: 6px; align-items: center; }
  .qr-card, .cert-box { display: flex; gap: 12px; align-items: center; padding: 10px; border-radius: 8px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .qr-box { padding: 6px; border-radius: 6px; background: #fff; flex-shrink: 0; line-height: 0; }
  .qr-box.sm { padding: 4px; }
  .qr-info, .cert-txt { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 6px; }
  .st-row { display: flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 600; color: var(--text-primary); }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: #64748b; flex-shrink: 0; }
  .dot.on { background: #22c55e; box-shadow: 0 0 8px rgba(34, 197, 94, 0.7); }
  .url-line { font-family: var(--font-mono); font-size: 10px; color: #93c5fd; word-break: break-all; line-height: 1.35; }
  .cert-title { font-size: 11px; font-weight: 700; color: var(--text-primary); }
  .hint { font-size: 10.5px; color: var(--text-secondary); line-height: 1.35; }
  .hint code { padding: 1px 4px; border-radius: 3px; background: var(--bg-panel); color: #93c5fd; }
  .btn.primary { background: rgba(59, 130, 246, 0.28); border-color: var(--accent-preview); color: #eff6ff; font-weight: 600; }
  .warn-bar { padding: 6px 9px; border-radius: 5px; font-size: 11px; background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg); }
</style>
