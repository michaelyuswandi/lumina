<script lang="ts">
  import Icon from "./Icon.svelte";

  interface Props {
    count: number;
    totalCount?: number;
    itemLabel?: string;
    canSelectAll?: boolean;
    armed?: boolean;
    onArmChange?: (next: boolean) => void;
    onSelectAll?: () => void;
    onClear: () => void;
    onDelete: () => void;
  }

  let {
    count,
    totalCount,
    itemLabel = "selected",
    canSelectAll = true,
    armed = false,
    onArmChange,
    onSelectAll,
    onClear,
    onDelete,
  }: Props = $props();

  let timer: ReturnType<typeof setTimeout> | null = null;
  let localArmed = $state(false);
  let isArmed = $derived(armed || localArmed);

  $effect(() => {
    count;
    localArmed = false;
    onArmChange?.(false);
    if (timer) { clearTimeout(timer); timer = null; }
  });

  export function triggerDelete() {
    if (count === 0) return;
    if (!isArmed) {
      localArmed = true;
      onArmChange?.(true);
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => {
        localArmed = false;
        onArmChange?.(false);
        timer = null;
      }, 2800);
      return;
    }
    localArmed = false;
    onArmChange?.(false);
    if (timer) { clearTimeout(timer); timer = null; }
    onDelete();
  }
</script>

{#if count > 0}
  <div class="bulk-bar" role="region" aria-label="Bulk selection actions">
    <span class="bulk-cnt tabular">{count} {itemLabel}</span>
    {#if canSelectAll && onSelectAll && (!totalCount || count < totalCount)}
      <button type="button" class="bulk-btn" title="Select all visible (⌘A)" onclick={onSelectAll}>All</button>
    {/if}
    <button type="button" class="bulk-btn" title="Clear selection" onclick={onClear}>Clear</button>
    <button
      type="button"
      class="bulk-btn del"
      class:armed={isArmed}
      title={isArmed ? "Click again to permanently delete" : "Delete selected (Backspace / Delete)"}
      onclick={triggerDelete}
    >
      <Icon name="trash" size={11} />
      <span>{isArmed ? `Confirm (${count})?` : `Delete (${count})`}</span>
    </button>
  </div>
{/if}

<style>
  .bulk-bar {
    display: flex;
    align-items: center;
    gap: 5px;
    padding: 4px 10px;
    border-bottom: 1px solid var(--border-hairline);
    background: var(--bg-row-selected);
    flex-shrink: 0;
  }
  .bulk-cnt {
    font-size: 11px;
    font-weight: 600;
    color: var(--badge-blue-fg);
    margin-right: auto;
  }
  .bulk-btn {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 21px;
    padding: 0 8px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg-control);
    color: var(--text-primary);
    font-size: 10.5px;
    font-weight: 600;
    cursor: pointer;
  }
  .bulk-btn:hover { background: var(--bg-control-hover); }
  .bulk-btn.del {
    border-color: rgba(239, 68, 68, 0.45);
    color: #fca5a5;
  }
  .bulk-btn.del:hover {
    background: rgba(239, 68, 68, 0.16);
    border-color: rgba(239, 68, 68, 0.7);
  }
  .bulk-btn.del.armed {
    background: var(--accent-live);
    border-color: var(--accent-live);
    color: #ffffff;
  }
</style>
