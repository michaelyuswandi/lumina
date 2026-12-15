<script lang="ts">
  import { RELEASES_URL, REPO_URL } from '../lib/siteContent';
  import { reveal } from '../lib/reveal';
</script>

<section id="download" class="dl-section">
  <div class="container">
    <div class="dl-card" use:reveal>
      <span class="eyebrow">Gratis Selamanya · Tanpa Watermark</span>
      <h2 class="section-title">Mulai pakai di ibadah Minggu ini.</h2>
      <p class="dl-sub">
        Tidak ada biaya berlangganan bulanan, tidak ada watermark di layar proyektor, dan tidak ada
        batas jumlah lagu atau slide. Unduh installer native untuk macOS atau Windows x64 sekarang.
      </p>

      <div class="dl-grid">
        <div class="os-box">
          <div class="os-title">Windows 10 / 11 (64-bit)</div>
          <p class="os-desc">Tersedia installer <code>.exe</code> &amp; <code>.msi</code>. WebView2 terpasang otomatis.</p>
          <a class="btn btn-primary" href={RELEASES_URL} target="_blank" rel="noreferrer">Download untuk Windows</a>
        </div>

        <div class="os-box">
          <div class="os-title">macOS (Apple Silicon &amp; Intel)</div>
          <p class="os-desc">Native WKWebView + VideoToolbox hardware video decoding. Ringan &amp; presisi.</p>
          <a class="btn btn-secondary" href={RELEASES_URL} target="_blank" rel="noreferrer">Download untuk macOS</a>
        </div>
      </div>

      <div class="dl-foot">
        <span>Rilis resmi &amp; catatan pembaruan tersedia di</span>
        <a href={REPO_URL} target="_blank" rel="noreferrer">GitHub Releases Lumina</a>
      </div>
    </div>
  </div>
</section>

<style>
  .dl-section { padding: 96px 0; }
  .dl-card {
    padding: clamp(28px, 5vw, 56px);
    border-radius: 22px;
    background: linear-gradient(180deg, #16181f 0%, #111216 100%);
    border: 1px solid var(--border-strong);
    text-align: center;
  }

  .dl-sub {
    margin: 0 auto 36px;
    max-width: 600px;
    font-size: 16px;
    color: var(--text-secondary);
  }

  .dl-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 18px;
    max-width: 780px;
    margin: 0 auto 28px;
  }

  .os-box {
    padding: 24px;
    border-radius: 16px;
    background: rgba(11, 11, 13, 0.72);
    border: 1px solid var(--border-subtle);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
  }

  .os-title { font-size: 16px; font-weight: 600; color: var(--text-primary); }
  .os-desc { margin: 0 0 6px; font-size: 13.5px; color: var(--text-secondary); }
  .os-desc code { font-family: var(--font-mono); color: var(--text-primary); font-size: 12px; }

  .dl-foot { font-size: 13px; color: var(--text-muted); }
  .dl-foot a { color: var(--accent-warm); margin-left: 6px; }
  .dl-foot a:hover { text-decoration: underline; }

  @media (max-width: 720px) {
    .dl-grid { grid-template-columns: 1fr; }
  }
</style>
