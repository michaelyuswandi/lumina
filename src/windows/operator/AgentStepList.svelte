<script lang="ts">
  import type { AgentStepLog } from "../../lib/aiAgentApi";

  interface Props {
    steps?: AgentStepLog[];
    thoughts?: string[];
    live?: boolean;
  }

  let { steps = [], thoughts = [], live = false }: Props = $props();
  let expandedId = $state<string | null>(null);

  function toggle(id: string) {
    expandedId = expandedId === id ? null : id;
  }
</script>

{#if thoughts.length > 0}
  <div class="thoughts-wrap">
    {#each thoughts as th, idx (idx)}
      <div class="thought-line">{th}</div>
    {/each}
  </div>
{/if}

{#if steps.length > 0}
  <div class="steps-wrap">
    {#each steps as st (st.stepId)}
      <div class="step-item">
        <button
          type="button"
          class="step-pill {st.status}"
          class:clickable={Boolean(st.detail)}
          title={st.detail ? "Klik untuk lihat detail argumen & hasil" : st.summary}
          onclick={() => st.detail && toggle(st.stepId)}
        >
          <span class="st-ico">{st.status === "done" ? "✓" : st.status === "running" ? (live ? "◉" : "…") : "✕"}</span>
          <span class="st-sum">{st.summary}</span>
          {#if st.detail}<span class="st-caret">{expandedId === st.stepId ? "▾" : "▸"}</span>{/if}
        </button>
        {#if expandedId === st.stepId && st.detail}
          <pre class="step-detail">{st.detail}</pre>
        {/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .thoughts-wrap { display: flex; flex-direction: column; gap: 3px; margin-bottom: 2px; }
  .thought-line { font-size: 11px; line-height: 1.4; color: var(--text-secondary); font-style: italic; padding-left: 7px; border-left: 2px solid var(--border-strong); }
  .steps-wrap { display: flex; flex-direction: column; gap: 3px; }
  .step-item { display: flex; flex-direction: column; gap: 2px; }
  .step-pill { display: flex; align-items: center; gap: 5px; width: 100%; padding: 3px 6px; border-radius: 4px; background: var(--bg-panel); border: 1px solid var(--border-hairline); font-family: var(--font-mono); font-size: 10px; color: var(--text-secondary); text-align: left; cursor: default; }
  .step-pill.clickable { cursor: pointer; }
  .step-pill.clickable:hover { filter: brightness(1.08); }
  .step-pill.done { color: var(--badge-green-fg); border-color: var(--badge-green-border); }
  .step-pill.running { color: var(--badge-blue-fg); border-color: var(--badge-blue-border); }
  .step-pill.failed, .step-pill.denied { color: var(--badge-live-fg); border-color: var(--badge-live-border); }
  .st-ico { flex-shrink: 0; }
  .st-sum { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .st-caret { font-size: 9px; opacity: 0.7; flex-shrink: 0; }
  .step-detail { margin: 0; padding: 5px 7px; border-radius: 4px; background: var(--bg-panel); border: 1px solid var(--border-hairline); font-family: var(--font-mono); font-size: 9.5px; line-height: 1.35; color: var(--text-secondary); white-space: pre-wrap; word-break: break-word; max-height: 140px; overflow-y: auto; }
</style>
