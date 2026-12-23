<script lang="ts">
  import { onMount } from "svelte";
  import { RemoteAuthError, remoteAction, remoteBibleVersions, remoteSearchBible, remoteSearchSongs, remoteUploadMedia, remoteUploadPdf, type RemoteSongSummary } from "../../lib/remoteApi";
  import { resolveScheduleItem } from "../../lib/style";
  import type { BibleVerse, ProjectionSnapshot, RemoteRole } from "../../lib/types";

  interface Props {
    snapshot: ProjectionSnapshot;
    role: RemoteRole;
    token: string;
    locked: boolean;
    onNotice: (msg: string) => void;
    onAuthError: (msg: string) => void;
  }

  let { snapshot, role, token, locked, onNotice, onAuthError }: Props = $props();
  let subTabOverride = $state<"upload" | "library" | "bible" | "schedule" | null>(null);
  let subTab = $derived(subTabOverride ?? (role === "full" ? "schedule" : "upload"));
  let searchedLib = $state(false);
  let searchedBible = $state(false);
  let libKind = $state<"songs" | "decks" | "media">("songs");
  let songQuery = $state("");
  let songResults = $state<RemoteSongSummary[]>([]);
  let bibleQuery = $state("");
  let bibleVersion = $state("");
  let bibleVersions = $state<string[]>([]);
  let bibleResults = $state<BibleVerse[]>([]);
  let secDraft = $state("");
  let confirmClear = $state<"items" | "all" | null>(null);
  let uploadBusy = $state(false);
  let uploadProgress = $state(0);
  let uploadStatus = $state("");
  let dragOver = $state(false);
  let insertAfterLive = $state(true);
  let uploadAbort: AbortController | null = null;

  let isFull = $derived(role === "full");
  let liveItemId = $derived(snapshot.live.item?.id ?? null);
  let insertIndex = $derived.by(() => {
    if (!insertAfterLive || !liveItemId) return null;
    const idx = snapshot.schedule.findIndex((e) => e.itemId === liveItemId);
    return idx >= 0 ? idx + 1 : null;
  });

  onMount(() => {
    void remoteBibleVersions(token)
      .then((vs) => { bibleVersions = vs; if (!bibleVersion && vs.length > 0) bibleVersion = vs[0]; })
      .catch((err) => { if (err instanceof RemoteAuthError) onAuthError(err.message); });
  });

  function handleErr(err: unknown) {
    if (err instanceof RemoteAuthError) onAuthError(err.message);
    else onNotice(err instanceof Error ? err.message : String(err));
  }

  async function doLibSearch(kind = libKind) {
    libKind = kind;
    searchedLib = true;
    try { songResults = await remoteSearchSongs(token, songQuery, kind); }
    catch (err) { handleErr(err); }
  }

  async function doBibleSearch() {
    searchedBible = true;
    try { bibleResults = await remoteSearchBible(token, bibleQuery, bibleVersion); }
    catch (err) { handleErr(err); }
  }

  async function uploadFiles(files: File[]) {
    if (files.length === 0 || uploadBusy) return;
    uploadBusy = true;
    uploadAbort = new AbortController();
    let added = 0;
    try {
      for (let i = 0; i < files.length; i++) {
        const file = files[i];
        const prefix = files.length > 1 ? `[${i + 1}/${files.length}] ` : "";
        uploadProgress = 0;
        uploadStatus = `${prefix}Uploading ${file.name}…`;
        const idx = insertIndex !== null ? insertIndex + added : null;
        if (/\.pdf$/i.test(file.name)) {
          await remoteUploadPdf(token, file, idx, (msg) => (uploadStatus = `${prefix}${msg}`), uploadAbort.signal);
        } else {
          await remoteUploadMedia(token, file, idx, (pct) => {
            uploadProgress = pct;
            uploadStatus = `${prefix}${file.name} (${pct}%)`;
          }, uploadAbort.signal);
        }
        added++;
      }
      onNotice(added === 1 ? `"${files[0].name}" masuk ke Schedule` : `${added} file masuk ke Schedule`);
      uploadStatus = `${added} file ditambahkan ✓`;
    } catch (err) {
      if (err instanceof RemoteAuthError) { onAuthError(err.message); return; }
      uploadStatus = err instanceof Error ? err.message : String(err);
      onNotice(uploadStatus);
    } finally {
      uploadBusy = false;
      uploadAbort = null;
    }
  }

  function handleFilePick(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const files = Array.from(input.files ?? []);
    input.value = "";
    void uploadFiles(files);
  }

  function handleDrop(e: DragEvent) {
    e.preventDefault();
    dragOver = false;
    void uploadFiles(Array.from(e.dataTransfer?.files ?? []));
  }

  async function act(payload: Record<string, unknown>, msg?: string) {
    try { await remoteAction(token, payload); if (msg) onNotice(msg); }
    catch (err) { handleErr(err); }
  }
</script>

<div class="prep-wrap">
  <div class="sub-tabs">
    <button class="stab" class:active={subTab === "schedule"} onclick={() => (subTabOverride = "schedule")}>Schedule ({snapshot.schedule.filter((s) => !s.sectionHeader).length})</button>
    <button class="stab" class:active={subTab === "library"} onclick={() => { subTabOverride = "library"; void doLibSearch(libKind); }}>Library</button>
    <button class="stab" class:active={subTab === "bible"} onclick={() => (subTabOverride = "bible")}>Bible</button>
    <button class="stab" class:active={subTab === "upload"} onclick={() => (subTabOverride = "upload")}>Upload</button>
  </div>

  {#if subTab === "upload"}
    <div class="upload-card">
      <div class="u-title">Kirim Video / Gambar / PDF ke Antrean</div>
      <div class="u-sub">Bisa pilih banyak file sekaligus atau tarik-lepas (tablet/laptop). Tidak mengganggu tampilan Live.</div>
      <label class="chk-row">
        <input type="checkbox" bind:checked={insertAfterLive} />
        <span>Sisipkan tepat setelah item yang sedang Live</span>
      </label>
      <label
        class="pick-btn"
        class:disabled={uploadBusy}
        class:drag={dragOver}
        ondragover={(e) => { e.preventDefault(); dragOver = true; }}
        ondragleave={() => (dragOver = false)}
        ondrop={handleDrop}
      >
        <span>{uploadBusy ? uploadStatus : "Pilih Video (MP4/MOV), Gambar, atau PDF…"}</span>
        <input type="file" multiple accept="video/*,image/*,.pdf" disabled={uploadBusy} onchange={handleFilePick} />
      </label>
      {#if uploadBusy}
        <div class="prog-row">
          <div class="prog-bar"><div class="prog-fill" style:width="{uploadProgress || 15}%"></div></div>
          <button class="cancel-btn" onclick={() => uploadAbort?.abort()}>Batal</button>
        </div>
      {:else if uploadStatus}
        <div class="u-note">{uploadStatus}</div>
      {/if}
    </div>
  {:else if subTab === "library"}
    <div class="kind-seg">
      <button class="kbtn" class:active={libKind === "songs"} onclick={() => void doLibSearch("songs")}>Songs</button>
      <button class="kbtn" class:active={libKind === "decks"} onclick={() => void doLibSearch("decks")}>Decks</button>
      <button class="kbtn" class:active={libKind === "media"} onclick={() => void doLibSearch("media")}>Media</button>
    </div>
    <div class="search-row">
      <input class="in" placeholder={libKind === "media" ? "Cari video / gambar…" : "Cari judul atau lirik…"} bind:value={songQuery} onkeydown={(e) => e.key === "Enter" && void doLibSearch()} />
      <button class="act-btn" onclick={() => void doLibSearch()}>Cari</button>
    </div>
    <div class="list">
      {#each songResults as s (s.id)}
        <div class="row">
          <div class="meta"><div class="t">{s.title}</div><div class="s">{s.author || s.kind} • {s.kind === "video" || s.kind === "image" ? s.kind : `${s.slidesCount} slides`}</div></div>
          {#if isFull}
            <button class="go-btn" disabled={locked} onclick={() => void act(s.mediaId ? { type: "projectMediaLive", mediaId: s.mediaId } : { type: "goLive", itemId: s.id, slideIndex: 0 }, `Live: "${s.title}"`)}>Live</button>
          {/if}
          <button class="add-btn" onclick={() => void act(s.mediaId ? { type: "projectMediaSchedule", mediaId: s.mediaId, index: insertIndex } : { type: "addToSchedule", itemId: s.id, index: insertIndex }, `Ditambahkan: "${s.title}"`)}>+ Sch</button>
        </div>
      {:else}
        {#if searchedLib}<div class="empty-hint">Tidak ada hasil ditemukan.</div>{/if}
      {/each}
    </div>
  {:else if subTab === "bible"}
    <div class="search-row">
      {#if bibleVersions.length > 0}
        <select class="ver-sel" bind:value={bibleVersion} aria-label="Versi Alkitab">
          {#each bibleVersions as ver (ver)}<option value={ver}>{ver}</option>{/each}
        </select>
      {/if}
      <input class="in" placeholder="Yohanes 3:16-18 atau kasih" bind:value={bibleQuery} onkeydown={(e) => e.key === "Enter" && void doBibleSearch()} />
      <button class="act-btn" onclick={() => void doBibleSearch()}>Cari</button>
    </div>
    <div class="list">
      {#if bibleResults.length > 0}
        <div class="bible-bulk">
          <button class="add-all" onclick={() => void act({ type: "projectBibleSchedule", verses: bibleResults.slice(0, 12), index: insertIndex }, "Ayat masuk ke Schedule")}>+ {Math.min(12, bibleResults.length)} Ayat ke Schedule</button>
          {#if isFull}
            <button class="live-all" disabled={locked} onclick={() => void act({ type: "projectBibleLive", verses: bibleResults.slice(0, 12) }, "Ayat langsung Live")}>Live Semua</button>
          {/if}
        </div>
      {/if}
      {#each bibleResults.slice(0, 20) as v (`${v.version}-${v.book}-${v.chapter}-${v.verse}`)}
        <div class="row">
          <div class="meta"><div class="t">{v.book} {v.chapter}:{v.verse} ({v.version})</div><div class="s">{v.text}</div></div>
          {#if isFull}
            <button class="go-btn" disabled={locked} onclick={() => void act({ type: "projectBibleLive", verses: [v] }, `Live: ${v.book} ${v.chapter}:${v.verse}`)}>Live</button>
          {/if}
          <button class="add-btn" onclick={() => void act({ type: "projectBibleSchedule", verses: [v], index: insertIndex }, `${v.book} ${v.chapter}:${v.verse} ditambahkan`)}>+1</button>
        </div>
      {:else}
        {#if searchedBible}<div class="empty-hint">Ayat tidak ditemukan. Coba ketik mis. Yohanes 3:16.</div>{/if}
      {/each}
    </div>
  {:else}
    <div class="search-row">
      <input class="in" placeholder="Tambah Section (mis. WORSHIP)…" bind:value={secDraft} onkeydown={(e) => { if (e.key === "Enter" && secDraft.trim()) { void act({ type: "addScheduleSection", title: secDraft.trim(), index: insertIndex }, "Section ditambahkan"); secDraft = ""; } }} />
      <button class="act-btn" disabled={!secDraft.trim()} onclick={() => { if (secDraft.trim()) { void act({ type: "addScheduleSection", title: secDraft.trim(), index: insertIndex }, "Section ditambahkan"); secDraft = ""; } }}>+ Sec</button>
    </div>
    {#if isFull && snapshot.schedule.length > 0}
      <div class="clear-bar">
        <button class="clr-btn" class:confirm={confirmClear === "items"} disabled={locked} onclick={() => { if (confirmClear !== "items") { confirmClear = "items"; setTimeout(() => { if (confirmClear === "items") confirmClear = null; }, 2500); return; } confirmClear = null; void act({ type: "clearSchedule", keepSections: true }, "Item schedule dibersihkan"); }}>{confirmClear === "items" ? "Tap lagi: Bersihkan" : "Clean Items"}</button>
        <button class="clr-btn danger" class:confirm={confirmClear === "all"} disabled={locked} onclick={() => { if (confirmClear !== "all") { confirmClear = "all"; setTimeout(() => { if (confirmClear === "all") confirmClear = null; }, 2500); return; } confirmClear = null; void act({ type: "clearSchedule", keepSections: false }, "Schedule dikosongkan"); }}>{confirmClear === "all" ? "Tap lagi: Hapus Semua" : "Clear All"}</button>
      </div>
    {/if}
    <div class="list">
      {#each snapshot.schedule as entry (entry.entryId)}
        {#if entry.sectionHeader}
          <div class="sec-hdr" style:border-left-color={entry.sectionColor || "#3b82f6"}>
            <span>{entry.sectionHeader}</span>
            <button class="del-btn" onclick={() => void act({ type: "removeSchedule", entryId: entry.entryId })}>×</button>
          </div>
        {:else}
          {@const item = resolveScheduleItem(snapshot, entry)}
          {@const isLive = Boolean(item && liveItemId === item.id)}
          {#if item}
            <div class="row" class:live={isLive}>
              <div class="meta"><div class="t">{item.title}</div><div class="s">{isLive ? "SEDANG LIVE" : `${item.kind} • ${item.slides.length}s`}</div></div>
              {#if isFull}
                <button class="go-btn" disabled={locked} onclick={() => void act({ type: "goLive", itemId: item.id, slideIndex: 0 })}>Live</button>
              {/if}
              <button class="mv-btn" aria-label="Pindah naik" onclick={() => void act({ type: "moveSchedule", entryId: entry.entryId, delta: -1 })}>↑</button>
              <button class="mv-btn" aria-label="Pindah turun" onclick={() => void act({ type: "moveSchedule", entryId: entry.entryId, delta: 1 })}>↓</button>
              {#if !isLive}
                <button class="del-btn" aria-label="Hapus dari schedule" onclick={() => void act({ type: "removeSchedule", entryId: entry.entryId })}>×</button>
              {/if}
            </div>
          {/if}
        {/if}
      {/each}
    </div>
  {/if}
</div>

<style>
  .prep-wrap { display: flex; flex-direction: column; gap: 10px; }
  .sub-tabs, .kind-seg { display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; }
  .kind-seg { grid-template-columns: repeat(3, 1fr); }
  .stab, .kbtn { min-height: 38px; border-radius: 8px; border: 1px solid #262b36; background: #141820; color: #94a3b8; font-size: 11.5px; font-weight: 700; cursor: pointer; touch-action: manipulation; }
  .stab.active, .kbtn.active { background: #1e293b; border-color: #3b82f6; color: #f8fafc; }
  .upload-card { padding: 14px; border-radius: 10px; border: 1px solid #262b36; background: #141820; display: flex; flex-direction: column; gap: 10px; }
  .u-title { font-size: 15px; font-weight: 700; color: #f8fafc; }
  .u-sub { font-size: 12px; color: #94a3b8; line-height: 1.4; }
  .chk-row { display: flex; align-items: center; gap: 8px; font-size: 12.5px; color: #e2e8f0; min-height: 28px; }
  .pick-btn { display: flex; align-items: center; justify-content: center; min-height: 76px; padding: 14px; border-radius: 10px; border: 1.5px dashed #3b82f6; background: rgba(59, 130, 246, 0.1); color: #bfdbfe; font-size: 13px; font-weight: 600; text-align: center; cursor: pointer; }
  .pick-btn.drag { background: rgba(59, 130, 246, 0.28); border-color: #93c5fd; }
  .pick-btn input { display: none; }
  .prog-row { display: flex; align-items: center; gap: 8px; }
  .prog-bar { flex: 1; height: 7px; border-radius: 99px; background: #1e293b; overflow: hidden; }
  .prog-fill { height: 100%; background: #3b82f6; transition: width 120ms; }
  .cancel-btn { height: 32px; padding: 0 11px; border-radius: 7px; border: 1px solid #dc2626; background: rgba(220, 38, 38, 0.18); color: #fecaca; font-size: 12px; font-weight: 700; cursor: pointer; }
  .u-note { font-size: 12px; color: #6ee7b7; }
  .search-row { display: flex; gap: 6px; }
  .ver-sel { height: 40px; max-width: 82px; padding: 0 6px; border-radius: 8px; border: 1px solid #334155; background: #0f131a; color: #e2e8f0; font-size: 12px; font-weight: 700; }
  .in { flex: 1; min-width: 0; height: 40px; padding: 0 10px; border-radius: 8px; border: 1px solid #334155; background: #0f131a; color: #f8fafc; font-size: 14px; }
  .act-btn, .add-all { height: 40px; padding: 0 14px; border-radius: 8px; border: 1px solid #3b82f6; background: #2563eb; color: #fff; font-size: 13px; font-weight: 700; cursor: pointer; touch-action: manipulation; }
  .act-btn:disabled { opacity: 0.45; }
  .list { display: flex; flex-direction: column; gap: 6px; }
  .sec-hdr { display: flex; align-items: center; justify-content: space-between; padding: 5px 8px; border-left: 3px solid #3b82f6; background: rgba(255,255,255,0.04); font-size: 10.5px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: #94a3b8; }
  .row { display: flex; align-items: center; gap: 6px; padding: 9px 10px; border-radius: 8px; border: 1px solid #262b36; background: #141820; }
  .row.live { border-color: #e5484d; }
  .meta { flex: 1; min-width: 0; }
  .t { font-size: 13px; font-weight: 600; color: #f1f5f9; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .s { font-size: 11px; color: #94a3b8; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .bible-bulk { display: flex; gap: 6px; }
  .bible-bulk .add-all { flex: 1; }
  .live-all { height: 40px; padding: 0 14px; border-radius: 8px; border: 1px solid #e5484d; background: rgba(229, 72, 77, 0.24); color: #ffe4e6; font-size: 13px; font-weight: 700; cursor: pointer; }
  .add-btn, .mv-btn, .del-btn, .go-btn { min-height: 36px; min-width: 34px; padding: 0 10px; border-radius: 7px; border: 1px solid #334155; background: #1e293b; color: #e2e8f0; font-size: 12.5px; font-weight: 600; cursor: pointer; touch-action: manipulation; }
  .go-btn { border-color: #e5484d; background: rgba(229, 72, 77, 0.2); color: #ffe4e6; }
  .del-btn { color: #fca5a5; border-color: rgba(220, 38, 38, 0.4); }
  .clear-bar { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .clr-btn { min-height: 36px; border-radius: 8px; border: 1px solid #334155; background: #141820; color: #cbd5e1; font-size: 12px; font-weight: 600; cursor: pointer; touch-action: manipulation; }
  .clr-btn.danger { border-color: rgba(220, 38, 38, 0.45); color: #fca5a5; }
  .clr-btn.confirm { border-color: #f59e0b; background: #78350f; color: #fef3c7; }
  .clr-btn:disabled, .live-all:disabled, .go-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .empty-hint { padding: 14px; text-align: center; font-size: 12px; color: #64748b; }
</style>
