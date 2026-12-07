<script lang="ts">
  import { onMount } from "svelte";
  import IconButton from "../../../components/ui/IconButton.svelte";
  import { api } from "../../../lib/ipc";
  import { createDefaultElement } from "../../../lib/presentationTypes";
  import type { BibleVerse, SlideElement } from "../../../lib/types";

  interface Props {
    onInsertElements: (els: SlideElement[]) => void;
    onClose: () => void;
  }

  let { onInsertElements, onClose }: Props = $props();
  let query = $state("");
  let version = $state("TB");
  let versions = $state<string[]>([]);
  let results = $state<BibleVerse[]>([]);

  onMount(async () => {
    const st = await api.getBibleStatus();
    versions = st.versions;
    if (st.versions.length > 0 && !st.versions.includes(version)) version = st.versions[0];
    results = await api.searchBible("", version, null, null, null, null);
  });

  async function search() {
    results = await api.searchBible(query.trim(), version === "ALL" ? null : version, null, null, null, null);
  }

  function insertVerse(v: BibleVerse) {
    const card = { ...createDefaultElement("shape", 1), shapeKind: "rounded" as const, xPct: 10, yPct: 20, wPct: 80, hPct: 58, fillColor: "rgba(15, 23, 42, 0.78)", strokeColor: "rgba(255,255,255,0.16)", strokeWidthPx: 2, backdropBlurPx: 14 };
    const body = { ...createDefaultElement("text", 2), xPct: 14, yPct: 25, wPct: 72, hPct: 40, text: `“${v.text}”`, fontFamily: "serif", fontSizePx: 34, fontWeight: 600, italic: true, align: "center" as const };
    const ref = { ...createDefaultElement("text", 3), xPct: 14, yPct: 67, wPct: 72, hPct: 8, text: `${v.book} ${v.chapter}:${v.verse} (${v.version})`, fontSizePx: 22, fontWeight: 700, color: "#fbbf24", align: "right" as const };
    onInsertElements([card, body, ref]);
    onClose();
  }
</script>

<div class="modal-backdrop" role="presentation" onclick={onClose}>
  <div class="sc-modal" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <header class="sc-head">
      <span>Insert Scripture Block</span>
      <IconButton icon="x" tooltip="Close" variant="ghost" onclick={onClose} />
    </header>
    <div class="sc-bar">
      <input class="sc-in" type="search" placeholder="Search verse (e.g. Yoh 3:16 or kasih)…" bind:value={query} oninput={() => void search()} />
      <select class="sc-ver" bind:value={version} onchange={() => void search()}>
        <option value="ALL">All</option>
        {#each versions as ver (ver)}<option value={ver}>{ver}</option>{/each}
      </select>
    </div>
    <div class="scroll-area sc-list">
      {#each results as v (`${v.version}-${v.book}-${v.chapter}-${v.verse}`)}
        <button type="button" class="sc-row" onclick={() => insertVerse(v)}>
          <div class="sc-ref">{v.book} {v.chapter}:{v.verse} <span class="sc-v">{v.version}</span></div>
          <div class="sc-txt">{v.text}</div>
        </button>
      {:else}
        <div class="sc-empty">No verses found.</div>
      {/each}
    </div>
  </div>
</div>

<style>
  .modal-backdrop { position: fixed; inset: 0; z-index: 120; background: rgba(0, 0, 0, 0.65); display: flex; align-items: center; justify-content: center; }
  .sc-modal { width: min(460px, 92vw); max-height: 75vh; background: var(--bg-panel); border: 1px solid var(--border-strong); border-radius: 8px; display: flex; flex-direction: column; overflow: hidden; box-shadow: 0 20px 50px rgba(0,0,0,0.65); }
  .sc-head { display: flex; align-items: center; justify-content: space-between; padding: 8px 12px; border-bottom: 1px solid var(--border-hairline); font-size: 12.5px; font-weight: 600; }
  .sc-bar { display: flex; gap: 6px; padding: 8px 12px; border-bottom: 1px solid var(--border-hairline); }
  .sc-in { flex: 1; height: 26px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; }
  .sc-ver { width: 68px; height: 26px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
  .sc-list { padding: 4px 0; max-height: 360px; }
  .sc-row { width: 100%; padding: 7px 12px; border: none; border-bottom: 1px solid rgba(255,255,255,0.04); background: transparent; text-align: left; cursor: pointer; display: flex; flex-direction: column; gap: 2px; }
  .sc-row:hover { background: var(--bg-row-selected); }
  .sc-ref { font-size: 11.5px; font-weight: 600; color: #93c5fd; }
  .sc-v { font-size: 9.5px; color: var(--text-muted); margin-left: 4px; }
  .sc-txt { font-size: 11px; color: var(--text-secondary); line-height: 1.35; }
  .sc-empty { padding: 24px; text-align: center; font-size: 11.5px; color: var(--text-muted); }
</style>
