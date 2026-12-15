<script lang="ts">
  import { pickMotionLyricVideos, presentationApi } from "../../lib/presentationApi";
  import type { ForegroundBlendMode, ProjectionSnapshot } from "../../lib/types";

  interface Props {
    onImported: (snap: ProjectionSnapshot) => void;
    onClose: () => void;
  }

  let { onImported, onClose }: Props = $props();
  let title = $state("");
  let paths = $state<string[]>([]);
  let blendMode = $state<ForegroundBlendMode>("screen");
  let autoTranscodeAlpha = $state(true);
  let addToSchedule = $state(true);
  let busy = $state(false);
  let err = $state<string | null>(null);

  function fileName(p: string): string {
    return p.split(/[\\/]/).pop() ?? p;
  }

  function folderGuess(p: string): string {
    const parts = p.split(/[\\/]/).filter(Boolean);
    return parts.length >= 2 ? parts[parts.length - 2] : "Motion Lyric Song";
  }

  function badgeFor(name: string): { label: string; color: string; loop: boolean } {
    const lo = name.toLowerCase();
    if (/(pre[\s_-]?chorus|\bpc\b)/.test(lo)) return { label: "Pre-Chorus", color: "#eab308", loop: false };
    if (/(chorus|reff|\bc\d\b|gloria|loop)/.test(lo)) return { label: "Chorus · Loop", color: "#ec4899", loop: true };
    if (/(bridge|\bb\d\b)/.test(lo)) return { label: "Bridge", color: "#f97316", loop: false };
    if (/(tag|outro|ending)/.test(lo)) return { label: "Tag", color: "#10b981", loop: false };
    return { label: "Verse", color: "#3b82f6", loop: false };
  }

  async function pickFiles() {
    err = null;
    try {
      const picked = await pickMotionLyricVideos();
      if (picked.length === 0) return;
      paths = [...picked].sort((a, b) =>
        fileName(a).localeCompare(fileName(b), undefined, { numeric: true, sensitivity: "base" }),
      );
      if (!title.trim()) title = folderGuess(paths[0]);
      const hasAlpha = paths.some((p) => /\.(mov|webm)$/i.test(p));
      blendMode = hasAlpha ? "alpha" : "screen";
    } catch (e) {
      err = e instanceof Error ? e.message : String(e);
    }
  }

  async function submit() {
    if (paths.length === 0 || !title.trim()) return;
    busy = true;
    err = null;
    try {
      const snap = await presentationApi.importMotionLyricPack(
        title.trim(),
        paths,
        blendMode,
        autoTranscodeAlpha,
        addToSchedule,
      );
      onImported(snap);
      onClose();
    } catch (e) {
      err = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div class="modal" role="dialog" tabindex="-1" aria-label="Import Motion Lyric Pack" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <div class="hdr">
      <span>✦ Import Motion Lyric Pack (Alpha / Screen Blend)</span>
      <button class="btn-icon" onclick={onClose}>×</button>
    </div>

    <div class="body">
      <div class="row-in">
        <button class="btn primary" disabled={busy} onclick={() => void pickFiles()}>
          {paths.length > 0 ? `Ganti File (${paths.length} video)` : "Pilih Video Motion Lyric (.mp4 / .mov / .webm)"}
        </button>
      </div>

      <label class="fld">
        <span>Judul Lagu</span>
        <input bind:value={title} placeholder="Contoh: Dari Pulau dan Benua" />
      </label>

      <label class="fld">
        <span>Mode Transparansi Layer Depan</span>
        <select bind:value={blendMode}>
          <option value="screen">Screen Blend — Video Latar Hitam (.mp4 biasa, langsung transparan!)</option>
          <option value="alpha">Native Alpha Channel (.mov HEVC/ProRes 4444 / .webm VP9 Alpha)</option>
          <option value="lighten">Lighten Blend — Latar Gelap</option>
        </select>
      </label>

      {#if blendMode === "alpha"}
        <label class="chk">
          <input type="checkbox" bind:checked={autoTranscodeAlpha} />
          <span>Auto-optimasi codec Alpha untuk OS ini via FFmpeg (cegah layar hitam di Mac/Windows)</span>
        </label>
      {/if}

      <label class="chk">
        <input type="checkbox" bind:checked={addToSchedule} />
        <span>Langsung tambahkan ke Schedule ibadah aktif</span>
      </label>

      {#if paths.length > 0}
        <div class="preview-list">
          {#each paths as p, i (p)}
            {@const info = badgeFor(fileName(p))}
            <div class="p-row">
              <span class="p-idx">{i + 1}</span>
              <span class="p-name">{fileName(p)}</span>
              <span class="p-tag" style:border-color={info.color} style:color={info.color}>{info.label}</span>
            </div>
          {/each}
        </div>
      {:else}
        <div class="hint">
          Pilih semua file video slide dalam 1 lagu (misalnya <code>01_V1.mp4</code>, <code>05_GLORIA_C1.mov</code>). Lumina otomatis mengurutkan nomor, mendeteksi grup Verse/Chorus, dan memasangnya di atas Motion Background!
        </div>
      {/if}

      {#if err}<div class="err">{err}</div>{/if}

      <div class="ftr">
        <button class="btn" disabled={busy} onclick={onClose}>Batal</button>
        <button class="btn primary" disabled={busy || paths.length === 0 || !title.trim()} onclick={() => void submit()}>
          {busy ? "Memproses Motion Lyric..." : `Import ${paths.length} Slide`}
        </button>
      </div>
    </div>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: 96; background: rgba(0,0,0,0.65); display: flex; align-items: center; justify-content: center; }
  .modal { width: 520px; max-width: 94vw; border-radius: 10px; border: 1px solid var(--border-strong); background: var(--bg-panel); box-shadow: 0 22px 60px rgba(0,0,0,0.65); overflow: hidden; display: flex; flex-direction: column; }
  .hdr { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); font-weight: 600; font-size: 13px; }
  .body { padding: 14px; display: flex; flex-direction: column; gap: 10px; }
  .row-in { display: flex; gap: 6px; align-items: center; }
  .fld { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .fld input, .fld select { height: 30px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; width: 100%; }
  .chk { display: flex; align-items: center; gap: 7px; font-size: 11px; color: var(--text-secondary); cursor: pointer; }
  .chk input { width: auto; }
  .preview-list { display: flex; flex-direction: column; gap: 4px; max-height: 170px; overflow-y: auto; padding: 6px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .p-row { display: flex; align-items: center; gap: 7px; font-size: 11px; padding: 3px 5px; border-radius: 4px; }
  .p-idx { width: 20px; font-family: var(--font-mono); color: var(--text-muted); text-align: right; flex-shrink: 0; }
  .p-name { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; color: var(--text-primary); }
  .p-tag { font-size: 9.5px; font-weight: 700; padding: 1px 6px; border-radius: 4px; border: 1px solid; flex-shrink: 0; }
  .hint { font-size: 11px; color: var(--text-secondary); line-height: 1.45; }
  .hint code { padding: 1px 4px; border-radius: 3px; background: var(--bg-well); color: #93c5fd; font-family: var(--font-mono); }
  .err { font-size: 11px; color: #fca5a5; }
  .ftr { display: flex; justify-content: flex-end; gap: 6px; margin-top: 4px; }
  .btn.primary { background: rgba(59, 130, 246, 0.28); border-color: var(--accent-preview); color: #eff6ff; font-weight: 600; }
</style>
