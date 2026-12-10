<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { beginLuminaDrag } from "../../lib/drag";
  import { api, pickBibleFile } from "../../lib/ipc";
  import type { BibleBookInfo, BibleStatus, BibleVerse } from "../../lib/types";

  let query = $state("");
  let version = $state("TB");
  let selectedBook = $state("");
  let selectedChapter = $state(1);
  let verseFrom = $state("");
  let verseTo = $state("");
  let books = $state<BibleBookInfo[]>([]);
  let status = $state<BibleStatus>({ totalVerses: 0, versions: [] });
  let results = $state<BibleVerse[]>([]);
  let selectedKeys = $state<string[]>([]);
  let lastClickIdx = $state<number | null>(null);
  let importName = $state("TB");
  let showImport = $state(false);
  let notice = $state<string | null>(null);

  let currentBookInfo = $derived(books.find((b) => b.book === selectedBook) ?? null);
  let chapterCount = $derived(currentBookInfo?.chapters ?? 1);
  let vKey = (v: BibleVerse) => `${v.version}-${v.book}-${v.chapter}-${v.verse}`;

  let activeBatch = $derived.by(() => {
    if (selectedKeys.length > 0) {
      const set = new Set(selectedKeys);
      const picked = results.filter((v) => set.has(vKey(v)));
      if (picked.length > 0) return picked;
    }
    return results.length > 1 && (query.trim() !== "" || selectedBook !== "") ? results : [];
  });

  let batchLabel = $derived.by(() => {
    if (activeBatch.length === 0) return "";
    const a = activeBatch[0];
    const b = activeBatch[activeBatch.length - 1];
    return a.chapter === b.chapter && a.book === b.book
      ? `${a.book} ${a.chapter}:${a.verse}-${b.verse}`
      : `${a.book} ${a.chapter}:${a.verse}–${b.chapter}:${b.verse}`;
  });

  async function refreshMeta() {
    const [st, bks] = await Promise.all([
      api.getBibleStatus(),
      api.listBibleBooks(version === "ALL" ? null : version),
    ]);
    status = st;
    books = bks;
    if (st.versions.length > 0 && version !== "ALL" && !st.versions.includes(version)) {
      version = st.versions[0];
    }
  }

  async function runSearch() {
    const q = query.trim();
    const ver = version === "ALL" ? null : version;
    const vs = verseFrom.trim() ? Number(verseFrom) || null : null;
    const ve = verseTo.trim() ? Number(verseTo) || null : null;
    results = await api.searchBible(q, ver, selectedBook || null, selectedBook ? selectedChapter : null, vs, ve);
    selectedKeys = [];
    lastClickIdx = null;
  }

  async function handleImport() {
    const path = await pickBibleFile();
    if (!path) return;
    notice = "Importing Bible…";
    try {
      const ver = importName.trim() || "TB";
      status = await api.importBibleFile(path, ver);
      version = ver;
      showImport = false;
      await refreshMeta();
      await runSearch();
      notice = `Imported ${ver} (${status.totalVerses} verses)`;
    } catch (err) {
      notice = `Error: ${err instanceof Error ? err.message : String(err)}`;
    }
  }

  function selectBook(book: string) {
    selectedBook = book;
    selectedChapter = 1;
    query = "";
    verseFrom = "";
    verseTo = "";
  }

  function clickVerseRow(v: BibleVerse, idx: number, e: MouseEvent) {
    if (e.shiftKey && lastClickIdx !== null) {
      const [lo, hi] = idx >= lastClickIdx ? [lastClickIdx, idx] : [idx, lastClickIdx];
      selectedKeys = results.slice(lo, hi + 1).map(vKey);
      return;
    }
    if (e.metaKey || e.ctrlKey) {
      const k = vKey(v);
      selectedKeys = selectedKeys.includes(k) ? selectedKeys.filter((x) => x !== k) : [...selectedKeys, k];
      lastClickIdx = idx;
      return;
    }
    selectedKeys = [vKey(v)];
    lastClickIdx = idx;
    void api.projectBibleVerses([v], "preview");
  }

  $effect(() => {
    query; version; selectedBook; selectedChapter; verseFrom; verseTo;
    const t = setTimeout(() => void runSearch(), 80);
    return () => clearTimeout(t);
  });

  onMount(() => { void refreshMeta(); });
</script>

<div class="bible-split">
  <aside class="bible-rail">
    <div class="rail-top">
      <select class="b-ver" bind:value={version} onchange={() => void refreshMeta()}>
        <option value="ALL">All Versions</option>
        {#each status.versions as ver (ver)}<option value={ver}>{ver}</option>{/each}
      </select>
      <button type="button" class="b-imp-btn" title="Import Bible File" onclick={() => (showImport = !showImport)}>
        <Icon name="folder-input" size={11} />
      </button>
    </div>

    {#if showImport}
      <div class="imp-box">
        <input class="b-tag" type="text" placeholder="Ver" bind:value={importName} />
        <button class="btn btn-compact" onclick={() => void handleImport()}>Choose File</button>
      </div>
    {/if}

    <div class="rail-cols">
      <div class="books-col scroll-area">
        <button type="button" class="bk-btn" class:active={selectedBook === ""} onclick={() => selectBook("")}>Semua Kitab</button>
        {#each books as b (b.book)}
          <button type="button" class="bk-btn" class:active={selectedBook === b.book} onclick={() => selectBook(b.book)}>{b.book}</button>
        {/each}
      </div>

      {#if selectedBook}
        <div class="ch-col scroll-area">
          <div class="ch-grid">
            {#each Array.from({ length: chapterCount }, (_, i) => i + 1) as ch (ch)}
              <button type="button" class="ch-btn tabular" class:active={selectedChapter === ch} onclick={() => { selectedChapter = ch; verseFrom = ""; verseTo = ""; }}>
                {ch}
              </button>
            {/each}
          </div>
        </div>
      {/if}
    </div>

    <div class="rail-foot tabular">{status.totalVerses.toLocaleString()} verses</div>
  </aside>

  <div class="bible-main">
    <div class="bible-top">
      <input class="b-search" type="search" placeholder="Yoh 3:3-7, yohan 3 3-7, atau cari kata..." bind:value={query} />
      {#if selectedBook}
        <button class="b-step" title="Prev Chapter" disabled={selectedChapter <= 1} onclick={() => (selectedChapter = Math.max(1, selectedChapter - 1))}><Icon name="chevron-left" size={12} /></button>
        <span class="b-ch-lbl tabular">{selectedBook} {selectedChapter}</span>
        <button class="b-step" title="Next Chapter" disabled={selectedChapter >= chapterCount} onclick={() => (selectedChapter = Math.min(chapterCount, selectedChapter + 1))}><Icon name="chevron-right" size={12} /></button>
        <input class="b-rng tabular" type="number" min="1" placeholder="Ayat" bind:value={verseFrom} />
        <span class="dash">–</span>
        <input class="b-rng tabular" type="number" min="1" placeholder="s/d" bind:value={verseTo} />
      {/if}
    </div>

    {#if activeBatch.length > 1}
      <div class="batch-bar" role="region" aria-label="Verse range actions" onpointerdown={(e) => beginLuminaDrag(e, { kind: "bible", verses: activeBatch }, batchLabel)}>
        <span class="batch-lbl" title="Drag to Schedule">{batchLabel} ({activeBatch.length}v)</span>
        <button class="b-mini" onclick={() => void api.projectBibleVerses(activeBatch, "preview")}>Preview</button>
        <button class="b-mini" onclick={() => void api.projectBibleVerses(activeBatch, "live")}>Live</button>
        <button class="b-mini primary" onclick={() => void api.projectBibleVerses(activeBatch, "schedule")}>+ Sched</button>
      </div>
    {/if}

    {#if notice}<div class="b-note">{notice}</div>{/if}

    <div class="scroll-area b-list">
      {#each results as v, idx (vKey(v))}
        {@const isSel = selectedKeys.includes(vKey(v))}
        <div
          class="b-row"
          class:selected={isSel}
          role="button"
          tabindex="0"
          onpointerdown={(e) => {
            const verses = isSel && activeBatch.length > 0 ? activeBatch : [v];
            beginLuminaDrag(e, { kind: "bible", verses }, `${v.book} ${v.chapter}:${v.verse}`);
          }}
          onclick={(e) => clickVerseRow(v, idx, e)}
          ondblclick={() => void api.projectBibleVerses([v], "live")}
          onkeydown={(e) => { if (e.key === "Enter") void api.projectBibleVerses([v], "live"); }}
        >
          <div class="b-ref-bar">
            <span class="b-ref tabular">{v.book} {v.chapter}:{v.verse}</span>
            <span class="b-ver-pill">{v.version}</span>
            <div class="b-acts">
              <button class="b-mini" title="Go Live" onclick={(e) => { e.stopPropagation(); void api.projectBibleVerses([v], "live"); }}><Icon name="radio" size={10} /> Live</button>
              <button class="b-mini" title="Add to Schedule" onclick={(e) => { e.stopPropagation(); void api.projectBibleVerses([v], "schedule"); }}><Icon name="plus" size={10} /></button>
            </div>
          </div>
          <div class="b-txt">{v.text}</div>
        </div>
      {:else}
        <div class="b-empty">Ketik "Yoh 3:3-7", pilih Kitab &amp; Pasal di kiri, atau cari kata.</div>
      {/each}
    </div>
  </div>
</div>

<style>
  .bible-split { display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .bible-rail { display: flex; flex-direction: column; width: 238px; flex-shrink: 0; min-height: 0; border-right: 1px solid var(--border-hairline); background: var(--bg-well); }
  .rail-top { display: flex; align-items: center; gap: 4px; padding: 6px; border-bottom: 1px solid var(--border-hairline); }
  .b-ver { flex: 1; min-width: 0; height: 23px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-panel); font-size: 11px; color: var(--text-primary); }
  .b-imp-btn { display: inline-flex; align-items: center; justify-content: center; width: 24px; height: 23px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-secondary); cursor: pointer; }
  .b-imp-btn:hover { color: var(--text-primary); }
  .imp-box { display: flex; align-items: center; gap: 4px; padding: 5px 6px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-panel); }
  .b-tag { width: 44px; height: 22px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); font-size: 11px; text-align: center; }
  .rail-cols { display: flex; flex: 1; min-height: 0; overflow: hidden; }
  .books-col { flex: 1; min-width: 0; padding: 4px; display: flex; flex-direction: column; gap: 1px; }
  .bk-btn { flex-shrink: 0; min-height: 22px; line-height: 1.35; padding: 3px 6px; border: none; border-radius: 4px; background: transparent; color: var(--text-secondary); font-size: 11px; text-align: left; cursor: pointer; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .bk-btn:hover { background: var(--bg-row-hover); color: var(--text-primary); }
  .bk-btn.active { background: var(--bg-row-selected); color: var(--text-primary); font-weight: 600; }
  .ch-col { width: 92px; flex-shrink: 0; border-left: 1px solid var(--border-hairline); padding: 4px; }
  .ch-grid { display: grid; grid-template-columns: repeat(3, 1fr); gap: 2px; }
  .ch-btn { height: 22px; border: 1px solid transparent; border-radius: 4px; background: transparent; color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .ch-btn:hover { background: var(--bg-row-hover); color: var(--text-primary); }
  .ch-btn.active { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); font-weight: 600; }
  .rail-foot { padding: 4px 8px; border-top: 1px solid var(--border-hairline); font-size: 10px; color: var(--text-muted); }
  .bible-main { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .bible-top { display: flex; align-items: center; gap: 5px; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); }
  .b-search { width: 0; flex: 1; min-width: 120px; height: 24px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 12px; color: var(--text-primary); outline: none; }
  .b-step { display: inline-flex; align-items: center; justify-content: center; width: 22px; height: 24px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-primary); cursor: pointer; }
  .b-step:disabled { opacity: 0.35; cursor: default; }
  .b-ch-lbl { font-size: 11px; font-weight: 600; color: var(--text-primary); white-space: nowrap; padding: 0 3px; }
  .b-rng { width: 46px; height: 24px; padding: 0 5px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); font-size: 11px; }
  .dash { font-size: 10px; color: var(--text-muted); }
  .batch-bar { display: flex; align-items: center; gap: 5px; padding: 4px 10px; background: var(--badge-blue-bg); border-bottom: 1px solid var(--border-hairline); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; }
  .batch-lbl { flex: 1; min-width: 0; font-size: 11px; font-weight: 600; color: var(--badge-blue-fg); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .b-note { padding: 4px 10px; font-size: 10.5px; color: var(--accent-preview); border-bottom: 1px solid var(--border-hairline); }
  .b-list { padding: 2px 0; }
  .b-row { padding: 7px 10px; border-left: 2px solid transparent; border-bottom: 1px solid var(--border-hairline); cursor: pointer; user-select: none; -webkit-user-select: none; touch-action: none; }
  .b-row:hover { background: var(--bg-row-hover); }
  .b-row.selected { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .b-ref-bar { display: flex; align-items: center; gap: 6px; margin-bottom: 3px; }
  .b-ref { font-size: 11.5px; font-weight: 600; color: var(--badge-blue-fg); }
  .b-ver-pill { font-size: 9px; padding: 0 4px; border-radius: 3px; background: var(--bg-control); border: 1px solid var(--border-hairline); color: var(--text-secondary); }
  .b-acts { margin-left: auto; display: flex; gap: 4px; }
  .b-mini { display: inline-flex; align-items: center; gap: 3px; height: 19px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 3px; background: var(--bg-control); color: var(--text-primary); font-size: 10px; cursor: pointer; }
  .b-mini.primary { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .b-txt { font-size: 12px; line-height: 1.45; color: var(--text-primary); }
  .b-empty { padding: 24px 14px; text-align: center; font-size: 11.5px; color: var(--text-muted); }
</style>
