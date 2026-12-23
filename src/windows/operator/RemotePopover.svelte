<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { qrToSvgPath } from "../../lib/qrcode";
  import type { RemoteConfig, RemoteSessionInfo, WebServerStatus } from "../../lib/types";

  interface Props {
    config: RemoteConfig;
    sessions: RemoteSessionInfo[];
    webServer: WebServerStatus;
    onUpdateConfig: (next: RemoteConfig) => void;
    onKick: (sessionId: string) => void;
    onClose: () => void;
  }

  let { config, sessions, webServer, onUpdateConfig, onKick, onClose }: Props = $props();
  let selectedIp = $state("");
  let copied = $state(false);
  let pinError = $state<string | null>(null);
  let primaryIp = $derived(
    (selectedIp && webServer.lanIps.includes(selectedIp) ? selectedIp : webServer.lanIps[0]) ?? "127.0.0.1",
  );
  let remoteUrl = $derived(`http://${primaryIp}:${webServer.port}/#/remote`);
  let qr = $derived(qrToSvgPath(remoteUrl));

  const patch = (p: Partial<RemoteConfig>) => {
    pinError = null;
    onUpdateConfig({ ...config, ...p });
  };
  const patchPin = (key: "clickerPin" | "assistantPin" | "fullPin", raw: string) => {
    const clean = raw.replace(/[^a-zA-Z0-9]/g, "").slice(0, 8);
    if (clean.length < 4) {
      pinError = "PIN harus 4–8 karakter (huruf atau angka).";
      return;
    }
    patch({ [key]: clean });
  };
  const randPin = () => String(1000 + Math.floor(Math.random() * 9000));

  async function copyUrl() {
    try {
      await navigator.clipboard.writeText(remoteUrl);
      copied = true;
      setTimeout(() => (copied = false), 1400);
    } catch {}
  }
</script>

<div class="pop-backdrop" role="presentation" onclick={onClose}></div>
<div class="pop" role="dialog" aria-label="Remote Control & Dual-Operator">
  <div class="pop-head">
    <span>Remote &amp; Operator 2</span>
    <button class="btn btn-compact" onclick={onClose}>Done</button>
  </div>

  <div class="pop-body">
    <div class="row-line">
      <div>
        <div class="lbl">Enable Web Remote</div>
        <div class="sub">HP / iPad / Laptop 2 on same Wi-Fi</div>
      </div>
      <label class="sw">
        <input type="checkbox" checked={config.enabled} onchange={(e) => patch({ enabled: e.currentTarget.checked })} />
        <span class="tr"></span>
      </label>
    </div>

    <div class="row-line">
      <div>
        <div class="lbl">Lock Live Controls</div>
        <div class="sub">Block remote Next/Go Live (Assistant Prep stays active)</div>
      </div>
      <label class="sw">
        <input type="checkbox" checked={config.liveLocked} onchange={(e) => patch({ liveLocked: e.currentTarget.checked })} />
        <span class="tr warn"></span>
      </label>
    </div>

    <div class="row-line">
      <div>
        <div class="lbl">Allow Props Control</div>
        <div class="sub">Let Assistant &amp; Full toggle lower-thirds / props</div>
      </div>
      <label class="sw">
        <input type="checkbox" checked={config.allowPropsControl ?? true} onchange={(e) => patch({ allowPropsControl: e.currentTarget.checked })} />
        <span class="tr"></span>
      </label>
    </div>

    {#if config.enabled}
      <div class="url-card">
        <div class="url-qr-wrap">
          {#if qr}
            <svg class="qr-svg" viewBox={`0 0 ${qr.size} ${qr.size}`} aria-label="Remote QR Code">
              <rect width={qr.size} height={qr.size} fill="#ffffff" rx="1.5" />
              <path d={qr.path} fill="#090b0f" />
            </svg>
          {/if}
          <div class="url-col">
            <div class="url-row">
              {#if webServer.lanIps.length > 1}
                <select class="ip-sel tabular" value={primaryIp} onchange={(e) => (selectedIp = e.currentTarget.value)}>
                  {#each webServer.lanIps as ip (ip)}<option value={ip}>{ip}</option>{/each}
                </select>
              {/if}
              <button class="btn btn-compact" onclick={() => void copyUrl()}>{copied ? "Copied" : "Copy"}</button>
              {#if webServer.running}
                <button class="btn btn-compact" onclick={() => void openUrl(remoteUrl)}>Open</button>
              {/if}
            </div>
            <div class="url-txt tabular">{remoteUrl}</div>
            <div class="sub">Scan QR di HP / iPad untuk masuk cepat</div>
            {#if webServer.error}<div class="err-msg">{webServer.error}</div>{/if}
          </div>
        </div>
      </div>

      {#if pinError}<div class="err-msg">{pinError}</div>{/if}
      <div class="pin-grid">
        <div class="pin-box">
          <div class="pin-title">Stage Clicker</div>
          <div class="pin-desc">Next / Prev slide only</div>
          <div class="pin-in">
            <input class="pin-field tabular" value={config.clickerPin} maxlength="8" onchange={(e) => patchPin("clickerPin", e.currentTarget.value)} />
            <button class="btn btn-compact" title="Random PIN" onclick={() => patch({ clickerPin: randPin() })}>↻</button>
          </div>
        </div>
        <div class="pin-box">
          <div class="pin-title">Assistant (Op 2)</div>
          <div class="pin-desc">Upload Media, Bible &amp; Schedule</div>
          <div class="pin-in">
            <input class="pin-field tabular" value={config.assistantPin} maxlength="8" onchange={(e) => patchPin("assistantPin", e.currentTarget.value)} />
            <button class="btn btn-compact" title="Random PIN" onclick={() => patch({ assistantPin: randPin() })}>↻</button>
          </div>
        </div>
        <div class="pin-box">
          <div class="pin-title">Full Remote</div>
          <div class="pin-desc">Live + Schedule + Media</div>
          <div class="pin-in">
            <input class="pin-field tabular" value={config.fullPin} maxlength="8" onchange={(e) => patchPin("fullPin", e.currentTarget.value)} />
            <button class="btn btn-compact" title="Random PIN" onclick={() => patch({ fullPin: randPin() })}>↻</button>
          </div>
        </div>
      </div>

      <div class="sess-head">Connected Devices ({sessions.length})</div>
      <div class="sess-list">
        {#each sessions as s (s.id)}
          <div class="sess-row">
            <span class="sess-name">{s.deviceName}</span>
            <span class="role-badge" class:full={s.role === "full"} class:asst={s.role === "assistant"}>{s.role.toUpperCase()}</span>
            <button class="btn btn-compact kick-btn" onclick={() => onKick(s.id)}>Kick</button>
          </div>
        {:else}
          <div class="empty-sess">No remote devices signed in yet.</div>
        {/each}
      </div>
    {/if}
  </div>
</div>

<style>
  .pop-backdrop { position: fixed; inset: 0; z-index: 70; }
  .pop { position: fixed; top: 44px; left: 260px; width: 420px; z-index: 71; border: 1px solid var(--border-strong); border-radius: 8px; background: var(--bg-panel); box-shadow: 0 18px 44px rgba(0, 0, 0, 0.58); overflow: hidden; }
  .pop-head { display: flex; align-items: center; justify-content: space-between; padding: 9px 12px; border-bottom: 1px solid var(--border-hairline); font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-secondary); }
  .pop-body { display: flex; flex-direction: column; gap: 10px; padding: 11px 12px; }
  .row-line { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .lbl { font-size: 12px; font-weight: 600; color: var(--text-primary); }
  .sub { font-size: 10.5px; color: var(--text-muted); }
  .sw { position: relative; display: inline-flex; width: 34px; height: 19px; cursor: pointer; flex-shrink: 0; }
  .sw input { opacity: 0; width: 0; height: 0; }
  .tr { position: absolute; inset: 0; border-radius: 99px; background: var(--switch-track); border: 1px solid var(--switch-border); transition: 140ms; }
  .tr::after { content: ""; position: absolute; left: 2px; top: 2px; width: 13px; height: 13px; border-radius: 50%; background: #ffffff; box-shadow: 0 1px 2px rgba(0, 0, 0, 0.25); transition: 140ms; }
  .sw input:checked + .tr { background: #16a34a; border-color: #22c55e; }
  .sw input:checked + .tr.warn { background: #d97706; border-color: #f59e0b; }
  .sw input:checked + .tr::after { transform: translateX(15px); background: #fff; }
  .url-card { padding: 8px; border-radius: 6px; background: var(--bg-well); border: 1px solid var(--border-hairline); }
  .url-qr-wrap { display: flex; align-items: center; gap: 10px; }
  .qr-svg { width: 78px; height: 78px; flex-shrink: 0; border-radius: 5px; }
  .url-col { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .url-row { display: flex; align-items: center; gap: 5px; min-width: 0; }
  .ip-sel { height: 22px; padding: 0 5px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; }
  .url-txt { font-family: var(--font-mono); font-size: 11px; color: var(--badge-blue-fg); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; user-select: text; }
  .err-msg { margin-top: 2px; font-size: 10.5px; color: var(--badge-live-fg); }
  .pin-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 6px; }
  .pin-box { padding: 7px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); display: flex; flex-direction: column; gap: 3px; }
  .pin-title { font-size: 11px; font-weight: 700; color: var(--text-primary); }
  .pin-desc { font-size: 9.5px; color: var(--text-muted); line-height: 1.2; min-height: 22px; }
  .pin-in { display: flex; gap: 3px; margin-top: 2px; }
  .pin-field { width: 0; flex: 1; min-width: 0; height: 22px; padding: 0 5px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-family: var(--font-mono); font-size: 11.5px; text-align: center; }
  .sess-head { font-size: 10.5px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-secondary); }
  .sess-list { display: flex; flex-direction: column; gap: 4px; max-height: 120px; overflow-y: auto; }
  .sess-row { display: flex; align-items: center; gap: 6px; padding: 5px 8px; border-radius: 5px; background: var(--bg-well); border: 1px solid var(--border-hairline); }
  .sess-name { flex: 1; min-width: 0; font-size: 11.5px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .role-badge { font-family: var(--font-mono); font-size: 9px; font-weight: 700; padding: 2px 5px; border-radius: 3px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .role-badge.asst { background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .role-badge.full { background: var(--badge-live-bg); color: var(--badge-live-fg); }
  .kick-btn:hover { border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .empty-sess { font-size: 11px; color: var(--text-muted); padding: 4px 0; }
</style>
