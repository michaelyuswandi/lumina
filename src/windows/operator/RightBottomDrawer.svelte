<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { api } from "../../lib/ipc";
  import { subscribeLuxoraStatus } from "../../lib/luxoraApi";
  import { loadStoredNum, saveStoredNum, startSplitDrag } from "../../lib/split";
  import { findSnapshotItem } from "../../lib/style";
  import type { ActionMacro, LuxoraStatus, ProjectionSnapshot, SlideTheme } from "../../lib/types";
  import ActionPadsPanel from "./ActionPadsPanel.svelte";
  import LightingPanel from "./LightingPanel.svelte";
  import SplitHandle from "./SplitHandle.svelte";
  import ThemeStrip from "./ThemeStrip.svelte";

  type DrawerTab = "actions" | "style" | "lighting";

  interface Props {
    snapshot: ProjectionSnapshot;
    onUpdateTheme: (theme: SlideTheme, persist?: boolean) => void;
    onOpenTemplates: () => void;
    onOpenSettings: () => void;
    onOpenLuxoraSettings?: () => void;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    onExecuteMacro: (macroId: string) => void;
    onSaveMacros: (macros: ActionMacro[]) => void;
    onResetMacros: () => void;
  }

  let {
    snapshot, onUpdateTheme, onOpenTemplates, onOpenSettings, onOpenLuxoraSettings, onSnapshot,
    onExecuteMacro, onSaveMacros, onResetMacros,
  }: Props = $props();

  function readStoredTab(): DrawerTab {
    try {
      const v = localStorage.getItem("lumina.rightBottomTab");
      if (v === "style" || v === "lighting") return v;
    } catch {}
    return "actions";
  }

  function readStoredOpen(): boolean {
    try {
      return localStorage.getItem("lumina.rightBottomOpen") === "1";
    } catch {
      return false;
    }
  }

  let bottomH = $state(loadStoredNum("lumina.opRightBottomH", 210, 110, 420));
  let drawerOpen = $state(readStoredOpen());
  let bottomTab = $state<DrawerTab>(readStoredTab());
  let luxStatus = $state<LuxoraStatus | null>(null);
  let luxoraEnabled = $derived(Boolean(snapshot.luxoraConfig?.enabled));

  let styleOverrideInfo = $derived.by(() => {
    const target = snapshot.live.item ?? findSnapshotItem(snapshot, snapshot.previewItemId);
    if (!target || target.kind === "video") return null;
    const slideIdx = snapshot.live.item ? snapshot.live.slideIndex : snapshot.previewSlideIndex;
    const slide = target.slides[slideIdx] ?? null;
    const customTpl = target.templateId && target.templateId !== snapshot.activeTemplateId
      ? (snapshot.templates.find((t) => t.id === target.templateId)?.name ?? "Template khusus")
      : null;
    const songOv = target.styleOverride;
    const slideOv = slide?.styleOverride;
    const hasQuickOv = Boolean(
      songOv?.fontSizePx != null || songOv?.scrimOpacity != null || songOv?.textAlign != null ||
      songOv?.bgBlurPx != null || songOv?.bgPlaybackRate != null ||
      slideOv?.fontSizePx != null || slideOv?.scrimOpacity != null || slideOv?.textAlign != null ||
      slideOv?.bgBlurPx != null || slideOv?.bgPlaybackRate != null || slide?.scrimOpacity != null,
    );
    if (!customTpl && !hasQuickOv) return null;
    return {
      itemId: target.id,
      label: customTpl
        ? `Mengikuti template: ${customTpl}`
        : "Lagu/slide aktif memakai override style",
      canResetTemplate: Boolean(customTpl),
    };
  });

  function resetItemToGlobalTemplate(itemId: string) {
    void api.applyTemplateToItem(null, itemId).then((snap) => onSnapshot?.(snap)).catch(() => {});
  }

  $effect(() => {
    if (!luxoraEnabled) {
      luxStatus = null;
      if (bottomTab === "lighting") bottomTab = "actions";
      return;
    }
    return subscribeLuxoraStatus((s) => (luxStatus = s));
  });

  function persistOpen(next: boolean) {
    drawerOpen = next;
    try { localStorage.setItem("lumina.rightBottomOpen", next ? "1" : "0"); } catch {}
  }

  function clickTab(tab: DrawerTab) {
    if (drawerOpen && bottomTab === tab) {
      persistOpen(false);
      return;
    }
    bottomTab = tab;
    try { localStorage.setItem("lumina.rightBottomTab", tab); } catch {}
    persistOpen(true);
  }
</script>

{#if drawerOpen}
  <SplitHandle
    axis="y"
    label="Resize monitors and bottom drawer"
    onDragStart={(e) => startSplitDrag("y", e, bottomH, 110, 420, -1, (v) => (bottomH = v), (v) => saveStoredNum("lumina.opRightBottomH", v))}
  />
{/if}

<section class="bottom-drawer" class:collapsed={!drawerOpen} style:height={drawerOpen ? `${bottomH}px` : undefined}>
  <div class="btab-bar" class:has-lux={luxoraEnabled}>
    <button type="button" class="btab" class:active={drawerOpen && bottomTab === "actions"} onclick={() => clickTab("actions")}>
      <Icon name="zap" size={11} />
      <span>Actions</span>
    </button>
    <button type="button" class="btab" class:active={drawerOpen && bottomTab === "style"} onclick={() => clickTab("style")}>
      <Icon name="palette" size={11} />
      <span>Quick Style</span>
    </button>
    {#if luxoraEnabled}
      <button type="button" class="btab" class:active={drawerOpen && bottomTab === "lighting"} onclick={() => clickTab("lighting")}>
        <span class="lux-dot" class:ok={luxStatus?.connected && !snapshot.luxoraConfig?.paused} class:paused={snapshot.luxoraConfig?.paused}></span>
        <span>Lighting</span>
      </button>
    {/if}
    <button
      type="button"
      class="chev-btn"
      title={drawerOpen ? "Minimize panel" : "Expand panel"}
      aria-label={drawerOpen ? "Minimize panel" : "Expand panel"}
      onclick={() => persistOpen(!drawerOpen)}
    >
      <Icon name={drawerOpen ? "chevron-down" : "arrow-up"} size={12} />
    </button>
  </div>

  {#if drawerOpen}
    <div class="drawer-body scroll-area">
      {#if bottomTab === "actions"}
        <ActionPadsPanel macros={snapshot.actionMacros ?? []} templates={snapshot.templates} schedule={snapshot.schedule} media={snapshot.media} library={snapshot.library} propsList={snapshot.props ?? []} {luxoraEnabled} onExecute={onExecuteMacro} {onSaveMacros} {onResetMacros} />
      {:else if bottomTab === "lighting" && snapshot.luxoraConfig}
        <LightingPanel config={snapshot.luxoraConfig} status={luxStatus} {onSnapshot} onOpenSettings={onOpenLuxoraSettings} />
      {:else}
        <ThemeStrip
          theme={snapshot.theme}
          overrideInfo={styleOverrideInfo}
          onResetItemTemplate={resetItemToGlobalTemplate}
          {onUpdateTheme}
          {onOpenTemplates}
          {onOpenSettings}
        />
      {/if}
    </div>
  {/if}
</section>

<style>
  .bottom-drawer { display: flex; flex-direction: column; flex-shrink: 0; min-height: 0; overflow: hidden; background: var(--bg-panel); border-top: 1px solid var(--border-hairline); }
  .bottom-drawer.collapsed { height: auto; }
  .btab-bar { display: grid; grid-template-columns: 1fr 1fr 28px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); flex-shrink: 0; }
  .bottom-drawer.collapsed .btab-bar { border-bottom: none; }
  .btab-bar.has-lux { grid-template-columns: 1fr 1fr 1fr 28px; }
  .btab { display: inline-flex; align-items: center; justify-content: center; gap: 5px; height: 27px; min-width: 0; padding: 0 6px; border: none; border-right: 1px solid var(--border-hairline); border-bottom: 2px solid transparent; background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 600; cursor: pointer; white-space: nowrap; }
  .btab:hover { color: var(--text-primary); }
  .btab.active { color: var(--text-primary); border-bottom-color: var(--accent-preview); background: rgba(59, 130, 246, 0.06); }
  .chev-btn { display: inline-flex; align-items: center; justify-content: center; height: 27px; padding: 0; border: none; background: transparent; color: var(--text-muted); cursor: pointer; }
  .chev-btn:hover { color: var(--text-primary); background: var(--bg-row-hover); }
  .lux-dot { width: 6px; height: 6px; border-radius: 50%; background: #ef4444; flex-shrink: 0; }
  .lux-dot.ok { background: #22c55e; }
  .lux-dot.paused { background: #f59e0b; }
  .drawer-body { flex: 1; min-height: 0; overflow-y: auto; }
</style>
