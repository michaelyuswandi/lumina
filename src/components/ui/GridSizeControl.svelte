<script lang="ts">
  import type { GridSize } from "../../lib/split";

  interface Props {
    value: GridSize;
    onChange: (next: GridSize) => void;
    title?: string;
  }

  let { value, onChange, title = "Thumbnail / Grid Size" }: Props = $props();
  const options: Array<[GridSize, string]> = [["xs", "XS"], ["s", "S"], ["m", "M"], ["l", "L"]];
</script>

<div class="grid-seg" role="group" aria-label={title} {title}>
  {#each options as [sz, lbl] (sz)}
    <button type="button" class="grid-seg-btn" class:active={value === sz} onclick={() => onChange(sz)}>{lbl}</button>
  {/each}
</div>

<style>
  .grid-seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .grid-seg-btn { height: 22px; padding: 0 5px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 9.5px; font-weight: 600; cursor: pointer; }
  .grid-seg-btn:last-child { border-right: none; }
  .grid-seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .grid-seg-btn:hover:not(.active) { color: var(--text-primary); }
</style>
