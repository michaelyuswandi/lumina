<script lang="ts">
  import { reveal } from '../lib/reveal';

  const highlights = [
    {
      eyebrow: 'Alkitab Offline · SQLite FTS5',
      title: 'Cari ayat dan lirik dalam hitungan milidetik.',
      desc: 'Alkitab Terjemahan Baru (TB) sudah terbundel langsung di dalam aplikasi. Ketik "Yoh 3:16" atau potongan kata kunci — tampil instan tanpa internet saat ibadah.',
      tags: ['Alkitab TB Terbundel', 'Import XML / .gz', 'Pencarian Kata Kunci Instan'],
      cardTitle: 'Pencarian Alkitab (FTS5)',
      cardLines: ['> Yoh 3:16', 'Yohanes 3:16 (TB) · 0.4ms', 'Karena begitu besar kasih Allah akan dunia ini...'],
    },
    {
      eyebrow: 'Migrasi & Editor Canvas',
      title: 'Pindah dari EasyWorship tanpa mengetik ulang.',
      desc: 'Impor database lagu EasyWorship (Songs.db / RTF), batch file .txt, hingga slide PowerPoint (.pptx) dan PDF. Edit tata letak secara presisi lewat Visual Slide Canvas Editor.',
      tags: ['EasyWorship Importer', 'Import .pptx & .pdf', 'Layers & Build Order'],
      cardTitle: 'Importer & Slide Canvas',
      cardLines: ['✓ 412 lagu EasyWorship terimpor (Skip Duplicates)', '✓ Khotbah_Minggu.pptx · 18 slide siap live', '✓ Safe Guides + QR Code + Countdown'],
    },
    {
      eyebrow: 'Remote HP & Lighting Luxora v2',
      title: 'Kendali dari HP, sinkron hingga ke lampu panggung.',
      desc: 'Buka kontrol remote langsung di browser HP lewat LAN dengan PIN dan peran (Clicker / Assistant). Hubungkan ke Luxora v2 (port 7878) untuk auto-trigger scene lighting dan timecode drama.',
      tags: ['Remote Browser + PIN', 'Audio BGM Deck', 'Luxora v2 Sync (:7878)'],
      cardTitle: 'LAN Ecosystem & FOH Sync',
      cardLines: ['● Remote HP · 192.168.1.24:4242 (PIN Aktif)', '● Audio BGM Deck · Auto-Fade saat Blackout', '● Luxora v2 · Auto Cue + Drama Timecode Sync'],
    },
  ];

  const extras = [
    { title: 'Service Bundle (.lumina)', desc: 'Simpan jadwal lengkap beserta media untuk dipindahkan antar laptop persiapan dan PC FOH.' },
    { title: 'Action Pads & Makro', desc: 'Satu tombol untuk ubah output, fade-out Audio Deck, nyalakan timer, dan kirim cue lighting.' },
    { title: 'Live Props & Overlays', desc: 'Tampilkan pengumuman, lower-third, atau nomor plat kendaraan di atas slide tanpa memutus lagu.' },
    { title: 'NDI® Output & Input', desc: 'Kirim feed langsung ke jaringan produksi video dan terima kamera/capture card secara native.' },
    { title: 'Audio BGM Deck', desc: 'Playlist musik pengiring terpisah untuk pra-ibadah, doa, dan persembahan dengan fade otomatis.' },
    { title: 'AI Lyric Helper (Opsional)', desc: 'Bantu merapikan bait lagu dan susunan slide lewat endpoint OpenAI-compatible pilihan gereja.' },
  ];
</script>

<section id="fitur" class="features-section">
  <div class="container">
    <div class="feature-rows">
      {#each highlights as item, i}
        <div class="feature-row" class:reverse={i % 2 === 1} use:reveal>
          <div class="f-copy">
            <span class="eyebrow">{item.eyebrow}</span>
            <h3 class="f-title">{item.title}</h3>
            <p class="f-desc">{item.desc}</p>
            <div class="f-tags">
              {#each item.tags as tag}<span class="pill-tag">{tag}</span>{/each}
            </div>
          </div>

          <div class="f-visual">
            <div class="mock-box">
              <div class="mock-head">{item.cardTitle}</div>
              <div class="mock-body">
                {#each item.cardLines as ln}
                  <div class="mock-line">{ln}</div>
                {/each}
              </div>
            </div>
          </div>
        </div>
      {/each}
    </div>

    <div class="extras-wrap" use:reveal>
      <span class="eyebrow">Semua Sudah Termasuk</span>
      <h2 class="section-title">Dirancang untuk seluruh alur ibadah.</h2>
      <div class="extras-grid">
        {#each extras as ex}
          <div class="extra-card">
            <h4>{ex.title}</h4>
            <p>{ex.desc}</p>
          </div>
        {/each}
      </div>
    </div>
  </div>
</section>

<style>
  .features-section { padding: 96px 0; }
  .feature-rows { display: flex; flex-direction: column; gap: 72px; margin-bottom: 96px; }
  .feature-row { display: grid; grid-template-columns: 1fr 1fr; gap: 48px; align-items: center; }
  .feature-row.reverse .f-copy { order: 2; }
  .f-title { margin: 0 0 14px; font-size: clamp(24px, 3vw, 34px); font-weight: 600; letter-spacing: -0.025em; line-height: 1.18; }
  .f-desc { margin: 0 0 20px; font-size: 15px; color: var(--text-secondary); }
  .f-tags { display: flex; flex-wrap: wrap; gap: 8px; }

  .mock-box { border-radius: 16px; background: var(--bg-surface); border: 1px solid var(--border-strong); overflow: hidden; box-shadow: 0 24px 64px rgba(0, 0, 0, 0.45); }
  .mock-head { padding: 11px 16px; font-size: 12px; font-family: var(--font-mono); color: var(--text-muted); border-bottom: 1px solid var(--border-subtle); background: #101115; }
  .mock-body { padding: 18px 16px; display: flex; flex-direction: column; gap: 10px; }
  .mock-line { padding: 10px 12px; border-radius: 8px; background: #16181f; border: 1px solid var(--border-subtle); font-family: var(--font-mono); font-size: 12.5px; color: var(--text-primary); }

  .extras-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 16px; margin-top: 32px; }
  .extra-card { padding: 20px; border-radius: 14px; background: var(--bg-surface); border: 1px solid var(--border-subtle); }
  .extra-card h4 { margin: 0 0 8px; font-size: 15px; font-weight: 600; color: var(--text-primary); }
  .extra-card p { margin: 0; font-size: 13.5px; color: var(--text-secondary); line-height: 1.6; }

  @media (max-width: 860px) {
    .feature-row, .extras-grid { grid-template-columns: 1fr; }
    .feature-row.reverse .f-copy { order: 0; }
  }
</style>
