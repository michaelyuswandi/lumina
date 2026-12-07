<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import type {
    DisplayInfo, OutputPlacement, OutputScreen, ScreenRole, ScreenTransport, WebServerStatus,
  } from "../../lib/types";
  import ScreenNdiSection from "./ScreenNdiSection.svelte";
  import ScreenObsSection from "./ScreenObsSection.svelte";
  import ScreenVideotronSection from "./ScreenVideotronSection.svelte";

  interface Props {
    screen: OutputScreen;
    displays: DisplayInfo[];
    webServer: WebServerStatus;
    canDelete: boolean;
    onSave: (next: OutputScreen) => void;
    onDelete: (id: string) => void;
    onEditLayout: () => void;
  }

  let { screen, displays, webServer, canDelete, onSave, onDelete, onEditLayout }: Props = $props();
  let copiedUrl = $state(false);

  const roles: Array<{ value: ScreenRole; label: string }> = [
    { value: "main", label: "Main Audience (FOH)" },
    { value: "singer", label: "Singer Stage Monitor" },
    { value: "backstage", label: "Backstage / Crew TV" },
    { value: "obs", label: "OBS / Livestream Feed" },
  ];

  const placements: Array<{ value: OutputPlacement; label: string }> = [
    { value: "auto", label: "Auto" },
    { value: "windowed", label: "Win 16:9" },
    { value: "fullscreen", label: "Fullscreen" },
  ];

  let selectedIp = $state("");
  let primaryIp = $derived(
    (selectedIp && webServer.lanIps.includes(selectedIp) ? selectedIp : webServer.lanIps[0]) ?? "127.0.0.1",
  );
  let webUrl = $derived(`http://${primaryIp}:${webServer.port}/#/screen/${encodeURIComponent(screen.id)}`);

  const update = (patch: Partial<OutputScreen>) => onSave({ ...screen, ...patch });

  async function copyWebUrl() {
    try {
      await navigator.clipboard.writeText(webUrl);
      copiedUrl = true;
      setTimeout(() => (copiedUrl = false), 1500);
    } catch {}
  }
</script>

<div class="insp">
  <div class="insp-head">
    <input
      class="name-input"
      value={screen.name}
      onchange={(e) => update({ name: e.currentTarget.value })}
      placeholder="Screen name"
    />
    <div class="insp-head-actions">
      <button class="btn btn-compact btn-lay" onclick={onEditLayout}>Edit Layout…</button>
      <button
        class="btn btn-compact"
        class:btn-on={screen.enabled}
        onclick={() => update({ enabled: !screen.enabled })}
      >
        {screen.enabled ? "Active" : "Enable"}
      </button>
      {#if canDelete}
        <button class="btn btn-compact btn-del" onclick={() => onDelete(screen.id)}>Delete</button>
      {/if}
    </div>
  </div>

  <div class="stg-group">
    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Layout Role</div>
        <div class="stg-sub">Determines what this screen renders</div>
      </div>
      <select
        class="stg-select"
        value={screen.role}
        onchange={(e) => update({ role: e.currentTarget.value as ScreenRole })}
      >
        {#each roles as r (r.value)}
          <option value={r.value}>{r.label}</option>
        {/each}
      </select>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Output Transport</div>
        <div class="stg-sub">Physical GPU display or LAN browser / OBS</div>
      </div>
      <div class="stg-seg">
        <button
          class="stg-seg-btn"
          class:active={screen.transport === "display"}
          onclick={() => update({ transport: "display" as ScreenTransport })}
        >Display</button>
        <button
          class="stg-seg-btn"
          class:active={screen.transport === "web"}
          onclick={() => update({ transport: "web" as ScreenTransport })}
        >Web / LAN</button>
        <button
          class="stg-seg-btn"
          class:active={screen.transport === "ndi"}
          onclick={() => update({ transport: "ndi" as ScreenTransport })}
        >NDI</button>
      </div>
    </div>

    {#if screen.transport === "display"}
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Target Monitor</div>
          <div class="stg-sub">Connected display on this computer</div>
        </div>
        <select
          class="stg-select tabular"
          value={screen.displayId ?? ""}
          onchange={(e) => update({ displayId: e.currentTarget.value || null })}
        >
          <option value="">Auto Select</option>
          {#each displays as d (d.id)}
            <option value={d.id}>{d.name} ({d.width}×{d.height}){d.isPrimary ? " • Main" : ""}</option>
          {/each}
        </select>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Window Mode</div>
          <div class="stg-sub">Auto uses 16:9 on primary &amp; fullscreen on external</div>
        </div>
        <div class="stg-seg">
          {#each placements as p (p.value)}
            <button
              class="stg-seg-btn"
              class:active={screen.placement === p.value}
              onclick={() => update({ placement: p.value })}
            >{p.label}</button>
          {/each}
        </div>
      </div>
    {:else if screen.transport === "ndi"}
      <ScreenNdiSection {screen} onUpdate={update} />
    {:else}
      <div class="stg-row col">
        <div class="url-top">
          <div class="stg-info">
            <div class="stg-title">LAN / OBS Browser URL</div>
            <div class="stg-sub">
              {#if webServer.error}
                <span class="err-txt">Server error: {webServer.error}</span>
              {:else if webServer.running}
                Live on port {webServer.port} • {webServer.activeClients} client(s) connected
              {:else}
                Web server starts automatically when this screen is enabled
              {/if}
            </div>
          </div>
          <div class="url-btns">
            {#if webServer.lanIps.length > 1}
              <select class="stg-select tabular" style="min-width: 118px;" value={primaryIp} onchange={(e) => (selectedIp = e.currentTarget.value)}>
                {#each webServer.lanIps as ip (ip)}
                  <option value={ip}>{ip}</option>
                {/each}
              </select>
            {/if}
            <button class="btn btn-compact" onclick={() => void copyWebUrl()}>
              {copiedUrl ? "Copied" : "Copy URL"}
            </button>
            {#if webServer.running}
              <button class="btn btn-compact" onclick={() => void openUrl(webUrl)}>Open</button>
            {/if}
          </div>
        </div>
        <div class="url-box tabular">{webUrl}</div>
      </div>
    {/if}

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Follow FOH Overrides</div>
        <div class="stg-sub">React to Clear Text, Logo, and Blackout keys</div>
      </div>
      <label class="stg-switch" aria-label="Follow FOH Overrides">
        <input
          type="checkbox"
          checked={screen.followOverrides}
          onchange={(e) => update({ followOverrides: e.currentTarget.checked })}
        />
        <span class="stg-track"></span>
      </label>
    </div>

    <div class="stg-row">
      <div class="stg-info">
        <div class="stg-title">Text Scale ({screen.fontScalePct}%)</div>
        <div class="stg-sub">Fine-tune font size for this screen</div>
      </div>
      <input
        class="scale-range"
        type="range"
        min="70"
        max="150"
        step="5"
        value={screen.fontScalePct}
        onchange={(e) => update({ fontScalePct: Number(e.currentTarget.value) })}
      />
    </div>

    {#if screen.role === "main" || screen.role === "obs"}
      <ScreenVideotronSection {screen} onUpdate={update} />
    {/if}

    {#if screen.role === "obs"}
      <ScreenObsSection {screen} onUpdate={update} />
    {/if}
  </div>
</div>

<style>
  .insp { display: flex; flex-direction: column; gap: 10px; min-width: 0; }
  .insp-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .insp-head-actions { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
  .name-input { flex: 1; min-width: 0; height: 30px; padding: 0 10px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-weight: 600; font-size: 13px; }
  .btn-on { border-color: var(--badge-green-border); background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .btn-lay { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .btn-del:hover { border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .url-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; width: 100%; }
  .url-btns { display: flex; gap: 6px; flex-shrink: 0; }
  .url-box { width: 100%; padding: 7px 10px; border-radius: 6px; background: var(--bg-well); border: 1px solid var(--border-hairline); font-family: var(--font-mono); font-size: 11.5px; color: var(--text-primary); user-select: text; overflow-x: auto; white-space: nowrap; }
  .err-txt { color: var(--badge-live-fg); }
  .scale-range { width: 136px; accent-color: var(--accent-preview); }
</style>
