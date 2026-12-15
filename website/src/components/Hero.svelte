<script lang="ts">
  import { onMount } from 'svelte';
  import { RELEASES_URL } from '../lib/siteContent';

  const targets = [
    'Proyektor & Videotron',
    'Stage Monitor Penyanyi',
    'Livestream OBS Lower-Third',
    'Lighting Luxora v2',
  ];

  let targetIdx = $state(0);
  let outputMode = $state<'LIVE' | 'CLEAR' | 'LOGO' | 'BLACKOUT'>('LIVE');

  onMount(() => {
    const id = setInterval(() => {
      targetIdx = (targetIdx + 1) % targets.length;
    }, 2800);
    return () => clearInterval(id);
  });
</script>

<section id="top" class="hero">
  <div class="container hero-inner">
    <div class="hero-badges">
      <span class="pill-tag">Gratis 100% untuk setiap gereja</span>
      <span class="pill-tag">macOS & Windows x64</span>
      <span class="pill-tag">Rust + Tauri v2 · Zero-Flicker</span>
    </div>

    <h1 class="hero-title">
      Software presentasi ibadah modern untuk
      <span class="word-cycler" aria-live="polite">{targets[targetIdx]}</span>
    </h1>

    <p class="hero-sub">
      Lirik lagu, Alkitab Terjemahan Baru offline, 6 GPU shader bawaan, dan kontrol multi-layar
      dalam satu konsol native yang sangat ringan. Cepat seperti EasyWorship, modern seperti
      aplikasi kreatif pro.
    </p>

    <div class="hero-cta">
      <a class="btn btn-primary" href={RELEASES_URL} target="_blank" rel="noreferrer">
        Download Gratis (Mac & Windows)
      </a>
      <a class="btn btn-secondary" href="#simulator">Coba Simulasi Live</a>
    </div>
    <p class="hero-note">Tanpa watermark · Tanpa kartu kredit · Offline-ready saat ibadah</p>

    <!-- Interactive Hero Console Mockup + 6 Staggered Callout Pins -->
    <div class="console-stage">
      <div class="console-frame">
        <div class="console-topbar">
          <div class="dots"><span></span><span></span><span></span></div>
          <span class="console-title">Lumina — Ibadah Raya Minggu · 09.00 WIB</span>
          <div class="mode-pills">
            <button class:active={outputMode === 'LIVE'} class="m-live" onclick={() => (outputMode = 'LIVE')}>F1 LIVE</button>
            <button class:active={outputMode === 'CLEAR'} class="m-clear" onclick={() => (outputMode = 'CLEAR')}>F2 CLEAR</button>
            <button class:active={outputMode === 'LOGO'} class="m-logo" onclick={() => (outputMode = 'LOGO')}>F3 LOGO</button>
            <button class:active={outputMode === 'BLACKOUT'} class="m-black" onclick={() => (outputMode = 'BLACKOUT')}>ESC BLACK</button>
          </div>
        </div>

        <div class="console-grid">
          <aside class="pane">
            <div class="pane-head">SCHEDULE IBADAH</div>
            <div class="sched-item active">01 · Kumenyembah (Live)</div>
            <div class="sched-item">02 · Sungguh Besar Setia-Mu</div>
            <div class="sched-item">03 · Yohanes 3:16 (TB)</div>
            <div class="sched-item">04 · Video Bumper Khotbah</div>
            <div class="sched-item">05 · Pengumuman Gereja.pptx</div>
          </aside>

          <div class="pane center-pane">
            <div class="pane-head">AUDIENCE OUTPUT · MAIN (1920×1080)</div>
            <div class="live-canvas" class:blackout={outputMode === 'BLACKOUT'}>
              <div class="shader-bg shader-light-rays"></div>
              {#if outputMode === 'LIVE'}
                <div class="slide-text">
                  <span>Kumenyembah dalam kudus hadirat-Mu</span>
                  <span>Hampiri takhta kasih karunia-Mu Bapa</span>
                </div>
              {:else if outputMode === 'CLEAR'}
                <div class="state-chip">CLEAR TEXT · Background tetap berjalan mulus</div>
              {:else if outputMode === 'LOGO'}
                <div class="logo-chip">GEREJA · LOGO MODE</div>
              {:else}
                <div class="state-chip">BLACKOUT · Video & Audio terjeda aman</div>
              {/if}
            </div>
          </div>

          <aside class="pane">
            <div class="pane-head">STAGE & LAN SYNC</div>
            <div class="stage-mini">
              <div class="stage-clock tabular">09:14:22</div>
              <div class="stage-next">NEXT: Sungguh besar setia-Mu...</div>
              <div class="sync-row"><span class="dot-green"></span>OBS Lower-Third (:4242)</div>
              <div class="sync-row"><span class="dot-amber"></span>Luxora v2 Cue #04 (:7878)</div>
            </div>
          </aside>
        </div>
      </div>

      <!-- 6 Staggered Callout Pins ala LlamaPresenter -->
      <div class="callout-pin pin-1" style="--callout-delay:0.15s;--callout-shift:-8px;">Rust Single-State · Zero Flicker</div>
      <div class="callout-pin pin-2" style="--callout-delay:0.45s;--callout-shift:8px;">Mode F1–F3 & Esc Instan</div>
      <div class="callout-pin pin-3" style="--callout-delay:0.75s;--callout-shift:-8px;">Edit Schedule Aman Saat Live</div>
      <div class="callout-pin pin-4" style="--callout-delay:1.05s;--callout-shift:8px;">6 Built-in GPU Shaders</div>
      <div class="callout-pin pin-5" style="--callout-delay:1.35s;--callout-shift:8px;">OBS & Luxora v2 Auto-Sync</div>
      <div class="callout-pin pin-6" style="--callout-delay:1.65s;--callout-shift:-8px;">Alkitab TB Offline (FTS5)</div>
    </div>
  </div>
</section>

<style>
  .hero { padding: 128px 0 84px; position: relative; overflow: hidden; }
  .hero-inner { display: flex; flex-direction: column; align-items: center; text-align: center; }
  .hero-badges { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; margin-bottom: 24px; }
  .hero-title { margin: 0 0 20px; max-width: 860px; font-size: clamp(34px, 5.4vw, 62px); font-weight: 600; letter-spacing: -0.035em; line-height: 1.08; }
  .word-cycler { display: block; color: var(--accent-warm); margin-top: 6px; }
  .hero-sub { margin: 0 0 28px; max-width: 640px; font-size: 17px; color: var(--text-secondary); }
  .hero-cta { display: flex; flex-wrap: wrap; justify-content: center; gap: 12px; }
  .hero-note { margin: 14px 0 54px; font-size: 13px; color: var(--text-muted); }

  .console-stage { position: relative; width: 100%; max-width: 1040px; }
  .console-frame { border-radius: 16px; background: #141518; border: 1px solid var(--border-strong); overflow: hidden; box-shadow: 0 32px 90px rgba(0, 0, 0, 0.72); text-align: left; }
  .console-topbar { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 10px 14px; background: #111215; border-bottom: 1px solid var(--border-subtle); flex-wrap: wrap; }
  .dots { display: flex; gap: 6px; }
  .dots span { width: 10px; height: 10px; border-radius: 50%; background: rgba(255, 255, 255, 0.14); }
  .console-title { font-size: 12px; color: var(--text-secondary); font-weight: 500; }
  .mode-pills { display: flex; gap: 6px; flex-wrap: wrap; }
  .mode-pills button { padding: 4px 9px; border-radius: 6px; font-size: 11px; font-weight: 600; font-family: var(--font-mono); background: #1d2027; border: 1px solid var(--border-subtle); color: var(--text-secondary); }
  .mode-pills button.m-live.active { background: rgba(229, 72, 77, 0.22); border-color: #e5484d; color: #fda4af; }
  .mode-pills button.m-clear.active { background: rgba(245, 158, 11, 0.22); border-color: #f59e0b; color: #fcd34d; }
  .mode-pills button.m-logo.active { background: rgba(16, 185, 129, 0.22); border-color: #10b981; color: #6ee7b7; }
  .mode-pills button.m-black.active { background: rgba(255, 255, 255, 0.14); border-color: #fff; color: #fff; }

  .console-grid { display: grid; grid-template-columns: 220px 1fr 220px; min-height: 330px; }
  .pane { padding: 12px; border-right: 1px solid var(--border-subtle); }
  .pane:last-child { border-right: none; }
  .pane-head { font-size: 10px; font-weight: 600; letter-spacing: 0.08em; color: var(--text-muted); margin-bottom: 10px; }
  .sched-item { padding: 7px 9px; border-radius: 6px; font-size: 12px; color: var(--text-secondary); margin-bottom: 4px; }
  .sched-item.active { background: rgba(59, 130, 246, 0.18); color: #93c5fd; border: 1px solid rgba(59, 130, 246, 0.35); }
  .live-canvas { position: relative; aspect-ratio: 16 / 9; border-radius: 10px; overflow: hidden; display: grid; place-items: center; padding: 24px; border: 1px solid var(--border-subtle); background: #07080b; }
  .live-canvas.blackout .shader-bg { opacity: 0; }
  .slide-text { position: relative; z-index: 1; display: flex; flex-direction: column; gap: 6px; text-align: center; font-size: clamp(16px, 2vw, 23px); font-weight: 600; text-shadow: 0 2px 16px rgba(0, 0, 0, 0.85); }
  .state-chip, .logo-chip { position: relative; z-index: 1; padding: 8px 14px; border-radius: 8px; font-size: 12px; font-family: var(--font-mono); background: rgba(0, 0, 0, 0.65); border: 1px solid var(--border-strong); color: var(--text-secondary); }
  .logo-chip { color: #6ee7b7; border-color: rgba(16, 185, 129, 0.45); letter-spacing: 0.12em; }
  .stage-mini { display: flex; flex-direction: column; gap: 10px; background: #07080b; padding: 12px; border-radius: 10px; border: 1px solid var(--border-subtle); }
  .stage-clock { font-size: 24px; font-weight: 600; color: #eceef2; }
  .stage-next { font-size: 12px; color: var(--text-secondary); border-left: 2px solid var(--accent-warm); padding-left: 8px; }
  .sync-row { display: flex; align-items: center; gap: 7px; font-size: 11px; color: var(--text-secondary); font-family: var(--font-mono); }
  .dot-green, .dot-amber { width: 7px; height: 7px; border-radius: 50%; }
  .dot-green { background: #10b981; }
  .dot-amber { background: #f59e0b; }

  .callout-pin { position: absolute; z-index: 5; padding: 6px 11px; border-radius: 999px; font-size: 11px; font-weight: 500; background: rgba(20, 22, 27, 0.92); border: 1px solid var(--border-strong); color: var(--text-primary); backdrop-filter: blur(8px); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.45); pointer-events: none; }
  .pin-1 { top: -16px; left: 24px; }
  .pin-2 { top: -16px; right: 28px; }
  .pin-3 { top: 44%; left: -18px; }
  .pin-4 { bottom: -16px; left: 38%; }
  .pin-5 { top: 42%; right: -18px; }
  .pin-6 { bottom: -16px; left: 24px; }

  @media (max-width: 960px) {
    .console-grid { grid-template-columns: 1fr; }
    .pane { border-right: none; border-bottom: 1px solid var(--border-subtle); }
    .callout-pin { display: none; }
  }
</style>
