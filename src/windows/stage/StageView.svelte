<script lang="ts">
  import { onMount } from "svelte";
  import { api, onProjectionUpdated } from "../../lib/ipc";
  import type { OutputScreen, ProjectionSnapshot } from "../../lib/types";
  import StageLayoutView from "./StageLayoutView.svelte";

  interface Props {
    snapshot?: ProjectionSnapshot | null;
    screen?: OutputScreen | null;
  }

  let { snapshot: externalSnapshot = undefined, screen = null }: Props = $props();
  let internalSnapshot = $state<ProjectionSnapshot | null>(null);
  let snapshot = $derived(externalSnapshot !== undefined ? externalSnapshot : internalSnapshot);
  let resolvedScreen = $derived(
    screen ??
      snapshot?.screens.find((s) => s.role === "singer") ??
      snapshot?.screens[0] ??
      null,
  );

  onMount(() => {
    if (externalSnapshot !== undefined) return;
    let unlisten: (() => void) | undefined;
    void (async () => {
      internalSnapshot = await api.getSnapshot();
      unlisten = await onProjectionUpdated(
        (next) => (internalSnapshot = next),
        () => internalSnapshot,
      );
    })();
    return () => unlisten?.();
  });
</script>

{#if snapshot && resolvedScreen}
  <StageLayoutView {snapshot} screen={resolvedScreen} />
{/if}
