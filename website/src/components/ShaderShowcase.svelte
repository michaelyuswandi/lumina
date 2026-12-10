<script lang="ts">
  import { SHADER_PRESETS } from '../lib/siteContent';
  import { reveal } from '../lib/reveal';

  let selected = $state(SHADER_PRESETS[0]);
</script>

<section id="shaders" class="shader-section">
  <div class="container shader-layout">
    <div class="shader-copy" use:reveal>
      <span class="eyebrow">6 Built-in GPU Shaders · Three.js</span>
      <h2 class="section-title">Background ibadah mulus, tanpa unduh video bergiga-giga.</h2>
      <p class="section-desc">
        Lumina menyertakan 6 shader GPU bawaan yang berputar mulus tanpa sambungan (*seamless loop*)
        dan tetap tenang di belakang lirik. Klik preset di bawah untuk melihat suasananya langsung.
      </p>

      <div class="preset-grid">
        {#each SHADER_PRESETS as preset}
          <button
            class="preset-card"
            class:active={selected.id === preset.id}
            onclick={() => (selected = preset)}
          >
            <strong>{preset.name}</strong>
            <span>{preset.mood}</span>
          </button>
        {/each}
      </div>
    </div>

    <div class="shader-preview-wrap" use:reveal={140}>
      <div class="shader-viewport">
        <div class={`shader-bg shader-${selected.id}`}></div>
        <div class="shader-overlay-text">
          <span class="shader-pill">{selected.name} · Seamless Loop</span>
          <p class="worship-lyric">
            Sebab Engkau besar dan perbuatan-Mu ajaib,<br />
            tiada yang seperti Engkau Tuhan
          </p>
          <span class="shader-caption">{selected.desc}</span>
        </div>
      </div>
    </div>
  </div>
</section>

<style>
  .shader-section {
    padding: 96px 0;
    border-top: 1px solid var(--border-subtle);
    background: #0d0e12;
  }

  .shader-layout {
    display: grid;
    grid-template-columns: 1fr 1.15fr;
    gap: 44px;
    align-items: center;
  }

  .preset-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 10px;
    margin-top: 28px;
  }

  .preset-card {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 3px;
    padding: 12px 14px;
    border-radius: 12px;
    background: var(--bg-panel);
    border: 1px solid var(--border-subtle);
    text-align: left;
    transition: border-color 160ms ease, background 160ms ease;
  }

  .preset-card strong {
    font-size: 14px;
    color: var(--text-primary);
  }

  .preset-card span {
    font-size: 12px;
    color: var(--text-muted);
  }

  .preset-card:hover {
    border-color: var(--border-strong);
  }

  .preset-card.active {
    background: rgba(245, 158, 11, 0.12);
    border-color: rgba(245, 158, 11, 0.55);
  }

  .preset-card.active span {
    color: #fcd34d;
  }

  .shader-viewport {
    position: relative;
    aspect-ratio: 16 / 10;
    border-radius: 18px;
    overflow: hidden;
    border: 1px solid var(--border-strong);
    box-shadow: 0 28px 80px rgba(0, 0, 0, 0.6);
    display: grid;
    place-items: center;
    padding: 28px;
    text-align: center;
  }

  .shader-overlay-text {
    position: relative;
    z-index: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 16px;
  }

  .shader-pill {
    padding: 5px 12px;
    border-radius: 999px;
    font-size: 11px;
    font-family: var(--font-mono);
    background: rgba(0, 0, 0, 0.52);
    border: 1px solid rgba(255, 255, 255, 0.16);
    color: var(--text-primary);
  }

  .worship-lyric {
    margin: 0;
    font-size: clamp(18px, 2.2vw, 26px);
    font-weight: 600;
    line-height: 1.35;
    text-shadow: 0 3px 20px rgba(0, 0, 0, 0.85);
  }

  .shader-caption {
    font-size: 13px;
    color: rgba(236, 238, 242, 0.78);
    max-width: 420px;
  }

  @media (max-width: 920px) {
    .shader-layout {
      grid-template-columns: 1fr;
    }
  }
</style>
