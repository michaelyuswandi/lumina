<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { applyUiScale, applyUiTheme, getUiThemePref, resolveEffectiveTheme, stepUiScale, subscribeUiTheme } from "../../lib/uiTheme";
  import type { OverrideMode } from "../../lib/types";
  import type { SettingsTab } from "../settings/SettingsModal.svelte";

  interface Props {
    outputOpen: boolean;
    stageOpen: boolean;
    overrideMode: OverrideMode;
    textCleared?: boolean;
    libOpen: boolean;
    onNewSong: () => void;
    onNewDeck: () => void;
    onOpenSchedule: () => void;
    onSaveSchedule: () => void;
    onExportBundle: () => void;
    onToggleOutput: () => void;
    onToggleStage: () => void;
    onSetOverride: (mode: OverrideMode) => void;
    onToggleLibrary: () => void;
    onOpenSettings: (tab?: SettingsTab) => void;
    onShowAbout: () => void;
  }

  let {
    outputOpen, stageOpen, overrideMode, textCleared = false, libOpen,
    onNewSong, onNewDeck, onOpenSchedule, onSaveSchedule, onExportBundle,
    onToggleOutput, onToggleStage, onSetOverride, onToggleLibrary, onOpenSettings, onShowAbout,
  }: Props = $props();

  type MenuId = "file" | "edit" | "projection" | "view" | "help";
  type MenuEntry =
    | { sep: true }
    | { label: string; shortcut?: string; checked?: boolean; action: () => void };

  let openMenu = $state<MenuId | null>(null);
  let isLightUi = $state(resolveEffectiveTheme(getUiThemePref()) === "light");
  let barEl = $state<HTMLElement | null>(null);

  $effect(() => {
    return subscribeUiTheme((effective) => { isLightUi = effective === "light"; });
  });

  $effect(() => {
    if (!openMenu) return;
    const onPointerDown = (e: PointerEvent) => {
      if (barEl && !barEl.contains(e.target as Node)) openMenu = null;
    };
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") openMenu = null;
    };
    window.addEventListener("pointerdown", onPointerDown, true);
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("pointerdown", onPointerDown, true);
      window.removeEventListener("keydown", onKey, true);
    };
  });

  function execEdit(cmd: string) {
    try { document.execCommand(cmd); } catch {}
  }

  function run(fn: () => void) {
    openMenu = null;
    fn();
  }

  let menus = $derived<Array<{ id: MenuId; label: string; items: MenuEntry[] }>>([
    {
      id: "file",
      label: "File",
      items: [
        { label: "New Song…", action: onNewSong },
        { label: "New Presentation Deck…", action: onNewDeck },
        { sep: true },
        { label: "Open Schedule…", shortcut: "Ctrl+O", action: onOpenSchedule },
        { label: "Save Schedule…", shortcut: "Ctrl+S", action: onSaveSchedule },
        { label: "Export Service Bundle…", action: onExportBundle },
        { sep: true },
        { label: "Settings…", shortcut: "Ctrl+,", action: () => onOpenSettings("display") },
        { sep: true },
        { label: "Exit", shortcut: "Alt+F4", action: () => void getCurrentWindow().close() },
      ],
    },
    {
      id: "edit",
      label: "Edit",
      items: [
        { label: "Undo", shortcut: "Ctrl+Z", action: () => execEdit("undo") },
        { label: "Redo", shortcut: "Ctrl+Y", action: () => execEdit("redo") },
        { sep: true },
        { label: "Cut", shortcut: "Ctrl+X", action: () => execEdit("cut") },
        { label: "Copy", shortcut: "Ctrl+C", action: () => execEdit("copy") },
        { label: "Paste", shortcut: "Ctrl+V", action: () => execEdit("paste") },
        { sep: true },
        { label: "Select All", shortcut: "Ctrl+A", action: () => execEdit("selectAll") },
      ],
    },
    {
      id: "projection",
      label: "Projection",
      items: [
        { label: "Audience Output", checked: outputOpen, action: onToggleOutput },
        { label: "Stage Monitor", checked: stageOpen, action: onToggleStage },
        { sep: true },
        { label: "Live", shortcut: "F1", checked: outputOpen && overrideMode !== "blackout", action: () => onSetOverride("live") },
        { label: "Clear Text", shortcut: "F2", checked: textCleared || overrideMode === "clearText", action: () => onSetOverride("clearText") },
        { label: "Logo", shortcut: "F3", checked: overrideMode === "logo", action: () => onSetOverride("logo") },
        { label: "Blackout", shortcut: "Esc", checked: overrideMode === "blackout", action: () => onSetOverride("blackout") },
        { sep: true },
        { label: "Display & Screens Settings…", action: () => onOpenSettings("display") },
      ],
    },
    {
      id: "view",
      label: "View",
      items: [
        { label: "Show Library Panel", shortcut: "Ctrl+L", checked: libOpen, action: onToggleLibrary },
        { sep: true },
        { label: isLightUi ? "Switch to Dark Theme" : "Switch to Light Theme", action: () => applyUiTheme(isLightUi ? "dark" : "light", false) },
        { sep: true },
        { label: "Zoom In", shortcut: "Ctrl++", action: () => stepUiScale(0.1) },
        { label: "Zoom Out", shortcut: "Ctrl+-", action: () => stepUiScale(-0.1) },
        { label: "Reset Zoom", shortcut: "Ctrl+0", action: () => applyUiScale(1) },
      ],
    },
    {
      id: "help",
      label: "Help",
      items: [
        { label: "Storage & Database…", action: () => onOpenSettings("storage") },
        { label: "About Lumina", action: onShowAbout },
      ],
    },
  ]);
</script>

<nav class="win-menubar" aria-label="Application menu" bind:this={barEl}>
  {#each menus as m (m.id)}
    <div class="mb-wrap">
      <button
        type="button"
        class="mb-top"
        class:open={openMenu === m.id}
        aria-haspopup="menu"
        aria-expanded={openMenu === m.id}
        onclick={() => (openMenu = openMenu === m.id ? null : m.id)}
        onmouseenter={() => { if (openMenu) openMenu = m.id; }}
      >
        {m.label}
      </button>

      {#if openMenu === m.id}
        <div class="mb-drop" role="menu">
          {#each m.items as item, idx (idx)}
            {#if "sep" in item}
              <div class="mb-sep" role="separator"></div>
            {:else}
              <button type="button" class="mb-item" role="menuitem" onclick={() => run(item.action)}>
                <span class="mb-chk">{item.checked ? "✓" : ""}</span>
                <span class="mb-lbl">{item.label}</span>
                {#if item.shortcut}<span class="mb-sc">{item.shortcut}</span>{/if}
              </button>
            {/if}
          {/each}
        </div>
      {/if}
    </div>
  {/each}
</nav>

<style>
  .win-menubar {
    display: flex;
    align-items: center;
    height: 26px;
    padding: 0 6px;
    gap: 2px;
    background: var(--bg-well);
    border-bottom: 1px solid var(--border-hairline);
    font-family: "Segoe UI", var(--font-sans);
    font-size: 12px;
    user-select: none;
    position: relative;
    z-index: 60;
  }
  .mb-wrap { position: relative; }
  .mb-top {
    height: 22px;
    padding: 0 8px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text-secondary);
    font-size: 12px;
    cursor: default;
  }
  .mb-top:hover,
  .mb-top.open {
    background: var(--bg-control);
    color: var(--text-primary);
  }
  .mb-drop {
    position: absolute;
    top: calc(100% + 2px);
    left: 0;
    min-width: 224px;
    padding: 4px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--bg-modal);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
    display: flex;
    flex-direction: column;
    gap: 1px;
    z-index: 90;
  }
  .mb-item {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 8px 0 6px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text-primary);
    font-size: 12px;
    text-align: left;
    cursor: default;
    white-space: nowrap;
  }
  .mb-item:hover {
    background: var(--bg-row-selected);
  }
  .mb-chk {
    width: 14px;
    text-align: center;
    font-size: 11px;
    color: var(--accent-preview);
    flex-shrink: 0;
  }
  .mb-lbl { flex: 1; }
  .mb-sc {
    margin-left: 18px;
    font-size: 11px;
    color: var(--text-muted);
  }
  .mb-sep {
    height: 1px;
    margin: 3px 6px;
    background: var(--border-hairline);
  }
</style>
