<script lang="ts">
  import { onMount } from "svelte";
  import { propApi } from "../../lib/propApi";
  import { formatPropRemainingSec, formatPropRoutingSummary } from "../../lib/propRouting";
  import type { ActivePropState, PropItem } from "../../lib/propTypes";
  import type { OutputScreen, ProjectionSnapshot } from "../../lib/types";

  interface Props {
    propsList: PropItem[];
    activeProps: ActivePropState[];
    screens: OutputScreen[];
    onSnapshot: (snap: ProjectionSnapshot) => void;
    onClose: () => void;
  }

  let { propsList, activeProps, screens, onSnapshot, onClose }: Props = $props();
  let nowMs = $state(Date.now());
  let activeMap = $derived(new Map(activeProps.map((a) => [a.propId, a])));

  onMount(() => {
    const t = setInterval(() => { if (activeProps.length > 0) nowMs = Date.now(); }, 500);
    return () => clearInterval(t);
  });

  async function toggle(id: string) {
    try { onSnapshot(await propApi.toggleProp(id)); } catch {}
  }

  async function clearAll() {
    try { onSnapshot(await propApi.clearAllProps()); } catch {}
  }
</script>

<div class="pop-backdrop" role="presentation" onclick={onClose}>
  <div class="props-pop" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <div class="pop-hdr">
      <span>Live Props ({activeProps.length} active)</span>
      {#if activeProps.length > 0}
        <button type="button" class="clr-btn" onclick={clearAll}>Clear All</button>
      {/if}
    </div>
    <div class="pop-list">
      {#each propsList as p (p.id)}
        {@const act = activeMap.get(p.id) ?? null}
        {@const rem = formatPropRemainingSec(act?.expiresAtEpochMs, nowMs)}
        <button type="button" class="pop-row" class:live={Boolean(act)} onclick={() => toggle(p.id)}>
          <span class="dot" class:on={Boolean(act)}></span>
          <div class="meta">
            <span class="name">{p.name}</span>
            <span class="sub">{formatPropRoutingSummary(p, screens)}{p.hotkey ? ` · ${p.hotkey}` : ""}</span>
          </div>
          {#if act}
            <span class="badge tabular">{rem ?? "LIVE"}</span>
          {/if}
        </button>
      {:else}
        <div class="empty">No props configured yet.</div>
      {/each}
    </div>
  </div>
</div>

<style>
  .pop-backdrop { position: fixed; inset: 0; z-index: 60; }
  .props-pop {
    position: fixed; top: 42px; left: 420px; width: 290px; max-height: 380px;
    border-radius: 9px; border: 1px solid var(--border-strong); background: var(--bg-panel);
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.55); display: flex; flex-direction: column; overflow: hidden;
  }
  .pop-hdr { display: flex; align-items: center; justify-content: space-between; padding: 8px 11px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); font-size: 11.5px; font-weight: 700; }
  .clr-btn { height: 21px; padding: 0 8px; border-radius: 4px; border: 1px solid var(--accent-live); background: rgba(220, 38, 38, 0.22); color: #fecaca; font-size: 10px; font-weight: 700; cursor: pointer; }
  .pop-list { padding: 6px; display: flex; flex-direction: column; gap: 4px; overflow-y: auto; }
  .pop-row { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); text-align: left; cursor: pointer; }
  .pop-row:hover { background: var(--bg-row-hover); }
  .pop-row.live { border-color: var(--accent-live); background: rgba(220, 38, 38, 0.12); }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--text-muted); flex-shrink: 0; }
  .dot.on { background: var(--accent-live); }
  .meta { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  .name { font-size: 11.5px; font-weight: 600; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 9.5px; color: var(--text-secondary); }
  .badge { font-size: 9.5px; font-weight: 700; padding: 1px 5px; border-radius: 4px; background: rgba(220, 38, 38, 0.85); color: #fff; }
  .empty { padding: 14px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
