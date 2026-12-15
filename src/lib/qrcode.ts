// Compact offline QR Code (ISO/IEC 18004) Byte-mode ECC-L encoder for Versions 1..4 (up to 78 UTF-8 bytes)

const VER_SPEC: Array<{ ver: number; size: number; dataCw: number; ecCw: number; align: number[] }> = [
  { ver: 1, size: 21, dataCw: 19, ecCw: 7, align: [] },
  { ver: 2, size: 25, dataCw: 34, ecCw: 10, align: [6, 18] },
  { ver: 3, size: 29, dataCw: 55, ecCw: 15, align: [6, 22] },
  { ver: 4, size: 33, dataCw: 80, ecCw: 20, align: [6, 26] },
];

const GF_EXP = new Uint8Array(512);
const GF_LOG = new Uint8Array(256);
(() => {
  let x = 1;
  for (let i = 0; i < 255; i++) {
    GF_EXP[i] = x;
    GF_LOG[x] = i;
    x <<= 1;
    if (x & 0x100) x ^= 0x11d;
  }
  for (let i = 255; i < 512; i++) GF_EXP[i] = GF_EXP[i - 255];
})();

function gfMul(a: number, b: number): number {
  return a === 0 || b === 0 ? 0 : GF_EXP[GF_LOG[a] + GF_LOG[b]];
}

function rsRemainder(data: Uint8Array, ecLen: number): Uint8Array {
  let poly = new Uint8Array([1]);
  for (let i = 0; i < ecLen; i++) {
    const next = new Uint8Array(poly.length + 1);
    const root = GF_EXP[i];
    for (let j = 0; j < poly.length; j++) {
      next[j] ^= poly[j];
      next[j + 1] ^= gfMul(poly[j], root);
    }
    poly = next;
  }
  const rem = new Uint8Array(ecLen);
  for (const b of data) {
    const factor = b ^ rem[0];
    rem.copyWithin(0, 1);
    rem[ecLen - 1] = 0;
    for (let j = 0; j < ecLen; j++) rem[j] ^= gfMul(poly[j + 1], factor);
  }
  return rem;
}

function formatBits(mask: number): number {
  const data = (0b01 << 3) | mask; // ECC level L = 01
  let rem = data << 10;
  for (let i = 14; i >= 10; i--) {
    if ((rem >> i) & 1) rem ^= 0x537 << (i - 10);
  }
  return ((data << 10) | rem) ^ 0x5412;
}

export function qrToSvgPath(text: string): { size: number; path: string } | null {
  const bytes = new TextEncoder().encode(text);
  const spec = VER_SPEC.find((v) => bytes.length + 2 <= v.dataCw);
  if (!spec) return null;

  const bits: number[] = [];
  const pushBits = (val: number, len: number) => {
    for (let i = len - 1; i >= 0; i--) bits.push((val >> i) & 1);
  };
  pushBits(0b0100, 4); // Byte mode
  pushBits(bytes.length, 8);
  for (const b of bytes) pushBits(b, 8);
  pushBits(0, Math.min(4, spec.dataCw * 8 - bits.length));
  while (bits.length % 8 !== 0) bits.push(0);

  const data = new Uint8Array(spec.dataCw);
  for (let i = 0; i < bits.length / 8; i++) {
    let v = 0;
    for (let b = 0; b < 8; b++) v = (v << 1) | bits[i * 8 + b];
    data[i] = v;
  }
  const pad = [0xec, 0x11];
  for (let i = bits.length / 8, p = 0; i < spec.dataCw; i++, p ^= 1) data[i] = pad[p];

  const ec = rsRemainder(data, spec.ecCw);
  const allCw = new Uint8Array(data.length + ec.length);
  allCw.set(data, 0);
  allCw.set(ec, data.length);

  const n = spec.size;
  const grid = Array.from({ length: n }, () => new Int8Array(n)); // 0=unset, 1=dark, -1=light
  const reserved = Array.from({ length: n }, () => new Uint8Array(n));
  const setMod = (r: number, c: number, dark: boolean, res = true) => {
    if (r < 0 || c < 0 || r >= n || c >= n) return;
    grid[r][c] = dark ? 1 : -1;
    if (res) reserved[r][c] = 1;
  };

  const drawFinder = (r0: number, c0: number) => {
    for (let dr = -1; dr <= 7; dr++) {
      for (let dc = -1; dc <= 7; dc++) {
        const inside = dr >= 0 && dr <= 6 && dc >= 0 && dc <= 6;
        const dark = inside && (dr === 0 || dr === 6 || dc === 0 || dc === 6 || (dr >= 2 && dr <= 4 && dc >= 2 && dc <= 4));
        setMod(r0 + dr, c0 + dc, dark);
      }
    }
  };
  drawFinder(0, 0);
  drawFinder(0, n - 7);
  drawFinder(n - 7, 0);

  for (let i = 8; i < n - 8; i++) {
    setMod(6, i, i % 2 === 0);
    setMod(i, 6, i % 2 === 0);
  }
  for (const ar of spec.align) {
    for (const ac of spec.align) {
      if ((ar === 6 && ac === 6) || (ar === 6 && ac === n - 7) || (ar === n - 7 && ac === 6)) continue;
      for (let dr = -2; dr <= 2; dr++) {
        for (let dc = -2; dc <= 2; dc++) {
          setMod(ar + dr, ac + dc, Math.max(Math.abs(dr), Math.abs(dc)) !== 1);
        }
      }
    }
  }
  setMod(4 * spec.ver + 9, 8, true);

  // Reserve format info strips
  for (let i = 0; i < 9; i++) { reserved[8][i] = 1; reserved[i][8] = 1; }
  for (let i = 0; i < 8; i++) { reserved[8][n - 1 - i] = 1; reserved[n - 1 - i][8] = 1; }

  // Place data bits with mask 0 ((r + c) % 2 === 0)
  const mask = 0;
  let bitIdx = 0;
  let up = true;
  for (let col = n - 1; col >= 1; col -= 2) {
    if (col === 6) col = 5;
    for (let step = 0; step < n; step++) {
      const r = up ? n - 1 - step : step;
      for (let dx = 0; dx < 2; dx++) {
        const c = col - dx;
        if (reserved[r][c]) continue;
        const rawBit = bitIdx < allCw.length * 8 ? (allCw[bitIdx >> 3] >> (7 - (bitIdx & 7))) & 1 : 0;
        bitIdx++;
        const dark = (rawBit ^ ((r + c) % 2 === 0 ? 1 : 0)) === 1;
        setMod(r, c, dark, false);
      }
    }
    up = !up;
  }

  const fmt = formatBits(mask);
  for (let i = 0; i <= 5; i++) setMod(8, i, ((fmt >> (14 - i)) & 1) === 1);
  setMod(8, 7, ((fmt >> 8) & 1) === 1);
  setMod(8, 8, ((fmt >> 7) & 1) === 1);
  setMod(7, 8, ((fmt >> 6) & 1) === 1);
  for (let i = 0; i <= 5; i++) setMod(5 - i, 8, ((fmt >> (5 - i)) & 1) === 1);
  for (let i = 0; i < 8; i++) setMod(8, n - 8 + i, ((fmt >> (7 - i)) & 1) === 1);
  for (let i = 0; i < 7; i++) setMod(n - 1 - i, 8, ((fmt >> (14 - i)) & 1) === 1);

  const parts: string[] = [];
  for (let r = 0; r < n; r++) {
    for (let c = 0; c < n; c++) {
      if (grid[r][c] === 1) parts.push(`M${c + 2},${r + 2}h1v1h-1z`);
    }
  }
  return { size: n + 4, path: parts.join("") };
}
