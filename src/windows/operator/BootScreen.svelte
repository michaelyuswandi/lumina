<script lang="ts">
  interface Props {
    statusNotice: string | null;
    onRetry: () => void;
  }

  let { statusNotice, onRetry }: Props = $props();
</script>

<div class="boot-screen">
  <div>Initializing Lumina Engine…</div>
  {#if statusNotice}<div class="boot-err">{statusNotice}</div>{/if}
  <button class="btn" onclick={onRetry}>Retry</button>
</div>

<style>
  .boot-screen { display: flex; flex-direction: column; gap: 10px; align-items: center; justify-content: center; width: 100vw; height: 100vh; color: var(--text-secondary); }
  .boot-err { font-size: 12px; color: var(--accent-live); max-width: 520px; text-align: center; }
</style>
