<script lang="ts">
  interface Props {
    axis: "x" | "y";
    label: string;
    onDragStart: (e: PointerEvent) => void;
  }

  let { axis, label, onDragStart }: Props = $props();
</script>

<div
  role="separator"
  aria-orientation={axis === "x" ? "vertical" : "horizontal"}
  aria-label={label}
  class={axis === "x" ? "split-col" : "split-row"}
  onpointerdown={onDragStart}
>
  <span class="grip" class:horiz={axis === "y"}></span>
</div>

<style>
  .split-col,
  .split-row {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    user-select: none;
    -webkit-user-select: none;
    touch-action: none;
    background: var(--bg-app);
    transition: background 120ms ease;
    flex-shrink: 0;
  }
  .split-col {
    cursor: col-resize;
    border-left: 1px solid var(--border-hairline);
    border-right: 1px solid var(--border-hairline);
  }
  .split-row {
    cursor: row-resize;
    border-top: 1px solid var(--border-hairline);
    border-bottom: 1px solid var(--border-hairline);
  }
  .split-col:hover,
  .split-row:hover {
    background: var(--badge-blue-bg);
  }
  .grip {
    width: 2px;
    height: 28px;
    border-radius: 2px;
    background: var(--border-strong);
    pointer-events: none;
  }
  .grip.horiz {
    width: 34px;
    height: 2px;
  }
  .split-col:hover .grip,
  .split-row:hover .grip {
    background: var(--accent-preview);
  }
</style>
