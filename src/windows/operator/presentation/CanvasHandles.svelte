<script lang="ts">
  import type { ResizeHandle } from "../../../lib/canvasGeometry";
  import type { SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    rotatingDeg: number | null;
    onStartResize: (e: PointerEvent, handle: ResizeHandle) => void;
    onStartRotate: (e: PointerEvent) => void;
  }

  let { element, rotatingDeg, onStartResize, onStartRotate }: Props = $props();

  const HANDLES: Array<{ id: ResizeHandle; cursor: string; style: string }> = [
    { id: "nw", cursor: "nwse-resize", style: "left:-4px;top:-4px;" },
    { id: "n", cursor: "ns-resize", style: "left:50%;top:-4px;transform:translateX(-50%);" },
    { id: "ne", cursor: "nesw-resize", style: "right:-4px;top:-4px;" },
    { id: "e", cursor: "ew-resize", style: "right:-4px;top:50%;transform:translateY(-50%);" },
    { id: "se", cursor: "nwse-resize", style: "right:-4px;bottom:-4px;" },
    { id: "s", cursor: "ns-resize", style: "left:50%;bottom:-4px;transform:translateX(-50%);" },
    { id: "sw", cursor: "nesw-resize", style: "left:-4px;bottom:-4px;" },
    { id: "w", cursor: "ew-resize", style: "left:-4px;top:50%;transform:translateY(-50%);" },
  ];
</script>

{#if element.kind !== "shape" || element.shapeKind !== "line"}
  <div class="rot-stem"></div>
  <div
    class="rot-knob"
    role="presentation"
    title="Drag to rotate (Hold Shift for 15° snap)"
    onpointerdown={onStartRotate}
  ></div>
  {#if rotatingDeg !== null}
    <div class="rot-pill tabular">{Math.round(rotatingDeg)}°</div>
  {/if}
{/if}

{#each HANDLES as h (h.id)}
  <div
    class="r-handle"
    style="{h.style}cursor:{h.cursor};"
    role="presentation"
    onpointerdown={(e) => onStartResize(e, h.id)}
  ></div>
{/each}

<style>
  .r-handle {
    position: absolute;
    width: 8px;
    height: 8px;
    border-radius: 2px;
    background: #ffffff;
    border: 1.5px solid var(--accent-preview);
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.6);
    z-index: 12;
  }
  .rot-stem {
    position: absolute;
    left: 50%;
    top: -18px;
    width: 1px;
    height: 18px;
    background: var(--accent-preview);
    pointer-events: none;
  }
  .rot-knob {
    position: absolute;
    left: 50%;
    top: -25px;
    width: 10px;
    height: 10px;
    transform: translateX(-50%);
    border-radius: 50%;
    background: #ffffff;
    border: 1.5px solid var(--accent-preview);
    cursor: grab;
    z-index: 12;
  }
  .rot-knob:active {
    cursor: grabbing;
  }
  .rot-pill {
    position: absolute;
    left: 50%;
    top: -48px;
    transform: translateX(-50%);
    padding: 2px 6px;
    border-radius: 4px;
    background: rgba(15, 23, 42, 0.92);
    border: 1px solid var(--border-strong);
    color: #fff;
    font-size: 10px;
    font-weight: 600;
    pointer-events: none;
    white-space: nowrap;
  }
</style>
