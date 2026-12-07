<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import LuxoraCuePicker from "../../components/ui/LuxoraCuePicker.svelte";
  import { subscribeLuxoraStatus } from "../../lib/luxoraApi";
  import { MACRO_ICON_OPTIONS, resolveMacroIconName } from "../../lib/macroIcons";
  import { clonePlain, type ActionMacro, type LuxoraStatus, type MacroStep, type PresentationTemplate, type PropItem } from "../../lib/types";

  interface Props {
    macro: ActionMacro;
    templates: PresentationTemplate[];
    sections: string[];
    propsList?: PropItem[];
    luxoraEnabled?: boolean;
    onSave: (next: ActionMacro) => void;
    onDelete?: () => void;
    onClose: () => void;
  }

  let { macro, templates, sections, propsList = [], luxoraEnabled = false, onSave, onDelete, onClose }: Props = $props();
  let luxStatus = $state<LuxoraStatus | null>(null);
  $effect(() => {
    if (!luxoraEnabled) return;
    return subscribeLuxoraStatus((s) => (luxStatus = s));
  });
  const COLORS = ["#d97706", "#2563eb", "#16a34a", "#dc2626", "#9333ea", "#0891b2"];

  let name = $state("");
  let color = $state("#2563eb");
  let icon = $state("zap");
  let steps = $state<MacroStep[]>([]);

  $effect(() => {
    name = macro.name;
    color = macro.color;
    icon = resolveMacroIconName(macro.icon);
    steps = clonePlain(macro.steps);
  });

  function stepLabel(s: MacroStep): string {
    if (s.kind === "setOverride") return `Mode: ${s.mode}`;
    if (s.kind === "audio") return `Audio: ${s.action}`;
    if (s.kind === "setTemplate") return "Set Template";
    if (s.kind === "stageTimer") return `Timer: ${s.action}`;
    if (s.kind === "stageAlert") return s.active ? "Show Alert" : "Clear Alert";
    if (s.kind === "setProp") return s.active ? "Prop: ON" : "Prop: OFF";
    if (s.kind === "clearAllProps") return "Clear Props";
    if (s.kind === "luxoraCue") return "Luxora Light";
    return "Jump Section";
  }

  function addStep(kind: MacroStep["kind"]) {
    if (steps.length >= 6) return;
    if (kind === "setOverride") steps = [...steps, { kind: "setOverride", mode: "live" }];
    else if (kind === "audio") steps = [...steps, { kind: "audio", action: "fadeOut" }];
    else if (kind === "setTemplate") steps = [...steps, { kind: "setTemplate", templateId: templates[0]?.id ?? "" }];
    else if (kind === "stageTimer") steps = [...steps, { kind: "stageTimer", action: "start", durationSec: 600 }];
    else if (kind === "stageAlert") steps = [...steps, { kind: "stageAlert", active: false, text: "" }];
    else if (kind === "setProp") steps = [...steps, { kind: "setProp", propId: propsList[0]?.id ?? "", active: true }];
    else if (kind === "clearAllProps") steps = [...steps, { kind: "clearAllProps", groupFilter: null }];
    else if (kind === "luxoraCue") {
      const first = luxStatus?.scenes[0];
      steps = [...steps, { kind: "luxoraCue", cue: { action: "triggerScene", sceneId: first?.id ?? "", sceneLabel: first ? `${first.code} ${first.name}`.trim() : "" } }];
    }
    else steps = [...steps, { kind: "previewSection", sectionTitle: sections[0] ?? "", autoLive: false }];
  }

  function patchStep(idx: number, next: MacroStep) {
    steps = steps.map((s, i) => (i === idx ? next : s));
  }
</script>

<div class="modal-backdrop" role="presentation" onclick={onClose}>
  <div class="pad-modal" role="dialog" tabindex="-1" aria-label="Edit Action Pad" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <div class="m-hdr">
      <span>Edit Action Pad</span>
      <button class="btn-icon" onclick={onClose}>×</button>
    </div>

    <div class="m-body">
      <div class="row-top">
        <input class="in-name" placeholder="Pad name..." bind:value={name} />
        <div class="pick-row">
          {#each MACRO_ICON_OPTIONS as opt (opt.key)}
            <button type="button" class="ic-btn" class:sel={resolveMacroIconName(icon) === opt.icon} title={opt.label} onclick={() => (icon = opt.key)}><Icon name={opt.icon} size={13} /></button>
          {/each}
        </div>
        <div class="pick-row">
          {#each COLORS as c (c)}
            <button type="button" class="c-btn" class:sel={color === c} style:background={c} onclick={() => (color = c)} aria-label="Color"></button>
          {/each}
        </div>
      </div>

      <div class="steps-hdr">
        <span>Steps ({steps.length}/6)</span>
        <select class="add-sel" value="" onchange={(e) => { const v = e.currentTarget.value as MacroStep["kind"]; if (v) addStep(v); e.currentTarget.value = ""; }}>
          <option value="">+ Add Step…</option>
          <option value="setOverride">Set Output Mode</option>
          <option value="audio">Audio Deck (Play/Fade)</option>
          <option value="stageTimer">Stage Timer</option>
          <option value="stageAlert">Stage Alert</option>
          <option value="setProp">Prop ON / OFF</option>
          <option value="clearAllProps">Clear All Props</option>
          <option value="setTemplate">Active Template</option>
          <option value="previewSection">Jump to Schedule Section</option>
          {#if luxoraEnabled}
            <option value="luxoraCue">Luxora Lighting Cue</option>
          {/if}
        </select>
      </div>

      <div class="steps-list">
        {#each steps as s, i (i)}
          <div class="step-card">
            <span class="s-tag">{stepLabel(s)}</span>
            <div class="s-ctrl">
              {#if s.kind === "setOverride"}
                <select value={s.mode} onchange={(e) => patchStep(i, { kind: "setOverride", mode: e.currentTarget.value as typeof s.mode })}>
                  <option value="live">Live</option>
                  <option value="clearText">Clear Text</option>
                  <option value="logo">Logo</option>
                  <option value="blackout">Blackout</option>
                </select>
              {:else if s.kind === "audio"}
                <select value={s.action} onchange={(e) => patchStep(i, { kind: "audio", action: e.currentTarget.value })}>
                  <option value="play">Play Queue / Track</option>
                  <option value="fadeOut">Fade Out BGM</option>
                  <option value="pause">Pause Audio</option>
                </select>
              {:else if s.kind === "setTemplate"}
                <select value={s.templateId} onchange={(e) => patchStep(i, { kind: "setTemplate", templateId: e.currentTarget.value })}>
                  {#each templates as t (t.id)}<option value={t.id}>{t.name}</option>{/each}
                </select>
              {:else if s.kind === "stageTimer"}
                <select value={s.action} onchange={(e) => patchStep(i, { ...s, action: e.currentTarget.value })}>
                  <option value="start">Start</option>
                  <option value="pause">Pause</option>
                  <option value="reset">Reset</option>
                </select>
                {#if s.action === "start"}
                  <input class="num-in" type="number" min="1" max="180" value={Math.round((s.durationSec ?? 600) / 60)} onchange={(e) => patchStep(i, { ...s, durationSec: Math.max(1, Number(e.currentTarget.value)) * 60 })} />
                  <span class="unit">min</span>
                {/if}
              {:else if s.kind === "stageAlert"}
                <select value={s.active ? "show" : "clear"} onchange={(e) => patchStep(i, { ...s, active: e.currentTarget.value === "show" })}>
                  <option value="clear">Clear Alert</option>
                  <option value="show">Show Alert</option>
                </select>
                {#if s.active}
                  <input class="txt-in" placeholder="Alert message..." value={s.text ?? ""} oninput={(e) => patchStep(i, { ...s, text: e.currentTarget.value })} />
                {/if}
              {:else if s.kind === "setProp"}
                <select value={s.propId} onchange={(e) => patchStep(i, { ...s, propId: e.currentTarget.value })}>
                  {#each propsList as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
                </select>
                <select value={s.active ? "on" : "off"} onchange={(e) => patchStep(i, { ...s, active: e.currentTarget.value === "on" })}>
                  <option value="on">ON</option>
                  <option value="off">OFF</option>
                </select>
              {:else if s.kind === "clearAllProps"}
                <input class="txt-in" placeholder="Group filter (empty = all)..." value={s.groupFilter ?? ""} oninput={(e) => patchStep(i, { ...s, groupFilter: e.currentTarget.value || null })} />
              {:else if s.kind === "previewSection"}
                <input class="txt-in" placeholder="Section name..." value={s.sectionTitle} oninput={(e) => patchStep(i, { ...s, sectionTitle: e.currentTarget.value })} />
                <label class="chk"><input type="checkbox" checked={s.autoLive} onchange={(e) => patchStep(i, { ...s, autoLive: e.currentTarget.checked })} /> Live</label>
              {:else if s.kind === "luxoraCue"}
                <LuxoraCuePicker
                  cue={s.cue}
                  scenes={luxStatus?.scenes ?? []}
                  chasers={luxStatus?.chasers ?? []}
                  showfiles={luxStatus?.showfiles ?? []}
                  allowClear={false}
                  onChange={(next) => { if (next) patchStep(i, { kind: "luxoraCue", cue: next }); }}
                />
              {/if}
            </div>
            <button class="btn-icon" onclick={() => (steps = steps.filter((_, idx) => idx !== i))}>×</button>
          </div>
        {:else}
          <div class="empty">No steps yet. Add at least one step above.</div>
        {/each}
      </div>
    </div>

    <div class="m-ftr">
      {#if onDelete}<button class="btn del" onclick={onDelete}>Delete</button>{/if}
      <div class="sp"></div>
      <button class="btn" onclick={onClose}>Cancel</button>
      <button class="btn primary" disabled={!name.trim() || steps.length === 0} onclick={() => onSave({ ...macro, name: name.trim(), color, icon, steps })}>Save Pad</button>
    </div>
  </div>
</div>

<style>
  .modal-backdrop { position: fixed; inset: 0; z-index: 90; background: rgba(0, 0, 0, 0.65); display: flex; align-items: center; justify-content: center; }
  .pad-modal { width: 460px; max-width: 94vw; border-radius: 10px; border: 1px solid var(--border-strong); background: var(--bg-panel); box-shadow: 0 20px 50px rgba(0,0,0,0.6); display: flex; flex-direction: column; overflow: hidden; }
  .m-hdr, .m-ftr { display: flex; align-items: center; gap: 8px; padding: 10px 14px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); font-weight: 600; font-size: 13px; }
  .m-ftr { border-top: 1px solid var(--border-hairline); border-bottom: none; }
  .m-hdr { justify-content: space-between; }
  .m-body { padding: 12px 14px; display: flex; flex-direction: column; gap: 10px; max-height: 70vh; overflow-y: auto; }
  .row-top { display: flex; flex-direction: column; gap: 8px; }
  .in-name { height: 30px; padding: 0 10px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-well); color: var(--text-primary); font-size: 13px; font-weight: 600; }
  .pick-row { display: flex; gap: 6px; align-items: center; }
  .ic-btn { width: 28px; height: 26px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); cursor: pointer; }
  .ic-btn.sel { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .c-btn { width: 20px; height: 20px; border-radius: 50%; border: 2px solid transparent; cursor: pointer; }
  .c-btn.sel { border-color: #fff; }
  .steps-hdr { display: flex; align-items: center; justify-content: space-between; font-size: 11.5px; font-weight: 600; color: var(--text-secondary); }
  .add-sel { height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .steps-list { display: flex; flex-direction: column; gap: 6px; }
  .step-card { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .s-tag { font-size: 10.5px; font-weight: 600; color: var(--text-secondary); min-width: 86px; }
  .s-ctrl { flex: 1; display: flex; align-items: center; gap: 6px; min-width: 0; }
  .s-ctrl select, .txt-in, .num-in { height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11.5px; }
  .txt-in { flex: 1; min-width: 0; }
  .num-in { width: 52px; }
  .unit, .chk { font-size: 11px; color: var(--text-secondary); display: inline-flex; align-items: center; gap: 3px; }
  .empty { text-align: center; padding: 14px; font-size: 11.5px; color: var(--text-muted); }
  .sp { flex: 1; }
  .btn.primary { background: rgba(59, 130, 246, 0.28); border-color: var(--accent-preview); color: #eff6ff; }
  .btn.del { border-color: rgba(220, 38, 38, 0.5); color: #fca5a5; }
</style>
