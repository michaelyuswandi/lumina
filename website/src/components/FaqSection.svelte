<script lang="ts">
  import { FAQ_ITEMS, RELEASES_URL, REPO_URL } from '../lib/siteContent';
  import { reveal } from '../lib/reveal';

  let openIdx = $state<number | null>(0);

  function toggle(i: number) {
    openIdx = openIdx === i ? null : i;
  }
</script>

<section id="faq" class="faq-section">
  <div class="container faq-split">
    <div class="faq-left" use:reveal>
      <span class="eyebrow">Pertanyaan Umum</span>
      <h2 class="section-title">Hal yang sering ditanyakan tim multimedia.</h2>
      <p class="section-desc">
        Masih ada pertanyaan soal migrasi lagu, konfigurasi OBS, atau integrasi Luxora v2?
        Buka diskusi langsung di repositori GitHub kami.
      </p>
    </div>

    <div class="faq-right" use:reveal={100}>
      {#each FAQ_ITEMS as item, i}
        <div class="faq-item">
          <button
            class="faq-trigger"
            aria-expanded={openIdx === i}
            onclick={() => toggle(i)}
          >
            <span>{item.q}</span>
            <span class="faq-icon" class:rotated={openIdx === i}>+</span>
          </button>
          <div class="faq-body" class:open={openIdx === i}>
            <div class="faq-inner">
              <p class="faq-answer">{item.a}</p>
            </div>
          </div>
        </div>
      {/each}
    </div>
  </div>
</section>

<footer class="site-footer">
  <div class="container footer-inner">
    <div>
      <strong>Lumina</strong>
      <p class="footer-note">Dibuat untuk membantu tim multimedia gereja melayani dengan tenang.</p>
    </div>
    <div class="footer-links">
      <a href="#simulator">Multi-Layar</a>
      <a href="#shaders">GPU Shaders</a>
      <a href={RELEASES_URL} target="_blank" rel="noreferrer">Download</a>
      <a href={REPO_URL} target="_blank" rel="noreferrer">GitHub</a>
    </div>
  </div>
</footer>

<style>
  .faq-section {
    padding: 96px 0;
    border-top: 1px solid var(--border-subtle);
  }

  .faq-split {
    display: grid;
    grid-template-columns: 0.8fr 1.2fr;
    gap: 56px;
    align-items: start;
  }

  .faq-left {
    position: sticky;
    top: 100px;
  }

  .faq-right {
    display: flex;
    flex-direction: column;
    border-top: 1px solid var(--border-subtle);
  }

  .faq-item {
    border-bottom: 1px solid var(--border-subtle);
  }

  .faq-trigger {
    width: 100%;
    padding: 20px 0;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 16px;
    background: none;
    border: none;
    color: var(--text-primary);
    font-size: 16px;
    font-weight: 500;
    text-align: left;
  }

  .faq-icon {
    font-size: 20px;
    color: var(--text-muted);
    transition: transform 220ms ease;
    flex-shrink: 0;
  }

  .faq-icon.rotated {
    transform: rotate(45deg);
    color: var(--accent-warm);
  }

  .faq-answer {
    margin: 0 0 20px;
    font-size: 14.5px;
    color: var(--text-secondary);
    line-height: 1.65;
  }

  .site-footer {
    border-top: 1px solid var(--border-subtle);
    padding: 36px 0 48px;
    background: #090a0c;
  }

  .footer-inner {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 20px;
    flex-wrap: wrap;
  }

  .footer-note {
    margin: 6px 0 0;
    font-size: 13px;
    color: var(--text-muted);
  }

  .footer-links {
    display: flex;
    gap: 20px;
    font-size: 13px;
    color: var(--text-secondary);
  }

  .footer-links a:hover { color: var(--text-primary); }

  @media (max-width: 860px) {
    .faq-split { grid-template-columns: 1fr; gap: 32px; }
    .faq-left { position: static; }
  }
</style>
