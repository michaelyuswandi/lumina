<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { LuxoraDiscoveredHost } from "../../lib/types";

  interface Props {
    scanning: boolean;
    scanned: boolean;
    hosts: LuxoraDiscoveredHost[];
    selectedHost: string;
    selectedPort: number;
    busy?: boolean;
    onSelect: (item: LuxoraDiscoveredHost) => void;
  }

  let { scanning, scanned, hosts, selectedHost, selectedPort, busy = false, onSelect }: Props = $props();

  function isSelected(item: LuxoraDiscoveredHost): boolean {
    return selectedHost.trim() === item.host && selectedPort === item.port;
  }

  function statusSummary(item: LuxoraDiscoveredHost): string {
    const parts: string[] = [];
    if (item.timelineName) parts.push(item.timelineName);
    if (item.activeCueCode) parts.push(`Cue ${item.activeCueCode}`);
    if (item.bridgeLocked) parts.push("Bridge Locked");
    else if (item.readOnlyMode) parts.push("Read-Only");
    else if (!item.remoteEnabled) parts.push("Remote Off");
    else if (item.pinRequired) parts.push("PIN Required");
    else parts.push("No PIN");
    return parts.join(" • ");
  }
</script>

{#if scanning || scanned || hosts.length > 0}
  <div class="stg-row col disc-wrap">
    <div class="disc-head">
      <span class="disc-title">
        {#if scanning}
          Scanning local network for Luxora…
        {:else if hosts.length > 0}
          Detected Luxora ({hosts.length})
        {:else}
          No Luxora detected on LAN
        {/if}
      </span>
      {#if !scanning && hosts.length === 0}
        <span class="disc-hint">Ensure Luxora v2 is running on the same network, or enter IP manually.</span>
      {/if}
    </div>

    {#if hosts.length > 0}
      <div class="disc-list">
        {#each hosts as item (`${item.host}:${item.port}`)}
          {@const active = isSelected(item)}
          <button
            type="button"
            class="disc-item"
            class:active
            disabled={busy}
            onclick={() => onSelect(item)}
          >
            <span class="disc-dot" class:ok={item.remoteEnabled && !item.bridgeLocked}></span>
            <div class="disc-main">
              <div class="disc-top">
                <span class="mono disc-addr tabular">{item.host}:{item.port}</span>
                {#if item.isLocal}
                  <span class="disc-tag">THIS DEVICE</span>
                {/if}
                <span class="disc-lat tabular">{item.latencyMs}ms</span>
              </div>
              <div class="disc-meta">{statusSummary(item)}</div>
            </div>
            <span class="disc-act" class:selected={active}>
              {#if active}
                <Icon name="check" size={11} /> Selected
              {:else}
                Use
              {/if}
            </span>
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .disc-wrap { gap: 7px; padding-top: 8px; padding-bottom: 10px; background: var(--bg-well); }
  .disc-head { display: flex; align-items: baseline; justify-content: space-between; gap: 10px; flex-wrap: wrap; }
  .disc-title { font-size: 11px; font-weight: 600; color: var(--text-secondary); }
  .disc-hint { font-size: 11px; color: var(--text-muted); }
  .disc-list { display: flex; flex-direction: column; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-elevated); overflow: hidden; max-height: 168px; overflow-y: auto; }
  .disc-item { display: flex; align-items: center; gap: 9px; width: 100%; padding: 7px 10px; border: none; background: transparent; color: var(--text-primary); text-align: left; cursor: pointer; }
  .disc-item + .disc-item { border-top: 1px solid var(--border-hairline); }
  .disc-item:hover:not(:disabled) { background: var(--bg-row-hover); }
  .disc-item.active { background: var(--bg-row-selected); }
  .disc-item:disabled { opacity: 0.6; cursor: default; }
  .disc-dot { width: 7px; height: 7px; border-radius: 50%; background: #f59e0b; flex-shrink: 0; }
  .disc-dot.ok { background: #22c55e; }
  .disc-main { min-width: 0; flex: 1; display: flex; flex-direction: column; gap: 1px; }
  .disc-top { display: flex; align-items: center; gap: 7px; }
  .disc-addr { font-size: 12px; font-weight: 600; color: var(--text-primary); }
  .disc-tag { font-family: var(--font-mono); font-size: 9px; font-weight: 700; letter-spacing: 0.04em; padding: 1px 5px; border-radius: 3px; border: 1px solid var(--border-strong); color: var(--text-secondary); }
  .disc-lat { font-size: 10.5px; color: var(--text-muted); margin-left: auto; }
  .disc-meta { font-size: 11px; color: var(--text-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .disc-act { display: inline-flex; align-items: center; gap: 4px; font-size: 11px; font-weight: 600; color: var(--text-secondary); padding: 3px 8px; border-radius: 5px; border: 1px solid var(--border-strong); background: var(--bg-control); flex-shrink: 0; }
  .disc-act.selected { border-color: var(--badge-green-border); background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .mono { font-family: var(--font-mono); }
</style>
