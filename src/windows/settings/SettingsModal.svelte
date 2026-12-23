<script lang="ts">
  import "../../styles/settings.css";
  import BrandLogo from "../../components/ui/BrandLogo.svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import type { IconName } from "../../components/ui/IconPaths";
  import { fmtMod } from "../../lib/shortcuts";
  import type { DisplayInfo, OutputScreen, ProjectionSnapshot, SlideTheme } from "../../lib/types";
  import AutoLyricsTab from "./AutoLyricsTab.svelte";
  import DisplayTab from "./DisplayTab.svelte";
  import GeneralTab from "./GeneralTab.svelte";
  import ImportTab from "./ImportTab.svelte";
  import LuxoraTab from "./LuxoraTab.svelte";
  import McpTab from "./McpTab.svelte";
  import ShortcutsTab from "./ShortcutsTab.svelte";
  import StorageTab from "./StorageTab.svelte";
  import TypographyTab from "./TypographyTab.svelte";

  export type SettingsTab = "display" | "typography" | "general" | "autolyrics" | "luxora" | "mcp" | "shortcuts" | "storage" | "import";

  interface Props {
    snapshot: ProjectionSnapshot;
    displays: DisplayInfo[];
    initialTab?: SettingsTab;
    onClose: () => void;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
    onRefreshDisplays: () => void;
    onSetAutoOpenOutput: (enabled: boolean) => void;
    onSetCopyMedia: (enabled: boolean) => void;
    onUpdateTheme: (theme: SlideTheme) => void;
    onSetLogoPath: (path: string | null) => void;
    onToggleScreen: (screenId: string, enabled: boolean) => void;
    onUpsertScreen: (screen: OutputScreen) => void;
    onDeleteScreen: (screenId: string) => void;
    onSetWebPort: (port: number) => void;
    onResetScreens: () => void;
    onSetLiveSafety: (opts: { blackoutMutesAudio?: boolean; audioFadeMs?: number; overrideFadeMs?: number; clearTextFadeMs?: number }) => void;
  }

  let {
    snapshot, displays, initialTab = "display",
    onClose, onSnapshot, onRefreshDisplays,
    onSetAutoOpenOutput, onSetCopyMedia, onUpdateTheme, onSetLogoPath,
    onToggleScreen, onUpsertScreen, onDeleteScreen, onSetWebPort,
    onResetScreens, onSetLiveSafety,
  }: Props = $props();

  let activeTab = $state<SettingsTab>("display");
  $effect(() => { activeTab = initialTab; });

  const sections: Array<{
    group: string;
    items: Array<{ id: SettingsTab; label: string; icon: IconName; color: string; badge?: string }>;
  }> = [
    {
      group: "Outputs & Visuals",
      items: [
        { id: "display", label: "Screens & Web/OBS", icon: "monitor", color: "#3b82f6" },
        { id: "typography", label: "Appearance & Theme", icon: "palette", color: "#8b5cf6" },
      ],
    },
    {
      group: "Operation",
      items: [
        { id: "general", label: "Live Safety & Audio", icon: "shield", color: "#f59e0b" },
        { id: "autolyrics", label: "Auto Lyrics", icon: "mic", color: "#10b981", badge: "BETA" },
        { id: "luxora", label: "Lighting (Luxora)", icon: "zap", color: "#eab308" },
        { id: "mcp", label: "AI & MCP", icon: "sparkles", color: "#8b5cf6" },
        { id: "shortcuts", label: "Keyboard Shortcuts", icon: "keyboard", color: "#06b6d4" },
      ],
    },
    {
      group: "Library & Data",
      items: [
        { id: "storage", label: "Media & Storage", icon: "database", color: "#10b981" },
        { id: "import", label: "Bible & Song Import", icon: "upload", color: "#6366f1" },
      ],
    },
  ];

  let activeMeta = $derived(
    sections.flatMap((s) => s.items).find((i) => i.id === activeTab) ?? { label: "Settings", icon: "settings" as IconName, color: "#3b82f6" },
  );
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div
    class="modal"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
  >
    <aside class="nav">
      <div class="nav-head">
        <div class="nav-brand">
          <BrandLogo size={18} />
          <span class="nav-title">Lumina</span>
        </div>
        <span class="nav-badge">PREFERENCES</span>
      </div>
      {#each sections as sec (sec.group)}
        <div class="nav-group">{sec.group}</div>
        {#each sec.items as t (t.id)}
          <button class="nav-item" class:active={activeTab === t.id} onclick={() => (activeTab = t.id)}>
            <span class="nav-ico" style:background={t.color}>
              <Icon name={t.icon} size={13} strokeWidth={2} />
            </span>
            <span class="nav-lbl">{t.label}</span>
            {#if t.badge}<span class="nav-beta">{t.badge}</span>{/if}
          </button>
        {/each}
      {/each}
    </aside>

    <div class="main-col">
      <header class="modal-head">
        <div class="head-left">
          <span class="head-ico" style:background={activeMeta.color}>
            <Icon name={activeMeta.icon} size={13} strokeWidth={2} />
          </span>
          <span class="head-title">{activeMeta.label}</span>
          {#if "badge" in activeMeta && activeMeta.badge}<span class="nav-beta">{activeMeta.badge}</span>{/if}
        </div>
        <div class="head-right">
          <span class="head-sub tabular">{fmtMod(",")} • Esc to close</span>
          <button class="close-btn" title="Close (Esc)" aria-label="Close Settings" onclick={onClose}>
            <Icon name="x" size={14} />
          </button>
        </div>
      </header>
      <div class="content scroll-area">
        {#if activeTab === "display"}
          <DisplayTab
            {snapshot} {displays} {onRefreshDisplays} {onSetLogoPath}
            {onToggleScreen} {onUpsertScreen} {onDeleteScreen} {onResetScreens}
          />
        {:else if activeTab === "typography"}
          <TypographyTab theme={snapshot.theme} {onUpdateTheme} />
        {:else if activeTab === "general"}
          <GeneralTab
            {snapshot} {onSetAutoOpenOutput} {onSetWebPort} {onSetLiveSafety}
          />
        {:else if activeTab === "autolyrics"}
          <AutoLyricsTab />
        {:else if activeTab === "luxora"}
          <LuxoraTab {snapshot} {onSnapshot} />
        {:else if activeTab === "mcp"}
          <McpTab />
        {:else if activeTab === "shortcuts"}
          <ShortcutsTab />
        {:else if activeTab === "storage"}
          <StorageTab copyMediaOnImport={snapshot.copyMediaOnImport} onUpdated={(snap, msg) => onSnapshot(snap, msg)} {onSetCopyMedia} />
        {:else}
          <ImportTab onApplied={(snap, msg) => onSnapshot(snap, msg)} />
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; z-index: 60;
    background: var(--backdrop-scrim);
    backdrop-filter: blur(4px);
    display: flex; align-items: center; justify-content: center;
  }
  .modal {
    width: min(1040px, 92vw);
    height: min(720px, 88vh);
    display: grid;
    grid-template-columns: 232px minmax(0, 1fr);
    background: var(--bg-modal);
    border: 1px solid var(--border-strong);
    border-radius: 10px;
    box-shadow: var(--shadow-modal);
    overflow: hidden;
  }
  .nav {
    display: flex; flex-direction: column; gap: 3px;
    padding: 16px 10px;
    background: var(--bg-nav);
    border-right: 1px solid var(--border-hairline);
  }
  .nav-head { display: flex; align-items: center; justify-content: space-between; padding: 0 8px 12px; border-bottom: 1px solid var(--border-hairline); margin-bottom: 4px; }
  .nav-brand { display: flex; align-items: center; gap: 7px; }
  .nav-title { font-size: 13.5px; font-weight: 700; color: var(--text-primary); letter-spacing: 0.01em; }
  .nav-badge { font-family: var(--font-mono); font-size: 9px; font-weight: 700; color: var(--badge-blue-fg); background: var(--badge-blue-bg); padding: 2px 5px; border-radius: 4px; letter-spacing: 0.06em; }
  .nav-group { padding: 12px 8px 4px; font-size: 10px; font-weight: 700; letter-spacing: 0.07em; text-transform: uppercase; color: var(--text-muted); }
  .nav-item {
    display: flex; align-items: center; gap: 9px;
    height: 32px; padding: 0 8px;
    border: none; border-radius: 6px;
    background: transparent; color: var(--text-secondary);
    font-size: 12.5px; font-weight: 500; text-align: left; cursor: pointer;
    transition: background 120ms ease, color 120ms ease;
  }
  .nav-item:hover { background: var(--bg-row-hover); color: var(--text-primary); }
  .nav-item.active { background: var(--bg-row-selected); color: var(--text-primary); font-weight: 600; }
  .nav-ico, .head-ico {
    width: 22px; height: 22px; border-radius: 5px;
    display: inline-flex; align-items: center; justify-content: center;
    color: #ffffff; flex-shrink: 0;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.25), 0 1px 2px rgba(0, 0, 0, 0.18);
  }
  .nav-lbl { white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .nav-beta { margin-left: auto; font-family: var(--font-mono); font-size: 8.5px; font-weight: 700; letter-spacing: 0.06em; padding: 1px 5px; border-radius: 4px; background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg); flex-shrink: 0; }
  .main-col { display: flex; flex-direction: column; min-height: 0; background: var(--bg-modal); }
  .modal-head {
    display: flex; align-items: center; justify-content: space-between;
    height: 46px; padding: 0 16px 0 24px;
    background: var(--bg-panel);
    border-bottom: 1px solid var(--border-hairline);
    flex-shrink: 0;
  }
  .head-left { display: flex; align-items: center; gap: 9px; }
  .head-title { font-size: 13.5px; font-weight: 600; color: var(--text-primary); }
  .head-right { display: flex; align-items: center; gap: 12px; }
  .head-sub { font-size: 11px; color: var(--text-muted); }
  .close-btn {
    width: 26px; height: 26px; border: 1px solid var(--border-strong); border-radius: 6px;
    background: var(--bg-control); color: var(--text-secondary);
    display: inline-flex; align-items: center; justify-content: center; cursor: pointer;
  }
  .close-btn:hover { background: var(--bg-control-hover); color: var(--text-primary); }
  .content { flex: 1; padding: 22px 26px; min-height: 0; }
</style>
