<script lang="ts">
  import { onMount } from "svelte";
  import { api, onProjectionUpdated } from "../../lib/ipc";
  import { remoteAuth } from "../../lib/remoteApi";
  import type { ProjectionSnapshot, RemoteSessionInfo } from "../../lib/types";
  import RemoteLiveTab from "./RemoteLiveTab.svelte";
  import RemotePrepTab from "./RemotePrepTab.svelte";

  const STORAGE_KEY = "lumina.remoteAuth";

  let snapshot = $state<ProjectionSnapshot | null>(null);
  let token = $state<string | null>(null);
  let session = $state<RemoteSessionInfo | null>(null);
  let pin = $state("");
  let deviceName = $state(
    /iPad/i.test(navigator.userAgent) ? "iPad" : /iPhone|Android/i.test(navigator.userAgent) ? "Phone" : "Laptop Op 2",
  );
  let authError = $state<string | null>(null);
  let notice = $state<string | null>(null);
  let tab = $state<"live" | "prep">("live");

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

    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        snapshot = await api.getSnapshot();
        unlisten = await onProjectionUpdated((next) => (snapshot = next), () => snapshot);
      } catch (err) {
        authError = err instanceof Error ? err.message : String(err);
      }
    })();
    return () => unlisten?.();
  });

  let locked = $derived(Boolean(snapshot?.remoteConfig?.liveLocked));
  let remoteEnabled = $derived(snapshot?.remoteConfig?.enabled ?? true);
</script>

<main class="rem-shell">
  {#if !token || !session}
    <form class="login-card" onsubmit={doLogin}>
      <div class="brand">LUMINA REMOTE</div>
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
        {#if locked}<span class="lock-pill">LIVE LOCKED</span>{/if}
      </div>
      <button class="out-btn" onclick={logout}>Keluar</button>
    </header>

    {#if session.role === "full"}
      <div class="main-tabs">
        <button class="mtab" class:active={tab === "live"} onclick={() => (tab = "live")}>Live Control</button>
        <button class="mtab" class:active={tab === "prep"} onclick={() => (tab = "prep")}>Prep / Upload</button>
      </div>
    {/if}

    {#if notice}<div class="toast">{notice}</div>{/if}

    <div class="rem-body">
      {#if session.role === "assistant" || (session.role === "full" && tab === "prep")}
        <RemotePrepTab {snapshot} {token} onNotice={setNotice} />
      {:else}
        <RemoteLiveTab {snapshot} role={session.role} {token} {locked} onNotice={setNotice} />
      {/if}
    </div>
  {:else}
    <div class="loading">Connecting to Lumina…</div>
  {/if}
</main>

<style>
  .rem-shell { min-height: 100vh; background: #0c0e12; color: #f1f5f9; display: flex; flex-direction: column; overflow-y: auto; }
  .login-card { width: min(360px, 92vw); margin: auto; padding: 24px 20px; border-radius: 12px; border: 1px solid #262b36; background: #141820; display: flex; flex-direction: column; gap: 12px; }
  .brand { font-size: 16px; font-weight: 800; letter-spacing: 0.1em; color: #f8fafc; }
  .sub { font-size: 12.5px; color: #94a3b8; line-height: 1.4; }
  .in { height: 44px; padding: 0 12px; border-radius: 8px; border: 1px solid #334155; background: #0b0e14; color: #f8fafc; font-size: 15px; }
  .in.pin { font-family: var(--font-mono); font-size: 20px; letter-spacing: 0.25em; text-align: center; }
  .btn-login { height: 46px; border-radius: 8px; border: none; background: #2563eb; color: #fff; font-size: 15px; font-weight: 700; cursor: pointer; }
  .err-box { padding: 8px 10px; border-radius: 6px; background: rgba(220, 38, 38, 0.2); color: #fecaca; font-size: 12px; }
  .warn-box { padding: 8px 10px; border-radius: 6px; background: rgba(245, 158, 11, 0.2); color: #fde68a; font-size: 12px; }
  .rem-head { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; border-bottom: 1px solid #222733; background: #12151c; position: sticky; top: 0; z-index: 10; }
  .head-left { display: flex; align-items: center; gap: 7px; min-width: 0; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: #22c55e; flex-shrink: 0; }
  .dev { font-size: 13px; font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .role-pill, .lock-pill { font-size: 10px; font-weight: 700; padding: 2px 6px; border-radius: 4px; background: #1e293b; color: #93c5fd; }
  .lock-pill { background: rgba(245, 158, 11, 0.22); color: #fde68a; }
  .out-btn { height: 28px; padding: 0 10px; border-radius: 6px; border: 1px solid #334155; background: transparent; color: #cbd5e1; font-size: 12px; cursor: pointer; }
  .main-tabs { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; padding: 10px 14px 0; max-width: 680px; width: 100%; margin: 0 auto; }
  .mtab { height: 38px; border-radius: 8px; border: 1px solid #262b36; background: #141820; color: #94a3b8; font-size: 13px; font-weight: 700; cursor: pointer; }
  .mtab.active { background: #2563eb; border-color: #3b82f6; color: #fff; }
  .toast { margin: 10px auto 0; width: min(652px, calc(100% - 28px)); padding: 8px 12px; border-radius: 8px; background: rgba(16, 185, 129, 0.2); border: 1px solid #10b981; color: #a7f3d0; font-size: 12.5px; }
  .rem-body { width: min(680px, 100%); margin: 0 auto; padding: 12px 14px 28px; }
  .loading { margin: auto; color: #94a3b8; }
</style>
