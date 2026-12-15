<script lang="ts">
  import { fmtMod } from "../../lib/shortcuts";
  import type { DisplayInfo } from "../../lib/types";

  interface Props {
    statusNotice: string | null;
    activeDisplay: DisplayInfo | null;
  }

  let { statusNotice, activeDisplay }: Props = $props();
</script>

<footer class="statusbar">
  <span>
    Keys: ↑/↓/←/→/Space Step • 1–9 Slide • V/P/C/B/T Section • F1–F3/Esc Override • {fmtMod(",")} Settings
  </span>
  <span class="tabular">
    {#if statusNotice}
      {statusNotice}
    {:else if activeDisplay}
      Target: {activeDisplay.name} ({activeDisplay.width}×{activeDisplay.height})
    {:else}
      No display selected
    {/if}
  </span>
</footer>
