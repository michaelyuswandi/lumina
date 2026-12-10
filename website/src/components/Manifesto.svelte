<script lang="ts">
  import { reveal } from '../lib/reveal';
</script>

<section class="manifesto">
  <div class="container manifesto-inner">
    <p class="line" use:reveal={0}>Malam Minggu bukan waktunya pusing mengejar slide.</p>
    <p class="line muted" use:reveal={120}>Laptop gereja tidak seharusnya berat hanya untuk menampilkan lirik.</p>
    <p class="line muted" use:reveal={240}>Satu klik harus cukup untuk proyektor, stage monitor, dan livestream.</p>
    <p class="line accent" use:reveal={360}>Fokus pada ibadah. Biar Lumina menjaga layarnya tetap tenang.</p>
  </div>
</section>

<style>
  .manifesto {
    padding: 96px 0;
    border-top: 1px solid var(--border-subtle);
    border-bottom: 1px solid var(--border-subtle);
    background: #0d0e11;
  }

  .manifesto-inner {
    max-width: 820px;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }

  .line {
    margin: 0;
    font-size: clamp(22px, 3.2vw, 34px);
    font-weight: 500;
    letter-spacing: -0.025em;
    line-height: 1.25;
    color: var(--text-primary);
  }

  .line.muted {
    color: var(--text-secondary);
  }

  .line.accent {
    color: var(--accent-warm);
  }
</style>
