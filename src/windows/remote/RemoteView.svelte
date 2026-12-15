<script lang="ts">
  import { onMount } from "svelte";
  import { api, onProjectionUpdated } from "../../lib/ipc";
  import { remoteAction, remoteAuth } from "../../lib/remoteApi";
  import { detectRemoteDevice } from "../../lib/remoteDevice";
  import type { ProjectionSnapshot, RemoteSessionInfo } from "../../lib/types";
  import RemoteLiveTab from "./RemoteLiveTab.svelte";
  import RemotePrepTab from "./RemotePrepTab.svelte";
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
  let tab = $state<"live" | "prep" | "stage">("live");
  let viewportW = $state(typeof window !== "undefined" ? window.innerWidth : 390);
  let forceCompact = $state(false);

  function setNotice(msg: string) {
    notice = msg;
    setTimeout(() => { if (notice === msg) notice = null; }, 3200);
  }

  async function doLogin(e: Event) {
    e.preventDefault();
    authError = null;
    try {
      const res = await remoteAuth(pin, deviceName);
      token = res.token;
      session = res.session;
      tab = res.session.role === "assistant" ? "prep" : "live";
      sessionStorage.setItem(STORAGE_KEY, JSON.stringify(res));
    } catch (err) {
      authError = err instanceof Error ? err.message : String(err);
    }
  }

  function logout() {
    token = null;
    session = null;
    sessionStorage.removeItem(STORAGE_KEY);
  }

  async function actAssist(payload: Record<string, unknown>, msg?: string) {
    if (!token) return;
    try { await remoteAction(token, payload); if (msg) setNotice(msg); }
    catch (err) { setNotice(err instanceof Error ? err.message : String(err)); }
  }

  onMount(() => {
    try {
      const saved = sessionStorage.getItem(STORAGE_KEY);
      if (saved) {
        const parsed = JSON.parse(saved) as { token: string; session: RemoteSessionInfo };
        token = parsed.token;
        session = parsed.session;
        tab = parsed.session.role === "assistant" ? "prep" : "live";
      }
    } catch {}

    const onResize = () => { viewportW = window.innerWidth; };
    window.addEventListener("resize", onResize);

    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        snapshot = await api.getSnapshot();
        unlisten = await onProjectionUpdated((next) => (snapshot = next), () => snapshot);
      } catch (err) {
        authError = err instanceof Error ? err.message : String(err);
      }
    })();
    return () => {
      window.removeEventListener("resize", onResize);
      unlisten?.();
    };
  });

  let locked = $derived(Boolean(snapshot?.remoteConfig?.liveLocked));
  let remoteEnabled = $derived(snapshot?.remoteConfig?.enabled ?? true);
  let canUseWide = $derived(viewportW >= 860 && (detected.kind !== "phone" || viewportW >= 960));
  let wideMode = $derived(canUseWide && !forceCompact);

  function onRemoteKeydown(e: KeyboardEvent) {
    if (!token || !session || session.role === "assistant" || locked) return;
    const tag = (e.target as HTMLElement | null)?.tagName;
    if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;
    if (e.key === "ArrowRight" || e.key === "PageDown") {
      e.preventDefault();
      void actAssist({ type: "stepSlide", delta: 1 });
    } else if (e.key === "ArrowLeft" || e.key === "PageUp") {
      e.preventDefault();
      void actAssist({ type: "stepSlide", delta: -1 });
    }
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
      <div class="sub">Masukkan PIN sesuai peran (Stage Clicker, Assistant / Operator 2, atau Full).</div>
      {#if snapshot && !remoteEnabled}
        <div class="warn-box">Remote Control sedang dimatikan oleh Operator utama.</div>
      {/if}
      <input class="in" placeholder="Nama Perangkat (mis. iPad Mimbar)" bind:value={deviceName} />
      <input class="in pin" type="password" inputmode="numeric" placeholder="PIN" bind:value={pin} />
      {#if authError}<div class="err-box">{authError}</div>{/if}
      <button class="btn-login" type="submit">Masuk</button>
    </form>
  {:else if snapshot}
    <header class="rem-head">
      <div class="head-left">
        <span class="dot"></span>
        <span class="dev">{session.deviceName}</span>
        <span class="role-pill">{session.role.toUpperCase()}</span>
        <span class="dev-pill">{detected.kind.toUpperCase()}</span>
        {#if locked}<span class="lock-pill">LOCKED</span>{/if}
      </div>
      <div class="head-right">
        {#if canUseWide && session.role !== "clicker"}
          <button class="out-btn" onclick={() => (forceCompact = !forceCompact)}>
            {wideMode ? "Compact" : "Split View"}
          </button>
        {/if}
        <button class="out-btn" onclick={logout}>Keluar</button>
      </div>
    </header>

    {#if session.role === "assistant" && !wideMode}
      <div class="asst-live-bar">
        <span class="alb-tag">LIVE</span>
        <span class="alb-title">{snapshot.live.item ? `${snapshot.live.item.title} (${snapshot.live.slideIndex + 1}/${snapshot.live.item.slides.length})` : "Nothing Live"}</span>
      </div>
      <div class="main-tabs">
        <button class="mtab" class:active={tab !== "stage"} onclick={() => (tab = "prep")}>Prep / Upload</button>
        <button class="mtab" class:active={tab === "stage"} onclick={() => (tab = "stage")}>Alert &amp; Props</button>
      </div>
    {:else if session.role === "full" && !wideMode}
      <div class="main-tabs">
        <button class="mtab" class:active={tab === "live"} onclick={() => (tab = "live")}>Live Control</button>
        <button class="mtab" class:active={tab === "prep"} onclick={() => (tab = "prep")}>Prep / Upload</button>
      </div>
    {/if}

    {#if notice}<div class="toast" class:wide-toast={wideMode}>{notice}</div>{/if}

    <div class="rem-body" class:wide-body={wideMode} class:wide-clicker={wideMode && session.role === "clicker"}>
      {#if session.role === "assistant"}
        {#if wideMode}
          <div class="wide-split-asst">
            <section class="pane">
              <div class="pane-hdr">Prep, Library &amp; Schedule</div>
              <RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} />
            </section>
            <section class="pane">
              <div class="asst-live-bar inline">
                <span class="alb-tag">LIVE</span>
                <span class="alb-title">{snapshot.live.item ? `${snapshot.live.item.title} (${snapshot.live.slideIndex + 1}/${snapshot.live.item.slides.length})` : "Nothing Live"}</span>
              </div>
              <div class="asst-stage">
                <RemoteStagePanel stage={snapshot.stageControl} canEditAlert={true} canEditTimer={false} onAct={(p, m) => void actAssist(p, m)} />
                {#if (snapshot.props?.length ?? 0) > 0 && (snapshot.remoteConfig?.allowPropsControl ?? true)}
                  <div class="props-head">
                    <span class="sec-lbl">Live Props ({snapshot.activeProps?.length ?? 0})</span>
                    {#if (snapshot.activeProps?.length ?? 0) > 0}
                      <button class="mini-clr" disabled={locked} onclick={() => void actAssist({ type: "clearAllProps", groupFilter: null }, "Props cleared")}>Clear All</button>
                    {/if}
                  </div>
                  <div class="props-grid">
                    {#each snapshot.props ?? [] as p (p.id)}
                      {@const isOn = Boolean(snapshot.activeProps?.some((a) => a.propId === p.id))}
                      <button class="p-card" class:on={isOn} disabled={locked} onclick={() => void actAssist({ type: "toggleProp", propId: p.id, active: !isOn }, `${p.name} ${isOn ? "OFF" : "ON"}`)}>
                        <span class="p-dot" class:on={isOn}></span>{p.name}
                      </button>
                    {/each}
                  </div>
                {/if}
              </div>
            </section>
          </div>
        {:else if tab === "stage"}
          <div class="asst-stage">
            <RemoteStagePanel stage={snapshot.stageControl} canEditAlert={true} canEditTimer={false} onAct={(p, m) => void actAssist(p, m)} />
            {#if (snapshot.props?.length ?? 0) > 0 && (snapshot.remoteConfig?.allowPropsControl ?? true)}
              <div class="props-head">
                <span class="sec-lbl">Live Props ({snapshot.activeProps?.length ?? 0})</span>
                {#if (snapshot.activeProps?.length ?? 0) > 0}
                  <button class="mini-clr" disabled={locked} onclick={() => void actAssist({ type: "clearAllProps", groupFilter: null }, "Props cleared")}>Clear All</button>
                {/if}
              </div>
              <div class="props-grid">
                {#each snapshot.props ?? [] as p (p.id)}
                  {@const isOn = Boolean(snapshot.activeProps?.some((a) => a.propId === p.id))}
                  <button class="p-card" class:on={isOn} disabled={locked} onclick={() => void actAssist({ type: "toggleProp", propId: p.id, active: !isOn }, `${p.name} ${isOn ? "OFF" : "ON"}`)}>
                    <span class="p-dot" class:on={isOn}></span>{p.name}
                  </button>
                {/each}
              </div>
            {/if}
          </div>
        {:else}
          <RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} />
        {/if}
      {:else if session.role === "full"}
        {#if wideMode}
          <div class="wide-split-full">
            <section class="pane prep-pane">
              <div class="pane-hdr">Schedule, Library &amp; Prep</div>
              <RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} />
            </section>
            <section class="pane live-pane">
              <RemoteLiveTab {snapshot} role={session.role} {token} {locked} wide={true} onNotice={setNotice} />
            </section>
          </div>
        {:else if tab === "prep"}
          <RemotePrepTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} />
        {:else}
          <RemoteLiveTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} />
        {/if}
      {:else}
        <RemoteLiveTab {snapshot} role={session.role} {token} {locked} wide={wideMode} onNotice={setNotice} />
      {/if}
    </div>
  {:else}
    <div class="loading">Connecting to Lumina…</div>
  {/if}
</main>

<style>
  :global(html:has(.rem-shell)), :global(body:has(.rem-shell)), :global(#app:has(.rem-shell)) {
    height: auto !important; min-height: 100%; overflow-x: hidden; overflow-y: auto !important; -webkit-overflow-scrolling: touch;
  }
  .rem-shell { min-height: 100vh; min-height: 100dvh; background: #0c0e12; color: #f1f5f9; display: flex; flex-direction: column; padding-bottom: env(safe-area-inset-bottom, 16px); }
  .login-card { width: min(360px, 92vw); margin: auto; padding: 24px 20px; border-radius: 12px; border: 1px solid #262b36; background: #141820; display: flex; flex-direction: column; gap: 12px; }
  .brand-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
  .brand { font-size: 16px; font-weight: 800; letter-spacing: 0.1em; color: #f8fafc; }
  .dev-badge, .dev-pill { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: #1f2937; color: #cbd5e1; }
  .sub { font-size: 12.5px; color: #94a3b8; line-height: 1.4; }
  .in { height: 44px; padding: 0 12px; border-radius: 8px; border: 1px solid #334155; background: #0b0e14; color: #f8fafc; font-size: 15px; }
  .in.pin { font-family: var(--font-mono); font-size: 20px; letter-spacing: 0.25em; text-align: center; }
  .btn-login { height: 46px; border-radius: 8px; border: none; background: #2563eb; color: #fff; font-size: 15px; font-weight: 700; cursor: pointer; }
  .err-box { padding: 8px 10px; border-radius: 6px; background: rgba(220, 38, 38, 0.2); color: #fecaca; font-size: 12px; }
  .warn-box { padding: 8px 10px; border-radius: 6px; background: rgba(245, 158, 11, 0.2); color: #fde68a; font-size: 12px; }
  .rem-head { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; border-bottom: 1px solid #222733; background: #12151c; position: sticky; top: 0; z-index: 20; gap: 8px; }
  .head-left, .head-right { display: flex; align-items: center; gap: 7px; min-width: 0; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: #22c55e; flex-shrink: 0; }
  .dev { font-size: 13px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .role-pill, .lock-pill { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: #1e293b; color: #93c5fd; }
  .lock-pill { background: rgba(245, 158, 11, 0.22); color: #fde68a; }
  .out-btn { height: 28px; padding: 0 10px; border-radius: 6px; border: 1px solid #334155; background: transparent; color: #cbd5e1; font-size: 12px; cursor: pointer; white-space: nowrap; }
  .asst-live-bar { display: flex; align-items: center; gap: 8px; margin: 10px auto 0; width: min(652px, calc(100% - 28px)); padding: 7px 10px; border-radius: 8px; border: 1px solid rgba(229, 72, 77, 0.45); background: #151923; }
  .asst-live-bar.inline { width: 100%; margin: 0 0 10px; }
  .alb-tag { font-size: 9.5px; font-weight: 800; padding: 2px 6px; border-radius: 4px; background: rgba(229, 72, 77, 0.24); color: #fda4af; flex-shrink: 0; }
  .alb-title { font-size: 12px; font-weight: 600; color: #e2e8f0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .main-tabs { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; padding: 10px 14px 0; max-width: 680px; width: 100%; margin: 0 auto; }
  .mtab { height: 38px; border-radius: 8px; border: 1px solid #262b36; background: #141820; color: #94a3b8; font-size: 13px; font-weight: 700; cursor: pointer; }
  .mtab.active { background: #2563eb; border-color: #3b82f6; color: #fff; }
  .toast { margin: 10px auto 0; width: min(652px, calc(100% - 28px)); padding: 8px 12px; border-radius: 8px; background: rgba(16, 185, 129, 0.2); border: 1px solid #10b981; color: #a7f3d0; font-size: 12.5px; }
  .toast.wide-toast { width: min(1452px, calc(100% - 28px)); }
  .rem-body { width: min(680px, 100%); margin: 0 auto; padding: 12px 14px 36px; }
  .rem-body.wide-body { width: min(1480px, 100%); padding: 14px 16px 36px; }
  .rem-body.wide-clicker { width: min(920px, 100%); }
  .wide-split-full { display: grid; grid-template-columns: minmax(320px, 380px) minmax(0, 1fr); gap: 16px; align-items: start; }
  .wide-split-asst { display: grid; grid-template-columns: minmax(0, 1.1fr) minmax(300px, 0.9fr); gap: 16px; align-items: start; }
  .pane { background: #10131a; border: 1px solid #1f2430; border-radius: 12px; padding: 12px; min-width: 0; }
  .pane-hdr { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: #94a3b8; margin-bottom: 10px; }
  .asst-stage { display: flex; flex-direction: column; gap: 10px; }
  .props-head { display: flex; align-items: center; justify-content: space-between; }
  .sec-lbl { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: #94a3b8; }
  .mini-clr { height: 28px; padding: 0 10px; border-radius: 6px; border: 1px solid #dc2626; background: transparent; color: #fecaca; font-size: 11.5px; font-weight: 600; }
  .props-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 6px; }
  .p-card { display: inline-flex; align-items: center; gap: 6px; height: 38px; padding: 0 10px; border-radius: 8px; border: 1px solid #334155; background: #141820; color: #f8fafc; font-size: 12.5px; font-weight: 700; cursor: pointer; }
  .p-card.on { border-color: #e5484d; background: rgba(229, 72, 77, 0.2); }
  .p-card:disabled { opacity: 0.4; }
  .p-dot { width: 7px; height: 7px; border-radius: 50%; background: #475569; flex-shrink: 0; }
  .p-dot.on { background: #ef4444; }
  .loading { margin: auto; color: #94a3b8; }
</style>
