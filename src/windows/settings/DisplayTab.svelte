<script lang="ts">
  import BrandLogo from "../../components/ui/BrandLogo.svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { findLogoAsset, isVideoAsset, pickMediaFiles, versionedMediaUrl } from "../../lib/ipc";
  import type { DisplayInfo, OutputScreen, ProjectionSnapshot, ScreenRole } from "../../lib/types";
  import LayoutEditorModal from "./LayoutEditorModal.svelte";
  import ScreenInspector from "./ScreenInspector.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    displays: DisplayInfo[];
    onRefreshDisplays: () => void;
    onSetLogoPath: (path: string | null) => void;
    onToggleScreen: (screenId: string, enabled: boolean) => void;
    onUpsertScreen: (screen: OutputScreen) => void;
    onDeleteScreen: (screenId: string) => void;
    onResetScreens: () => void;
  }

  let {
    snapshot, displays, onRefreshDisplays, onSetLogoPath,
    onToggleScreen, onUpsertScreen, onDeleteScreen, onResetScreens,
  }: Props = $props();

  let selectedId = $state("main");
  let editingLayout = $state(false);
  let selectedScreen = $derived(
    snapshot.screens.find((s) => s.id === selectedId) ?? snapshot.screens[0] ?? null,
  );
  let logoAsset = $derived(findLogoAsset(snapshot.media, snapshot.logoMediaId));
  let logoIsVideo = $derived(isVideoAsset(logoAsset));
  let logoUrl = $derived(versionedMediaUrl(snapshot.logoMediaId, logoAsset));

  function addPreset(role: ScreenRole) {
    const names: Record<ScreenRole, string> = {
      main: "Main Audience",
      singer: "Singer Stage",
      backstage: "Backstage TV",
      obs: "OBS Stream",
    };
    const isWeb = role === "backstage" || role === "obs";
    onUpsertScreen({
      id: "",
      name: `${names[role]} ${snapshot.screens.length + 1}`,
      role,
      transport: isWeb ? "web" : "display",
      enabled: false,
      displayId: null,
      placement: isWeb ? "windowed" : "auto",
      followOverrides: role === "main" || role === "obs",
      obsBgMode: role === "obs" ? "transparent" : "solidBlack",
      obsLowerThird: role === "obs",
      obsShowMedia: role === "obs",
      fontScalePct: 100,
      layout: null,
    });
  }

  async function chooseLogo() {
    const files = await pickMediaFiles("logo");
    if (files[0]) onSetLogoPath(files[0]);
  }
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>Screens &amp; Web/OBS Outputs</h3>
  </div>

  <div class="disp-strip">
    <div class="disp-list">
      {#each displays as d (d.id)}
        <div class="disp-chip tabular" title={d.id}>
          <div class="disp-top">
            <Icon name="monitor" size={12} />
            <span class="disp-name">{d.name}</span>
            {#if d.isPrimary}<span class="disp-pri">PRIMARY</span>{/if}
          </div>
          <span class="disp-res">{d.width}×{d.height}</span>
        </div>
      {/each}
    </div>
    <div class="stg-ctrl">
      <button class="btn" onclick={onRefreshDisplays}>Scan Displays</button>
      <button class="btn" onclick={onResetScreens}>Reset</button>
    </div>
  </div>

  <div class="mgr-grid">
    <div class="scr-col">
      <div class="scr-list">
        {#each snapshot.screens as scr (scr.id)}
          <div
            class="scr-row"
            class:selected={selectedScreen?.id === scr.id}
            role="button"
            tabindex="0"
            onclick={() => (selectedId = scr.id)}
            onkeydown={(e) => { if (e.key === "Enter") selectedId = scr.id; }}
          >
            <span class="dot" class:on={scr.enabled} class:web={scr.enabled && scr.transport === "web"}></span>
            <div class="scr-meta">
              <div class="scr-name">{scr.name}</div>
              <div class="scr-sub">
                <span class="role-badge role-{scr.role}">{scr.role.toUpperCase()}</span>
                <span>{scr.transport === "web" ? "Web LAN" : scr.transport === "ndi" ? "NDI" : "Display"}</span>
              </div>
            </div>
            <button
              type="button"
              role="switch"
              aria-checked={scr.enabled}
              aria-label="Toggle {scr.name}"
              class="stg-switch sm switch-btn"
              class:checked={scr.enabled}
              onclick={(e) => { e.stopPropagation(); onToggleScreen(scr.id, !scr.enabled); }}
            >
              <span class="stg-track"></span>
            </button>
          </div>
        {/each}
      </div>

      <div class="add-row">
        <button class="btn btn-compact" onclick={() => addPreset("main")}>+ Main</button>
        <button class="btn btn-compact" onclick={() => addPreset("singer")}>+ Singer</button>
        <button class="btn btn-compact" onclick={() => addPreset("backstage")}>+ Backstage</button>
        <button class="btn btn-compact" onclick={() => addPreset("obs")}>+ OBS</button>
      </div>
    </div>

    <div class="insp-col">
      {#if selectedScreen}
        <ScreenInspector
          screen={selectedScreen}
          {displays}
          webServer={snapshot.webServer}
          canDelete={snapshot.screens.length > 1}
          onSave={onUpsertScreen}
          onDelete={onDeleteScreen}
          onEditLayout={() => (editingLayout = true)}
        />
      {/if}
    </div>
  </div>

  {#if editingLayout && selectedScreen}
    <LayoutEditorModal
      screen={selectedScreen}
      {snapshot}
      onSave={onUpsertScreen}
      onClose={() => (editingLayout = false)}
    />
  {/if}

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>Emergency Logo Screen (F3)</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="logo-preview">
          {#if logoUrl && logoIsVideo}
            {#key logoUrl}
              <video
                class="logo-thumb"
                src={logoUrl}
                autoplay
                loop
                muted
                playsinline
                preload="metadata"
                onloadedmetadata={(e) => { e.currentTarget.muted = true; e.currentTarget.volume = 0; }}
              ></video>
            {/key}
          {:else if logoUrl}
            <img class="logo-thumb" src={logoUrl} alt="Church Logo" />
          {:else}<div class="logo-def-wrap"><BrandLogo size={20} variant="glyph" /><span class="logo-def">LUMINA</span></div>{/if}
        </div>
        <div class="stg-info">
          <div class="stg-title">Church Logo (Image / Video)</div>
          {#if logoUrl && logoIsVideo}<div class="stg-sub">Fullscreen muted video loop</div>{/if}
        </div>
        <div class="stg-ctrl">
          <button class="btn" onclick={() => void chooseLogo()}>{logoUrl ? "Change Media" : "Choose Media…"}</button>
          {#if logoUrl}<button class="btn" onclick={() => onSetLogoPath(null)}>Reset</button>{/if}
        </div>
      </div>
    </div>
  </div>
</div>

<style>
  .disp-strip {
    display: flex; align-items: center; justify-content: space-between; gap: 10px;
    padding: 10px 12px; border-radius: 8px; border: 1px solid var(--border-hairline); background: var(--bg-elevated);
  }
  .disp-list { display: flex; flex-wrap: wrap; gap: 8px; min-width: 0; }
  .disp-chip { display: flex; flex-direction: column; gap: 2px; padding: 6px 10px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .disp-top { display: flex; align-items: center; gap: 5px; color: var(--text-primary); }
  .disp-name { font-size: 11.5px; font-weight: 600; }
  .disp-pri { font-size: 9px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .disp-res { font-size: 10.5px; color: var(--text-secondary); padding-left: 17px; }
  .mgr-grid { display: grid; grid-template-columns: 240px minmax(0, 1fr); gap: 14px; align-items: start; }
  .scr-col { display: flex; flex-direction: column; gap: 8px; }
  .scr-list { display: flex; flex-direction: column; gap: 5px; }
  .scr-row {
    display: flex; align-items: center; gap: 9px; padding: 9px 10px;
    border-radius: 7px; border: 1px solid var(--border-hairline); background: var(--bg-elevated); cursor: pointer;
    transition: border-color 120ms ease, background 120ms ease;
  }
  .scr-row:hover { border-color: var(--border-strong); }
  .scr-row.selected { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--text-muted); flex-shrink: 0; }
  .dot.on { background: var(--accent-logo); box-shadow: 0 0 0 2px var(--badge-green-bg); }
  .dot.web { background: var(--accent-preview); box-shadow: 0 0 0 2px var(--badge-blue-bg); }
  .scr-meta { flex: 1; min-width: 0; }
  .scr-name { font-size: 12.5px; font-weight: 600; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .scr-sub { display: flex; align-items: center; gap: 5px; font-size: 10px; color: var(--text-secondary); margin-top: 2px; }
  .role-badge { font-family: var(--font-mono); font-size: 9px; font-weight: 700; padding: 0 4px; border-radius: 3px; }
  .role-main { background: var(--badge-live-bg); color: var(--badge-live-fg); }
  .role-singer { background: var(--badge-purple-bg); color: var(--badge-purple-fg); }
  .role-backstage { background: var(--badge-teal-bg); color: var(--badge-teal-fg); }
  .role-obs { background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .switch-btn { padding: 0; border: none; background: transparent; }
  .switch-btn.checked .stg-track { background: var(--accent-preview); border-color: var(--accent-preview); }
  .switch-btn.checked .stg-track::after { transform: translateX(12px); }
  .add-row { display: grid; grid-template-columns: 1fr 1fr; gap: 5px; }
  .logo-preview {
    width: 92px; height: 52px; border-radius: 6px; border: 1px solid var(--border-strong); background: #090a0d;
    display: flex; align-items: center; justify-content: center; overflow: hidden; flex-shrink: 0;
  }
  .logo-thumb { max-width: 100%; max-height: 100%; object-fit: contain; }
  .logo-def-wrap { display: flex; align-items: center; gap: 5px; }
  .logo-def { font-family: var(--font-mono); font-size: 10.5px; font-weight: 700; letter-spacing: 0.1em; color: #e2e8f0; }
</style>
