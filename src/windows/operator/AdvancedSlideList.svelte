<script lang="ts">
  import type { Slide } from "../../lib/types";

  interface Props {
    slides: Slide[];
    selectedIndex: number;
    onSelect: (idx: number) => void;
    onChangeSlides: (next: Slide[]) => void;
  }

  let { slides, selectedIndex, onSelect, onChangeSlides }: Props = $props();

  const presetTags = ["V1", "V2", "V3", "PC", "C", "B", "T", "Intro", "Outro"];

  let current = $derived(slides[selectedIndex] ?? null);

  function nextSlideLabel(): string {
    if (!current) return `V${slides.length + 1}`;
    const base = current.label.replace(/\(\d+\)$/, "").trim() || "S";
    const re = new RegExp(`^${base.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}(?:\\((\\d+)\\))?$`, "i");
    let maxNum = 0;
    for (const s of slides) {
      const m = s.label.trim().match(re);
      if (m) maxNum = Math.max(maxNum, m[1] ? Number(m[1]) : 1);
    }
    return maxNum > 0 ? `${base}(${maxNum + 1})` : base;
  }

  function addSlide() {
    const idx = slides.length + 1;
    const nextSlide: Slide = {
      id: `s-${Date.now()}-${idx}`,
      label: nextSlideLabel(),
      lines: "",
      backgroundMediaId: null,
      styleOverride: null,
    };
    const copy = [...slides];
    copy.splice(selectedIndex + 1, 0, nextSlide);
    onChangeSlides(copy);
    onSelect(selectedIndex + 1);
  }

  function duplicateSlide() {
    if (!current) return;
    const clone: Slide = {
      ...current,
      id: `s-${Date.now()}`,
      styleOverride: current.styleOverride ? { ...current.styleOverride } : null,
    };
    const copy = [...slides];
    copy.splice(selectedIndex + 1, 0, clone);
    onChangeSlides(copy);
    onSelect(selectedIndex + 1);
  }

  function removeSlide() {
    if (slides.length <= 1) return;
    const copy = slides.filter((_, i) => i !== selectedIndex);
    onChangeSlides(copy);
    onSelect(Math.max(0, selectedIndex - 1));
  }

  function moveSlide(delta: number) {
    const target = selectedIndex + delta;
    if (target < 0 || target >= slides.length) return;
    const copy = [...slides];
    const [item] = copy.splice(selectedIndex, 1);
    copy.splice(target, 0, item);
    onChangeSlides(copy);
    onSelect(target);
  }

  function updateField(patch: Partial<Slide>) {
    const copy = slides.map((s, i) => (i === selectedIndex ? { ...s, ...patch } : s));
    onChangeSlides(copy);
  }
</script>

<div class="adv-wrap">
  <div class="adv-toolbar">
    <button type="button" class="btn btn-compact" onclick={addSlide}>+ Slide</button>
    <button type="button" class="btn btn-compact" disabled={!current} onclick={duplicateSlide}>
      Duplicate
    </button>
    <button type="button" class="btn btn-compact" disabled={selectedIndex <= 0} onclick={() => moveSlide(-1)}>
      ↑
    </button>
    <button
      type="button"
      class="btn btn-compact"
      disabled={selectedIndex >= slides.length - 1}
      onclick={() => moveSlide(1)}
    >
      ↓
    </button>
    <button
      type="button"
      class="btn btn-compact danger"
      disabled={slides.length <= 1}
      onclick={removeSlide}
    >
      Delete
    </button>
  </div>

  <div class="adv-split">
    <div class="slide-rail scroll-area">
      {#each slides as s, idx (`${s.id}-${idx}`)}
        <button
          type="button"
          class="rail-row"
          class:active={idx === selectedIndex}
          onclick={() => onSelect(idx)}
        >
          <span class="rail-num tabular">{idx + 1}</span>
          <span class="rail-tag">{s.label}</span>
          <span class="rail-text">{s.lines || "(empty)"}</span>
          {#if s.backgroundMediaId || s.backgroundPreset || s.styleOverride}
            <span class="custom-dot" title="Custom slide style or background"></span>
          {/if}
        </button>
      {/each}
    </div>

    {#if current}
      <div class="slide-detail">
        <div class="tag-row">
          <span class="lbl">Section</span>
          <select
            class="tag-select"
            value={presetTags.includes(current.label) ? current.label : "__custom"}
            onchange={(e) => {
              if (e.currentTarget.value !== "__custom") {
                updateField({ label: e.currentTarget.value });
              }
            }}
          >
            {#each presetTags as tag (tag)}
              <option value={tag}>{tag}</option>
            {/each}
            {#if !presetTags.includes(current.label)}
              <option value="__custom">{current.label}</option>
            {/if}
          </select>
          <input
            class="tag-input"
            type="text"
            maxlength="8"
            placeholder="Custom"
            value={current.label}
            oninput={(e) => updateField({ label: e.currentTarget.value })}
          />
        </div>

        <textarea
          class="slide-textarea"
          placeholder="Type lyrics for this slide..."
          value={current.lines}
          oninput={(e) => updateField({ lines: e.currentTarget.value })}
        ></textarea>
      </div>
    {/if}
  </div>
</div>

<style>
  .adv-wrap { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 8px; }
  .adv-toolbar { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
  .danger { background: var(--badge-live-bg); border-color: var(--badge-live-border); color: var(--badge-live-fg); font-weight: 600; }
  .danger:hover:not(:disabled) { filter: brightness(1.08); }
  .adv-split { flex: 1; min-height: 0; display: grid; grid-template-columns: 170px minmax(0, 1fr); border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .slide-rail { border-right: 1px solid var(--border-hairline); padding: 4px; display: flex; flex-direction: column; gap: 2px; }
  .rail-row { flex-shrink: 0; display: flex; align-items: center; gap: 5px; width: 100%; padding: 5px 6px; border: none; border-radius: 4px; background: transparent; text-align: left; cursor: pointer; }
  .rail-row:hover { background: var(--bg-row-hover); }
  .rail-row.active { background: var(--bg-row-selected); }
  .rail-num { width: 14px; font-size: 10px; color: var(--text-muted); text-align: right; flex-shrink: 0; }
  .rail-tag { font-family: var(--font-mono); font-size: 10px; font-weight: 600; padding: 1px 4px; border-radius: 3px; background: var(--bg-control); color: var(--text-primary); flex-shrink: 0; }
  .rail-text { flex: 1; min-width: 0; font-size: 11px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .custom-dot { width: 6px; height: 6px; border-radius: 50%; background: var(--accent-preview); flex-shrink: 0; }
  .slide-detail { display: flex; flex-direction: column; gap: 8px; padding: 8px; min-width: 0; }
  .tag-row { display: flex; align-items: center; gap: 6px; }
  .lbl { font-size: 11px; color: var(--text-secondary); }
  .tag-select,
  .tag-input { height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); font-family: var(--font-mono); font-size: 11px; outline: none; }
  .tag-input { width: 72px; }
  .slide-textarea { flex: 1; min-height: 0; width: 100%; padding: 8px; border: 1px solid var(--border-hairline); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-family: var(--font-mono); font-size: 12px; line-height: 1.45; resize: none; outline: none; }
</style>
