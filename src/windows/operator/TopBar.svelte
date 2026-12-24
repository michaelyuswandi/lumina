<script lang="ts">
  import { onMount } from "svelte";
  import BrandLogo from "../../components/ui/BrandLogo.svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { subscribeAutoLyricsRuntime, type AutoLyricsRuntimeState } from "../../lib/autoLyricsApi";
  import { luxoraApi, subscribeLuxoraStatus } from "../../lib/luxoraApi";
  import { fmtMod, fmtShiftMod } from "../../lib/shortcuts";
  import { applyUiTheme, getUiThemePref, resolveEffectiveTheme, subscribeUiTheme } from "../../lib/uiTheme";
  import { checkForUpdates, subscribeUpdater } from "../../lib/updater";
  import type { ActivePropState, DisplayInfo, LuxoraConfig, LuxoraStatus, OutputScreen, OverrideMode, ProjectionSnapshot, PropItem, RemoteConfig, RemoteSessionInfo, StageControlState, WebServerStatus } from "../../lib/types";
  import AutoLyricsPopover from "./AutoLyricsPopover.svelte";
  import LuxoraPopover from "./LuxoraPopover.svelte";
  import PropsPopover from "./PropsPopover.svelte";
  import RemotePopover from "./RemotePopover.svelte";
  import ScreensPopover from "./ScreensPopover.svelte";
  import StageControlPopover from "./StageControlPopover.svelte";

  interface Props {
    activeDisplay: DisplayInfo | null;
    outputOpen: boolean;
    screens: OutputScreen[];
    webServer: WebServerStatus;
    remoteConfig: RemoteConfig;
    remoteSessions: RemoteSessionInfo[];
    luxoraConfig?: LuxoraConfig;
    propsList?: PropItem[];
    activeProps?: ActivePropState[];
    inEditor: boolean;
    aiOpen?: boolean;
    liveStepLabel: string | null;
    overrideMode: OverrideMode;
    textCleared?: boolean;
    stageControl: StageControlState;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    onToggleAi?: () => void;
    onToggleScreen: (screenId: string, enabled: boolean) => void;
    onUpdateRemoteConfig: (cfg: RemoteConfig) => void;
    onKickRemote: (sessionId: string) => void;
    onUpdateStageControl: (opts: {
      alertText?: string;
      alertActive?: boolean;
      timerDurationSec?: number;
      timerAction?: "start" | "pause" | "reset";
    }) => void;
    onStepLive: (delta: number) => void;
    onSetOverride: (mode: OverrideMode) => void;
    onOpenDisplaySettings: () => void;
    onOpenLuxoraSettings?: () => void;
    onOpenAutoLyricsSettings?: () => void;
    onOpenSettings: () => void;
  }

  let {
    activeDisplay, outputOpen, screens, webServer, remoteConfig, remoteSessions,
    luxoraConfig, propsList = [], activeProps = [], inEditor, aiOpen = false, liveStepLabel, overrideMode, textCleared = false, stageControl,
    onSnapshot, onToggleAi, onToggleScreen, onUpdateRemoteConfig,
    onKickRemote, onUpdateStageControl, onStepLive, onSetOverride, onOpenDisplaySettings, onOpenLuxoraSettings, onOpenAutoLyricsSettings, onOpenSettings,
  }: Props = $props();

  let showStagePopover = $state(false);
  let showScreensPopover = $state(false);
  let showRemotePopover = $state(false);
  let showPropsPopover = $state(false);
  let showAutoLyricsPopover = $state(false);
  let alAnchorLeft = $state(320);
  let alRuntime = $state<AutoLyricsRuntimeState | null>(null);
  let updateAvailableVer = $state<string | null>(null);
  onMount(() => {
    const unsubUpd = subscribeUpdater((s) => {
      updateAvailableVer = s.status === "available" ? s.availableVersion : null;
    });
    const unsubAl = subscribeAutoLyricsRuntime((rt) => (alRuntime = rt));
    const t = setTimeout(() => void checkForUpdates(true), 4500);
    return () => { unsubUpd(); unsubAl(); clearTimeout(t); };
  });
  let showLuxoraPopover = $state(false);
  let luxAnchorLeft = $state(260);
  let luxStatus = $state<LuxoraStatus | null>(null);
  let activeScreenCount = $derived(screens.filter((s) => s.enabled).length);
  let isClearTextActive = $derived(textCleared || overrideMode === "clearText");
  let isLiveOnAir = $derived(outputOpen && overrideMode !== "blackout");
  let isLightUi = $state(resolveEffectiveTheme(getUiThemePref()) === "light");
  const propsHotkeyHint = fmtShiftMod("P");
  const settingsHotkeyHint = fmtMod(",");

  $effect(() => {
    return subscribeUiTheme((effective) => {
      isLightUi = effective === "light";
    });
  });

  $effect(() => {
    if (!luxoraConfig?.enabled) { luxStatus = null; return; }
    return subscribeLuxoraStatus((st) => { luxStatus = st; });
  });

  function toggleQuickTheme() {
    const next = isLightUi ? "dark" : "light";
    applyUiTheme(next, false);
  }

  const overrides: Array<{ mode: OverrideMode; label: string; key: string }> = [
    { mode: "live", label: "Live", key: "F1" },
    { mode: "clearText", label: "Clear Text", key: "F2" },
    { mode: "logo", label: "Logo", key: "F3" },
    { mode: "blackout", label: "Blackout", key: "Esc" },
  ];
</script>

<header class="topbar">
  <div class="group">
    <div class="brand">
      <span class="tally-dot" class:on={isLiveOnAir}></span>
      <BrandLogo size={20} />
      <span class="brand-name">Lumina</span>
    </div>

    <span class="sep"></span>

    <button class="btn output-btn btn-compact tabular" class:active={activeScreenCount > 0} title="Screens ({activeScreenCount}/{screens.length}) — Manage Main, Stage, Backstage, OBS & NDI Outputs" aria-label="Screens" onclick={() => (showScreensPopover = !showScreensPopover)}>
      <Icon name="layers" size={12} />
      <span>Screens {activeScreenCount}/{screens.length}</span>
    </button>

    <button
      class="btn output-btn btn-compact tabular"
      class:active={remoteConfig.enabled && !remoteConfig.liveLocked}
      class:stage-alert-on={remoteConfig.enabled && remoteConfig.liveLocked}
      title="Remote Control & Operator 2 (HP / iPad / Web)"
      aria-label="Remote Control"
      onclick={() => (showRemotePopover = !showRemotePopover)}
    >
      <Icon name="smartphone" size={12} />
      {#if remoteConfig.enabled}<span>{remoteConfig.liveLocked ? "LOCK" : remoteSessions.length}</span>{/if}
    </button>

    <button class="btn btn-compact" class:stage-alert-on={stageControl.alertActive || stageControl.timerRunning} title="Stage Alert Message & Countdown Timer" aria-label="Stage Alert and Timer" onclick={() => (showStagePopover = !showStagePopover)}>
      <Icon name="timer" size={12} />
      {#if stageControl.alertActive || stageControl.timerRunning}<span>{stageControl.alertActive ? "Alert" : "Timer"}</span>{/if}
    </button>

    <button class="btn btn-compact tabular" class:props-on={activeProps.length > 0} title="Live Overlay Props ({propsHotkeyHint} to Clear All)" aria-label="Overlay Props" onclick={() => (showPropsPopover = !showPropsPopover)}>
      <Icon name="sparkles" size={12} />
      {#if activeProps.length > 0}<span>{activeProps.length}</span>{/if}
    </button>

    <button
      class="btn output-btn btn-compact"
      class:active={Boolean(alRuntime?.listening && alRuntime.mode === "copilot")}
      class:al-auto-on={Boolean(alRuntime?.listening && alRuntime.mode === "auto")}
      title="Auto Lyrics (BETA) — Whisper Lokal"
      aria-label="Auto Lyrics BETA"
      onclick={(e) => { alAnchorLeft = Math.round(e.currentTarget.getBoundingClientRect().left); showAutoLyricsPopover = !showAutoLyricsPopover; }}
    >
      <Icon name="mic" size={12} />
      <span>{alRuntime?.listening ? (alRuntime.mode === "auto" ? "AUTO" : "CO-PILOT") : "Auto Lyrics"}</span>
      <span class="tb-beta">BETA</span>
    </button>

    {#if luxoraConfig?.enabled}
      <button
        class="btn btn-compact"
        class:output-btn={true}
        class:active={Boolean(luxStatus?.connected && !luxoraConfig.paused)}
        class:stage-alert-on={luxoraConfig.paused}
        title="Luxora Lighting Bridge"
        onclick={(e) => { luxAnchorLeft = Math.round(e.currentTarget.getBoundingClientRect().left); showLuxoraPopover = !showLuxoraPopover; }}
      >
        <Icon name="zap" size={12} />
        <span>{luxoraConfig.paused ? "PAUSED" : luxStatus?.connected ? (luxStatus.activeCueCode ? luxStatus.activeCueCode : "Luxora") : "OFF"}</span>
      </button>
    {/if}

    <button class="btn-display tabular" title={activeDisplay ? `Target Display: ${activeDisplay.name} (${activeDisplay.width}×${activeDisplay.height})` : "Configure Second Screen & Display Placement"} onclick={onOpenDisplaySettings}>
      <Icon name="monitor" size={11} />
      <span>{activeDisplay ? activeDisplay.name : "Display"}</span>
    </button>
  </div>

  <div class="group">
    {#if inEditor}
      <div class="seg" title="Control Live slides while editing">
        <button class="seg-btn" onclick={() => onStepLive(-1)}><Icon name="chevron-left" size={11} /> Live</button>
        {#if liveStepLabel}<span class="seg-lbl tabular">{liveStepLabel}</span>{/if}
        <button class="seg-btn" onclick={() => onStepLive(1)}>Live <Icon name="chevron-right" size={11} /></button>
      </div>
    {/if}

    {#each overrides as o (o.mode)}
      <button
        class="btn override-btn"
        class:active-live={o.mode === "live" && isLiveOnAir}
        class:active-clear={o.mode === "clearText" && isClearTextActive}
        class:active-logo={o.mode === "logo" && overrideMode === "logo"}
        class:active-black={o.mode === "blackout" && overrideMode === "blackout"}
        title={o.mode === "live" ? (isLiveOnAir ? (overrideMode === "logo" ? "Logo active over Live — click or press F1 to return to slides" : "Live on Output — click or press F1 again to Unlive (hide 2nd screen)") : "Show Live on Output (F1)") : o.mode === "clearText" ? (isClearTextActive ? "Text cleared (sticky) — click or press F2 to show text again" : "Clear Text / hide text while staying Live (F2)") : o.mode === "logo" ? (overrideMode === "logo" ? "Logo active (sticky) — click or press F3 to hide Logo" : "Show Logo over Live (F3)") : "Blackout output (Esc)"}
        onclick={() => onSetOverride(o.mode)}
      >
        <span>{o.label}</span>
        <span class="kbd">{o.key}</span>
      </button>
    {/each}

    <span class="sep"></span>

    {#if onToggleAi}
      <button class="btn output-btn btn-compact" class:active={aiOpen} title="Toggle AI Agent Panel" onclick={onToggleAi}>
        <Icon name="sparkles" size={12} />
        <span>AI</span>
      </button>
    {/if}

    <button class="btn gear-btn" title={isLightUi ? "Switch to Dark Theme" : "Switch to Light Theme"} aria-label="Toggle Theme" onclick={toggleQuickTheme}>
      <Icon name={isLightUi ? "moon" : "sun"} size={14} />
    </button>
    <button class="btn gear-btn" title={updateAvailableVer ? `Settings — Update v${updateAvailableVer} available (${settingsHotkeyHint})` : `Settings (${settingsHotkeyHint})`} aria-label="Settings" onclick={onOpenSettings}>
      <Icon name="settings" size={14} />
      {#if updateAvailableVer}<span class="upd-dot" aria-hidden="true"></span>{/if}
    </button>
  </div>
</header>

{#if showStagePopover}
  <StageControlPopover {stageControl} onUpdate={onUpdateStageControl} onClose={() => (showStagePopover = false)} />
{/if}
{#if showScreensPopover}
  <ScreensPopover {screens} {webServer} {onToggleScreen} onOpenSettings={onOpenDisplaySettings} onClose={() => (showScreensPopover = false)} />
{/if}
{#if showRemotePopover}
  <RemotePopover config={remoteConfig} sessions={remoteSessions} {webServer} onUpdateConfig={onUpdateRemoteConfig} onKick={onKickRemote} onClose={() => (showRemotePopover = false)} />
{/if}
{#if showPropsPopover && onSnapshot}
  <PropsPopover {propsList} {activeProps} {screens} {onSnapshot} onClose={() => (showPropsPopover = false)} />
{/if}
{#if showAutoLyricsPopover}
  <AutoLyricsPopover
    anchorLeft={alAnchorLeft}
    onOpenSettings={() => (onOpenAutoLyricsSettings ?? onOpenSettings)()}
    onClose={() => (showAutoLyricsPopover = false)}
  />
{/if}
{#if showLuxoraPopover && luxoraConfig?.enabled}
  <LuxoraPopover
    config={luxoraConfig}
    status={luxStatus}
    anchorLeft={luxAnchorLeft}
    onTogglePause={() => void luxoraApi.updateConfig({ ...luxoraConfig, paused: !luxoraConfig.paused }).then((s) => onSnapshot?.(s))}
    onOpenSettings={() => (onOpenLuxoraSettings ?? onOpenSettings)()}
    onClose={() => (showLuxoraPopover = false)}
  />
{/if}

<style>
  .topbar { display: flex; align-items: center; justify-content: space-between; min-width: 0; overflow: hidden; padding: 0 12px; background: var(--bg-panel); border-bottom: 1px solid var(--border-hairline); gap: 8px; }
  .group { display: flex; align-items: center; gap: 6px; min-width: 0; }
  .brand { display: flex; align-items: center; gap: 7px; }
  .tally-dot { width: 7px; height: 7px; border-radius: 50%; background: var(--text-muted); }
  .tally-dot.on { background: var(--accent-live); box-shadow: 0 0 0 2px var(--accent-live-soft); }
  .brand-name { font-family: var(--font-display); font-weight: 700; font-size: 13px; letter-spacing: 0.06em; }
  .sep { width: 1px; height: 18px; background: var(--border-hairline); margin: 0 2px; }
  .btn-display { display: inline-flex; align-items: center; gap: 4px; height: 24px; max-width: 150px; padding: 0 7px; border: 1px solid var(--border-hairline); border-radius: 5px; background: var(--bg-well); color: var(--text-secondary); font-size: 11px; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .btn-display span { overflow: hidden; text-overflow: ellipsis; }
  .btn-display:hover { color: var(--text-primary); border-color: var(--border-strong); }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .seg-btn { height: 24px; padding: 0 7px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 500; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-lbl { display: inline-flex; align-items: center; padding: 0 7px; font-size: 10.5px; color: var(--text-secondary); border-right: 1px solid var(--border-hairline); }
  .gear-btn { position: relative; width: 26px; padding: 0; justify-content: center; }
  .upd-dot { position: absolute; top: 3px; right: 3px; width: 6px; height: 6px; border-radius: 50%; background: #22c55e; box-shadow: 0 0 0 1.5px var(--bg-panel); }
  .stage-alert-on { border-color: var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .props-on { border-color: var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); }
  .output-btn.active { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .output-btn.al-auto-on { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .tb-beta { font-family: var(--font-mono); font-size: 8px; font-weight: 700; letter-spacing: 0.05em; padding: 0 4px; border-radius: 3px; background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg); }
  .override-btn.active-live { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); }
  .override-btn.active-clear { background: var(--badge-amber-bg); border-color: var(--badge-amber-border); color: var(--badge-amber-fg); }
  .override-btn.active-logo { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .override-btn.active-black { background: #09090b; border-color: #52525b; color: #ffffff; }
</style>
