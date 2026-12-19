<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";

  export type ScheduleViewMode = "list" | "thumb";

  interface Props {
    itemCount: number;
    scheduleLen: number;
    activeScheduleLabel?: string | null;
    viewMode: ScheduleViewMode;
    onSetView: (mode: ScheduleViewMode) => void;
    onOpenQuickSearch: () => void;
    onStartNewSection: () => void;
    onAddTempSchedule: (kind: "pdf" | "video" | "image") => void;
    onNewSchedule?: () => void;
    onOpenScheduleLibrary?: () => void;
    onAutoMatch?: () => void;
    onOpenIndexer?: () => void;
    onOpenSchedule: () => void;
    onSaveSchedule: () => void;
    onSaveScheduleAs?: () => void;
    onClearSchedule: (keepSections?: boolean) => void;
  }

  let {
    itemCount, scheduleLen, activeScheduleLabel = null, viewMode, onSetView,
    onOpenQuickSearch, onStartNewSection, onAddTempSchedule, onNewSchedule, onOpenScheduleLibrary,
    onAutoMatch, onOpenIndexer, onOpenSchedule, onSaveSchedule, onSaveScheduleAs, onClearSchedule,
  }: Props = $props();

  let openMenu = $state<"add" | "more" | null>(null);
  let confirmClearMode = $state<"items" | "all" | null>(null);
  let confirmNew = $state(false);

  function triggerNew() {
    if (!onNewSchedule) return;
    if (scheduleLen > 0 && !confirmNew) {
      confirmNew = true;
      setTimeout(() => (confirmNew = false), 2800);
      return;
    }
    confirmNew = false; openMenu = null; onNewSchedule();
  }
  function triggerClear(mode: "items" | "all") {
    if (confirmClearMode !== mode) { confirmClearMode = mode; return; }
    confirmClearMode = null; openMenu = null; onClearSchedule(mode === "items");
  }
</script>

<svelte:window onclick={() => { openMenu = null; confirmClearMode = null; }} />

<div class="pane-header">
  <span class="sch-hdr-title" title={activeScheduleLabel ? `Active schedule: ${activeScheduleLabel}` : "Service Schedule"}>
    Schedule <span class="cnt tabular">{itemCount}</span>
  </span>
  <div class="sch-actions" role="presentation" onclick={(e) => e.stopPropagation()}>
    <button class="btn-mini" title="Quick Search & Paste Song List (⌘K)" onclick={onOpenQuickSearch}>
      <Icon name="search" size={10} />
    </button>
    <div class="add-wrap">
      <button class="btn-mini btn-pdf" title="Add section header or temporary media" onclick={() => (openMenu = openMenu === "add" ? null : "add")}>
        <Icon name="plus" size={10} /> Add
      </button>
      {#if openMenu === "add"}
        <div class="add-menu" role="menu">
          <button class="add-opt" onclick={() => { openMenu = null; onStartNewSection(); }}>Section Header…</button>
          <button class="add-opt" onclick={() => { openMenu = null; onAddTempSchedule("pdf"); }}>PDF Slides (.pdf)</button>
          <button class="add-opt" onclick={() => { openMenu = null; onAddTempSchedule("video"); }}>Guest Video (.mp4/.mov)</button>
          <button class="add-opt" onclick={() => { openMenu = null; onAddTempSchedule("image"); }}>Image(s) / Deck</button>
        </div>
      {/if}
    </div>
    {#if onNewSchedule}
      <button
        class="btn-mini"
        class:warn-btn={confirmNew}
        title={confirmNew ? "Click again to start a blank schedule (saved schedules stay safe)" : "New blank schedule (keeps saved schedules intact)"}
        onclick={triggerNew}
      >
        {confirmNew ? "New?" : "New"}
      </button>
    {/if}
    {#if onOpenScheduleLibrary}
      <button class="btn-mini" title="Schedule Library (saved in database)" onclick={() => { openMenu = null; onOpenScheduleLibrary(); }}>
        <Icon name="book-open" size={10} />
      </button>
    {/if}
    <div class="seg" role="group" aria-label="Schedule layout">
      <button type="button" class="seg-btn" class:active={viewMode === "list"} title="Compact List" onclick={() => onSetView("list")}><Icon name="list" size={10} /></button>
      <button type="button" class="seg-btn" class:active={viewMode === "thumb"} title="List with Thumbnails" onclick={() => onSetView("thumb")}><Icon name="image" size={10} /></button>
    </div>
    <div class="add-wrap">
      <button class="btn-mini" title="More Schedule Actions" aria-label="More schedule actions" onclick={() => { openMenu = openMenu === "more" ? null : "more"; confirmClearMode = null; }}>
        <Icon name="more-horizontal" size={11} />
      </button>
      {#if openMenu === "more"}
        <div class="add-menu add-menu-r" role="menu">
          {#if onAutoMatch}<button class="add-opt" onclick={() => { openMenu = null; onAutoMatch(); }}>Auto-Match Backgrounds</button>{/if}
          {#if onOpenIndexer}<button class="add-opt" onclick={() => { openMenu = null; onOpenIndexer(); }}>Open BG Indexer…</button>{/if}
          {#if onAutoMatch || onOpenIndexer}<div class="menu-sep"></div>{/if}
          <button class="add-opt" onclick={() => { openMenu = null; onOpenSchedule(); }}>Import Schedule (.json)…</button>
          <button class="add-opt" onclick={() => { openMenu = null; onSaveSchedule(); }}>Export Schedule{activeScheduleLabel ? ` (${activeScheduleLabel})` : " (.json)…"}</button>
          {#if onSaveScheduleAs}<button class="add-opt" onclick={() => { openMenu = null; onSaveScheduleAs(); }}>Export As JSON…</button>{/if}
          <div class="menu-sep"></div>
          <button class="add-opt" class:danger-opt={confirmClearMode === "items"} disabled={scheduleLen === 0} onclick={() => triggerClear("items")}>
            {confirmClearMode === "items" ? "Confirm: Clear Items Only" : "Clear Songs / Items Only"}
          </button>
          <button class="add-opt danger-opt" disabled={scheduleLen === 0} onclick={() => triggerClear("all")}>
            {confirmClearMode === "all" ? "Confirm: Clear Everything" : "Clear Entire Schedule"}
          </button>
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .sch-hdr-title { display: inline-flex; align-items: center; gap: 4px; font-size: 10.5px; white-space: nowrap; }
  .cnt { font-size: 9.5px; padding: 0 4px; border-radius: 3px; background: var(--bg-control); border: 1px solid var(--border-hairline); color: var(--text-primary); }
  .sch-actions { display: flex; align-items: center; gap: 3px; flex-shrink: 0; }
  .btn-mini { display: inline-flex; align-items: center; justify-content: center; gap: 3px; height: 20px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10px; cursor: pointer; white-space: nowrap; }
  .btn-mini:hover { color: var(--text-primary); background: var(--bg-control); }
  .btn-pdf { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .warn-btn { border-color: var(--accent-logo); background: rgba(245, 158, 11, 0.18); color: #fde68a; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .seg-btn { display: inline-flex; align-items: center; justify-content: center; height: 18px; width: 20px; padding: 0; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .add-wrap { position: relative; }
  .add-menu { position: absolute; top: 22px; left: 0; z-index: 40; min-width: 184px; padding: 4px; border-radius: 6px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 10px 28px rgba(0,0,0,0.38); display: flex; flex-direction: column; gap: 2px; }
  .add-menu-r { left: auto; right: 0; }
  .menu-sep { height: 1px; background: var(--border-hairline); margin: 2px 4px; }
  .add-opt { padding: 5px 8px; border: none; border-radius: 4px; background: transparent; color: var(--text-primary); font-size: 11px; text-align: left; cursor: pointer; white-space: nowrap; }
  .add-opt:hover:not(:disabled) { background: var(--bg-row-selected); }
  .add-opt:disabled { opacity: 0.45; cursor: default; }
  .danger-opt { color: #fca5a5; }
</style>
