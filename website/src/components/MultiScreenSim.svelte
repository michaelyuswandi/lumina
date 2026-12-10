<script lang="ts">
  import { DEMO_SLIDES } from '../lib/siteContent';
  import { reveal } from '../lib/reveal';

  let activeIdx = $state(0);
  let mode = $state<'LIVE' | 'CLEAR' | 'BLACKOUT'>('LIVE');

  const current = $derived(DEMO_SLIDES[activeIdx]);

  function handleKey(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement || e.target instanceof HTMLTextAreaElement) return;
    const k = e.key.toUpperCase();
    const idx = DEMO_SLIDES.findIndex((s) => s.key === k);
    if (idx >= 0) {
      activeIdx = idx;
      mode = 'LIVE';
    } else if (k === 'F2') {
      mode = 'CLEAR';
    } else if (k === 'ESCAPE') {
      mode = 'BLACKOUT';
    }
  }
</script>

<svelte:window onkeydown={handleKey} />

<section id="simulator" class="sim-section">
  <div class="container">
    <div class="sim-header" use:reveal>
      <span class="eyebrow">Multi-Screen Engine · 4 Peran Layar</span>
      <h2 class="section-title">Satu tombol, empat layar langsung sinkron.</h2>
      <p class="section-desc">
        Coba klik tombol di bawah (atau tekan <span class="kbd">V</span> <span class="kbd">C</span>
        <span class="kbd">B</span> <span class="kbd">T</span> dan <span class="kbd">Esc</span> di
        keyboard) untuk merasakan respon <em>zero-flicker</em> ke Proyektor, Stage Monitor, Backstage,
        dan OBS Lower-Third sekaligus.
      </p>
    </div>

    <div class="hotkey-bar" use:reveal={100}>
      {#each DEMO_SLIDES as slide, i}
        <button
          class="hotkey-btn"
          class:active={activeIdx === i && mode === 'LIVE'}
          onclick={() => {
            activeIdx = i;
            mode = 'LIVE';
          }}
        >
          <span class="kbd">{slide.key}</span>
          <span>{slide.label}</span>
        </button>
      {/each}
      <button class="hotkey-btn warn" class:active={mode === 'CLEAR'} onclick={() => (mode = 'CLEAR')}>
        <span class="kbd">F2</span>
        <span>Clear Text</span>
      </button>
      <button class="hotkey-btn dark" class:active={mode === 'BLACKOUT'} onclick={() => (mode = 'BLACKOUT')}>
        <span class="kbd">Esc</span>
        <span>Blackout</span>
      </button>
    </div>

    <div class="screens-grid" use:reveal={180}>
      <!-- 1. Main / Proyektor -->
      <div class="screen-card">
        <div class="card-bar"><span>MAIN · Proyektor / Videotron</span><span class="tag-live">{mode}</span></div>
        <div class="screen-view main-view" class:blackout={mode === 'BLACKOUT'}>
          <div class="shader-bg shader-deep-nebula"></div>
          {#if mode === 'LIVE'}
            <div class="main-lyrics">
              {#each current.lines as ln}<span>{ln}</span>{/each}
            </div>
          {:else if mode === 'CLEAR'}
            <span class="muted-state">Teks disembunyikan · Background tetap live</span>
          {/if}
        </div>
      </div>

      <!-- 2. Singer / Stage Monitor -->
      <div class="screen-card">
        <div class="card-bar"><span>SINGER · Stage Monitor</span><span class="tabular">09:18:04</span></div>
        <div class="screen-view stage-view">
          <div class="stage-tag">{current.tag} · {mode}</div>
          <div class="stage-curr">{mode === 'BLACKOUT' ? '— LAYAR BLACKOUT —' : current.lines.join(' ')}</div>
          <div class="stage-nxt">NEXT: {current.next}</div>
        </div>
      </div>

      <!-- 3. OBS Lower-Third -->
      <div class="screen-card">
        <div class="card-bar"><span>OBS · Livestream Lower-Third (Alpha)</span><span class="tag-obs">:4242</span></div>
        <div class="screen-view obs-view">
          <div class="camera-label">CAMERA FEED · LIVE STREAM</div>
          {#if mode === 'LIVE'}
            <div class="lower-third">
              <strong>{current.lines[0]}</strong>
              <span>{current.lines[1]}</span>
            </div>
          {/if}
        </div>
      </div>

      <!-- 4. Backstage -->
      <div class="screen-card">
        <div class="card-bar"><span>BACKSTAGE · Kru & Usher</span><span class="tag-ok">SSE SYNC</span></div>
        <div class="screen-view back-view">
          <div class="foh-badge" class:is-live={mode === 'LIVE'}>FOH STATUS: {mode}</div>
          <div class="back-timer tabular">14:32</div>
          <div class="back-queue">Up Next: {current.next}</div>
        </div>
      </div>
    </div>
  </div>
</section>

<style>
  .sim-section { padding: 100px 0; }
  .sim-header { margin-bottom: 28px; }
  .hotkey-bar { display: flex; flex-wrap: wrap; gap: 10px; margin-bottom: 28px; }
  .hotkey-btn { display: inline-flex; align-items: center; gap: 8px; padding: 8px 14px; border-radius: 10px; background: var(--bg-panel); border: 1px solid var(--border-subtle); color: var(--text-secondary); font-size: 13px; font-weight: 500; transition: border-color 150ms, background 150ms, color 150ms; }
  .hotkey-btn:hover { border-color: var(--border-strong); color: var(--text-primary); }
  .hotkey-btn.active { background: rgba(59, 130, 246, 0.16); border-color: #3b82f6; color: #93c5fd; }
  .hotkey-btn.warn.active { background: rgba(245, 158, 11, 0.18); border-color: #f59e0b; color: #fcd34d; }
  .hotkey-btn.dark.active { background: rgba(229, 72, 77, 0.18); border-color: #e5484d; color: #fda4af; }

  .screens-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 18px; }
  .screen-card { border-radius: 14px; background: var(--bg-surface); border: 1px solid var(--border-subtle); overflow: hidden; }
  .card-bar { display: flex; justify-content: space-between; align-items: center; padding: 9px 14px; font-size: 11px; font-weight: 600; letter-spacing: 0.04em; color: var(--text-secondary); border-bottom: 1px solid var(--border-subtle); background: #101115; }
  .tag-live { color: #fda4af; font-family: var(--font-mono); }
  .tag-obs { color: #93c5fd; font-family: var(--font-mono); }
  .tag-ok { color: #6ee7b7; font-family: var(--font-mono); }
  .screen-view { position: relative; aspect-ratio: 16 / 9; overflow: hidden; padding: 18px; display: flex; flex-direction: column; justify-content: center; }

  .main-view { align-items: center; text-align: center; background: #07080b; }
  .main-view.blackout .shader-bg { opacity: 0; }
  .main-lyrics { position: relative; z-index: 1; display: flex; flex-direction: column; gap: 4px; font-size: clamp(14px, 1.6vw, 19px); font-weight: 600; text-shadow: 0 2px 14px rgba(0, 0, 0, 0.85); }
  .muted-state { position: relative; z-index: 1; font-size: 12px; color: var(--text-secondary); background: rgba(0, 0, 0, 0.55); padding: 6px 12px; border-radius: 8px; }

  .stage-view { background: #07080b; justify-content: space-between; text-align: left; }
  .stage-tag { font-size: 11px; font-family: var(--font-mono); color: var(--accent-warm); }
  .stage-curr { font-size: clamp(14px, 1.5vw, 18px); font-weight: 600; color: #fff; }
  .stage-nxt { font-size: 12px; color: var(--text-secondary); padding-top: 8px; border-top: 1px solid var(--border-subtle); }

  .obs-view { background: radial-gradient(circle at 60% 35%, #232836, #0d1017 75%); justify-content: flex-end; }
  .camera-label { position: absolute; top: 12px; left: 14px; font-size: 10px; font-family: var(--font-mono); color: rgba(255, 255, 255, 0.38); }
  .lower-third { display: flex; flex-direction: column; gap: 2px; padding: 10px 14px; border-radius: 8px; background: rgba(11, 12, 16, 0.82); border-left: 3px solid var(--accent-warm); font-size: 13px; }
  .lower-third span { font-size: 12px; color: var(--text-secondary); }

  .back-view { background: #0b0c10; justify-content: space-between; align-items: flex-start; }
  .foh-badge { padding: 4px 10px; border-radius: 6px; font-size: 11px; font-family: var(--font-mono); background: rgba(245, 158, 11, 0.16); color: #fcd34d; }
  .foh-badge.is-live { background: rgba(229, 72, 77, 0.2); color: #fda4af; }
  .back-timer { font-size: 34px; font-weight: 600; color: #eceef2; }
  .back-queue { font-size: 12px; color: var(--text-secondary); }

  @media (max-width: 780px) {
    .screens-grid { grid-template-columns: 1fr; }
  }
</style>
