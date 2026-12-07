<script lang="ts">
  import { api, isTauriRuntime } from "../../lib/ipc";
  import type { NdiStatus, OutputScreen } from "../../lib/types";

  interface Props {
    screen: OutputScreen;
    onUpdate: (patch: Partial<OutputScreen>) => void;
  }

  let { screen, onUpdate }: Props = $props();
  let ndiStatus = $state<NdiStatus | null>(null);

  $effect(() => {
    if (isTauriRuntime) {
      void api.getNdiStatus().then((st) => (ndiStatus = st)).catch(() => {});
    }
  });
</script>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">NDI Stream Name</div>
    <div class="stg-sub">
      {#if ndiStatus?.error}
        <span class="err-txt">{ndiStatus.error}</span>
      {:else if ndiStatus?.available}
        NDI ready (True Alpha RGBA{ndiStatus.ffmpegAvailable ? " + Video FFmpeg" : ""})
      {:else}
        Checking NDI Runtime…
      {/if}
    </div>
  </div>
  <input
    class="ndi-input"
    value={screen.ndiStreamName ?? ""}
    placeholder={`Lumina — ${screen.name}`}
    onchange={(e) => onUpdate({ ndiStreamName: e.currentTarget.value.trim() || null })}
  />
</div>

<div class="stg-row">
  <div class="stg-info">
    <div class="stg-title">NDI Frame Rate</div>
    <div class="stg-sub">1920×1080 RGBA with True Alpha key+fill &amp; auto multimedia</div>
  </div>
  <div class="stg-seg">
    <button
      class="stg-seg-btn"
      class:active={(screen.ndiFps ?? 30) === 30}
      onclick={() => onUpdate({ ndiFps: 30 })}
    >30 fps</button>
    <button
      class="stg-seg-btn"
      class:active={screen.ndiFps === 60}
      onclick={() => onUpdate({ ndiFps: 60 })}
    >60 fps</button>
  </div>
</div>

<style>
  .ndi-input {
    max-width: 210px;
    flex: 1;
    height: 30px;
    padding: 0 10px;
    border: 1px solid #343944;
    border-radius: 5px;
    background: #121418;
    color: #f1f5f9;
    font-weight: 600;
    font-size: 12.5px;
  }
  .err-txt { color: #fca5a5; }
</style>
