<script lang="ts">
  import type { OutputScreen, WebServerStatus } from "../../lib/types";

  interface Props {
    screens: OutputScreen[];
    webServer: WebServerStatus;
    onToggleScreen: (screenId: string, enabled: boolean) => void;
    onOpenSettings: () => void;
    onClose: () => void;
  }

  let { screens, webServer, onToggleScreen, onOpenSettings, onClose }: Props = $props();
  let copiedId = $state<string | null>(null);
  let primaryIp = $derived(webServer.lanIps[0] ?? "127.0.0.1");

  async function copyUrl(screenId: string) {
    const url = `http://${primaryIp}:${webServer.port}/#/screen/${encodeURIComponent(screenId)}`;
    try {
      await navigator.clipboard.writeText(url);
      copiedId = screenId;
      setTimeout(() => (copiedId = null), 1200);
    } catch {
      // Ignore clipboard failure
    }
  }
</script>

<div class="pop-backdrop" role="presentation" onclick={onClose}>
  <div class="pop" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <div class="pop-head">
      <span>OUTPUT SCREENS</span>
      <span class="srv-pill" class:on={webServer.running}>
        {webServer.running ? `LAN :${webServer.port} (${webServer.activeClients})` : "LAN OFF"}
      </span>
    </div>

    <div class="list">
      {#each screens as scr (scr.id)}
        <div class="row">
          <button
            class="toggle-btn"
            class:on={scr.enabled}
            onclick={() => onToggleScreen(scr.id, !scr.enabled)}
          >
            <span class="dot" class:on={scr.enabled}></span>
            <span class="name">{scr.name}</span>
            <span class="kind">{scr.transport === "web" ? "WEB" : "DISP"}</span>
          </button>
          {#if scr.transport === "web"}
            <button class="btn btn-compact" onclick={() => void copyUrl(scr.id)}>
              {copiedId === scr.id ? "Copied" : "URL"}
            </button>
          {/if}
        </div>
      {/each}
    </div>

    <div class="pop-foot">
      <button class="btn btn-compact" onclick={() => { onClose(); onOpenSettings(); }}>
        Manage Screens &amp; OBS…
      </button>
    </div>
  </div>
</div>

<style>
  .pop-backdrop { position: fixed; inset: 0; z-index: 50; }
  .pop {
    position: fixed; top: 46px; left: 170px; width: 310px;
    padding: 10px; border-radius: 8px;
    background: var(--bg-panel); border: 1px solid var(--border-strong);
    box-shadow: 0 14px 36px rgba(0, 0, 0, 0.55);
    display: flex; flex-direction: column; gap: 8px;
  }
  .pop-head { display: flex; justify-content: space-between; align-items: center; font-size: 10.5px; font-weight: 700; letter-spacing: 0.06em; color: var(--text-muted); }
  .srv-pill { padding: 1px 6px; border-radius: 4px; background: var(--bg-well); font-family: var(--font-mono); font-size: 10px; }
  .srv-pill.on { color: var(--badge-blue-fg); border: 1px solid var(--badge-blue-border); }
  .list { display: flex; flex-direction: column; gap: 5px; }
  .row { display: flex; align-items: center; gap: 5px; }
  .toggle-btn {
    flex: 1; display: flex; align-items: center; gap: 7px; height: 28px; padding: 0 8px;
    border-radius: 5px; border: 1px solid var(--border-hairline);
    background: var(--bg-well); color: var(--text-secondary); cursor: pointer; text-align: left;
  }
  .toggle-btn.on { border-color: var(--accent-logo); background: rgba(16, 185, 129, 0.16); color: var(--text-primary); }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: var(--text-muted); flex-shrink: 0; }
  .dot.on { background: var(--accent-logo); }
  .name { flex: 1; font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .kind { font-family: var(--font-mono); font-size: 10px; color: var(--text-muted); }
  .pop-foot { display: flex; justify-content: flex-end; padding-top: 4px; border-top: 1px solid var(--border-hairline); }
</style>
