<script lang="ts">
  import { onMount } from "svelte";
  import { api, isTauriRuntime, onProjectionUpdated } from "../../lib/ipc";
  import type { OutputScreen, ProjectionSnapshot } from "../../lib/types";
  import OutputView from "../output/OutputView.svelte";
  import StageView from "../stage/StageView.svelte";
  import BackstageView from "./BackstageView.svelte";
  import KeystoneStage from "./KeystoneStage.svelte";
  import ObsView from "./ObsView.svelte";

  interface Props {
    screenId: string;
  }

  let { screenId }: Props = $props();
  let snapshot = $state<ProjectionSnapshot | null>(null);
  let loadError = $state<string | null>(null);

  let screen = $derived.by<OutputScreen | null>(() => {
    if (!snapshot) return null;
    return (
      snapshot.screens.find((s) => s.id === screenId) ??
      snapshot.screens.find((s) => s.role === screenId) ??
      snapshot.screens[0] ??
      null
    );
  });

  let isTransparentObs = $derived(
    screen?.role === "obs" && screen.obsBgMode === "transparent",
  );

  $effect(() => {
    const bg = isTransparentObs ? "transparent" : "";
    document.documentElement.style.background = bg;
    document.body.style.background = bg;
    const appEl = document.getElementById("app");
    if (appEl) appEl.style.background = bg;
  });

  onMount(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    void (async () => {
      for (let attempt = 0; attempt < 3; attempt++) {
        try {
          snapshot = await api.getSnapshot();
          loadError = null;
          break;
        } catch (err) {
          loadError = err instanceof Error ? err.message : String(err);
          if (attempt < 2 && !disposed) {
            await new Promise((r) => setTimeout(r, 150));
          }
        }
      }
      if (disposed) return;
      try {
        unlisten = await onProjectionUpdated(
          (next) => {
            snapshot = next;
            loadError = null;
          },
          () => snapshot,
        );
      } catch (err) {
        loadError = err instanceof Error ? err.message : String(err);
      }
    })();
    return () => {
      disposed = true;
      unlisten?.();
    };
  });
</script>

{#if snapshot && screen}
  {#if !isTauriRuntime && !screen.enabled}
    {#if screen.role === "obs"}
      <div class="empty-transparent"></div>
    {:else}
      <div class="paused-screen">
        <div class="paused-title">{screen.name}</div>
        <div class="paused-sub">Screen output is paused by the operator.</div>
      </div>
    {/if}
  {:else}
    <KeystoneStage {screen} transparentBg={isTransparentObs}>
      {#if screen.role === "main"}
        <OutputView {snapshot} {screen} />
      {:else if screen.role === "singer"}
        <StageView {snapshot} {screen} />
      {:else if screen.role === "backstage"}
        <BackstageView {snapshot} {screen} />
      {:else}
        <ObsView {snapshot} {screen} />
      {/if}
    </KeystoneStage>
  {/if}
{:else if loadError}
  <div class="paused-screen">
    <div class="paused-title">Connecting to Lumina…</div>
    <div class="paused-sub">{loadError}</div>
  </div>
{:else if !isTransparentObs}
  <div class="loading-black"></div>
{/if}

<style>
  .loading-black {
    width: 100vw;
    height: 100vh;
    background: #000000;
  }
  .empty-transparent {
    width: 100vw;
    height: 100vh;
    background: transparent;
  }
  .paused-screen {
    width: 100vw;
    height: 100vh;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    background: #090b0f;
    color: #cbd5e1;
  }
  .paused-title { font-size: 20px; font-weight: 700; }
  .paused-sub { font-size: 13px; color: #64748b; }
</style>
