<script lang="ts">
  import { onMount } from "svelte";
  import { api, onProjectionUpdated } from "../../lib/ipc";
  import type { ProjectionSnapshot } from "../../lib/types";

  let snapshot = $state<ProjectionSnapshot | null>(null);
  let error = $state<string | null>(null);

  onMount(() => {
    let unlisten: (() => void) | undefined;
    void (async () => {
      try {
        snapshot = await api.getSnapshot();
        unlisten = await onProjectionUpdated(
          (next) => {
            snapshot = next;
          },
          () => snapshot,
        );
      } catch (err) {
        error = err instanceof Error ? err.message : String(err);
      }
    })();
    return () => unlisten?.();
  });
</script>

<main class="hub">
  <div class="hub-head">
    <h1>Lumina Web Outputs</h1>
    <p>Select a screen to open on this TV, tablet, or OBS Browser Source.</p>
  </div>

  {#if snapshot}
    <div class="cards">
      {#each snapshot.screens as scr (scr.id)}
        <a class="card" class:off={!scr.enabled} href="#/screen/{encodeURIComponent(scr.id)}">
          <div class="card-top">
            <span class="card-name">{scr.name}</span>
            <span class="badge" class:on={scr.enabled}>{scr.enabled ? "ACTIVE" : "OFF"}</span>
          </div>
          <div class="card-meta">
            Role: {scr.role.toUpperCase()} · Transport: {scr.transport.toUpperCase()}
          </div>
          <div class="card-url">/#/screen/{scr.id}</div>
        </a>
      {/each}
    </div>
  {:else if error}
    <div class="err">{error}</div>
  {:else}
    <div class="err">Connecting to Lumina…</div>
  {/if}
</main>

<style>
  .hub { min-height: 100vh; padding: 32px 24px; background: #0c0e12; color: #f1f5f9; overflow-y: auto; }
  .hub-head { max-width: 760px; margin: 0 auto 24px; }
  .hub-head h1 { margin: 0 0 6px; font-size: 24px; }
  .hub-head p { margin: 0; color: #94a3b8; font-size: 14px; }
  .cards { max-width: 760px; margin: 0 auto; display: grid; grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); gap: 12px; }
  .card { display: flex; flex-direction: column; gap: 6px; padding: 16px; border-radius: 9px; border: 1px solid #262b36; background: #141820; color: inherit; text-decoration: none; }
  .card:hover { border-color: #3b82f6; background: #181e29; }
  .card.off { opacity: 0.72; }
  .card-top { display: flex; justify-content: space-between; align-items: center; gap: 8px; }
  .card-name { font-size: 16px; font-weight: 700; }
  .badge { font-size: 10px; font-weight: 700; padding: 2px 7px; border-radius: 4px; background: #1e293b; color: #94a3b8; }
  .badge.on { background: rgba(16, 185, 129, 0.2); color: #6ee7b7; border: 1px solid #10b981; }
  .card-meta { font-size: 12px; color: #94a3b8; }
  .card-url { font-family: var(--font-mono); font-size: 11px; color: #60a5fa; }
  .err { max-width: 760px; margin: 0 auto; color: #94a3b8; }
</style>
