export interface HighlightSeg {
  text: string;
  hit: boolean;
  fuzzy?: boolean;
}

const SYNONYMS: Record<string, string> = {
  utk: "untuk", yg: "yang", dg: "dengan", dgn: "dengan", krn: "karena",
  kpd: "kepada", dr: "dari", dri: "dari", dlm: "dalam", pd: "pada",
  tdk: "tidak", tak: "tidak", gk: "tidak", gak: "tidak", sdh: "sudah",
  blm: "belum", jg: "juga", lg: "lagi", lgi: "lagi", sll: "selalu",
  sllu: "selalu", slamat: "selamat", slmt: "selamat", sorga: "surga",
  srga: "surga", trima: "terima", trm: "terima", ksih: "kasih", ksh: "kasih",
  smua: "semua", smw: "semua", bsm: "bersama", brsama: "bersama",
  skrg: "sekarang", skg: "sekarang", kmu: "kamu", km: "kamu",
  kta: "kita", kt: "kita", mrk: "mereka", bpk: "bapa",
  haleluyah: "haleluya", aleluya: "haleluya", aleluyah: "haleluya", hallelujah: "haleluya",
};

function stripScopePrefix(raw: string): string {
  const t = raw.trim();
  if (/^[tla]:/i.test(t)) return t.slice(2).trim();
  return t;
}

function canon(tok: string): string {
  const low = tok.toLowerCase();
  const stem = low.length >= 3 && low.endsWith("2") && /[a-z]/i.test(low.slice(0, -1)) ? low.slice(0, -1) : low;
  return SYNONYMS[stem] ?? stem;
}

function editDist(a: string, b: string): number {
  if (!a.length) return b.length;
  if (!b.length) return a.length;
  let prev = Array.from({ length: b.length + 1 }, (_, i) => i);
  const curr = new Array<number>(b.length + 1);
  for (let i = 0; i < a.length; i++) {
    curr[0] = i + 1;
    for (let j = 0; j < b.length; j++) {
      curr[j + 1] = Math.min(curr[j] + 1, prev[j + 1] + 1, prev[j] + (a[i] === b[j] ? 0 : 1));
    }
    prev = curr.slice();
  }
  return prev[b.length];
}

function wordMatchesQuery(word: string, qCanon: string[]): boolean {
  const cw = canon(word);
  if (!cw) return false;
  for (const qt of qCanon) {
    if (cw === qt) return true;
    if (qt.length >= 3 && (cw.includes(qt) || (cw.length >= 3 && qt.startsWith(cw)))) return true;
    const maxLen = Math.max(cw.length, qt.length);
    if (maxLen >= 4) {
      const d = editDist(cw, qt);
      if ((d === 1 && maxLen >= 4) || (d === 2 && maxLen >= 6)) return true;
    }
  }
  return false;
}

export function highlightSegments(text: string, rawQuery: string): HighlightSeg[] {
  const q = stripScopePrefix(rawQuery);
  if (!text || !q) return [{ text, hit: false }];

  const lowText = text.toLowerCase();
  const lowQ = q.toLowerCase();
  const exactIdx = lowText.indexOf(lowQ);
  if (exactIdx >= 0) {
    const out: HighlightSeg[] = [];
    let pos = 0;
    let idx = exactIdx;
    while (idx >= 0) {
      if (idx > pos) out.push({ text: text.slice(pos, idx), hit: false });
      out.push({ text: text.slice(idx, idx + q.length), hit: true, fuzzy: false });
      pos = idx + q.length;
      idx = lowText.indexOf(lowQ, pos);
    }
    if (pos < text.length) out.push({ text: text.slice(pos), hit: false });
    return out;
  }

  const qCanon = q
    .toLowerCase()
    .split(/[^a-z0-9]+/i)
    .map(canon)
    .filter((t) => t.length >= 2);
  if (qCanon.length === 0) return [{ text, hit: false }];

  const parts = text.split(/([a-zA-Z0-9\u00C0-\u024F]+)/);
  const segs: HighlightSeg[] = [];
  for (const part of parts) {
    if (!part) continue;
    const isWord = /[a-zA-Z0-9\u00C0-\u024F]/.test(part[0]);
    if (isWord && wordMatchesQuery(part, qCanon)) {
      const exactTok = qCanon.some((qt) => part.toLowerCase().includes(qt));
      segs.push({ text: part, hit: true, fuzzy: !exactTok });
    } else {
      segs.push({ text: part, hit: false });
    }
  }
  return segs;
}
