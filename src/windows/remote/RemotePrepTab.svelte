<script lang="ts">
  import { remoteAction, remoteSearchBible, remoteSearchSongs, remoteUploadMedia, remoteUploadPdf, type RemoteSongSummary } from "../../lib/remoteApi";
  import { resolveScheduleItem } from "../../lib/style";
  import type { BibleVerse, ProjectionSnapshot } from "../../lib/types";

  interface Props {
    snapshot: ProjectionSnapshot;
    token: string;
    onNotice: (msg: string) => void;
  }

  let { snapshot, token, onNotice }: Props = $props();
  let subTab = $state<"upload" | "songs" | "bible" | "schedule">("upload");
  let songQuery = $state("");
  let songResults = $state<RemoteSongSummary[]>([]);
  let bibleQuery = $state("");
  let bibleResults = $state<BibleVerse[]>([]);
  let uploadBusy = $state(false);
  let uploadProgress = $state(0);
  let uploadStatus = $state("");
  let insertAfterLive = $state(true);

  let liveItemId = $derived(snapshot.live.item?.id ?? null);
  let insertIndex = $derived.by(() => {
    if (!insertAfterLive || !liveItemId) return null;
    const idx = snapshot.schedule.findIndex((e) => e.itemId === liveItemId);
    return idx >= 0 ? idx + 1 : null;
  });

  async function doSongSearch() {
    try { songResults = await remoteSearchSongs(token, songQuery); }
    catch (err) { onNotice(err instanceof Error ? err.message : String(err)); }
  }

  async function doBibleSearch() {
    try { bibleResults = await remoteSearchBible(token, bibleQuery); }
    catch (err) { onNotice(err instanceof Error ? err.message : String(err)); }
  }

  async function handleFilePick(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    uploadBusy = true;
    uploadProgress = 0;
    uploadStatus = `Uploading ${file.name}…`;
    try {
      if (/\.pdf$/i.test(file.name)) {
        await remoteUploadPdf(token, file, insertIndex, (msg) => (uploadStatus = msg));
      } else {
        await remoteUploadMedia(token, file, insertIndex, (pct) => {
          uploadProgress = pct;
          uploadStatus = `Uploading ${file.name} (${pct}%)`;
        });
      }
      onNotice(`Added "${file.name}" to Schedule without interrupting Live`);
      uploadStatus = "Added to Schedule ✓";
    } catch (err) {
      uploadStatus = err instanceof Error ? err.message : String(err);
      onNotice(uploadStatus);
    } finally {
      uploadBusy = false;
    }
  }

  async function act(payload: Record<string, unknown>, msg?: string) {
    try { await remoteAction(token, payload); if (msg) onNotice(msg); }
    catch (err) { onNotice(err instanceof Error ? err.message : String(err)); }
  }
</script>

<div class="prep-wrap">
  <div class="sub-tabs">
    <button class="stab" class:active={subTab === "upload"} onclick={() => (subTab = "upload")}>Upload Media</button>
    <button class="stab" class:active={subTab === "songs"} onclick={() => { subTab = "songs"; if (songResults.length === 0) void doSongSearch(); }}>Songs</button>
    <button class="stab" class:active={subTab === "bible"} onclick={() => (subTab = "bible")}>Bible</button>
    <button class="stab" class:active={subTab === "schedule"} onclick={() => (subTab = "schedule")}>Schedule ({snapshot.schedule.filter((s) => !s.sectionHeader).length})</button>
  </div>

  {#if subTab === "upload"}
    <div class="upload-card">
      <div class="u-title">Kirim Video / Gambar / PDF ke Antrean</div>
      <div class="u-sub">File langsung masuk ke Schedule di Mac utama tanpa mengganggu lagu yang sedang Live.</div>
      <label class="chk-row">
        <input type="checkbox" bind:checked={insertAfterLive} />
        <span>Sisipkan tepat setelah item yang sedang Live</span>
      </label>
      <label class="pick-btn" class:disabled={uploadBusy}>
        <span>{uploadBusy ? uploadStatus : "Pilih Video (MP4/MOV), Gambar, atau PDF…"}</span>
        <input type="file" accept="video/*,image/*,.pdf" disabled={uploadBusy} onchange={handleFilePick} />
      </label>
      {#if uploadBusy && uploadProgress > 0}
        <div class="prog-bar"><div class="prog-fill" style:width="{uploadProgress}%"></div></div>
      {:else if uploadStatus}
        <div class="u-note">{uploadStatus}</div>
      {/if}
    </div>
  {:else if subTab === "songs"}
    <div class="search-row">
      <input class="in" placeholder="Cari judul lagu atau lirik…" bind:value={songQuery} onkeydown={(e) => e.key === "Enter" && void doSongSearch()} />
      <button class="act-btn" onclick={() => void doSongSearch()}>Cari</button>
    </div>
    <div class="list">
      {#each songResults as s (s.id)}
        <div class="row">
          <div class="meta"><div class="t">{s.title}</div><div class="s">{s.author} • {s.slidesCount} slides</div></div>
          <button class="add-btn" onclick={() => void act({ type: "addToSchedule", itemId: s.id, index: insertIndex }, `Added "${s.title}"`)}>+ Schedule</button>
        </div>
      {/each}
    </div>
  {:else if subTab === "bible"}
    <div class="search-row">
      <input class="in" placeholder="Contoh: Yohanes 3:16-18 atau kasih" bind:value={bibleQuery} onkeydown={(e) => e.key === "Enter" && void doBibleSearch()} />
      <button class="act-btn" onclick={() => void doBibleSearch()}>Cari</button>
    </div>
    <div class="list">
      {#if bibleResults.length > 0}
        <button class="add-all" onclick={() => void act({ type: "projectBibleSchedule", verses: bibleResults.slice(0, 12), index: insertIndex }, "Ayat masuk ke Schedule")}>
          + Masukkan {Math.min(12, bibleResults.length)} ayat ke Schedule
        </button>
      {/if}
      {#each bibleResults.slice(0, 20) as v (`${v.version}-${v.book}-${v.chapter}-${v.verse}`)}
        <div class="row">
          <div class="meta"><div class="t">{v.book} {v.chapter}:{v.verse} ({v.version})</div><div class="s">{v.text}</div></div>
          <button class="add-btn" onclick={() => void act({ type: "projectBibleSchedule", verses: [v], index: insertIndex }, `${v.book} ${v.chapter}:${v.verse} added`)}>+1</button>
        </div>
      {/each}
    </div>
  {:else}
    <div class="list">
      {#each snapshot.schedule as entry (entry.entryId)}
        {#if entry.sectionHeader}
          <div class="sec-hdr" style:border-left-color={entry.sectionColor || "#3b82f6"}>{entry.sectionHeader}</div>
        {:else}
          {@const item = resolveScheduleItem(snapshot, entry)}
          {@const isLive = Boolean(item && liveItemId === item.id)}
          {#if item}
            <div class="row" class:live={isLive}>
              <div class="meta"><div class="t">{item.title}</div><div class="s">{isLive ? "SEDANG LIVE (terkunci)" : `${item.kind} • ${item.slides.length}s`}</div></div>
              <button class="mv-btn" onclick={() => void act({ type: "moveSchedule", entryId: entry.entryId, delta: -1 })}>↑</button>
              <button class="mv-btn" onclick={() => void act({ type: "moveSchedule", entryId: entry.entryId, delta: 1 })}>↓</button>
              {#if !isLive}
                <button class="del-btn" onclick={() => void act({ type: "removeSchedule", entryId: entry.entryId })}>×</button>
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
  .sub-tabs { display: grid; grid-template-columns: repeat(4, 1fr); gap: 5px; }
  .stab { height: 34px; border-radius: 7px; border: 1px solid #262b36; background: #141820; color: #94a3b8; font-size: 11.5px; font-weight: 600; cursor: pointer; }
  .stab.active { background: #1e293b; border-color: #3b82f6; color: #f8fafc; }
  .upload-card { padding: 14px; border-radius: 10px; border: 1px solid #262b36; background: #141820; display: flex; flex-direction: column; gap: 10px; }
  .u-title { font-size: 15px; font-weight: 700; color: #f8fafc; }
  .u-sub { font-size: 12px; color: #94a3b8; line-height: 1.4; }
  .chk-row { display: flex; align-items: center; gap: 8px; font-size: 12.5px; color: #e2e8f0; }
  .pick-btn { display: flex; align-items: center; justify-content: center; min-height: 54px; padding: 12px; border-radius: 8px; border: 1px dashed #3b82f6; background: rgba(59, 130, 246, 0.12); color: #bfdbfe; font-size: 13px; font-weight: 600; text-align: center; cursor: pointer; }
  .pick-btn input { display: none; }
  .prog-bar { height: 6px; border-radius: 99px; background: #1e293b; overflow: hidden; }
  .prog-fill { height: 100%; background: #3b82f6; transition: width 120ms; }
  .u-note { font-size: 12px; color: #6ee7b7; }
  .search-row { display: flex; gap: 6px; }
  .in { flex: 1; height: 38px; padding: 0 10px; border-radius: 8px; border: 1px solid #334155; background: #0f131a; color: #f8fafc; font-size: 13px; }
  .act-btn, .add-all { height: 38px; padding: 0 14px; border-radius: 8px; border: 1px solid #3b82f6; background: #2563eb; color: #fff; font-size: 13px; font-weight: 600; cursor: pointer; }
  .list { display: flex; flex-direction: column; gap: 6px; }
  .sec-hdr { padding: 4px 8px; border-left: 3px solid #3b82f6; background: rgba(255,255,255,0.04); font-size: 10.5px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: #94a3b8; }
  .row { display: flex; align-items: center; gap: 8px; padding: 9px 10px; border-radius: 8px; border: 1px solid #262b36; background: #141820; }
  .row.live { border-color: #e5484d; }
  .meta { flex: 1; min-width: 0; }
  .t { font-size: 13px; font-weight: 600; color: #f1f5f9; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .s { font-size: 11px; color: #94a3b8; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .add-btn, .mv-btn, .del-btn { height: 30px; padding: 0 10px; border-radius: 6px; border: 1px solid #334155; background: #1e293b; color: #e2e8f0; font-size: 12px; font-weight: 600; cursor: pointer; }
  .del-btn { color: #fca5a5; border-color: rgba(220, 38, 38, 0.4); }
</style>
