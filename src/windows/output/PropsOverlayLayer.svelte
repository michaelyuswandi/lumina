<script lang="ts">
  import { onMount } from "svelte";
  import { resolveVisiblePropsForScreen } from "../../lib/propRouting";
  import type { PropItem } from "../../lib/propTypes";
  import { observeResize } from "../../lib/resizePool";
  import type { OutputScreen, ProjectionSnapshot } from "../../lib/types";
  import PropLayerItem from "./PropLayerItem.svelte";

  interface Props {
    snapshot: ProjectionSnapshot | null;
    screen: OutputScreen | null;
    zIndex?: number;
  }

  interface RenderedProp {
    prop: PropItem;
    phase: "entering" | "active" | "exiting";
  }

  let { snapshot, screen, zIndex = 30 }: Props = $props();
  let hostEl = $state<HTMLDivElement | null>(null);
  let stageScale = $state(1);
  let nowMs = $state(Date.now());
  let rendered = $state<RenderedProp[]>([]);
  const exitTimers = new Map<string, ReturnType<typeof setTimeout>>();

  let visibleProps = $derived(resolveVisiblePropsForScreen(snapshot, screen));

  $effect(() => {
    const nextMap = new Map(visibleProps.map((v) => [v.prop.id, v.prop]));
    const nextList: RenderedProp[] = [];
    const seen = new Set<string>();

    for (const cur of rendered) {
      const updated = nextMap.get(cur.prop.id);
      if (updated) {
        const t = exitTimers.get(cur.prop.id);
        if (t) {
          clearTimeout(t);
          exitTimers.delete(cur.prop.id);
        }
        nextList.push({ prop: updated, phase: cur.phase === "exiting" ? "entering" : "active" });
        seen.add(cur.prop.id);
      } else {
        if (cur.phase !== "exiting") {
          const spec = cur.prop.exitTransition ?? cur.prop.enterTransition;
          const ms = spec.kind === "cut" ? 0 : Math.max(80, spec.durationMs || 320);
          if (ms > 0) {
            nextList.push({ prop: cur.prop, phase: "exiting" });
            const timer = setTimeout(() => {
              exitTimers.delete(cur.prop.id);
              rendered = rendered.filter((r) => r.prop.id !== cur.prop.id || r.phase !== "exiting");
            }, ms + 30);
            exitTimers.set(cur.prop.id, timer);
          }
        } else {
          nextList.push(cur);
        }
        seen.add(cur.prop.id);
      }
    }

    for (const v of visibleProps) {
      if (!seen.has(v.prop.id)) {
        nextList.push({ prop: v.prop, phase: "entering" });
      }
    }

    rendered = nextList;
  });

  onMount(() => {
    const tickTimer = setInterval(() => {
      if (rendered.length > 0) nowMs = Date.now();
    }, 500);

    let stopResize: (() => void) | undefined;
    if (hostEl) {
      const updateScale = () => {
        if (!hostEl) return;
        const w = hostEl.clientWidth;
        const h = hostEl.clientHeight;
        if (w > 0 && h > 0) stageScale = Math.min(w / 1280, h / 720);
      };
      updateScale();
      stopResize = observeResize(hostEl, updateScale);
    }

    return () => {
      clearInterval(tickTimer);
      stopResize?.();
      for (const t of exitTimers.values()) clearTimeout(t);
      exitTimers.clear();
    };
  });
</script>

{#if snapshot}
  <div bind:this={hostEl} class="props-overlay-host" style:z-index={zIndex}>
    {#if rendered.length > 0}
      <div class="props-virtual-1280" style:transform="scale({stageScale})">
        {#each rendered as item (item.prop.id)}
          <PropLayerItem prop={item.prop} phase={item.phase} {snapshot} {nowMs} />
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .props-overlay-host {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    pointer-events: none;
    overflow: hidden;
  }
  .props-virtual-1280 {
    position: relative;
    width: 1280px;
    height: 720px;
    flex-shrink: 0;
    transform-origin: center center;
  }
</style>
