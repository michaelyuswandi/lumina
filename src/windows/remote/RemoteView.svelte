<script lang="ts">
  import { onMount } from "svelte";
  import { api, onProjectionUpdated, type ConnectionState } from "../../lib/ipc";
  import { RemoteAuthError, remoteAction, remoteAuth, remoteCheckSession } from "../../lib/remoteApi";
  import { detectRemoteDevice } from "../../lib/remoteDevice";
  import type { ProjectionSnapshot, RemoteSessionInfo } from "../../lib/types";
  import RemoteLiveTab from "./RemoteLiveTab.svelte";
  import RemotePrepTab from "./RemotePrepTab.svelte";
  import RemotePropsGrid from "./RemotePropsGrid.svelte";
  import RemoteStagePanel from "./RemoteStagePanel.svelte";

  const STORAGE_KEY = "lumina.remoteAuth";
  const detected = detectRemoteDevice();

  let snapshot = $state<ProjectionSnapshot | null>(null);
  let token = $state<string | null>(null);
  let session = $state<RemoteSessionInfo | null>(null);
  let pin = $state("");
  let deviceName = $state(detected.defaultName);
  let authError = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let connState = $state<ConnectionState>("connecting");
  let tab = $state<"live" | "prep" | "stage">("live");
  let viewportW = $state(typeof window !== "undefined" ? window.innerWidth : 390);
  let forceCompact = $state(false);
  let wakeLock: { release: () => Promise<void> } | null = null;

  function setNotice(msg: string) {
    notice = msg;
    setTimeout(() => { if (notice === msg) notice = null; }, 3200);
  }

  function clearSession(reason?: string) {
    token = null;
    session = null;
    try { localStorage.removeItem(STORAGE_KEY); sessionStorage.removeItem(STORAGE_KEY); } catch {}
    if (reason) authError = reason;
    if (wakeLock) { void wakeLock.release().catch(() => {}); wakeLock = null; }
  }

  async function ensureWakeLock() {
    if (!token || typeof navigator === "undefined" || !("wakeLock" in navigator)) return;
    try {
      const nav = navigator as Navigator & { wakeLock?: { request: (t: "screen") => Promise<{ release: () => Promise<void> }> } };
      wakeLock = (await nav.wakeLock?.request("screen")) ?? null;
    } catch {}
  }

  async function verifySession(tok: string) {
    try {
      const res = await remoteCheckSession(tok);
      session = res.session;
    } catch (err) {
      if (err instanceof RemoteAuthError) clearSession(err.message);
    }
  }

  async function doLogin(e: Event) {
    e.preventDefault();
    authError = null;
    try {
      const res = await remoteAuth(pin, deviceName);
      token = res.token;
      session = res.session;
      pin = "";
      tab = res.session.role === "assistant" ? "prep" : "live";
      try { localStorage.setItem(STORAGE_KEY, JSON.stringify(res)); } catch {}
      void ensureWakeLock();
    } catch (err) {
      authError = err instanceof Error ? err.message : String(err);
    }
  }

  async function actAssist(payload: Record<string, unknown>, msg?: string) {
    if (!token) return;
    try { await remoteAction(token, payload); if (msg) setNotice(msg); }
    catch (err) {
      if (err instanceof RemoteAuthError) clearSession(err.message);
      else setNotice(err instanceof Error ? err.message : String(err));
    }
  }

  onMount(() => {
    try {
      const saved = localStorage.getItem(STORAGE_KEY) ?? sessionStorage.getItem(STORAGE_KEY);
      if (saved) {
        const parsed = JSON.parse(saved) as { token: string; session: RemoteSessionInfo };
        token = parsed.token;
        session = parsed.session;
        tab = parsed.session.role === "assistant" ? "prep" : "live";
        void verifySession(parsed.token);
        void ensureWakeLock();
      }
    } catch {}

    const onResize = () => { viewportW = window.innerWidth; };
    const onVis = () => { if (document.visibilityState === "visible" && token) { void ensureWakeLock(); void verifySession(token); } };
    window.addEventListener("resize", onResize);
    document.addEventListener("visibilitychange", onVis);

    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        snapshot = await api.getSnapshot();
        unlisten = await onProjectionUpdated(
          (next) => (snapshot = next),
          () => snapshot,
          (st) => {
            const wasReconn = connState === "reconnecting" && st === "live";
            connState = st;
            if (wasReconn && token) void verifySession(token);
          },
        );
      } catch (err) {
        connState = "reconnecting";
        authError = err instanceof Error ? err.message : String(err);
      }
    })();
    return () => {
      window.removeEventListener("resize", onResize);
      document.removeEventListener("visibilitychange", onVis);
      unlisten?.();
      if (wakeLock) { void wakeLock.release().catch(() => {}); wakeLock = null; }
    };
  });

  let locked = $derived(Boolean(snapshot?.remoteConfig?.liveLocked));
  let remoteEnabled = $derived(snapshot?.remoteConfig?.enabled ?? true);
  let allowProps = $derived(snapshot?.remoteConfig?.allowPropsControl ?? true);
  let canUseWide = $derived(viewportW >= 820 && (detected.kind !== "phone" || viewportW >= 960));
  let wideMode = $derived(canUseWide && !forceCompact);

  function onRemoteKeydown(e: KeyboardEvent) {
    if (!token || !session || session.role === "assistant" || locked) return;
    const tag = (e.target as HTMLElement | null)?.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
    if (e.key === "ArrowRight" || e.key === "PageDown") { e.preventDefault(); void actAssist({ type: "stepSlide", delta: 1 }); }
    else if (e.key === "ArrowLeft" || e.key === "PageUp") { e.preventDefault(); void actAssist({ type: "stepSlide", delta: -1 }); }
  }
</script>

<svelte:window onkeydown={onRemoteKeydown} />

<main class="rem-shell">
  {#if !token || !session}
    <form class="login-card" onsubmit={doLogin}>
      <div class="brand-row">
        <div class="brand">LUMINA REMOTE</div>
        <span class="dev-badge">{detected.kind.toUpperCase()}</span>
      </div>
      <div class="sub">Masukkan PIN sesuai peran (Clicker, Assistant / Op 2, atau Full).</div>
      {#if snapshot && !remoteEnabled}<div class="warn-box">Remote Control sedang dimatikan oleh Operator utama.</div>{/if}
      <input class="in" placeholder="Nama Perangkat (mis. iPad Mimbar)" bind:value={deviceName} />
      <input class="in pin" type="password" inputmode="numeric" placeholder="PIN" bind:value={pin} />
      {#if authError}<div class="err-box">{authError}</div>{/if}
      <button class="btn-login" type="submit">Masuk</button>
    </form>
  {:else if snapshot}
    <header class="rem-head">
      <div class="head-left">
        <span class="dot" class:reconn={connState !== "live"} title={connState}></span>
        <span class="dev">{session.deviceName}</span>
        <span class="role-pill">{session.role.toUpperCase()}</span>
        {#if locked}<span class="lock-pill">LOCKED</span>{/if}
      </div>
      <div class="head-right">
        {#if canUseWide && session.role !== "clicker"}
          <button class="out-btn" onclick={() => (forceCompact = !forceCompact)}>{wideMode ? "Compact" : "Split View"}</button>
        {/if}
        <button class="out-btn" onclick={() => clearSession()}>Keluar</button>
      </div>
    </header>

    {#if connState !== "live"}
      <div class="conn-banner">Koneksi terputus — mencoba menyambung ulang ke Lumina…</div>
    {/if}
    {#if notice}<div class="toast" class:wide-toast={wideMode}>{notice}</div>{/if}

    <div class="rem-body" class:wide-body={wideMode} class:wide-clicker={wideMode && session.role === "clicker"} class:has-btm={!wideMode && session.role !== "clicker"}>
      {#if session.role === "assistant"}
        {#if wideMode}
          <div class="wide-split-asst">
            <section class="pane">
              <div class="pane-hdr">Prep, Library &amp; Schedule</div>
              <RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} onAuthError={(m) => clearSession(m)} />
            </section>
            <section class="pane">
              <div class="asst-live-bar"><span class="alb-tag">LIVE</span><span class="alb-title">{snapshot.live.item ? `${snapshot.live.item.title} (${snapshot.live.slideIndex + 1}/${snapshot.live.item.slides.length})` : "Nothing Live"}</span></div>
              <div class="asst-stage">
                <RemoteStagePanel stage={snapshot.stageControl} canEditAlert={true} canEditTimer={false} onAct={(p, m) => void actAssist(p, m)} />
                {#if allowProps}<RemotePropsGrid propsList={snapshot.props ?? []} activeProps={snapshot.activeProps ?? []} disabled={locked} onAct={(p, m) => void actAssist(p, m)} />{/if}
              </div>
            </section>
          </div>
        {:else if tab === "stage"}
          <div class="asst-live-bar"><span class="alb-tag">LIVE</span><span class="alb-title">{snapshot.live.item ? `${snapshot.live.item.title} (${snapshot.live.slideIndex + 1}/${snapshot.live.item.slides.length})` : "Nothing Live"}</span></div>
          <div class="asst-stage">
            <RemoteStagePanel stage={snapshot.stageControl} canEditAlert={true} canEditTimer={false} onAct={(p, m) => void actAssist(p, m)} />
            {#if allowProps}<RemotePropsGrid propsList={snapshot.props ?? []} activeProps={snapshot.activeProps ?? []} disabled={locked} onAct={(p, m) => void actAssist(p, m)} />{/if}
          </div>
        {:else}
          <div class="asst-live-bar"><span class="alb-tag">LIVE</span><span class="alb-title">{snapshot.live.item ? `${snapshot.live.item.title} (${snapshot.live.slideIndex + 1}/${snapshot.live.item.slides.length})` : "Nothing Live"}</span></div>
          <RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} onAuthError={(m) => clearSession(m)} />
        {/if}
      {:else if session.role === "full"}
        {#if wideMode}
          <div class="wide-split-full">
            <section class="pane"><div class="pane-hdr">Schedule, Library &amp; Prep</div><RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} onAuthError={(m) => clearSession(m)} /></section>
            <section class="pane"><RemoteLiveTab {snapshot} role={session.role} {token} {locked} wide={true} onNotice={setNotice} onAuthError={(m) => clearSession(m)} /></section>
          </div>
        {:else if tab === "prep"}
          <RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} onAuthError={(m) => clearSession(m)} />
        {:else}
          <RemoteLiveTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} onAuthError={(m) => clearSession(m)} />
        {/if}
      {:else}
        <RemoteLiveTab {snapshot} role={session.role} {token} {locked} wide={wideMode} onNotice={setNotice} onAuthError={(m) => clearSession(m)} />
      {/if}
    </div>

    {#if !wideMode && session.role !== "clicker"}
      <nav class="btm-nav" aria-label="Navigasi Remote">
        {#if session.role === "full"}
          <button class="ntab" class:active={tab === "live"} onclick={() => (tab = "live")}>Live Control</button>
          <button class="ntab" class:active={tab === "prep"} onclick={() => (tab = "prep")}>Prep / Upload</button>
        {:else}
          <button class="ntab" class:active={tab !== "stage"} onclick={() => (tab = "prep")}>Prep / Upload</button>
          <button class="ntab" class:active={tab === "stage"} onclick={() => (tab = "stage")}>Alert &amp; Props</button>
        {/if}
      </nav>
    {/if}
  {:else}
    <div class="loading">Menghubungkan ke Lumina…</div>
  {/if}
</main>

<style>
  :global(html:has(.rem-shell)), :global(body:has(.rem-shell)), :global(#app:has(.rem-shell)) {
    height: auto !important; min-height: 100%; overflow-x: hidden; overflow-y: auto !important; -webkit-overflow-scrolling: touch;
  }
  .rem-shell { min-height: 100vh; min-height: 100dvh; background: #0c0e12; color: #f1f5f9; display: flex; flex-direction: column; }
  .login-card { width: min(360px, 92vw); margin: auto; padding: 24px 20px; border-radius: 12px; border: 1px solid #262b36; background: #141820; display: flex; flex-direction: column; gap: 12px; }
  .brand-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .brand { font-size: 16px; font-weight: 800; letter-spacing: 0.1em; color: #f8fafc; }
  .dev-badge { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: #1f2937; color: #cbd5e1; }
  .sub { font-size: 12.5px; color: #94a3b8; line-height: 1.4; }
  .in { height: 46px; padding: 0 12px; border-radius: 8px; border: 1px solid #334155; background: #0b0e14; color: #f8fafc; font-size: 15px; }
  .in.pin { font-family: var(--font-mono); font-size: 20px; letter-spacing: 0.25em; text-align: center; }
  .btn-login { height: 48px; border-radius: 8px; border: none; background: #2563eb; color: #fff; font-size: 15px; font-weight: 700; cursor: pointer; touch-action: manipulation; }
  .err-box { padding: 8px 10px; border-radius: 6px; background: rgba(220, 38, 38, 0.2); color: #fecaca; font-size: 12px; }
  .warn-box { padding: 8px 10px; border-radius: 6px; background: rgba(245, 158, 11, 0.2); color: #fde68a; font-size: 12px; }
  .rem-head { display: flex; align-items: center; justify-content: space-between; padding: 9px 14px; border-bottom: 1px solid #222733; background: #12151c; position: sticky; top: 0; z-index: 20; gap: 8px; }
  .head-left, .head-right { display: flex; align-items: center; gap: 7px; min-width: 0; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: #22c55e; flex-shrink: 0; }
  .dot.reconn { background: #f59e0b; box-shadow: 0 0 6px rgba(245, 158, 11, 0.8); }
  .conn-banner { padding: 7px 14px; background: rgba(217, 119, 6, 0.24); border-bottom: 1px solid rgba(245, 158, 11, 0.5); color: #fde68a; font-size: 12px; font-weight: 600; text-align: center; }
  .dev { font-size: 13px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .role-pill, .lock-pill { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: #1e293b; color: #93c5fd; }
  .lock-pill { background: rgba(245, 158, 11, 0.22); color: #fde68a; }
  .out-btn { min-height: 32px; padding: 0 11px; border-radius: 7px; border: 1px solid #334155; background: transparent; color: #cbd5e1; font-size: 12px; cursor: pointer; white-space: nowrap; touch-action: manipulation; }
  .asst-live-bar { display: flex; align-items: center; gap: 8px; margin-bottom: 10px; padding: 8px 10px; border-radius: 8px; border: 1px solid rgba(229, 72, 77, 0.45); background: #151923; }
  .alb-tag { font-size: 9.5px; font-weight: 800; padding: 2px 6px; border-radius: 4px; background: rgba(229, 72, 77, 0.24); color: #fda4af; flex-shrink: 0; }
  .alb-title { font-size: 12px; font-weight: 600; color: #e2e8f0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .toast { margin: 10px auto 0; width: min(652px, calc(100% - 28px)); padding: 8px 12px; border-radius: 8px; background: rgba(16, 185, 129, 0.2); border: 1px solid #10b981; color: #a7f3d0; font-size: 12.5px; }
  .toast.wide-toast { width: min(1452px, calc(100% - 28px)); }
  .rem-body { width: min(680px, 100%); margin: 0 auto; padding: 12px 14px 36px; flex: 1; }
  .rem-body.has-btm { padding-bottom: calc(82px + env(safe-area-inset-bottom, 0px)); }
  .rem-body.wide-body { width: min(1480px, 100%); padding: 14px 16px 36px; }
  .rem-body.wide-clicker { width: min(920px, 100%); }
  .wide-split-full { display: grid; grid-template-columns: minmax(320px, 390px) minmax(0, 1fr); gap: 16px; align-items: start; }
  .wide-split-asst { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(300px, 0.9fr); gap: 16px; align-items: start; }
  .pane { background: #10131a; border: 1px solid #1f2430; border-radius: 12px; padding: 12px; min-width: 0; }
  .pane-hdr { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: #94a3b8; margin-bottom: 10px; }
  .asst-stage { display: flex; flex-direction: column; gap: 10px; }
  .btm-nav { position: fixed; left: 0; right: 0; bottom: 0; z-index: 30; display: grid; grid-template-columns: 1fr 1fr; gap: 8px; padding: 9px 14px calc(10px + env(safe-area-inset-bottom, 0px)); background: rgba(18, 21, 28, 0.96); border-top: 1px solid #262b36; backdrop-filter: blur(10px); }
  .ntab { height: 42px; border-radius: 9px; border: 1px solid #2b3240; background: #141820; color: #94a3b8; font-size: 13px; font-weight: 700; cursor: pointer; touch-action: manipulation; }
  .ntab.active { background: #2563eb; border-color: #3b82f6; color: #fff; }
  .loading { margin: auto; color: #94a3b8; }
</style>
