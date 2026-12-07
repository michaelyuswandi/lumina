<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { resolveMacroIconName } from "../../lib/macroIcons";
  import type { ActionMacro, PresentationTemplate, PropItem, ScheduleEntry } from "../../lib/types";
  import ActionPadModal from "./ActionPadModal.svelte";

  interface Props {
    macros: ActionMacro[];
    templates: PresentationTemplate[];
    schedule: ScheduleEntry[];
    propsList?: PropItem[];
    luxoraEnabled?: boolean;
    onExecute: (macroId: string) => void;
    onSaveMacros: (next: ActionMacro[]) => void;
    onResetMacros: () => void;
  }

  let { macros, templates, schedule, propsList = [], luxoraEnabled = false, onExecute, onSaveMacros, onResetMacros }: Props = $props();
  let editing = $state<ActionMacro | null>(null);
  let isNew = $state(false);
  let sections = $derived(schedule.map((e) => e.sectionHeader).filter((x): x is string => Boolean(x)));

  function openNew() {
    isNew = true;
    editing = {
      id: `mac-${Date.now().toString(36)}`,
      name: "New Action",
      color: "#2563eb",
      icon: "⚡",
      steps: [{ kind: "setOverride", mode: "live" }],
    };
  }

  function handleSave(next: ActionMacro) {
    const updated = isNew ? [...macros, next] : macros.map((m) => (m.id === next.id ? next : m));
    onSaveMacros(updated);
    editing = null;
  }
</script>

<div class="pads-wrap">
  <div class="pads-grid">
    {#each macros as mac (mac.id)}
      <div class="pad-shell" style:--pad-c={mac.color || "#3b82f6"}>
        <button class="pad-btn" onclick={() => onExecute(mac.id)}>
          <span class="pad-accent" aria-hidden="true"></span>
          <span class="pad-badge"><Icon name={resolveMacroIconName(mac.icon)} size={14} /></span>
          <span class="pad-meta">
            <span class="pad-name">{mac.name}</span>
            <span class="pad-steps">{mac.steps.length} {mac.steps.length === 1 ? "step" : "steps"}</span>
          </span>
        </button>
        <button class="pad-edit" title="Edit Action Pad" onclick={() => { isNew = false; editing = mac; }}><Icon name="pencil" size={10} /></button>
      </div>
    {/each}
  </div>
  <div class="pads-ftr">
    <button class="btn-pill add" onclick={openNew} disabled={macros.length >= 12}>+ Add Pad</button>
    <button class="btn-pill" onclick={onResetMacros}>Reset Default</button>
  </div>
</div>

{#if editing}
  <ActionPadModal
    macro={editing}
    {templates}
    {sections}
    {propsList}
    {luxoraEnabled}
    onSave={handleSave}
    onDelete={isNew ? undefined : () => { onSaveMacros(macros.filter((m) => m.id !== editing?.id)); editing = null; }}
    onClose={() => (editing = null)}
  />
{/if}

<style>
  .pads-wrap { padding: 9px 10px 12px; display: flex; flex-direction: column; gap: 9px; }
  .pads-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 7px; }
  .pad-shell { position: relative; }
  .pad-btn {
    position: relative;
    width: 100%;
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 24px 8px 11px;
    border-radius: 8px;
    cursor: pointer;
    text-align: left;
    overflow: hidden;
    border: 1px solid color-mix(in srgb, var(--pad-c) 24%, var(--border-strong));
    background: color-mix(in srgb, var(--pad-c) 5%, var(--bg-well));
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
    transition: transform 90ms ease, border-color 140ms ease, background 140ms ease, box-shadow 140ms ease;
  }
  .pad-btn:hover {
    border-color: var(--pad-c);
    background: color-mix(in srgb, var(--pad-c) 11%, var(--bg-well));
    box-shadow: 0 3px 10px color-mix(in srgb, var(--pad-c) 18%, transparent);
    transform: translateY(-1px);
  }
  .pad-btn:active { transform: scale(0.985); }
  .pad-accent {
    position: absolute;
    left: 0;
    top: 6px;
    bottom: 6px;
    width: 3px;
    border-radius: 0 3px 3px 0;
    background: var(--pad-c);
  }
  .pad-badge {
    width: 28px;
    height: 28px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--pad-c);
    flex-shrink: 0;
    background: color-mix(in srgb, var(--pad-c) 14%, transparent);
    border: 1px solid color-mix(in srgb, var(--pad-c) 30%, transparent);
  }
  .pad-meta { display: flex; flex-direction: column; min-width: 0; gap: 1px; }
  .pad-name { font-size: 11.5px; font-weight: 700; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .pad-steps { font-size: 10px; font-weight: 500; color: var(--text-secondary); }
  .pad-edit {
    position: absolute;
    top: 6px;
    right: 6px;
    width: 19px;
    height: 19px;
    border: none;
    border-radius: 5px;
    background: color-mix(in srgb, var(--bg-panel) 85%, transparent);
    color: var(--text-secondary);
    font-size: 10px;
    cursor: pointer;
    opacity: 0;
    transition: opacity 120ms ease;
  }
  .pad-shell:hover .pad-edit { opacity: 1; }
  .pad-edit:hover { color: var(--text-primary); background: var(--bg-control); }
  .pads-ftr { display: flex; justify-content: space-between; align-items: center; gap: 6px; padding-top: 2px; }
  .btn-pill {
    height: 24px;
    padding: 0 10px;
    border: 1px solid var(--border-strong);
    border-radius: 6px;
    background: var(--bg-well);
    color: var(--text-secondary);
    font-size: 10.5px;
    font-weight: 600;
    cursor: pointer;
    transition: background 120ms ease, color 120ms ease;
  }
  .btn-pill.add { border-color: color-mix(in srgb, var(--accent-preview) 45%, var(--border-strong)); color: var(--accent-preview); }
  .btn-pill:hover:not(:disabled) { color: var(--text-primary); background: var(--bg-control); }
</style>
