export const RELEASES_URL = import.meta.env.VITE_RELEASES_URL ?? '#download';
export const REPO_URL = import.meta.env.VITE_REPO_URL ?? '#download';

export interface DemoSlide {
  key: string;
  tag: string;
  label: string;
  lines: string[];
  next: string;
}

export const DEMO_SLIDES: DemoSlide[] = [
  {
    key: 'V',
    tag: 'VERSE 1',
    label: 'Bait 1',
    lines: ['Kumenyembah dalam kudus hadirat-Mu', 'Hampiri takhta kasih karunia-Mu Bapa'],
    next: 'CHORUS — Sungguh besar setia-Mu, nyata di sepanjang hidupku',
  },
  {
    key: 'C',
    tag: 'CHORUS',
    label: 'Reff',
    lines: ['Sungguh besar setia-Mu', 'Nyata di sepanjang hidupku'],
    next: 'BRIDGE — Kau yang pegang masa depanku, kupercaya penuh pada-Mu',
  },
  {
    key: 'B',
    tag: 'BRIDGE',
    label: 'Bridge',
    lines: ['Kau yang pegang masa depanku', 'Kupercaya penuh pada-Mu Tuhan'],
    next: 'YOHANES 3:16 — Karena begitu besar kasih Allah akan dunia ini...',
  },
  {
    key: 'T',
    tag: 'ALKITAB · TB',
    label: 'Ayat',
    lines: ['Karena begitu besar kasih Allah akan dunia ini,', 'sehingga Ia telah mengaruniakan Anak-Nya yang tunggal.'],
    next: 'PENGUMUMAN — Ibadah Pemuda · Sabtu 18.00 WIB',
  },
];

export interface ShaderPreset {
  id: string;
  name: string;
  mood: string;
  desc: string;
}

export const SHADER_PRESETS: ShaderPreset[] = [
  { id: 'light-rays', name: 'Light Rays', mood: 'Penyembahan', desc: 'Sorotan cahaya lembut yang perlahan bergeser di balik lirik.' },
  { id: 'warm-bokeh', name: 'Warm Bokeh', mood: 'Doa & Altar', desc: 'Partikel cahaya hangat dengan kedalaman fokus sinematik.' },
  { id: 'clouds', name: 'Clouds', mood: 'Pujian Pagi', desc: 'Lapisan awan lembut bergerak tenang tanpa garis sambungan.' },
  { id: 'fluted-glass', name: 'Fluted Glass', mood: 'Modern Minimal', desc: 'Refraksi kaca bertekstur bergaya editorial kontemporer.' },
  { id: 'deep-nebula', name: 'Deep Nebula', mood: 'Ibadah Malam', desc: 'Nuansa biru tua kontras tinggi yang nyaman dibaca dari jauh.' },
  { id: 'molten-gold', name: 'Molten Gold', mood: 'Perayaan', desc: 'Kilau emas halus untuk momen perayaan dan kebaktian khusus.' },
];

export const MARQUEE_ROW_1 = [
  { text: 'Tuhan adalah gembalaku, takkan kekurangan aku.', ref: 'Mazmur 23:1 · TB' },
  { text: 'Allah adalah kasih.', ref: '1 Yohanes 4:8 · TB' },
  { text: 'God is love.', ref: '1 John 4:8 · ESV' },
  { text: 'Firman-Mu itu pelita bagi kakiku.', ref: 'Mazmur 119:105 · TB' },
  { text: 'Segala perkara dapat kutanggung di dalam Dia.', ref: 'Filipi 4:13 · TB' },
  { text: 'Kasih setia-Nya untuk selama-lamanya.', ref: 'Mazmur 136:1 · TB' },
];

export const MARQUEE_ROW_2 = [
  { text: 'Sebab di mana dua atau tiga orang berkumpul...', ref: 'Matius 18:20 · TB' },
  { text: 'The Lord is my light and my salvation.', ref: 'Psalm 27:1 · NIV' },
  { text: 'Bersukacitalah senantiasa dalam Tuhan!', ref: 'Filipi 4:4 · TB' },
  { text: '神就是爱。', ref: '约翰一书 4:8 · 简体中文' },
  { text: 'Janganlah hendaknya kamu kuatir tentang apapun.', ref: 'Filipi 4:6 · TB' },
  { text: 'Damai sejahtera Kutinggalkan bagimu.', ref: 'Yohanes 14:27 · TB' },
];

export const ARCH_ROWS = [
  {
    aspect: 'Engine & Konsumsi RAM',
    other: 'Electron (Chromium + Node.js penuh, ~250–400 MB baseline)',
    lumina: 'Rust + Tauri v2 (WebView bawaan OS, super ringan di PC lama)',
  },
  {
    aspect: 'Keamanan Saat Live',
    other: 'Edit jadwal sering berbagi thread UI yang sama',
    lumina: 'Single-state otoritatif di Rust — edit di background zero-flicker',
  },
  {
    aspect: 'Pemutaran Video & Audio',
    other: 'Menyalin buffer lewat JS/IPC atau sandbox berat',
    lumina: 'Streaming zero-copy lewat media:// (HTTP 206) ke hardware decoder OS',
  },
  {
    aspect: 'Server Web & OBS',
    other: 'Daemon aktif terus-menerus memakan resource',
    lumina: 'Zero Idle Bloat — server LAN (port 4242) hanya aktif saat dipakai',
  },
  {
    aspect: 'Pencarian Alkitab & Lagu',
    other: 'Filter array di memori JS',
    lumina: 'SQLite FTS5 native di Rust — pencarian ayat & lirik instan',
  },
];

export const FAQ_ITEMS = [
  {
    q: 'Apakah Lumina benar-benar gratis untuk gereja?',
    a: 'Ya. Lumina gratis sepenuhnya untuk dipakai di ibadah gereja, tanpa watermark di layar proyektor, tanpa batas jumlah lagu, dan tanpa perlu kartu kredit.',
  },
  {
    q: 'Bisa jalan di laptop atau PC gereja yang spesifikasinya standar?',
    a: 'Bisa. Lumina tidak memakai Electron yang membundel browser Chromium penuh. Core-nya ditulis dengan Rust + Tauri v2 dan Svelte 5, sehingga startup cepat, konsumsi RAM rendah, dan pemutaran video langsung memakai hardware decoder OS.',
  },
  {
    q: 'Apakah Alkitab bahasa Indonesia sudah tersedia secara offline?',
    a: 'Sudah. Alkitab Terjemahan Baru (TB) sudah terbundel langsung di dalam aplikasi sejak pertama dijalankan dengan pencarian instan (misalnya ketik "Yoh 3:16" atau kata kunci), tanpa perlu koneksi internet saat ibadah.',
  },
  {
    q: 'Gereja kami sebelumnya pakai EasyWorship. Apakah harus ketik ulang semua lagu?',
    a: 'Tidak perlu. Lumina menyediakan EasyWorship Importer bawaan untuk memindai folder database Songs.db / RTF EasyWorship dengan opsi Skip Duplicates, plus Batch TXT Importer serta impor slide PowerPoint (.pptx) dan PDF.',
  },
  {
    q: 'Bagaimana cara menampilkan lirik di livestream OBS?',
    a: 'Aktifkan layar dengan peran OBS di Lumina, lalu salin tautan LAN (port 4242) ke OBS Browser Source. Lirik otomatis tampil sebagai Lower-Third dengan background transparan (Alpha) atau Chroma Key, dan otomatis fullscreen saat memutar video bumper.',
  },
  {
    q: 'Apa itu integrasi Lighting Luxora v2?',
    a: 'Jika gereja memakai Luxora v2 di PC Lighting FOH, Lumina bisa terhubung lewat jaringan LAN (port 7878) untuk memicu scene lighting otomatis saat lagu Go Live serta sinkronisasi timecode drama secara real-time.',
  },
];
