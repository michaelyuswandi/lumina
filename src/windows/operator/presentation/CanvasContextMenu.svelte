<script lang="ts">
  interface Props {
    x: number;
    y: number;
    selectedCount: number;
    canGroup: boolean;
    canUngroup: boolean;
    isLocked: boolean;
    onDuplicate: () => void;
    onBringFront: () => void;
    onSendBack: () => void;
    onGroup: () => void;
    onUngroup: () => void;
    onToggleLock: () => void;
    onHide: () => void;
    onDelete: () => void;
    onClose: () => void;
  }

  let {
    x, y, selectedCount, canGroup, canUngroup, isLocked,
    onDuplicate, onBringFront, onSendBack, onGroup, onUngroup, onToggleLock, onHide, onDelete, onClose,
  }: Props = $props();

  function run(fn: () => void) {
    fn();
    onClose();
  }
</script>

<svelte:window onclick={onClose} onkeydown={(e) => { if (e.key === "Escape") onClose(); }} />

<div
  class="ctx-menu"
  role="menu"
  tabindex="-1"
  style:left="{x}px"
  style:top="{y}px"
  onclick={(e) => e.stopPropagation()}
  onkeydown={(e) => { if (e.key === "Escape") onClose(); }}
  oncontextmenu={(e) => e.preventDefault()}
>
  <button type="button" class="ctx-item" onclick={() => run(onDuplicate)}>
    <span>Duplicate</span><kbd>⌘D</kbd>
  </button>
  <div class="ctx-sep"></div>
  <button type="button" class="ctx-item" onclick={() => run(onBringFront)}>Bring to Front</button>
  <button type="button" class="ctx-item" onclick={() => run(onSendBack)}>Send to Back</button>
  {#if canGroup || canUngroup}
    <div class="ctx-sep"></div>
    {#if canGroup}
      <button type="button" class="ctx-item" onclick={() => run(onGroup)}>
        <span>Group ({selectedCount})</span><kbd>⌘G</kbd>
      </button>
    {/if}
    {#if canUngroup}
      <button type="button" class="ctx-item" onclick={() => run(onUngroup)}>
        <span>Ungroup</span><kbd>⇧⌘G</kbd>
      </button>
    {/if}
  {/if}
  <div class="ctx-sep"></div>
  <button type="button" class="ctx-item" onclick={() => run(onToggleLock)}>{isLocked ? "Unlock" : "Lock Element"}</button>
  <button type="button" class="ctx-item" onclick={() => run(onHide)}>Hide Element</button>
  <div class="ctx-sep"></div>
  <button type="button" class="ctx-item danger" onclick={() => run(onDelete)}>
    <span>Delete</span><kbd>Del</kbd>
  </button>
</div>

<style>
  .ctx-menu {
    position: fixed; z-index: 140; min-width: 175px; padding: 4px;
    border-radius: 7px; border: 1px solid var(--border-strong);
    background: var(--bg-panel); box-shadow: 0 14px 34px rgba(0, 0, 0, 0.72);
    display: flex; flex-direction: column; gap: 1px;
  }
  .ctx-item {
    display: flex; align-items: center; justify-content: space-between; gap: 12px;
    padding: 5px 8px; border: none; border-radius: 4px;
    background: transparent; color: var(--text-primary);
    font-size: 11.5px; text-align: left; cursor: pointer;
  }
  .ctx-item:hover { background: var(--bg-row-selected); }
  .ctx-item.danger { color: #fda4af; }
  .ctx-item.danger:hover { background: rgba(225, 29, 72, 0.2); }
  .ctx-item kbd { font-family: var(--font-mono); font-size: 9.5px; color: var(--text-muted); }
  .ctx-sep { height: 1px; background: var(--border-hairline); margin: 3px 4px; }
</style>
