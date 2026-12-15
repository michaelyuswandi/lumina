<script lang="ts">
  export type AudioIconName =
    | "prev" | "play" | "pause" | "next" | "stop" | "loop" | "repeat" | "shuffle" | "trim" | "fade" | "queue" | "volume" | "muted";

  let { name, size = 13 }: { name: AudioIconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 16 16" fill="currentColor" aria-hidden="true" class="a-ico">
  {#if name === "prev"}
    <rect x="2.2" y="3" width="1.7" height="10" rx="0.6" />
    <path d="M13.3 3.4a.7.7 0 0 0-1.05-.6L4.8 7.4a.7.7 0 0 0 0 1.2l7.45 4.6a.7.7 0 0 0 1.05-.6V3.4Z" />
  {:else if name === "next"}
    <path d="M2.7 3.4a.7.7 0 0 1 1.05-.6l7.45 4.6a.7.7 0 0 1 0 1.2l-7.45 4.6a.7.7 0 0 1-1.05-.6V3.4Z" />
    <rect x="12.1" y="3" width="1.7" height="10" rx="0.6" />
  {:else if name === "play"}
    <path d="M4.2 3.1a.75.75 0 0 1 1.13-.65l8 4.9a.75.75 0 0 1 0 1.3l-8 4.9A.75.75 0 0 1 4.2 12.9V3.1Z" />
  {:else if name === "pause"}
    <rect x="3.5" y="2.8" width="3.1" height="10.4" rx="0.8" />
    <rect x="9.4" y="2.8" width="3.1" height="10.4" rx="0.8" />
  {:else if name === "stop"}
    <rect x="3.4" y="3.4" width="9.2" height="9.2" rx="1.2" />
  {:else if name === "loop"}
    <path fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" d="M3 6.5A4.2 4.2 0 0 1 7.2 2.8h3.6L9.4 1.4M13 9.5a4.2 4.2 0 0 1-4.2 3.7H5.2l1.4 1.4" />
  {:else if name === "repeat"}
    <path fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" d="M2.5 7V5.6A2.6 2.6 0 0 1 5.1 3h7.4l-1.7-1.6M13.5 9v1.4a2.6 2.6 0 0 1-2.6 2.6H3.5l1.7 1.6" />
  {:else if name === "shuffle"}
    <path fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round" d="M2 4.5h2.4c1 0 1.8.6 2.4 1.5l2.4 4c.6.9 1.4 1.5 2.4 1.5H14m-2-2 2 2-2 2M2 11.5h2.4c.8 0 1.5-.4 2-1m3.2-5c.5-.6 1.2-1 2-1H14m-2-2 2 2-2 2" />
  {:else if name === "trim"}
    <path fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round" d="M4.2 2.5v11M11.8 2.5v11M4.2 5.2h7.6M4.2 10.8h7.6" />
  {:else if name === "fade"}
    <path fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" d="M2 3.5c3.5 0 4.5 9 12 9" />
  {:else if name === "queue"}
    <path fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" d="M2.5 4h11M2.5 8h11M2.5 12h7.5" />
  {:else if name === "volume"}
    <path d="M2.5 6.2h2.6l3.4-2.8v9.2L5.1 9.8H2.5V6.2Z" />
    <path fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" d="M10.7 5.5a3.5 3.5 0 0 1 0 5M12.6 3.8a5.8 5.8 0 0 1 0 8.4" />
  {:else if name === "muted"}
    <path d="M2.5 6.2h2.6l3.4-2.8v9.2L5.1 9.8H2.5V6.2Z" />
    <path fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" d="m10.8 5.8 3.2 4.4M14 5.8l-3.2 4.4" />
  {/if}
</svg>

<style>
  .a-ico { display: block; flex-shrink: 0; }
</style>
