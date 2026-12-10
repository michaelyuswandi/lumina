<script lang="ts">
  import { onMount } from "svelte";
  import { scheduleSearchApi, type ScheduleListMatchLine } from "../../lib/scheduleSearchApi";

  interface Props {
    rawList: string;
    busy: boolean;
    onChangeRaw: (val: string) => void;
    onAddMany: (ids: string[]) => void;
  }

  let { rawList, busy, onChangeRaw, onAddMany }: Props = $props();
  let batchLines = $state<ScheduleListMatchLine[]>([]);
  let pickedByLine = $state<Record<number, string>>({});
  let checkedByLine = $state<Record<number, boolean>>({});
  let batchEl = $state<HTMLTextAreaElement | null>(null);

  onMount(() => { setTimeout(() => batchEl?.focus(), 10); });

  $effect(() => {
    const text = rawList;
    if (!text.trim()) { batchLines = []; pickedByLine = {}; checkedByLine = {}; return; }
    const timer = setTimeout(() => {
      void scheduleSearchApi.matchScheduleList(text, 5).then((lines) => {
        batchLines = lines;
        const nextPick: Record<number, string> = {};
        const nextChk: Record<number, boolean> = {};
        for (const l of lines) {
          const top = l.candidates[0];
          if (top) {
            nextPick[l.lineIndex] = pickedByLine[l.lineIndex] && l.candidates.some((c) => c.itemId === pickedByLine[l.lineIndex])
              ? pickedByLine[l.lineIndex] : top.itemId;
            nextChk[l.lineIndex] = checkedByLine[l.lineIndex] ?? top.score >= 48;
          } else { nextChk[l.lineIndex] = false; }
        }
        pickedByLine = nextPick;
        checkedByLine = nextChk;
      }).catch(() => {});
    }, 100);
    return () => clearTimeout(timer);
  });

  let selectedIds = $derived(
    batchLines.filter((l) => checkedByLine[l.lineIndex] && pickedByLine[l.lineIndex]).map((l) => pickedByLine[l.lineIndex]),
  );
  const scoreClass = (s: number) => (s >= 75 ? "sc-hi" : s >= 50 ? "sc-mid" : "sc-lo");
</script>

<div class="qs-batch-wrap">
  <textarea
    bind:this={batchEl}
    class="qs-textarea"
    rows="4"
    placeholder={"Paste daftar lagu (contoh):\n1. Slamat2 datang\n2. Gita surga bergema\n3. Dia lahir utk kami\n4. Jingle bel lonceng berbunyi"}
    value={rawList}
    oninput={(e) => onChangeRaw((e.currentTarget as HTMLTextAreaElement).value)}
  ></textarea>
</div>
<div class="qs-list scroll-area">
  {#each batchLines as line (line.lineIndex)}
    {@const pickedId = pickedByLine[line.lineIndex]}
    {@const pickedCand = line.candidates.find((c) => c.itemId === pickedId) ?? line.candidates[0]}
    <div class="qs-b-row" class:unmatched={!line.candidates.length}>
      <input type="checkbox" disabled={!line.candidates.length} bind:checked={checkedByLine[line.lineIndex]} />
      <div class="qs-b-col">
        <div class="qs-b-query">
          <span class="qs-b-raw">{line.cleanedQuery}</span>
          {#if pickedCand}
            <span class="qs-score tabular {scoreClass(pickedCand.score)}">{pickedCand.score}%</span>
          {:else}
            <span class="qs-score sc-none">Tidak ditemukan</span>
          {/if}
        </div>
        {#if line.candidates.length}
          <select class="qs-select" value={pickedId} onchange={(e) => { pickedByLine = { ...pickedByLine, [line.lineIndex]: (e.currentTarget as HTMLSelectElement).value }; checkedByLine = { ...checkedByLine, [line.lineIndex]: true }; }}>
            {#each line.candidates as c (c.itemId)}
              <option value={c.itemId}>{c.title} ({c.score}% • {c.slideCount} sl)</option>
            {/each}
          </select>
          {#if pickedCand?.matchedSnippet && pickedCand.matchedIn !== "title"}
            <div class="qs-snip">Lirik: {pickedCand.matchedSnippet}</div>
          {/if}
        {/if}
      </div>
    </div>
  {:else}
    <div class="qs-empty">Paste daftar lagu dari WhatsApp atau catatan ibadah di atas.</div>
  {/each}
</div>
<footer class="qs-foot">
  <span class="tabular">{selectedIds.length} dari {batchLines.length} baris dipilih</span>
  <div class="qs-foot-acts">
    {#if rawList.trim()}<button type="button" class="qs-mini" onclick={() => onChangeRaw("")}>Clear</button>{/if}
    <button type="button" class="qs-mini pri" disabled={!selectedIds.length || busy} onclick={() => onAddMany(selectedIds)}>
      Add {selectedIds.length} to Schedule
    </button>
  </div>
</footer>

<style>
  .qs-batch-wrap { padding: 8px 10px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); }
  .qs-textarea { width: 100%; box-sizing: border-box; resize: vertical; min-height: 76px; padding: 7px 9px; border: 1px solid var(--border-strong); border-radius: 6px; background: var(--bg-panel); color: var(--text-primary); font-family: var(--font-sans); font-size: 12px; line-height: 1.45; outline: none; }
  .qs-textarea:focus { border-color: var(--accent-preview); }
  .qs-list { flex: 1; min-height: 160px; max-height: 46vh; padding: 4px 0; }
  .qs-b-row { display: flex; align-items: flex-start; gap: 8px; padding: 7px 12px; border-bottom: 1px solid var(--border-hairline); }
  .qs-b-row.unmatched { opacity: 0.7; }
  .qs-b-col { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 4px; }
  .qs-b-query { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .qs-b-raw { font-size: 11.5px; font-weight: 500; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .qs-select { height: 25px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; outline: none; }
  .qs-snip { font-size: 11px; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .qs-score { font-size: 10px; font-weight: 600; padding: 1px 5px; border-radius: 3px; flex-shrink: 0; }
  .sc-hi { background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .sc-mid { background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .sc-lo, .sc-none { background: var(--badge-live-bg); color: var(--badge-live-fg); }
  .qs-mini { height: 23px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-primary); font-size: 11px; font-weight: 500; cursor: pointer; }
  .qs-mini:hover:not(:disabled) { background: var(--bg-control-hover); }
  .qs-mini.pri { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .qs-mini:disabled { opacity: 0.45; cursor: default; }
  .qs-empty { padding: 26px 14px; text-align: center; font-size: 12px; color: var(--text-muted); }
  .qs-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 7px 12px; border-top: 1px solid var(--border-hairline); background: var(--bg-header); font-size: 10.5px; color: var(--text-secondary); }
  .qs-foot-acts { display: flex; gap: 6px; }
</style>
