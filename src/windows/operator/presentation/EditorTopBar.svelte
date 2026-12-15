<script lang="ts">
  import Icon from "../../../components/ui/Icon.svelte";
  import IconButton from "../../../components/ui/IconButton.svelte";
  import { fmtMod, fmtShiftMod } from "../../../lib/shortcuts";
  import { formatTransitionSummary } from "../../../lib/transitions";
  import type { PresentationItem } from "../../../lib/types";

  interface Props {
    draft: PresentationItem;
    canUndo: boolean;
    canRedo: boolean;
    isDirty: boolean;
    isCurrentlyLive: boolean;
    autoPushOnSave?: boolean;
    exporting?: boolean;
    onBack: () => void;
    onTitleInput: (title: string) => void;
    onUndo: () => void;
    onRedo: () => void;
    onToggleStream: () => void;
    onChangeLoop: (sec: number) => void;
    onOpenDeckTx: () => void;
    onToggleAutoPush?: () => void;
    onExportPng: () => void;
    onExportPdf: (includeNotes: boolean) => void;
    onSave: (addToSchedule: boolean, applyToLive: boolean) => void;
  }

  let {
    draft, canUndo, canRedo, isDirty, isCurrentlyLive, autoPushOnSave = false, exporting = false,
    onBack, onTitleInput, onUndo, onRedo, onToggleStream,
    onChangeLoop, onOpenDeckTx, onToggleAutoPush, onExportPng, onExportPdf, onSave,
  }: Props = $props();

  let showExportMenu = $state(false);
  let pdfIncludeNotes = $state(true);
</script>

<svelte:window onclick={() => (showExportMenu = false)} />

<header class="ed-top">
  <div class="ed-left">
    <IconButton icon="chevron-left" label="Back" tooltip="Return to Operator" onclick={onBack} />
    <div class="title-wrap">
      <input
        class="title-in"
        placeholder="Presentation Title"
        value={draft.title}
        onchange={(e) => onTitleInput(e.currentTarget.value)}
      />
      {#if isDirty}
        <span class="dirty-dot" title="Unsaved changes"></span>
      {/if}
    </div>
    {#if isCurrentlyLive}
      <span class="live-pill" title="This deck is currently Live on Audience Output">
        <span class="live-dot"></span> LIVE DECK
      </span>
      {#if onToggleAutoPush}
        <IconButton
          icon="zap"
          label="Auto-Push"
          tooltip="Automatically push changes to Live when saving"
          active={autoPushOnSave}
          onclick={onToggleAutoPush}
        />
      {/if}
    {/if}
    <div class="seg-grp">
      <IconButton icon="undo" tooltip="Undo" shortcut={fmtMod("Z")} variant="ghost" disabled={!canUndo} onclick={onUndo} />
      <IconButton icon="redo" tooltip="Redo" shortcut={fmtShiftMod("Z")} variant="ghost" disabled={!canRedo} onclick={onRedo} />
    </div>
  </div>

  <div class="ed-controls">
    <IconButton
      icon={draft.sendToStream === false ? "monitor" : "radio"}
      label={draft.sendToStream === false ? "Room Only" : "Stream ON"}
      tooltip="Toggle Broadcast Stream Routing"
      variant={draft.sendToStream === false ? "default" : "stream"}
      onclick={onToggleStream}
    />

    <label class="loop-sel" title="Deck Auto-Loop Timer">
      <Icon name="repeat" size={13} />
      <select
        value={draft.loopEnabled ? (draft.loopIntervalSec ?? 8) : 0}
        onchange={(e) => onChangeLoop(Number(e.currentTarget.value))}
      >
        <option value={0}>Loop Off</option>
        <option value={5}>5s</option>
        <option value={8}>8s</option>
        <option value={12}>12s</option>
        <option value={20}>20s</option>
      </select>
    </label>

    <IconButton
      icon="sparkles"
      label="Tx: {formatTransitionSummary(draft.transition)}"
      tooltip="Deck Default Transition"
      onclick={onOpenDeckTx}
    />

    <div class="exp-wrap">
      <IconButton
        icon="download"
        label={exporting ? "Exporting…" : "Export"}
        tooltip="Export Presentation (PNG / PDF)"
        disabled={exporting}
        onclick={(e) => { e.stopPropagation(); showExportMenu = !showExportMenu; }}
      />
      {#if showExportMenu}
        <div class="exp-pop" role="menu" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") showExportMenu = false; }}>
          <button type="button" class="exp-item" onclick={() => { showExportMenu = false; onExportPng(); }}>
            <Icon name="image" size={13} /> Export PNG Slides (1080p)
          </button>
          <button type="button" class="exp-item" onclick={() => { showExportMenu = false; onExportPdf(pdfIncludeNotes); }}>
            <Icon name="file-text" size={13} /> Export PDF Handout
          </button>
          <label class="exp-chk">
            <input type="checkbox" bind:checked={pdfIncludeNotes} />
            <span>Include Presenter Notes</span>
          </label>
        </div>
      {/if}
    </div>

    <div class="sep"></div>

    <div class="seg-grp">
      <IconButton icon="save" label="Save" tooltip="Save Deck" shortcut={fmtMod("S")} variant="ghost" onclick={() => onSave(false, autoPushOnSave && isCurrentlyLive)} />
      <IconButton icon="calendar-plus" label="Schedule" tooltip="Save & Add to Service Schedule" variant="ghost" onclick={() => onSave(true, autoPushOnSave && isCurrentlyLive)} />
    </div>
    <IconButton
      icon="cast"
      label={isCurrentlyLive ? "Push Live" : "Go Live"}
      tooltip="Save & Project Immediately"
      shortcut={fmtShiftMod("↵")}
      variant="live"
      onclick={() => onSave(true, true)}
    />
  </div>
</header>

<style>
  .ed-top { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 7px 12px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .ed-left { display: flex; align-items: center; gap: 6px; flex: 1; min-width: 0; }
  .title-wrap { position: relative; display: flex; align-items: center; flex: 1; max-width: 230px; }
  .title-in { width: 100%; height: 26px; padding: 0 20px 0 9px; border: 1px solid rgba(255,255,255,0.12); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; font-weight: 600; outline: none; }
  .title-in:focus { border-color: var(--accent-preview); }
  .dirty-dot { position: absolute; right: 7px; width: 6px; height: 6px; border-radius: 50%; background: #fbbf24; }
  .live-pill { display: inline-flex; align-items: center; gap: 5px; padding: 3px 8px; border-radius: 5px; background: rgba(229, 72, 77, 0.2); border: 1px solid rgba(229, 72, 77, 0.45); color: #fda4af; font-size: 10px; font-weight: 700; letter-spacing: 0.04em; white-space: nowrap; }
  .live-dot { width: 6px; height: 6px; border-radius: 50%; background: #ef4444; }
  .seg-grp { display: inline-flex; align-items: center; gap: 2px; padding: 2px; border-radius: 7px; background: var(--bg-well); border: 1px solid var(--border-hairline); }
  .ed-controls { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
  .loop-sel { display: inline-flex; align-items: center; gap: 5px; height: 26px; padding: 0 7px; border: 1px solid rgba(255,255,255,0.12); border-radius: 6px; background: var(--bg-control); font-size: 11px; color: var(--text-secondary); }
  .loop-sel select { border: none; background: transparent; color: var(--text-primary); font-size: 11px; outline: none; cursor: pointer; }
  .exp-wrap { position: relative; }
  .exp-pop { position: absolute; top: 30px; right: 0; z-index: 80; min-width: 205px; padding: 5px; border-radius: 7px; background: var(--bg-panel); border: 1px solid var(--border-strong); box-shadow: 0 14px 32px rgba(0,0,0,0.68); display: flex; flex-direction: column; gap: 2px; }
  .exp-item { display: flex; align-items: center; gap: 7px; padding: 6px 8px; border: none; border-radius: 5px; background: transparent; color: var(--text-primary); font-size: 11.5px; text-align: left; cursor: pointer; }
  .exp-item:hover { background: var(--bg-row-selected); }
  .exp-chk { display: flex; align-items: center; gap: 6px; padding: 5px 8px 3px; border-top: 1px solid var(--border-hairline); margin-top: 2px; font-size: 10.5px; color: var(--text-secondary); cursor: pointer; }
  .sep { width: 1px; height: 18px; background: var(--border-hairline); margin: 0 2px; }
</style>
