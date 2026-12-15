import type { AudioCueMarker } from "./types";

export interface WaveformDrawOpts {
  duration: number;
  trimIn: number;
  trimOut: number;
  fadeInMs: number;
  fadeOutMs: number;
  peaks: number[] | null;
  markers: AudioCueMarker[];
  canJump: boolean;
  effectiveCurrentTime: number;
}

export function fmtSec(sec: number): string {
  if (!Number.isFinite(sec) || sec < 0) return "0:00.0";
  return `${Math.floor(sec / 60)}:${(sec % 60).toFixed(1).padStart(4, "0")}`;
}

export function drawWaveformCanvas(canvas: HTMLCanvasElement, opts: WaveformDrawOpts): void {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = "#0e1015";
  ctx.fillRect(0, 0, w, h);

  ctx.strokeStyle = "rgba(148,163,184,0.14)";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(0, h / 2);
  ctx.lineTo(w, h / 2);
  ctx.stroke();

  const dur = opts.duration || 1;
  const inX = Math.max(0, Math.min(w, (opts.trimIn / dur) * w));
  const effOut = opts.trimOut > opts.trimIn ? opts.trimOut : dur;
  const outX = Math.max(inX, Math.min(w, (effOut / dur) * w));

  if (opts.peaks && opts.peaks.length > 0) {
    const barW = w / opts.peaks.length;
    for (let i = 0; i < opts.peaks.length; i++) {
      const x = i * barW;
      const barH = Math.max(4, opts.peaks[i] * (h - 22));
      ctx.fillStyle = x >= inX && x <= outX ? "#60a5fa" : "#2f3a4d";
      ctx.fillRect(x + 0.5, (h - barH) / 2, Math.max(1.2, barW - 1.0), barH);
    }
  } else if (dur > 0) {
    ctx.fillStyle = "rgba(96, 165, 250, 0.16)";
    ctx.fillRect(inX, h * 0.35, Math.max(2, outX - inX), h * 0.3);
  }

  ctx.fillStyle = "rgba(0,0,0,0.48)";
  if (inX > 0) ctx.fillRect(0, 0, inX, h);
  if (outX < w) ctx.fillRect(outX, 0, w - outX, h);

  const fiW = Math.min(outX - inX, (opts.fadeInMs / 1000 / dur) * w);
  const foW = Math.min(outX - inX, (opts.fadeOutMs / 1000 / dur) * w);
  ctx.strokeStyle = "rgba(255,255,255,0.78)";
  ctx.lineWidth = 1.5;
  if (fiW > 1) {
    ctx.beginPath();
    ctx.moveTo(inX, h);
    ctx.lineTo(inX + fiW, 14);
    ctx.stroke();
  }
  ctx.fillStyle = "#e2e8f0";
  ctx.beginPath();
  ctx.arc(Math.min(outX - 4, inX + fiW), 14, 4, 0, Math.PI * 2);
  ctx.fill();

  if (foW > 1) {
    ctx.beginPath();
    ctx.moveTo(outX - foW, 14);
    ctx.lineTo(outX, h);
    ctx.stroke();
  }
  ctx.fillStyle = "#e2e8f0";
  ctx.beginPath();
  ctx.arc(Math.max(inX + 4, outX - foW), 14, 4, 0, Math.PI * 2);
  ctx.fill();

  for (const mk of opts.markers) {
    const mx = Math.max(0, Math.min(w, (mk.timeSec / dur) * w));
    ctx.strokeStyle = mk.color;
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(mx, 0);
    ctx.lineTo(mx, h);
    ctx.stroke();
    ctx.fillStyle = mk.color;
    ctx.fillRect(mx - 5, 0, 10, 9);
  }

  if (opts.canJump && dur > 0) {
    const playX = Math.max(0, Math.min(w, (opts.effectiveCurrentTime / dur) * w));
    ctx.strokeStyle = "#f8fafc";
    ctx.lineWidth = 1.5;
    ctx.beginPath();
    ctx.moveTo(playX, 0);
    ctx.lineTo(playX, h);
    ctx.stroke();
  }

  ctx.strokeStyle = "#22c55e";
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.moveTo(inX, 0);
  ctx.lineTo(inX, h);
  ctx.stroke();
  ctx.fillStyle = "#22c55e";
  ctx.fillRect(Math.max(0, inX - 3), h - 8, 6, 8);

  ctx.strokeStyle = "#f59e0b";
  ctx.lineWidth = 2.5;
  ctx.beginPath();
  ctx.moveTo(outX, 0);
  ctx.lineTo(outX, h);
  ctx.stroke();
  ctx.fillStyle = "#f59e0b";
  ctx.fillRect(Math.min(w - 6, outX - 3), h - 8, 6, 8);
}
