<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { api } from "../../lib/ipc";
  import { scheduleSearchApi, type SongMatchCandidate } from "../../lib/scheduleSearchApi";
  import { fmtMod } from "../../lib/shortcuts";
  import type { PresentationItem, ProjectionSnapshot, StatePayload } from "../../lib/types";
  import SchedulePasteListPane from "./SchedulePasteListPane.svelte";

  interface Props {
    library: PresentationItem[];
    onClose: () => void;
    onRunAction: (promise: Promise<StatePayload>, notice?: string) => void;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
  }

  let { library, onClose, onRunAction, onSnapshot }: Props = $props();

  let mode = $state<"single" | "batch">("single");
  let query = $state("");
  let singleResults = $state<SongMatchCandidate[]>([]);
  let selectedIdx = $state(0);
  let rawList = $state("");
  let busy = $state(false);
  let searchEl = $state<HTMLInputElement | null>(null);

  onMount(() => { setTimeout(() => searchEl?.focus(), 10); });

  let fallbackResults = $derived<SongMatchCandidate[]>(
    library.slice(0, 14).map((i) => ({
      itemId: i.id,
      title: i.title,
      kind: i.kind,
      slideCount: i.slides.length,
      score: 100,
      matchedIn: "title",
      matchedSnippet: i.slides[0]?.lines.split("\n")[0]?.trim() || null,
    })),
  );
  let activeResults = $derived(query.trim() ? singleResults : fallbackResults);

  $effect(() => {
    const q = query.trim();
    if (mode !== "single") return;
    if (!q) { singleResults = []; selectedIdx = 0; return; }
    const timer = setTimeout(() => {
      void scheduleSearchApi.smartSearchItems(q, 14).then((res) => {
        singleResults = res;
        selectedIdx = 0;
      }).catch(() => {});
    }, 55);
    return () => clearTimeout(timer);
  });

  function switchMode(next: "single" | "batch") {
    mode = next;
    if (next === "single") setTimeout(() => searchEl?.focus(), 15);
  }

  function handleSinglePaste(e: ClipboardEvent) {
    const pasted = e.clipboardData?.getData("text") ?? "";
    if (pasted.split(/\r?\n/).filter((l) => l.trim().length > 0).length >= 2) {
      e.preventDefault();
      rawList = pasted;
      switchMode("batch");
    }
  }

  function addSingle(cand: SongMatchCandidate, opts: { keepOpen?: boolean; preview?: boolean } = {}) {
    onRunAction(api.addToSchedule(cand.itemId), `Added "${cand.title}" to Schedule`);
    if (opts.preview) onRunAction(api.selectPreviewItem(cand.itemId, 0));
    if (opts.keepOpen) { query = ""; searchEl?.focus(); } else { onClose(); }
  }

  function onSingleKeydown(e: KeyboardEvent) {
    if (e.key === "ArrowDown") {
      e.preventDefault();
      if (activeResults.length) selectedIdx = (selectedIdx + 1) % activeResults.length;
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      if (activeResults.length) selectedIdx = (selectedIdx - 1 + activeResults.length) % activeResults.length;
    } else if (e.key === "Enter" && activeResults[selectedIdx]) {
      e.preventDefault();
      addSingle(activeResults[selectedIdx], { keepOpen: e.metaKey || e.ctrlKey, preview: e.shiftKey });
    }
  }

  async function addBatchToSchedule(ids: string[]) {
    if (!ids.length || busy) return;
    busy = true;
    try {
      const snap = await scheduleSearchApi.addManyToSchedule(ids);
      onSnapshot(snap, `Added ${ids.length} item(s) to Schedule`);
      onClose();
    } finally { busy = false; }
  }

  const scoreClass = (s: number) => (s >= 75 ? "sc-hi" : s >= 50 ? "sc-mid" : "sc-lo");
</script>

<div class="qs-backdrop" role="presentation" onclick={onClose}>
  <div class="qs-modal" role="dialog" aria-modal="true" aria-label="Quick Search Schedule" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <header class="qs-head">
      <div class="qs-tabs" role="tablist">
        <button type="button" class="qs-tab" class:active={mode === "single"} onclick={() => switchMode("single")}><Icon name="search" size={12} /> Quick Search</button>
        <button type="button" class="qs-tab" class:active={mode === "batch"} onclick={() => switchMode("batch")}><Icon name="clipboard-paste" size={12} /> Paste List</button>
      </div>
      <div class="qs-head-r">
        <kbd class="qs-kbd">{fmtMod("K")}</kbd>
        <button type="button" class="btn-icon" title="Close" onclick={onClose}><Icon name="x" size={13} /></button>
      </div>
    </header>

    {#if mode === "single"}
      <div class="qs-search-bar">
        <Icon name="search" size={14} />
        <input bind:this={searchEl} class="qs-input" type="search" placeholder="Cari judul / potongan lirik, atau paste daftar WA..." bind:value={query} onpaste={handleSinglePaste} onkeydown={onSingleKeydown} />
      </div>
      <div class="qs-list scroll-area">
        {#each activeResults as cand, i (cand.itemId)}
          <div
            class="qs-row"
            class:sel={i === selectedIdx}
            role="button"
            tabindex="0"
            onmouseenter={() => (selectedIdx = i)}
            onclick={() => addSingle(cand)}
            onkeydown={(e) => { if (e.key === "Enter" || e.key === " ") { e.preventDefault(); addSingle(cand); } }}
          >
            <div class="qs-row-main">
              <div class="qs-row-top">
                <span class="qs-title">{cand.title}</span>
                <span class="qs-meta tabular">{cand.kind} • {cand.slideCount} sl</span>
                {#if query.trim()}<span class="qs-score tabular {scoreClass(cand.score)}">{cand.score}%</span>{/if}
              </div>
              {#if cand.matchedSnippet}<div class="qs-snip">{cand.matchedSnippet}</div>{/if}
            </div>
            <div class="qs-row-btns">
              <button type="button" class="qs-mini" title="Add & Preview" onclick={(e) => { e.stopPropagation(); addSingle(cand, { preview: true }); }}>Preview</button>
              <button type="button" class="qs-mini pri" title="Add to Schedule" onclick={(e) => { e.stopPropagation(); addSingle(cand); }}>+ Add</button>
            </div>
          </div>
        {:else}
          <div class="qs-empty">Tidak ada lagu/item yang cocok untuk "{query.trim()}".</div>
        {/each}
      </div>
      <footer class="qs-foot">
        <span><kbd>↑↓</kbd> pilih • <kbd>↵</kbd> tambah • <kbd>⇧↵</kbd> tambah &amp; preview • <kbd>{fmtMod("↵")}</kbd> tambah lagi</span>
        <span class="qs-hint">Tips: Paste daftar multi-baris langsung di sini</span>
      </footer>
    {:else}
      <SchedulePasteListPane {rawList} {busy} onChangeRaw={(v) => (rawList = v)} onAddMany={(ids) => void addBatchToSchedule(ids)} />
    {/if}
  </div>
</div>

<style>
  .qs-backdrop { position: fixed; inset: 0; z-index: 95; background: var(--backdrop-scrim); display: flex; align-items: flex-start; justify-content: center; padding-top: 9vh; }
  .qs-modal { width: min(600px, 92vw); max-height: 76vh; display: flex; flex-direction: column; background: var(--bg-modal); border: 1px solid var(--border-strong); border-radius: 9px; box-shadow: var(--shadow-modal); overflow: hidden; }
  .qs-head { display: flex; align-items: center; justify-content: space-between; padding: 7px 10px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-header); }
  .qs-tabs { display: flex; gap: 4px; }
  .qs-tab { display: inline-flex; align-items: center; gap: 5px; height: 24px; padding: 0 9px; border: 1px solid transparent; border-radius: 5px; background: transparent; color: var(--text-secondary); font-size: 11.5px; font-weight: 500; cursor: pointer; }
  .qs-tab:hover { color: var(--text-primary); background: var(--bg-row-hover); }
  .qs-tab.active { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .qs-head-r { display: flex; align-items: center; gap: 6px; }
  .qs-kbd, .qs-foot kbd { padding: 1px 5px; border-radius: 4px; background: var(--kbd-bg); border: 1px solid var(--kbd-border); box-shadow: var(--kbd-shadow); font-family: var(--font-mono); font-size: 10px; color: var(--text-secondary); }
  .qs-search-bar { display: flex; align-items: center; gap: 8px; padding: 8px 12px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); color: var(--text-muted); }
  .qs-input { flex: 1; border: none; background: transparent; color: var(--text-primary); font-size: 13.5px; outline: none; }
  .qs-list { flex: 1; min-height: 160px; max-height: 46vh; padding: 4px 0; }
  .qs-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 7px 12px; border-left: 2px solid transparent; cursor: pointer; }
  .qs-row.sel { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .qs-row-main { flex: 1; min-width: 0; }
  .qs-row-top { display: flex; align-items: center; gap: 7px; }
  .qs-title { font-size: 12.5px; font-weight: 500; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .qs-meta { font-size: 10.5px; color: var(--text-muted); flex-shrink: 0; }
  .qs-snip { margin-top: 2px; font-size: 11px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .qs-row-btns { display: flex; gap: 4px; opacity: 0.35; flex-shrink: 0; }
  .qs-row.sel .qs-row-btns, .qs-row:hover .qs-row-btns { opacity: 1; }
  .qs-score { font-size: 10px; font-weight: 600; padding: 1px 5px; border-radius: 3px; flex-shrink: 0; }
  .sc-hi { background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .sc-mid { background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .sc-lo { background: var(--badge-live-bg); color: var(--badge-live-fg); }
  .qs-mini { height: 23px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-primary); font-size: 11px; font-weight: 500; cursor: pointer; }
  .qs-mini:hover { background: var(--bg-control-hover); }
  .qs-mini.pri { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .qs-empty { padding: 26px 14px; text-align: center; font-size: 12px; color: var(--text-muted); }
  .qs-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 7px 12px; border-top: 1px solid var(--border-hairline); background: var(--bg-header); font-size: 10.5px; color: var(--text-secondary); }
  .qs-hint { color: var(--text-muted); }
</style>
