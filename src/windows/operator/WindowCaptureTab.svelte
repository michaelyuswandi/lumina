<script lang="ts">
  import { onMount } from "svelte";
  import { api } from "../../lib/ipc";
  import type { CapturePermissionStatus, CaptureTarget } from "../../lib/types";

  interface Props {
    busy: boolean;
    onSubmit: (name: string, path: string, mime: string) => Promise<void>;
    onPreview?: (uri: string, label: string) => void;
  }

  let { busy, onSubmit, onPreview = undefined }: Props = $props();
  let perm = $state<CapturePermissionStatus | null>(null);
  let targets = $state<CaptureTarget[]>([]);
  let scanning = $state(false);
  let query = $state("");
  let preset = $state<"1080p60" | "1080p30" | "720p60">("1080p30");
  let err = $state<string | null>(null);

  let filtered = $derived(
    targets.filter((t) => {
      const q = query.trim().toLowerCase();
      if (!q) return true;
      return t.title.toLowerCase().includes(q) || t.appName.toLowerCase().includes(q);
    }),
  );

  function presetQuery(): string {
    if (preset === "1080p60") return "?w=1920&h=1080&fps=60";
    if (preset === "720p60") return "?w=1280&h=720&fps=60";
    return "?w=1920&h=1080&fps=30";
  }

  async function refresh() {
    scanning = true;
    err = null;
    try {
      perm = await api.getCapturePermission();
      if (perm.supported && perm.granted) {
        targets = await api.listCaptureTargets();
      } else {
        targets = [];
      }
    } catch (e) {
      err = e instanceof Error ? e.message : String(e);
    } finally {
      scanning = false;
    }
  }

  async function requestAccess() {
    err = null;
    try {
      await api.requestCapturePermission();
      await refresh();
    } catch (e) {
      err = e instanceof Error ? e.message : String(e);
    }
  }

  async function openSettings() {
    try {
      await api.openCaptureSettings();
    } catch (e) {
      err = e instanceof Error ? e.message : String(e);
    }
  }

  function targetUri(t: CaptureTarget): { displayName: string; uri: string } {
    const scheme = t.kind === "display" ? "live://display" : "live://window";
    const uri = `${scheme}/${t.id}${presetQuery()}`;
    const displayName = t.kind === "display"
      ? t.title
      : (t.appName && !t.title.toLowerCase().includes(t.appName.toLowerCase())
          ? `${t.appName} — ${t.title}`
          : t.title);
    return { displayName, uri };
  }

  function addTarget(t: CaptureTarget) {
    const { displayName, uri } = targetUri(t);
    void onSubmit(displayName, uri, "video/live-capture");
  }

  onMount(() => {
    void refresh();
  });
</script>

{#if perm && !perm.supported}
  <div class="banner info">{perm.hint}</div>
{:else if perm && !perm.granted}
  <div class="banner warn">
    <div>{perm.hint}</div>
    <div class="row-in" style="margin-top:6px">
      <button class="btn primary" onclick={() => void requestAccess()}>Request Permission</button>
      <button class="btn" onclick={() => void openSettings()}>Open System Settings</button>
      <button class="btn" onclick={() => void refresh()}>Check Again</button>
    </div>
  </div>
{:else}
  <div class="row-in">
    <input bind:value={query} placeholder="Filter window / app (Zoom, PowerPoint, Chrome, OBS)..." />
    <button class="btn" disabled={scanning} onclick={() => void refresh()}>
      {scanning ? "Scanning..." : "Refresh"}
    </button>
  </div>

  <label class="fld"><span>Capture Quality</span>
    <select bind:value={preset}>
      <option value="1080p60">1080p · 60 fps (Ultra Smooth)</option>
      <option value="1080p30">1080p · 30 fps (Balanced)</option>
      <option value="720p60">720p · 60 fps (Low CPU)</option>
    </select>
  </label>

  <div class="cap-list">
    {#each filtered as t (`${t.kind}-${t.id}`)}
      <div class="cap-row">
        <span class="badge" class:disp={t.kind === "display"}>{t.kind === "display" ? "DISPLAY" : "WINDOW"}</span>
        <div class="cap-meta">
          <div class="cap-title">{t.title}</div>
          <div class="cap-sub">{t.appName || "App"} · {t.width}×{t.height}</div>
        </div>
        {#if onPreview}
          <button type="button" class="btn" onclick={() => { const x = targetUri(t); onPreview(x.uri, x.displayName); }}>Preview</button>
        {/if}
        <button class="btn primary" disabled={busy} onclick={() => addTarget(t)}>+ Add</button>
      </div>
    {:else}
      <div class="hint">
        {scanning ? "Membaca daftar layar & window aktif..." : "Tidak ada window cocok. Buka aplikasi target lalu klik Refresh."}
      </div>
    {/each}
  </div>
{/if}

{#if err}<div class="err">{err}</div>{/if}

<style>
  .row-in { display: flex; gap: 6px; align-items: center; }
  .row-in input { height: 30px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; width: 100%; min-width: 0; }
  .fld { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .fld select { height: 30px; padding: 0 9px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; width: 100%; }
  .banner { padding: 9px 11px; border-radius: 6px; font-size: 11px; line-height: 1.45; }
  .banner.warn { background: rgba(245, 158, 11, 0.14); border: 1px solid rgba(245, 158, 11, 0.4); color: #fde68a; }
  .banner.info { background: rgba(59, 130, 246, 0.12); border: 1px solid rgba(59, 130, 246, 0.35); color: #bfdbfe; }
  .cap-list { display: flex; flex-direction: column; gap: 6px; max-height: 210px; overflow-y: auto; }
  .cap-row { display: flex; align-items: center; gap: 8px; padding: 7px 9px; border-radius: 6px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .badge { font-size: 9px; font-weight: 700; padding: 2px 5px; border-radius: 4px; background: rgba(59, 130, 246, 0.2); color: #93c5fd; flex-shrink: 0; }
  .badge.disp { background: rgba(16, 185, 129, 0.2); color: #6ee7b7; }
  .cap-meta { flex: 1; min-width: 0; }
  .cap-title { font-size: 12px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cap-sub { font-size: 10px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .btn.primary { background: rgba(59, 130, 246, 0.28); border-color: var(--accent-preview); color: #eff6ff; font-weight: 600; flex-shrink: 0; }
  .hint { font-size: 11px; color: var(--text-secondary); line-height: 1.4; }
  .err { font-size: 11px; color: #fca5a5; }
</style>
