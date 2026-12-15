<script lang="ts">
  import IconButton from "../../../components/ui/IconButton.svelte";
  import { computeEffectiveDelays, recomputeBuildOrder, sortBuildElements } from "../../../lib/buildOrder";
  import type { BuildTrigger, SlideElement } from "../../../lib/types";

  interface Props {
    elements: SlideElement[];
    selectedIds: string[];
    onSelect: (ids: string[]) => void;
    onUpdateElements: (updater: (els: SlideElement[]) => SlideElement[], recordHistory?: boolean) => void;
    onStepPreview?: (step: number | null) => void;
  }

  let { elements, selectedIds, onSelect, onUpdateElements, onStepPreview }: Props = $props();

  let ordered = $derived(sortBuildElements(elements));
  let delays = $derived(computeEffectiveDelays(elements));
  let maxStep = $derived(ordered.reduce((m, e) => Math.max(m, e.motion?.revealStep ?? 0), 0));
  let testStep = $state<number | null>(null);
  let dragId = $state<string | null>(null);

  function labelFor(el: SlideElement): string {
    if (el.name?.trim()) return el.name;
    if (el.kind === "text") return el.text.trim().slice(0, 18) || "Text";
    return el.kind.toUpperCase();
  }

  function setTrigger(id: string, trigger: BuildTrigger) {
    onUpdateElements((els) => {
      const next = els.map((e) => (e.id === id ? { ...e, motion: { ...e.motion, trigger } } : e));
      return recomputeBuildOrder(sortBuildElements(next).map((x) => x.id), next);
    }, true);
  }

  function moveBuild(fromId: string, toId: string) {
    if (fromId === toId) return;
    const ids = ordered.map((e) => e.id);
    const fi = ids.indexOf(fromId);
    const ti = ids.indexOf(toId);
    if (fi < 0 || ti < 0) return;
    const [m] = ids.splice(fi, 1);
    ids.splice(ti, 0, m);
    onUpdateElements((els) => recomputeBuildOrder(ids, els), true);
  }

  function stepTo(s: number | null) {
    testStep = s;
    onStepPreview?.(s);
  }
</script>

<div class="bo-wrap">
  <div class="bo-ctrl">
    <IconButton icon="skip-back" tooltip="Reset Step 0" variant="ghost" onclick={() => stepTo(0)} />
    <IconButton icon="chevron-left" tooltip="Prev Step" variant="ghost" disabled={testStep === null || testStep <= 0} onclick={() => stepTo(Math.max(0, (testStep ?? 0) - 1))} />
    <span class="bo-step-lbl tabular">{testStep === null ? "All" : `Step ${testStep}/${maxStep}`}</span>
    <IconButton icon="chevron-right" tooltip="Next Step" variant="ghost" disabled={testStep !== null && testStep >= maxStep} onclick={() => stepTo(testStep === null ? 0 : Math.min(maxStep, testStep + 1))} />
    {#if testStep !== null}
      <IconButton icon="x" tooltip="Exit Step Preview" variant="ghost" onclick={() => stepTo(null)} />
    {/if}
  </div>

  <div class="bo-list">
    {#each ordered as el (el.id)}
      {@const trig = el.motion?.trigger ?? "onClick"}
      {@const effDelay = delays.get(el.id) ?? 0}
      {@const dur = el.motion?.durationMs ?? 380}
      {@const step = el.motion?.revealStep ?? 0}
      <div
        class="bo-row"
        class:sel={selectedIds.includes(el.id)}
        class:indent={trig !== "onClick"}
        role="button"
        tabindex="0"
        onpointerdown={() => (dragId = el.id)}
        onpointerenter={() => { if (dragId && dragId !== el.id) { moveBuild(dragId, el.id); dragId = el.id; } }}
        onpointerup={() => (dragId = null)}
        onclick={() => onSelect([el.id])}
        onkeydown={(e) => { if (e.key === "Enter") onSelect([el.id]); }}
      >
        <div class="bo-top">
          <span class="bo-badge tabular">{trig === "onClick" ? `C${step}` : trig === "withPrevious" ? "With" : "After"}</span>
          <span class="bo-name">{labelFor(el)}</span>
          <select class="bo-trig" value={trig} onclick={(e) => e.stopPropagation()} onchange={(e) => setTrigger(el.id, e.currentTarget.value as BuildTrigger)}>
            <option value="onClick">On Click</option>
            <option value="withPrevious">With Prev</option>
            <option value="afterPrevious">After Prev</option>
          </select>
        </div>
        <div class="bo-bar-track" title="Delay {effDelay}ms • Duration {dur}ms">
          <div class="bo-bar-fill" style:margin-left="{Math.min(70, effDelay / 25)}%" style:width="{Math.max(10, Math.min(100, dur / 20))}%"></div>
        </div>
      </div>
    {:else}
      <div class="bo-empty">No elements to animate.</div>
    {/each}
  </div>
</div>

<style>
  .bo-wrap { display: flex; flex-direction: column; gap: 8px; }
  .bo-ctrl { display: flex; align-items: center; justify-content: space-between; padding: 4px 6px; border: 1px solid var(--border-hairline); border-radius: 5px; background: var(--bg-well); }
  .bo-step-lbl { font-size: 11px; font-weight: 600; color: var(--text-primary); }
  .bo-list { display: flex; flex-direction: column; gap: 4px; }
  .bo-row { padding: 5px 6px; border: 1px solid var(--border-hairline); border-radius: 5px; background: var(--bg-well); cursor: pointer; display: flex; flex-direction: column; gap: 4px; user-select: none; }
  .bo-row.indent { margin-left: 12px; border-left: 2px solid var(--accent-preview); }
  .bo-row.sel { border-color: var(--accent-preview); background: rgba(59,130,246,0.14); }
  .bo-top { display: flex; align-items: center; gap: 5px; }
  .bo-badge { font-size: 9px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: rgba(245, 158, 11, 0.25); color: #fcd34d; }
  .bo-name { flex: 1; min-width: 0; font-size: 11px; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .bo-trig { height: 20px; border: 1px solid var(--border-strong); border-radius: 3px; background: var(--bg-panel); color: var(--text-secondary); font-size: 10px; }
  .bo-bar-track { height: 4px; border-radius: 2px; background: rgba(255,255,255,0.08); overflow: hidden; }
  .bo-bar-fill { height: 100%; border-radius: 2px; background: var(--accent-preview); }
  .bo-empty { padding: 20px 8px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
