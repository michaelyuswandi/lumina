<script lang="ts">
  import BrandLogo from "../../components/ui/BrandLogo.svelte";

  interface Props {
    ready?: boolean;
    statusNotice: string | null;
    onRetry: () => void;
  }

  let { ready = false, statusNotice, onRetry }: Props = $props();

  let stage = $state("Starting Lumina Engine…");
  let showRetry = $state(false);
  let fading = $state(false);
  let dismissed = $state(false);
  let retryAttempt = $state(0);

  let hasError = $derived(Boolean(statusNotice && statusNotice.toLowerCase().includes("error")));

  $effect(() => {
    if (ready) {
      stage = "Workspace ready";
      fading = true;
      const doneTimer = setTimeout(() => { dismissed = true; }, 170);
      return () => clearTimeout(doneTimer);
    }
    const _attempt = retryAttempt;
    void _attempt;
    stage = "Starting Lumina Engine…";
    showRetry = false;
    const t1 = setTimeout(() => { stage = "Loading database & schedule…"; }, 380);
    const t2 = setTimeout(() => { stage = "Scanning displays & audio…"; }, 1300);
    const t3 = setTimeout(() => { showRetry = true; }, 3500);
    return () => { clearTimeout(t1); clearTimeout(t2); clearTimeout(t3); };
  });

  function handleRetry() {
    retryAttempt += 1;
    onRetry();
  }
</script>

{#if !dismissed}
  <div class="boot-screen" class:fading aria-busy={!fading}>
    <div class="boot-card">
      <div class="logo-wrap">
        <div class="logo-halo" aria-hidden="true"></div>
        <BrandLogo size={68} />
      </div>

      <div class="brand-row">
        <span class="brand-title">Lumina</span>
        <span class="brand-ver tabular">v0.1.1</span>
      </div>
      <div class="brand-sub">Worship Presentation Engine</div>

      <div class="progress-track" role="progressbar" aria-label="Loading Lumina">
        <div class="progress-bar" class:paused={hasError} class:complete={ready}></div>
      </div>

      <div class="stage-lbl">{stage}</div>

      {#if statusNotice}
        <div class="boot-err">{statusNotice}</div>
      {/if}

      {#if showRetry || hasError}
        <button class="btn retry-btn" onclick={handleRetry}>Retry Initialization</button>
      {/if}
    </div>
  </div>
{/if}

<style>
  .boot-screen {
    position: fixed;
    inset: 0;
    z-index: 90;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #141518;
    color: #eceef2;
    user-select: none;
    -webkit-user-select: none;
    transition: opacity 160ms ease-out;
  }
  .boot-screen.fading {
    opacity: 0;
    pointer-events: none;
  }
  .boot-card {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: min(360px, 88vw);
    padding: 24px 20px;
    text-align: center;
  }
  .logo-wrap {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .logo-halo {
    position: absolute;
    width: 88px;
    height: 88px;
    border-radius: 50%;
    background: radial-gradient(circle, rgba(245, 158, 11, 0.2) 0%, rgba(245, 158, 11, 0) 70%);
    pointer-events: none;
  }
  .brand-row {
    display: flex;
    align-items: center;
    gap: 7px;
    margin-top: 14px;
  }
  .brand-title {
    font-family: var(--font-display);
    font-size: 16px;
    font-weight: 700;
    letter-spacing: 0.08em;
    text-transform: uppercase;
    color: #eceef2;
  }
  .brand-ver {
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 600;
    padding: 1px 6px;
    border-radius: 4px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.04);
    color: #9ba1ae;
  }
  .brand-sub {
    margin-top: 3px;
    font-size: 11px;
    color: #6e7582;
    letter-spacing: 0.03em;
  }
  .progress-track {
    width: 176px;
    height: 2px;
    margin-top: 18px;
    border-radius: 999px;
    background: rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }
  .progress-bar {
    width: 44%;
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, rgba(245, 158, 11, 0.25), #f59e0b, rgba(255, 255, 255, 0.85));
    animation: boot-slide 1.15s cubic-bezier(0.4, 0, 0.2, 1) infinite;
  }
  .progress-bar.complete {
    animation: none;
    width: 100%;
    background: #f59e0b;
    transition: width 120ms ease-out;
  }
  .progress-bar.paused {
    animation: none;
    width: 100%;
    background: var(--accent-live);
    opacity: 0.7;
  }
  .stage-lbl {
    margin-top: 10px;
    font-size: 11.5px;
    color: #9ba1ae;
    min-height: 16px;
  }
  .boot-err {
    margin-top: 10px;
    padding: 7px 10px;
    border-radius: 6px;
    border: 1px solid var(--badge-live-border);
    background: var(--badge-live-bg);
    font-size: 11.5px;
    color: var(--badge-live-fg);
    max-width: 100%;
    word-break: break-word;
  }
  .retry-btn {
    margin-top: 12px;
    height: 28px;
    padding: 0 12px;
    font-size: 12px;
  }
  @keyframes boot-slide {
    0% { transform: translateX(-110%); }
    100% { transform: translateX(260%); }
  }
</style>
