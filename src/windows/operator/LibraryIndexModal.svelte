<script lang="ts">
  import { onMount } from "svelte";
  import { aiConfigApi, EMPTY_AI_CONFIG } from "../../lib/aiConfig";
  import { runBatchSongIndex, runBatchVideoIndex } from "../../lib/batchAiIndexer";
  import { autoMatchScheduleBackgrounds } from "../../lib/bgIndexApi";
  import type { ProjectionSnapshot } from "../../lib/types";
  import Icon from "../../components/ui/Icon.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    initialTab?: "video" | "song";
    onClose: () => void;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
  }

  let { snapshot, initialTab = "video", onClose, onSnapshot }: Props = $props();

  let tab = $state<"video" | "song">("video");
  $effect(() => { tab = initialTab; });

  let cfg = $state({ ...EMPTY_AI_CONFIG });
  onMount(() => {
    void aiConfigApi.getConfig().then((c) => (cfg = c)).catch(() => {});
  });
  let showAiCfg = $state(false);
  let reindexAll = $state(false);
  let overwriteSchedule = $state(false);
  let shaderFallback = $state(true);
  let busy = $state(false);
  let progDone = $state(0);
  let progTotal = $state(0);
  let statusMsg = $state("");

  let allVideos = $derived(
    snapshot.media.filter((m) => m.kind !== "liveInput" && (m.kind === "bgVideo" || m.kind === "clipVideo" || m.mime.startsWith("video/"))),
  );
  let unindexedVideos = $derived(allVideos.filter((m) => !snapshot.mediaTags?.[m.id]));
  let allSongs = $derived(
    snapshot.library.filter((i) => !["video", "image", "presentation", "announcement", "scripture", "live"].includes(i.kind)),
  );
  let unindexedSongs = $derived(allSongs.filter((s) => !snapshot.songTags?.[s.id]));

  let mediaStats = $derived.by(() => {
    const tags = Object.values(snapshot.mediaTags ?? {});
    return {
      total: tags.length,
      motionBg: tags.filter((t) => t.category === "motionBg").length,
      karaoke: tags.filter((t) => t.category === "karaoke").length,
      christmas: tags.filter((t) => t.themes.includes("christmas")).length,
      easter: tags.filter((t) => t.themes.includes("easter") || t.themes.includes("cross")).length,
    };
  });

  let songStats = $derived.by(() => {
    const tags = Object.values(snapshot.songTags ?? {});
    return {
      total: tags.length,
      praise: tags.filter((t) => t.mood === "praise" || t.tempo === "fast").length,
      worship: tags.filter((t) => t.mood === "worship" || t.mood === "solemn").length,
      christmas: tags.filter((t) => t.seasonal === "christmas" || t.themes.includes("christmas")).length,
      easter: tags.filter((t) => t.seasonal === "easter" || t.themes.includes("easter")).length,
    };
  });

  async function runVideoIndex(mode: "ai" | "heuristic") {
    const targets = reindexAll ? allVideos : unindexedVideos;
    if (targets.length === 0) { statusMsg = "Semua video sudah ter-index. Centang 'Re-index semua' jika ingin ulang."; return; }
    await aiConfigApi.saveConfig(cfg).catch(() => {});
    busy = true;
    progDone = 0;
    progTotal = targets.length;
    try {
      const res = await runBatchVideoIndex(targets, mode, (d, t, note) => {
        progDone = d; progTotal = t; statusMsg = note;
      });
      statusMsg = res.usedAi
        ? `AI selesai mengindex ${res.indexed} video (Contact Sheet 12/sheet) & auto-grouping.`
        : `Offline heuristic selesai mengindex ${res.indexed} video & auto-grouping.`;
      onSnapshot(res.snap, `${res.indexed} video ter-index`);
    } catch (e) {
      statusMsg = `Gagal index video: ${e instanceof Error ? e.message : String(e)}`;
    } finally { busy = false; }
  }

  async function runSongIndex(mode: "ai" | "heuristic") {
    const targets = reindexAll ? allSongs : unindexedSongs;
    if (targets.length === 0) { statusMsg = "Semua lagu sudah ter-index. Centang 'Re-index semua' jika ingin ulang."; return; }
    await aiConfigApi.saveConfig(cfg).catch(() => {});
    busy = true;
    progDone = 0;
    progTotal = targets.length;
    try {
      const res = await runBatchSongIndex(targets, mode, (d, t, note) => {
        progDone = d; progTotal = t; statusMsg = note;
      });
      statusMsg = res.usedAi
        ? `AI selesai mengindex ${res.indexed} lagu (Batch 30/req) & auto-grouping.`
        : `Offline heuristic selesai mengindex ${res.indexed} lagu & auto-grouping.`;
      onSnapshot(res.snap, `${res.indexed} lagu ter-index`);
    } catch (e) {
      statusMsg = `Gagal index lagu: ${e instanceof Error ? e.message : String(e)}`;
    } finally { busy = false; }
  }

  async function runAutoMatch() {
    busy = true;
    try {
      const rep = await autoMatchScheduleBackgrounds(overwriteSchedule, shaderFallback);
      statusMsg = `Auto-Match Schedule selesai: ${rep.matchedVideos} video, ${rep.matchedShaders} shader, ${rep.skipped} dilewati.`;
      onSnapshot(rep.snapshot, `Auto-BG: ${rep.matchedVideos} vid, ${rep.matchedShaders} shader`);
    } catch (e) {
      statusMsg = `Gagal auto-match: ${e instanceof Error ? e.message : String(e)}`;
    } finally { busy = false; }
  }
</script>

<div class="backdrop" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => { if (e.target === e.currentTarget && !busy) onClose(); }} onkeydown={(e) => { if (e.key === "Escape" && !busy) onClose(); }}>
  <div class="modal">
    <div class="hdr">
      <div class="hdr-left">
        <Icon name="sparkles" size={14} />
        <span>Library Auto-Index & Smart BG Matcher</span>
      </div>
      <div class="hdr-tabs">
        <button class="tab-btn" class:active={tab === "video"} onclick={() => (tab = "video")}>Videos ({unindexedVideos.length} baru)</button>
        <button class="tab-btn" class:active={tab === "song"} onclick={() => (tab = "song")}>Songs ({unindexedSongs.length} baru)</button>
      </div>
      <button class="close-btn" disabled={busy} onclick={onClose}>✕</button>
    </div>

    <div class="body">
      {#if tab === "video"}
        <p class="desc">Menggabungkan hingga <b>12 video per Contact Sheet</b> (frame ~30% durasi) dalam 1 gambar JPEG ke Vision AI untuk hemat quota, sekaligus memisahkan <b>Karaoke</b> agar tidak pernah dipakai sebagai background lirik.</p>
        <div class="stats-row tabular">
          <span>Total Video: <b>{allVideos.length}</b></span>
          <span>Sudah Index: <b>{mediaStats.total}</b></span>
          <span>Motion BG: <b>{mediaStats.motionBg}</b></span>
          <span>Karaoke: <b>{mediaStats.karaoke}</b></span>
          <span>Natal: <b>{mediaStats.christmas}</b></span>
          <span>Paskah: <b>{mediaStats.easter}</b></span>
        </div>
        <div class="act-row">
          <button class="btn primary" disabled={busy} onclick={() => runVideoIndex("ai")}><Icon name="sparkles" size={12} /> Index Video dengan AI ({Math.ceil((reindexAll ? allVideos.length : unindexedVideos.length) / 12)} sheet)</button>
          <button class="btn" disabled={busy} onclick={() => runVideoIndex("heuristic")}>Index Offline (Filename)</button>
        </div>
      {:else}
        <p class="desc">Mengirim batch hingga <b>30 lagu per request</b> untuk klasifikasi tema (Natal, Paskah, Salib, Api/Roh, Hadirat, Syukur) & auto-grouping. Untuk akurasi tempo ibadah, Anda dapat klik langsung badge <b>Slow / Med / Fast</b> pada lagu.</p>
        <div class="stats-row tabular">
          <span>Total Lagu: <b>{allSongs.length}</b></span>
          <span>Sudah Index: <b>{songStats.total}</b></span>
          <span>Praise: <b>{songStats.praise}</b></span>
          <span>Worship: <b>{songStats.worship}</b></span>
          <span>Natal: <b>{songStats.christmas}</b></span>
          <span>Paskah: <b>{songStats.easter}</b></span>
        </div>
        <div class="act-row">
          <button class="btn primary" disabled={busy} onclick={() => runSongIndex("ai")}><Icon name="sparkles" size={12} /> Index Lagu dengan AI ({Math.ceil((reindexAll ? allSongs.length : unindexedSongs.length) / 30)} batch)</button>
          <button class="btn" disabled={busy} onclick={() => runSongIndex("heuristic")}>Index Offline (Lirik)</button>
        </div>
      {/if}

      <div class="opts-row">
        <label class="chk"><input type="checkbox" bind:checked={reindexAll} disabled={busy} /> Re-index semua (bukan hanya yang belum)</label>
        <button class="link-btn" onclick={() => (showAiCfg = !showAiCfg)}>{showAiCfg ? "Tutup Pengaturan AI" : "Atur Endpoint / Model AI"}</button>
      </div>

      {#if showAiCfg}
        <div class="cfg-box">
          <label>Base URL <input type="text" bind:value={cfg.baseUrl} /></label>
          <label>Model <input type="text" bind:value={cfg.model} /></label>
          <label>API Key <input type="password" bind:value={cfg.apiKey} /></label>
        </div>
      {/if}

      {#if progTotal > 0}
        <div class="prog-wrap">
          <div class="prog-bar" style="width:{Math.round((progDone / Math.max(1, progTotal)) * 100)}%"></div>
        </div>
      {/if}
      {#if statusMsg}
        <div class="status-box">{statusMsg}</div>
      {/if}

      <div class="divider"></div>
      <div class="match-box">
        <div class="match-hdr">
          <b>Auto-Match Schedule (Zero-AI · Instan & Offline)</b>
          <span>Memilih 1 video per lagu di Schedule berdasarkan tema, mood, tempo, dan menghindari pengulangan berurutan.</span>
        </div>
        <div class="match-acts">
          <label class="chk"><input type="checkbox" bind:checked={overwriteSchedule} disabled={busy} /> Timpa BG yang sudah diset manual</label>
          <label class="chk"><input type="checkbox" bind:checked={shaderFallback} disabled={busy} /> Fallback Shader</label>
          <button class="btn accent" disabled={busy} onclick={runAutoMatch}><Icon name="sparkles" size={12} /> Auto-Match Schedule</button>
        </div>
      </div>
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: var(--backdrop-scrim); display: flex; align-items: center; justify-content: center; z-index: 900; }
  .modal { width: 640px; max-width: 94vw; background: var(--bg-modal); border: 1px solid var(--border-strong); border-radius: 8px; color: var(--text-primary); box-shadow: var(--shadow-modal); font-size: 12px; display: flex; flex-direction: column; overflow: hidden; }
  .hdr { display: flex; align-items: center; gap: 10px; padding: 10px 14px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-well); }
  .hdr-left { display: flex; align-items: center; gap: 6px; font-weight: 600; color: var(--badge-amber-fg); }
  .hdr-tabs { display: flex; gap: 4px; margin-left: auto; }
  .tab-btn { background: var(--bg-control); border: 1px solid var(--border-strong); color: var(--text-secondary); padding: 4px 10px; border-radius: 4px; font-size: 11px; cursor: pointer; }
  .tab-btn:hover { background: var(--bg-control-hover); color: var(--text-primary); }
  .tab-btn.active { background: var(--badge-amber-bg); color: var(--badge-amber-fg); border-color: var(--badge-amber-border); font-weight: 600; }
  .close-btn { background: none; border: none; color: var(--text-secondary); cursor: pointer; font-size: 14px; padding: 2px 6px; border-radius: 4px; }
  .close-btn:hover { color: var(--text-primary); background: var(--bg-control-hover); }
  .body { padding: 14px; display: flex; flex-direction: column; gap: 10px; }
  .desc { margin: 0; color: var(--text-secondary); line-height: 1.45; }
  .desc b { color: var(--text-primary); }
  .stats-row { display: flex; flex-wrap: wrap; gap: 10px; padding: 8px 10px; background: var(--bg-well); border: 1px solid var(--border-hairline); border-radius: 4px; color: var(--text-secondary); font-size: 11px; }
  .stats-row b { color: var(--text-primary); }
  .act-row { display: flex; gap: 8px; flex-wrap: wrap; }
  .btn { display: inline-flex; align-items: center; gap: 6px; padding: 6px 12px; border-radius: 4px; border: 1px solid var(--border-strong); background: var(--bg-control); color: var(--text-primary); font-size: 11.5px; cursor: pointer; }
  .btn:hover:not(:disabled) { background: var(--bg-control-hover); }
  .btn.primary { background: #b45309; border-color: #d97706; color: #fff; font-weight: 600; }
  .btn.primary:hover:not(:disabled) { background: #92400e; }
  .btn.accent { background: #1d4ed8; border-color: #3b82f6; color: #fff; font-weight: 600; margin-left: auto; }
  .btn.accent:hover:not(:disabled) { background: #1e40af; }
  .btn:disabled { opacity: 0.5; cursor: default; }
  .opts-row { display: flex; justify-content: space-between; align-items: center; font-size: 11px; color: var(--text-secondary); }
  .chk { display: inline-flex; align-items: center; gap: 6px; cursor: pointer; }
  .link-btn { background: none; border: none; color: var(--accent-preview); cursor: pointer; font-size: 11px; padding: 0; }
  .cfg-box { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 8px; padding: 8px; background: var(--bg-well); border: 1px solid var(--border-hairline); border-radius: 4px; }
  .cfg-box label { display: flex; flex-direction: column; gap: 3px; font-size: 10.5px; color: var(--text-secondary); }
  .cfg-box input { background: var(--bg-panel); border: 1px solid var(--border-strong); color: var(--text-primary); padding: 4px 6px; border-radius: 3px; font-size: 11px; }
  .prog-wrap { height: 4px; background: var(--bg-well); border: 1px solid var(--border-hairline); border-radius: 2px; overflow: hidden; }
  .prog-bar { height: 100%; background: var(--accent-clear); transition: width 0.2s; }
  .status-box { padding: 7px 10px; background: var(--badge-blue-bg); border: 1px solid var(--badge-blue-border); border-radius: 4px; color: var(--badge-blue-fg); font-size: 11px; }
  .divider { height: 1px; background: var(--border-hairline); margin: 2px 0; }
  .match-box { display: flex; flex-direction: column; gap: 8px; background: var(--bg-well); border: 1px solid var(--border-hairline); padding: 10px; border-radius: 4px; }
  .match-hdr { display: flex; flex-direction: column; gap: 2px; }
  .match-hdr span { color: var(--text-secondary); font-size: 11px; }
  .match-acts { display: flex; align-items: center; gap: 12px; flex-wrap: wrap; font-size: 11px; color: var(--text-secondary); }
  .tabular { font-variant-numeric: tabular-nums; }
</style>
