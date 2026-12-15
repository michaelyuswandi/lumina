<script lang="ts">
  import { RELEASES_URL, REPO_URL } from '../lib/siteContent';
</script>

<header class="nav-wrap">
  <nav class="pill-nav" aria-label="Navigasi utama">
    <a href="#top" class="brand">
      <span class="brand-mark" aria-hidden="true">
        <svg viewBox="0 0 64 64" width="24" height="24">
          <defs>
            <radialGradient id="nav-aura" cx="42" cy="20" r="32" gradientUnits="userSpaceOnUse">
              <stop offset="0%" stop-color="#f59e0b" stop-opacity="0.3" />
              <stop offset="100%" stop-color="#f59e0b" stop-opacity="0" />
            </radialGradient>
          </defs>
          <rect x="2" y="2" width="60" height="60" rx="14" fill="#14161d" stroke="rgba(255,255,255,0.16)" />
          <rect x="2" y="2" width="60" height="60" rx="14" fill="url(#nav-aura)" />
          <path d="M 18 16.5 C 18 15.67 18.67 15 19.5 15 H 25.5 C 26.33 15 27 15.67 27 16.5 V 39 H 44.5 C 45.33 39 46 39.67 46 40.5 V 46.5 C 46 47.33 45.33 48 44.5 48 H 19.5 C 18.67 48 18 47.33 18 46.5 Z" fill="#eceef2" />
          <path d="M 42 12.5 Q 42 20 49.5 20 Q 42 20 42 27.5 Q 42 20 34.5 20 Q 42 20 42 12.5 Z" fill="#fbbf24" />
          <circle cx="42" cy="20" r="1.45" fill="#fffbeb" />
        </svg>
      </span>
      <span class="brand-name">Lumina</span>
    </a>

    <div class="nav-links">
      <a href="#simulator">Multi-Layar</a>
      <a href="#shaders">GPU Shaders</a>
      <a href="#fitur">Fitur</a>
      <a href="#arsitektur">Arsitektur</a>
      <a href="#faq">FAQ</a>
    </div>

    <div class="nav-actions">
      <a class="nav-ghost" href={REPO_URL} target="_blank" rel="noreferrer">GitHub</a>
      <a class="nav-cta" href={RELEASES_URL} target="_blank" rel="noreferrer">Download Gratis</a>
    </div>
  </nav>
</header>

<style>
  .nav-wrap {
    position: fixed;
    inset: 14px 0 auto 0;
    z-index: 50;
    display: flex;
    justify-content: center;
    padding: 0 16px;
    pointer-events: none;
  }

  .pill-nav {
    pointer-events: auto;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 20px;
    width: 100%;
    max-width: 920px;
    padding: 6px 8px 6px 14px;
    border-radius: 999px;
    background: rgba(17, 18, 22, 0.78);
    border: 1px solid var(--border-strong);
    backdrop-filter: blur(16px);
    -webkit-backdrop-filter: blur(16px);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.45);
  }

  .brand {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    font-weight: 600;
    font-size: 15px;
    letter-spacing: -0.02em;
  }

  .brand-mark {
    display: inline-flex;
  }

  .nav-links {
    display: flex;
    align-items: center;
    gap: 20px;
    font-size: 13px;
    color: var(--text-secondary);
  }

  .nav-links a:hover {
    color: var(--text-primary);
  }

  .nav-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .nav-ghost {
    padding: 7px 12px;
    font-size: 13px;
    color: var(--text-secondary);
    border-radius: 999px;
  }

  .nav-ghost:hover {
    color: var(--text-primary);
    background: rgba(255, 255, 255, 0.06);
  }

  .nav-cta {
    padding: 8px 15px;
    font-size: 13px;
    font-weight: 500;
    border-radius: 999px;
    background: var(--text-primary);
    color: #0b0b0d;
  }

  .nav-cta:hover {
    background: #ffffff;
  }

  @media (max-width: 780px) {
    .nav-links,
    .nav-ghost {
      display: none;
    }
  }
</style>
