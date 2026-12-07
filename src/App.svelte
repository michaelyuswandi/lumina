<script lang="ts">
  import { onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { isTauriRuntime } from "./lib/ipc";
  import { initUiTheme } from "./lib/uiTheme";
  import OperatorView from "./windows/operator/OperatorView.svelte";
  import ScreenRouter from "./windows/screens/ScreenRouter.svelte";
  import WebHubIndex from "./windows/screens/WebHubIndex.svelte";

  function detectRoute(): { screenId: string | null; isRemote: boolean } {
    const hash = window.location.hash;
    if (hash.startsWith("#/remote")) return { screenId: null, isRemote: true };
    const screenMatch = hash.match(/#\/screen\/([^/?]+)/);
    if (screenMatch?.[1]) return { screenId: decodeURIComponent(screenMatch[1]), isRemote: false };
    if (hash.includes("output")) return { screenId: "main", isRemote: false };
    if (hash.includes("stage")) return { screenId: "singer", isRemote: false };
    if (!isTauriRuntime) return { screenId: null, isRemote: false };
    try {
      const lbl = getCurrentWindow().label;
      if (lbl.startsWith("screen-")) return { screenId: lbl.slice("screen-".length), isRemote: false };
      if (lbl === "output") return { screenId: "main", isRemote: false };
      if (lbl === "stage") return { screenId: "singer", isRemote: false };
    } catch {
      return { screenId: null, isRemote: false };
    }
    return { screenId: null, isRemote: false };
  }

  let route = $state(detectRoute());

  $effect(() => {
    return initUiTheme(Boolean(route.screenId));
  });

  onMount(() => {
    const onHash = () => { route = detectRoute(); };
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  });
</script>

{#if route.isRemote}
  {#await import("./windows/remote/RemoteView.svelte") then mod}
    <mod.default />
  {/await}
{:else if route.screenId}
  <ScreenRouter screenId={route.screenId} />
{:else if !isTauriRuntime}
  <WebHubIndex />
{:else}
  <OperatorView />
{/if}
