export function formatTimecode(sec: number, showTenths = false): string {
  if (!Number.isFinite(sec) || sec <= 0) return showTenths ? "00:00.0" : "00:00";
  const clamped = Math.max(0, sec);
  const totalTenths = Math.floor(clamped * 10 + 1e-6);
  const tenths = totalTenths % 10;
  const whole = Math.floor(totalTenths / 10);
  const h = Math.floor(whole / 3600);
  const m = Math.floor((whole % 3600) / 60);
  const s = whole % 60;
  const base = h > 0
    ? `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`
    : `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  return showTenths ? `${base}.${tenths}` : base;
}

export function parseTimecode(raw: string, maxSec?: number): number | null {
  const clean = raw.trim();
  if (!clean) return null;
  const parts = clean.split(":").map((p) => p.trim());
  if (parts.length > 3 || parts.some((p) => p === "" || Number.isNaN(Number(p)))) {
    return null;
  }
  let total = 0;
  if (parts.length === 1) total = Number(parts[0]);
  else if (parts.length === 2) total = Number(parts[0]) * 60 + Number(parts[1]);
  else total = Number(parts[0]) * 3600 + Number(parts[1]) * 60 + Number(parts[2]);
  if (!Number.isFinite(total) || total < 0) return null;
  if (maxSec && maxSec > 0) return Math.min(maxSec, total);
  return total;
}
