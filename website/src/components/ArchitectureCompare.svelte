<script lang="ts">
  import { ARCH_ROWS, MARQUEE_ROW_1, MARQUEE_ROW_2 } from '../lib/siteContent';
  import { reveal } from '../lib/reveal';
</script>

<section id="arsitektur" class="arch-section">
  <div class="container">
    <div class="arch-head" use:reveal>
      <span class="eyebrow">Arsitektur Native · Rust + Tauri v2 + Svelte 5</span>
      <h2 class="section-title">Kenapa Lumina tetap enteng di PC gereja standar.</h2>
      <p class="section-desc">
        Banyak software modern memakai Electron yang membawa browser Chromium utuh di dalamnya.
        Lumina dibangun dengan core Rust native agar RAM tetap lega dan output Live tidak pernah berkedip.
      </p>
    </div>

    <div class="table-wrap" use:reveal={120}>
      <table>
        <thead>
          <tr>
            <th>Aspek Teknis</th>
            <th>Aplikasi Berbasis Electron</th>
            <th class="col-lumina">Lumina (Rust + Tauri v2)</th>
          </tr>
        </thead>
        <tbody>
          {#each ARCH_ROWS as row}
            <tr>
              <td class="cell-aspect">{row.aspect}</td>
              <td class="cell-other">{row.other}</td>
              <td class="cell-lumina">{row.lumina}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  </div>

  <!-- Dual-Row Slow Marquee ala LlamaPresenter (70s / 80s) -->
  <div class="marquee-wrap" aria-label="Contoh ayat dan bahasa">
    <div class="marquee-mask">
      <div class="marquee-track" style="--marquee-duration:72s;">
        {#each [...MARQUEE_ROW_1, ...MARQUEE_ROW_1] as item}
          <div class="m-card">
            <span class="m-text">{item.text}</span>
            <span class="m-ref">{item.ref}</span>
          </div>
        {/each}
      </div>
    </div>

    <div class="marquee-mask">
      <div class="marquee-track reverse" style="--marquee-duration:82s;">
        {#each [...MARQUEE_ROW_2, ...MARQUEE_ROW_2] as item}
          <div class="m-card">
            <span class="m-text">{item.text}</span>
            <span class="m-ref">{item.ref}</span>
          </div>
        {/each}
      </div>
    </div>
  </div>
</section>

<style>
  .arch-section {
    padding: 96px 0 84px;
    border-top: 1px solid var(--border-subtle);
    border-bottom: 1px solid var(--border-subtle);
    background: #0d0e11;
  }

  .arch-head { margin-bottom: 32px; }

  .table-wrap {
    overflow-x: auto;
    border-radius: 16px;
    border: 1px solid var(--border-strong);
    background: var(--bg-surface);
  }

  table {
    width: 100%;
    border-collapse: collapse;
    text-align: left;
    font-size: 14px;
  }

  th, td {
    padding: 15px 18px;
    border-bottom: 1px solid var(--border-subtle);
  }

  tr:last-child td { border-bottom: none; }

  th {
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-muted);
    background: #101115;
  }

  th.col-lumina { color: var(--accent-warm); }
  .cell-aspect { font-weight: 600; color: var(--text-primary); white-space: nowrap; }
  .cell-other { color: var(--text-muted); }
  .cell-lumina { color: var(--text-primary); background: rgba(245, 158, 11, 0.04); }

  .marquee-wrap {
    margin-top: 72px;
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .m-card {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 14px 20px;
    border-radius: 12px;
    background: var(--bg-surface);
    border: 1px solid var(--border-subtle);
    min-width: 280px;
  }

  .m-text { font-size: 14px; font-weight: 500; color: var(--text-primary); }
  .m-ref { font-size: 11px; font-family: var(--font-mono); color: var(--text-muted); }
</style>
