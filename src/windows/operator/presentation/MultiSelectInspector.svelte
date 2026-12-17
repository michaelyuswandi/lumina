<script lang="ts">
  import IconButton from "../../../components/ui/IconButton.svelte";
  import type { AlignMode, DistributeMode } from "../../../lib/canvasGeometry";
  import { fmtMod, fmtShiftMod } from "../../../lib/shortcuts";

  interface Props {
    count: number;
    hasGrouped?: boolean;
    onAlign: (mode: AlignMode) => void;
    onDistribute: (mode: DistributeMode) => void;
    onGroup?: () => void;
    onUngroup?: () => void;
    onDuplicate: () => void;
    onDelete: () => void;
  }

  let { count, hasGrouped = false, onAlign, onDistribute, onGroup, onUngroup, onDuplicate, onDelete }: Props = $props();
</script>

<div class="multi-box">
  <p class="hint tabular">{count} elements selected. Drag any selected box to move together, or align below.</p>
  <div class="sec-sep">Align Selection</div>
  <div class="align-grid">
    <IconButton icon="align-left" tooltip="Align Left" onclick={() => onAlign("left")} />
    <IconButton icon="align-center-h" tooltip="Align Center Horizontal" onclick={() => onAlign("centerH")} />
    <IconButton icon="align-right" tooltip="Align Right" onclick={() => onAlign("right")} />
    <IconButton icon="align-top" tooltip="Align Top" onclick={() => onAlign("top")} />
    <IconButton icon="align-center-v" tooltip="Align Middle Vertical" onclick={() => onAlign("centerV")} />
    <IconButton icon="align-bottom" tooltip="Align Bottom" onclick={() => onAlign("bottom")} />
  </div>
  {#if count >= 3}
    <div class="sec-sep">Distribute</div>
    <div class="row-2">
      <IconButton icon="distribute-h" label="Horizontal" tooltip="Distribute Horizontally" onclick={() => onDistribute("horizontal")} />
      <IconButton icon="distribute-v" label="Vertical" tooltip="Distribute Vertically" onclick={() => onDistribute("vertical")} />
    </div>
  {/if}
  {#if onGroup || (hasGrouped && onUngroup)}
    <div class="sec-sep">Grouping</div>
    <div class="row-2">
      {#if onGroup}
        <IconButton icon="layers" label="Group" tooltip="Group Selected ({fmtMod('G')})" onclick={onGroup} />
      {/if}
      {#if hasGrouped && onUngroup}
        <IconButton icon="x" label="Ungroup" tooltip="Ungroup Selected ({fmtShiftMod('G')})" onclick={onUngroup} />
      {/if}
    </div>
  {/if}
  <div class="sec-sep">Batch Actions</div>
  <div class="row-2">
    <IconButton icon="copy" label="Duplicate" tooltip="Duplicate Selected ({fmtMod('D')})" onclick={onDuplicate} />
    <IconButton icon="trash" label="Delete" tooltip="Delete Selected (Del)" variant="danger" onclick={onDelete} />
  </div>
</div>

<style>
  .multi-box { display: flex; flex-direction: column; gap: 8px; }
  .hint { margin: 0; font-size: 11px; color: var(--text-secondary); line-height: 1.45; }
  .sec-sep { margin-top: 2px; padding-top: 6px; border-top: 1px solid var(--border-hairline); font-size: 10px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); }
  .align-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
</style>
