<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { luxoraApi } from "../../lib/luxoraApi";
  import { DEFAULT_LUXORA_CONFIG, type LuxoraConfig, type LuxoraSceneSummary, type LuxoraStatus, type ProjectionSnapshot } from "../../lib/types";

  interface Props {
    snapshot: ProjectionSnapshot;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
  }

  let { snapshot, onSnapshot }: Props = $props();

  let cfg = $state<LuxoraConfig>({ ...DEFAULT_LUXORA_CONFIG });
  let status = $state<LuxoraStatus | null>(null);
  let busy = $state(false);
  let msg = $state<string | null>(null);
  let lastSyncedCfg = "";

  $effect(() => {
    const src = snapshot.luxoraConfig;
    if (!src) return;
    const key = JSON.stringify(src);
    if (key !== lastSyncedCfg) {
      lastSyncedCfg = key;
      cfg = { ...src };
    }
  });

  onMount(() => {
    let unlisten: (() => void) | undefined;
    void luxoraApi.getStatus().then((s) => (status = s)).catch(() => {});
    void luxoraApi.onStatus((s) => (status = s)).then((fn) => (unlisten = fn));
    return () => unlisten?.();
  });

  onDestroy(() => {});

  async function saveConfig(next: LuxoraConfig, notice?: string) {
    busy = true;
    msg = null;
    try {
      const snap = await luxoraApi.updateConfig(next);
      onSnapshot(snap, notice);
      status = await luxoraApi.getStatus();
    } catch (e) {
      msg = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function connectAndPair() {
    busy = true;
    msg = null;
    try {
      const snap = await luxoraApi.updateConfig({ ...cfg, enabled: true });
      onSnapshot(snap);
      if (cfg.pin.trim()) {
        const paired = await luxoraApi.pair(cfg.pin.trim());
        onSnapshot(paired, "Luxora connected & paired");
      } else {
        await luxoraApi.refreshCatalog();
      }
      status = await luxoraApi.getStatus();
    } catch (e) {
      msg = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  async function testScene(scene: LuxoraSceneSummary) {
    try {
      await luxoraApi.triggerCue({
        action: "triggerScene",
        sceneId: scene.id,
        sceneLabel: `${scene.code} ${scene.name}`.trim(),
        fadeSec: scene.fadeInSec || 1.0,
      });
    } catch (e) {
      msg = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>Lighting Bridge (Luxora v2)</h3>
    <p>Optional 2-PC LAN integration to trigger lighting presets for songs, action pads, and drama timelines.</p>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#eab308"></span>Integration Status</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">
            Enable Luxora Lighting Sync
            {#if cfg.enabled}
              <span class="srv-pill" class:on={status?.connected}>
                {status?.connected ? (status.authOk ? `CONNECTED${status.latencyMs != null ? ` • ${status.latencyMs}ms` : ""}` : "CONNECTED (NEEDS PIN)") : "OFFLINE"}
              </span>
            {:else}
              <span class="srv-pill">DISABLED</span>
            {/if}
          </div>
          <div class="stg-sub">
            {cfg.enabled
              ? "Active: Lumina will send scene triggers & drama timecode to your Luxora FOH PC over LAN."
              : "Off by default. Zero network traffic or lighting UI clutter when your church does not use Luxora."}
          </div>
        </div>
        <label class="stg-switch" aria-label="Enable Luxora Lighting Sync">
          <input
            type="checkbox"
            checked={cfg.enabled}
            disabled={busy}
            onchange={(e) => void saveConfig({ ...cfg, enabled: e.currentTarget.checked }, e.currentTarget.checked ? "Luxora integration enabled" : "Luxora integration disabled")}
          />
          <span class="stg-track"></span>
        </label>
      </div>
    </div>
  </div>

  {#if cfg.enabled}
    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>Luxora PC Connection (LAN)</div>
      <div class="stg-group">
        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">FOH Lighting PC IP &amp; Port</div>
            <div class="stg-sub">Enter the LAN IP shown in Luxora Remote Access (default port 7878) or localhost if on same PC</div>
          </div>
          <div class="stg-ctrl">
            <input class="txt-in mono" placeholder="192.168.1.45" bind:value={cfg.host} />
            <input class="port-in tabular" type="number" min="1024" max="65535" bind:value={cfg.port} />
          </div>
        </div>

        <div class="stg-row">
          <div class="stg-info">
            <div class="stg-title">Pairing PIN</div>
            <div class="stg-sub">4–8 digit PIN from Luxora Remote Access (saved locally once paired)</div>
          </div>
          <div class="stg-ctrl">
            <input class="pin-in mono" type="password" placeholder="PIN" bind:value={cfg.pin} />
            <button class="btn" disabled={busy || !cfg.host.trim()} onclick={() => void connectAndPair()}>
              {busy ? "Connecting…" : "Connect & Sync"}
            </button>
            <button class="btn" disabled={busy || !cfg.host.trim()} onclick={() => void luxoraApi.refreshCatalog().then((s) => (status = s)).catch(() => {})}>
              Refresh
            </button>
          </div>
        </div>

        {#if status?.readOnlyMode}
          <div class="stg-row">
            <div class="warn-txt">Luxora dalam mode Read-Only — trigger scene dari Lumina sementara diblokir.</div>
          </div>
        {/if}

        {#if msg || status?.lastError}
          <div class="stg-row">
            <div class="err-txt">{msg ?? status?.lastError}</div>
          </div>
        {/if}
      </div>
    </div>

    <div class="stg-section">
      <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>Trigger Rules</div>
      <div class="stg-group">
        <div class="stg-row">
          <div class="stg-info"><div class="stg-title">Auto-trigger on Song / Schedule Go Live &amp; Slide Step</div><div class="stg-sub">Fires lighting presets linked to songs, slides, or schedule entries</div></div>
          <label class="stg-switch"><input type="checkbox" checked={cfg.autoTriggerItems} onchange={(e) => void saveConfig({ ...cfg, autoTriggerItems: e.currentTarget.checked })} /><span class="stg-track"></span></label>
        </div>
        <div class="stg-row">
          <div class="stg-info"><div class="stg-title">Execute Luxora steps in Action Macros</div><div class="stg-sub">Allows Action Pads (Worship, Sermon, Pre-Service) to trigger lighting scenes</div></div>
          <label class="stg-switch"><input type="checkbox" checked={cfg.autoTriggerMacros} onchange={(e) => void saveConfig({ ...cfg, autoTriggerMacros: e.currentTarget.checked })} /><span class="stg-track"></span></label>
        </div>
        <div class="stg-row">
          <div class="stg-info"><div class="stg-title">Sync Drama Video / Audio Timecode</div><div class="stg-sub">Streams playhead time (/api/sync) for clips &amp; tracks marked Drama Sync</div></div>
          <label class="stg-switch"><input type="checkbox" checked={cfg.syncDramaTimecode} onchange={(e) => void saveConfig({ ...cfg, syncDramaTimecode: e.currentTarget.checked })} /><span class="stg-track"></span></label>
        </div>
        <div class="stg-row">
          <div class="stg-info"><div class="stg-title">Release lighting to Standby on Lumina Blackout (Esc)</div><div class="stg-sub">Keep OFF if projector blackout should not turn off stage lights</div></div>
          <label class="stg-switch"><input type="checkbox" checked={cfg.syncBlackout} onchange={(e) => void saveConfig({ ...cfg, syncBlackout: e.currentTarget.checked })} /><span class="stg-track"></span></label>
        </div>
      </div>
    </div>

    {#if status && status.scenes.length > 0}
      <div class="stg-section">
        <div class="stg-label"><span class="stg-label-dot" style="background:#8b5cf6"></span>Synced Luxora Scenes ({status.scenes.length}) — Click to Test</div>
        <div class="scene-grid">
          {#each status.scenes as sc (sc.id)}
            <button type="button" class="scene-chip" class:active={status.activeSceneId === sc.id} onclick={() => void testScene(sc)}>
              <span class="sc-dot" style:background={sc.accentHex || "#3b82f6"}></span>
              <span class="sc-code tabular">{sc.code}</span>
              <span class="sc-name">{sc.name}</span>
            </button>
          {/each}
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .stg-title { display: flex; align-items: center; gap: 8px; }
  .srv-pill { font-family: var(--font-mono); font-size: 9px; font-weight: 700; letter-spacing: 0.05em; padding: 1px 6px; border-radius: 4px; background: var(--bg-well); border: 1px solid var(--border-strong); color: var(--text-muted); }
  .srv-pill.on { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .txt-in { width: 150px; height: 28px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; }
  .port-in { width: 74px; height: 28px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; }
  .pin-in { width: 84px; height: 28px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; }
  .mono { font-family: var(--font-mono); }
  .err-txt { font-size: 11.5px; color: #f87171; }
  .warn-txt { font-size: 11.5px; color: #fbbf24; }
  .scene-grid { display: flex; flex-wrap: wrap; gap: 6px; }
  .scene-chip { display: inline-flex; align-items: center; gap: 6px; height: 28px; padding: 0 10px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-elevated); color: var(--text-primary); font-size: 11.5px; cursor: pointer; }
  .scene-chip:hover { background: var(--bg-row-hover); }
  .scene-chip.active { border-color: var(--accent-live); background: var(--bg-row-selected); }
  .sc-dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0; }
  .sc-code { font-family: var(--font-mono); font-size: 10.5px; font-weight: 700; color: var(--text-secondary); }
  .sc-name { max-width: 160px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
</style>
