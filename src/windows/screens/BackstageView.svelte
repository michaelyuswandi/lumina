<script lang="ts">
  import type { OutputScreen, ProjectionSnapshot } from "../../lib/types";
  import StageLayoutView from "../stage/StageLayoutView.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    screen: OutputScreen;
  }

  let { snapshot, screen }: Props = $props();
</script>

<StageLayoutView {snapshot} {screen} />
