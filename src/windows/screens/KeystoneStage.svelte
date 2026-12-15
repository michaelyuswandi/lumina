<script lang="ts">
  import { onMount, type Snippet } from "svelte";
  import { isKeystoneActive, solveKeystoneMatrix3d } from "../../lib/keystone";
  import type { OutputScreen } from "../../lib/types";

  interface Props {
    screen: OutputScreen;
    transparentBg?: boolean;
    children: Snippet;
  }

  let { screen, transparentBg = false, children }: Props = $props();
  let hostEl = $state<HTMLDivElement | null>(null);
  let width = $state(0);
  let height = $state(0);

  let active = $derived(isKeystoneActive(screen.keystone));
  let showGrid = $derived(Boolean(screen.keystoneGrid));
  let matrix = $derived(
    active ? solveKeystoneMatrix3d(width, height, screen.keystone) : "none",
  );

  onMount(() => {
    const el = hostEl;
    if (!el) return;
    const sync = () => {
      width = el.clientWidth;
      height = el.clientHeight;
    };
    sync();
    const ro = new ResizeObserver(sync);
    ro.observe(el);
    return () => ro.disconnect();
  });
</script>

<div
  bind:this={hostEl}
  class="ks-outer"
  style:background={transparentBg ? "transparent" : "#000000"}
>
  <div
    class="ks-inner"
    style:transform={matrix}
  >
    {@render children()}

    {#if showGrid}
      <svg class="ks-grid" viewBox="0 0 1920 1080" preserveAspectRatio="none" aria-hidden="true">
        <rect x="0" y="0" width="1920" height="1080" fill="rgba(4, 9, 14, 0.35)" />
        <!-- 8x6 alignment grid -->
        {#each [240, 480, 720, 960, 1200, 1440, 1680] as x (x)}
          <line x1={x} y1="0" x2={x} y2="1080" stroke={x === 960 ? "rgba(34,197,94,0.85)" : "rgba(255,255,255,0.28)"} stroke-width={x === 960 ? 3 : 1.5} />
        {/each}
        {#each [180, 360, 540, 720, 900] as y (y)}
          <line x1="0" y1={y} x2="1920" y2={y} stroke={y === 540 ? "rgba(34,197,94,0.85)" : "rgba(255,255,255,0.28)"} stroke-width={y === 540 ? 3 : 1.5} />
        {/each}
        <!-- Diagonals & aspect circle -->
        <line x1="0" y1="0" x2="1920" y2="1080" stroke="rgba(255,255,255,0.2)" stroke-width="1.5" stroke-dasharray="12 10" />
        <line x1="1920" y1="0" x2="0" y2="1080" stroke="rgba(255,255,255,0.2)" stroke-width="1.5" stroke-dasharray="12 10" />
        <circle cx="960" cy="540" r="240" fill="none" stroke="rgba(34,197,94,0.8)" stroke-width="3" />
        <!-- Crisp outer screen border & safe margin -->
        <rect x="4" y="4" width="1912" height="1072" fill="none" stroke="#22c55e" stroke-width="8" />
        <rect x="64" y="48" width="1792" height="984" fill="none" stroke="rgba(56,189,248,0.65)" stroke-width="2" stroke-dasharray="10 8" />
        <!-- Corner targets -->
        <g fill="#22c55e" font-family="ui-monospace, monospace" font-size="24" font-weight="700">
          <rect x="12" y="12" width="54" height="34" rx="4" fill="rgba(0,0,0,0.82)" stroke="#22c55e" stroke-width="2" />
          <text x="39" y="36" text-anchor="middle">TL</text>
          <rect x="1854" y="12" width="54" height="34" rx="4" fill="rgba(0,0,0,0.82)" stroke="#22c55e" stroke-width="2" />
          <text x="1881" y="36" text-anchor="middle">TR</text>
          <rect x="1854" y="1034" width="54" height="34" rx="4" fill="rgba(0,0,0,0.82)" stroke="#22c55e" stroke-width="2" />
          <text x="1881" y="1058" text-anchor="middle">BR</text>
          <rect x="12" y="1034" width="54" height="34" rx="4" fill="rgba(0,0,0,0.82)" stroke="#22c55e" stroke-width="2" />
          <text x="39" y="1058" text-anchor="middle">BL</text>
        </g>
        <!-- Center label -->
        <g>
          <rect x="740" y="492" width="440" height="96" rx="10" fill="rgba(0,0,0,0.82)" stroke="#22c55e" stroke-width="2" />
          <text x="960" y="534" text-anchor="middle" fill="#f8fafc" font-family="system-ui, sans-serif" font-size="26" font-weight="700">
            KEYSTONE ALIGNMENT • {screen.name}
          </text>
          <text x="960" y="568" text-anchor="middle" fill="#86efac" font-family="ui-monospace, monospace" font-size="20">
            {width}×{height} • Turn off grid in Settings when aligned
          </text>
        </g>
      </svg>
    {/if}
  </div>
</div>

<style>
  .ks-outer {
    position: relative;
    width: 100vw;
    height: 100vh;
    overflow: hidden;
  }
  .ks-inner {
    position: relative;
    width: 100%;
    height: 100%;
    transform-origin: 0 0;
    will-change: transform;
  }
  .ks-grid {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    z-index: 9999;
  }
</style>
