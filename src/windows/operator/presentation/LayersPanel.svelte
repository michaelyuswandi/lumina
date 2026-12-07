<script lang="ts">
  import Icon from "../../../components/ui/Icon.svelte";
  import type { IconName } from "../../../components/ui/IconPaths";
  import type { SlideElement } from "../../../lib/types";

  interface Props {
    elements: SlideElement[];
    selectedIds: string[];
    onSelect: (ids: string[]) => void;
    onUpdateElements: (updater: (els: SlideElement[]) => SlideElement[], recordHistory?: boolean) => void;
  }

  let { elements, selectedIds, onSelect, onUpdateElements }: Props = $props();

  let editingNameId = $state<string | null>(null);
  let nameDraft = $state("");

  // Display top Z-index first (standard pro design tools)
  let sorted = $derived([...elements].sort((a, b) => (b.zIndex ?? 0) - (a.zIndex ?? 0)));

  function iconFor(el: SlideElement): IconName {
    if (el.kind === "text") return "type";
    if (el.kind === "shape") return "shapes";
    return "image";
  }

  function labelFor(el: SlideElement): string {
    if (el.name?.trim()) return el.name;
    if (el.kind === "text") return el.text.trim().slice(0, 22) || "Text Box";
    if (el.kind === "shape") return `Shape (${el.shapeKind})`;
    return "Image";
  }

  function moveLayer(id: string, delta: number) {
    const list = [...sorted];
    const idx = list.findIndex((e) => e.id === id);
    const target = idx + delta;
    if (idx < 0 || target < 0 || target >= list.length) return;
    const [item] = list.splice(idx, 1);
    list.splice(target, 0, item);
    const zMap = new Map(list.map((el, i) => [el.id, list.length - i]));
    onUpdateElements((els) => els.map((el) => ({ ...el, zIndex: zMap.get(el.id) ?? el.zIndex })), true);
  }

  function commitRename(id: string) {
    const clean = nameDraft.trim();
    editingNameId = null;
    onUpdateElements((els) => els.map((el) => (el.id === id ? { ...el, name: clean || null } : el)), true);
  }
</script>

<div class="layers-list">
  {#each sorted as el, idx (el.id)}
    {@const isSel = selectedIds.includes(el.id)}
    <div
      class="layer-row"
      class:sel={isSel}
      class:is-hidden={el.hidden}
      role="button"
      tabindex="0"
      onclick={(e) => {
        if (e.shiftKey) {
          onSelect(isSel ? selectedIds.filter((x) => x !== el.id) : [...selectedIds, el.id]);
        } else {
          onSelect([el.id]);
        }
      }}
      onkeydown={(e) => { if (e.key === "Enter") onSelect([el.id]); }}
    >
      <Icon name={iconFor(el)} size={13} />
      {#if editingNameId === el.id}
        <input
          class="rename-in"
          bind:value={nameDraft}
          onclick={(e) => e.stopPropagation()}
          onblur={() => commitRename(el.id)}
          onkeydown={(e) => { if (e.key === "Enter" || e.key === "Escape") commitRename(el.id); }}
        />
      {:else}
        <span
          class="l-name"
          role="presentation"
          ondblclick={(e) => { e.stopPropagation(); editingNameId = el.id; nameDraft = labelFor(el); }}
        >{labelFor(el)}</span>
      {/if}

      {#if (el.motion?.revealStep ?? 0) > 0}
        <span class="l-step tabular">#{el.motion.revealStep}</span>
      {/if}

      <div class="l-acts">
        <button type="button" class="l-btn" title="Bring Forward" disabled={idx === 0} onclick={(e) => { e.stopPropagation(); moveLayer(el.id, -1); }}>
          <Icon name="arrow-up" size={11} />
        </button>
        <button type="button" class="l-btn" title="Send Backward" disabled={idx === sorted.length - 1} onclick={(e) => { e.stopPropagation(); moveLayer(el.id, 1); }}>
          <Icon name="arrow-down" size={11} />
        </button>
        <button
          type="button"
          class="l-btn"
          class:on={el.locked}
          title={el.locked ? "Unlock Layer" : "Lock Layer"}
          onclick={(e) => { e.stopPropagation(); onUpdateElements((els) => els.map((x) => (x.id === el.id ? { ...x, locked: !x.locked } : x)), true); }}
        >
          <Icon name={el.locked ? "lock" : "unlock"} size={11} />
        </button>
        <button
          type="button"
          class="l-btn"
          class:on={el.hidden}
          title={el.hidden ? "Show Layer" : "Hide Layer"}
          onclick={(e) => { e.stopPropagation(); onUpdateElements((els) => els.map((x) => (x.id === el.id ? { ...x, hidden: !x.hidden } : x)), true); }}
        >
          <Icon name={el.hidden ? "eye-off" : "eye"} size={11} />
        </button>
      </div>
    </div>
  {:else}
    <div class="l-empty">No elements on this slide yet.</div>
  {/each}
</div>

<style>
  .layers-list { display: flex; flex-direction: column; gap: 3px; }
  .layer-row { display: flex; align-items: center; gap: 6px; padding: 5px 6px; border: 1px solid var(--border-hairline); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; cursor: pointer; }
  .layer-row:hover { border-color: var(--border-strong); }
  .layer-row.sel { border-color: var(--accent-preview); background: rgba(59, 130, 246, 0.14); }
  .layer-row.is-hidden { opacity: 0.45; }
  .l-name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .rename-in { flex: 1; min-width: 0; height: 19px; padding: 0 4px; border: 1px solid var(--accent-preview); border-radius: 3px; background: var(--bg-app); color: var(--text-primary); font-size: 11px; }
  .l-step { font-size: 9px; padding: 0 4px; border-radius: 3px; background: rgba(245, 158, 11, 0.25); color: #fcd34d; }
  .l-acts { display: flex; align-items: center; gap: 2px; }
  .l-btn { width: 18px; height: 18px; padding: 0; border: none; border-radius: 3px; background: transparent; color: var(--text-muted); cursor: pointer; display: inline-flex; align-items: center; justify-content: center; }
  .l-btn:hover:not(:disabled) { background: rgba(255,255,255,0.08); color: var(--text-primary); }
  .l-btn.on { color: #fbbf24; }
  .l-btn:disabled { opacity: 0.25; cursor: not-allowed; }
  .l-empty { padding: 20px 8px; text-align: center; font-size: 11px; color: var(--text-muted); }
</style>
