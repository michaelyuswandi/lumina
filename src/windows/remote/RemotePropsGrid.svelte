<script lang="ts">
  import type { ActivePropState, PropItem } from "../../lib/types";

  interface Props {
    propsList: PropItem[];
    activeProps: ActivePropState[];
    disabled: boolean;
    onAct: (payload: Record<string, unknown>, msg?: string) => void;
  }

  let { propsList, activeProps, disabled, onAct }: Props = $props();
</script>

{#if propsList.length > 0}
  <div class="rem-props">
    <div class="props-hdr">
      <span class="sec-lbl">Live Props ({activeProps.length})</span>
      {#if activeProps.length > 0}
        <button class="mini-clr" {disabled} onclick={() => onAct({ type: "clearAllProps", groupFilter: null }, "Semua props dimatikan")}>
          Clear All
        </button>
      {/if}
    </div>
    <div class="props-grid">
      {#each propsList as p (p.id)}
        {@const isOn = activeProps.some((a) => a.propId === p.id)}
        <button
          class="p-card"
          class:on={isOn}
          {disabled}
          onclick={() => onAct({ type: "toggleProp", propId: p.id, active: !isOn }, `${p.name} ${isOn ? "OFF" : "ON"}`)}
        >
          <span class="p-dot" class:on={isOn}></span>
          <span class="p-name">{p.name}</span>
        </button>
      {/each}
    </div>
  </div>
{/if}

<style>
  .rem-props { display: flex; flex-direction: column; gap: 6px; }
  .props-hdr { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .sec-lbl { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: #94a3b8; }
  .mini-clr { height: 30px; padding: 0 11px; border-radius: 6px; border: 1px solid #dc2626; background: transparent; color: #fecaca; font-size: 11.5px; font-weight: 600; cursor: pointer; }
  .mini-clr:disabled { opacity: 0.4; cursor: not-allowed; }
  .props-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(136px, 1fr)); gap: 6px; }
  .p-card { display: inline-flex; align-items: center; gap: 7px; min-height: 42px; padding: 0 11px; border-radius: 8px; border: 1px solid #334155; background: #141820; color: #f8fafc; font-size: 12.5px; font-weight: 700; cursor: pointer; text-align: left; }
  .p-card.on { border-color: #e5484d; background: rgba(229, 72, 77, 0.2); }
  .p-card:disabled { opacity: 0.4; cursor: not-allowed; }
  .p-name { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .p-dot { width: 8px; height: 8px; border-radius: 50%; background: #475569; flex-shrink: 0; }
  .p-dot.on { background: #ef4444; }
</style>
