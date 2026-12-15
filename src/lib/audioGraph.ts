import { audioApi } from "./audioApi";
import type { AudioChannelMode } from "./audioTypes";
import { isTauriRuntime } from "./ipc";

export interface WaveformResult {
  peaks: number[];
  duration: number;
}

const peakCache = new Map<string, WaveformResult>();
const gainCache = new Map<string, number>();

async function loadAudioBytes(mediaId: string, url: string): Promise<ArrayBuffer> {
  if (isTauriRuntime) return audioApi.readAudioBytes(mediaId);
  const res = await fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return res.arrayBuffer();
}

export async function decodeWaveformPeaks(mediaId: string, url: string, bars = 108): Promise<WaveformResult> {
  const cached = peakCache.get(mediaId);
  if (cached) return cached;
  const buf = await loadAudioBytes(mediaId, url);
  const Ctx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  const ctx = new Ctx();
  try {
    const decoded = await ctx.decodeAudioData(buf);
    const ch = decoded.getChannelData(0);
    const step = Math.max(1, Math.floor(ch.length / bars));
    const peaks: number[] = [];
    for (let i = 0; i < bars; i++) {
      let max = 0;
      const start = i * step;
      const end = Math.min(ch.length, start + step);
      for (let j = start; j < end; j += Math.max(1, Math.floor(step / 24))) {
        const v = Math.abs(ch[j]);
        if (v > max) max = v;
      }
      peaks.push(Math.min(1, max));
    }
    const result = { peaks, duration: Number.isFinite(decoded.duration) ? decoded.duration : 0 };
    peakCache.set(mediaId, result);
    return result;
  } finally {
    void ctx.close().catch(() => {});
  }
}

export async function computeAutoGainDb(mediaId: string, url: string, targetRmsDb = -16.0): Promise<number | null> {
  const cached = gainCache.get(mediaId);
  if (cached !== undefined) return cached;
  const buf = await loadAudioBytes(mediaId, url);
  const Ctx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  const ctx = new Ctx();
  try {
    const decoded = await ctx.decodeAudioData(buf);
    const chCount = Math.min(2, decoded.numberOfChannels);
    const len = decoded.length;
    if (len === 0 || chCount === 0) return null;
    const stride = Math.max(1, Math.floor(len / 48000));
    let sumSq = 0;
    let activeSamples = 0;
    const gateSq = 0.00001; // -50 dBFS noise gate
    for (let i = 0; i < len; i += stride) {
      let sampleSq = 0;
      for (let c = 0; c < chCount; c++) {
        const s = decoded.getChannelData(c)[i];
        sampleSq += s * s;
      }
      const avgSq = sampleSq / chCount;
      if (avgSq >= gateSq) {
        sumSq += avgSq;
        activeSamples += 1;
      }
    }
    if (activeSamples < 12) return 0;
    const rms = Math.sqrt(sumSq / activeSamples);
    const rmsDb = 20 * Math.log10(Math.max(1e-6, rms));
    const gainDb = Math.max(-12, Math.min(9, Math.round((targetRmsDb - rmsDb) * 10) / 10));
    gainCache.set(mediaId, gainDb);
    return gainDb;
  } catch {
    return null;
  } finally {
    void ctx.close().catch(() => {});
  }
}

export class WebAudioMixer {
  ctx: AudioContext | null = null;
  masterGain: GainNode | null = null;
  slotGains: [GainNode | null, GainNode | null] = [null, null];
  private routeGains: { ll: GainNode; rl: GainNode; lr: GainNode; rr: GainNode } | null = null;
  private analyserL: AnalyserNode | null = null;
  private analyserR: AnalyserNode | null = null;
  private bufL = new Float32Array(256);
  private bufR = new Float32Array(256);
  private smoothL = 0;
  private smoothR = 0;

  ensure(slots: [HTMLAudioElement, HTMLAudioElement]) {
    if (this.ctx) {
      if (this.ctx.state === "suspended") void this.ctx.resume().catch(() => {});
      return;
    }
    try {
      const Ctx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
      const ctx = new Ctx();
      const mixBus = ctx.createGain();
      const chSplitter = ctx.createChannelSplitter(2);
      const chMerger = ctx.createChannelMerger(2);
      const ll = ctx.createGain(); const rl = ctx.createGain();
      const lr = ctx.createGain(); const rr = ctx.createGain();
      chSplitter.connect(ll, 0); chSplitter.connect(lr, 0);
      chSplitter.connect(rl, 1); chSplitter.connect(rr, 1);
      ll.connect(chMerger, 0, 0); rl.connect(chMerger, 0, 0);
      lr.connect(chMerger, 0, 1); rr.connect(chMerger, 0, 1);
      rl.gain.value = 0; lr.gain.value = 0;
      mixBus.connect(chSplitter);

      const master = ctx.createGain();
      const limiter = ctx.createDynamicsCompressor();
      limiter.threshold.value = -2.0;
      limiter.knee.value = 6.0;
      limiter.ratio.value = 12.0;
      limiter.attack.value = 0.003;
      limiter.release.value = 0.12;
      chMerger.connect(master);
      master.connect(limiter);

      const meterSplit = ctx.createChannelSplitter(2);
      const aL = ctx.createAnalyser(); const aR = ctx.createAnalyser();
      aL.fftSize = 256; aR.fftSize = 256;
      aL.smoothingTimeConstant = 0.65; aR.smoothingTimeConstant = 0.65;
      limiter.connect(ctx.destination);
      limiter.connect(meterSplit);
      meterSplit.connect(aL, 0); meterSplit.connect(aR, 1);

      const g0 = ctx.createGain(); const g1 = ctx.createGain();
      ctx.createMediaElementSource(slots[0]).connect(g0);
      ctx.createMediaElementSource(slots[1]).connect(g1);
      g0.connect(mixBus); g1.connect(mixBus);

      this.ctx = ctx;
      this.masterGain = master;
      this.slotGains = [g0, g1];
      this.routeGains = { ll, rl, lr, rr };
      this.analyserL = aL;
      this.analyserR = aR;
    } catch {
      this.ctx = null;
    }
  }

  setChannelRouting(mode: AudioChannelMode, gainL = 1, gainR = 1) {
    if (!this.routeGains || !this.ctx) return;
    const l = Math.max(0, Math.min(1.5, gainL));
    const r = Math.max(0, Math.min(1.5, gainR));
    const t = this.ctx.currentTime;
    const rg = this.routeGains;
    if (mode === "mono") {
      rg.ll.gain.setTargetAtTime(0.5 * l, t, 0.02); rg.rl.gain.setTargetAtTime(0.5 * r, t, 0.02);
      rg.lr.gain.setTargetAtTime(0.5 * l, t, 0.02); rg.rr.gain.setTargetAtTime(0.5 * r, t, 0.02);
    } else if (mode === "leftOnly") {
      rg.ll.gain.setTargetAtTime(l, t, 0.02); rg.lr.gain.setTargetAtTime(l, t, 0.02);
      rg.rl.gain.setTargetAtTime(0, t, 0.02); rg.rr.gain.setTargetAtTime(0, t, 0.02);
    } else if (mode === "rightOnly") {
      rg.ll.gain.setTargetAtTime(0, t, 0.02); rg.lr.gain.setTargetAtTime(0, t, 0.02);
      rg.rl.gain.setTargetAtTime(r, t, 0.02); rg.rr.gain.setTargetAtTime(r, t, 0.02);
    } else {
      rg.ll.gain.setTargetAtTime(l, t, 0.02); rg.rl.gain.setTargetAtTime(0, t, 0.02);
      rg.lr.gain.setTargetAtTime(0, t, 0.02); rg.rr.gain.setTargetAtTime(r, t, 0.02);
    }
  }

  setSlotGain(slots: [HTMLAudioElement, HTMLAudioElement], slot: number, value: number, rampSec = 0, masterVol = 0.85) {
    const clamped = Math.max(0, Math.min(1, value));
    const gain = this.slotGains[slot];
    if (gain && this.ctx) {
      const now = this.ctx.currentTime;
      gain.gain.cancelScheduledValues(now);
      if (rampSec > 0.01) {
        gain.gain.setValueAtTime(gain.gain.value, now);
        gain.gain.linearRampToValueAtTime(clamped, now + rampSec);
      } else {
        gain.gain.setValueAtTime(clamped, now);
      }
    } else if (!this.ctx) {
      slots[slot].volume = Math.max(0, Math.min(1, clamped * masterVol));
    }
  }

  setMasterVolume(slots: [HTMLAudioElement, HTMLAudioElement], activeSlot: number, vol: number, rampTau = 0.02) {
    if (this.masterGain && this.ctx) {
      const clamped = Math.max(0, Math.min(2.0, vol));
      this.masterGain.gain.setTargetAtTime(clamped, this.ctx.currentTime, rampTau);
    } else {
      slots[activeSlot].volume = Math.max(0, Math.min(1, vol));
    }
  }

  rampMasterToZero(durationSec: number) {
    if (this.masterGain && this.ctx) {
      const now = this.ctx.currentTime;
      this.masterGain.gain.cancelScheduledValues(now);
      this.masterGain.gain.setValueAtTime(this.masterGain.gain.value, now);
      this.masterGain.gain.linearRampToValueAtTime(0, now + durationSec);
    }
  }

  readLevels(activeEl: HTMLAudioElement, volume: number): [number, number] {
    if (!this.analyserL || !this.analyserR) {
      const active = !activeEl.paused ? 0.35 * volume : 0;
      return [active, active];
    }
    this.analyserL.getFloatTimeDomainData(this.bufL);
    this.analyserR.getFloatTimeDomainData(this.bufR);
    const calc = (buf: Float32Array) => {
      let sum = 0;
      for (let i = 0; i < buf.length; i++) sum += buf[i] * buf[i];
      const rms = Math.sqrt(sum / buf.length);
      return rms < 0.0005 ? 0 : Math.max(0, Math.min(1, (20 * Math.log10(rms) + 48) / 48));
    };
    this.smoothL = Math.max(calc(this.bufL), this.smoothL * 0.82);
    this.smoothR = Math.max(calc(this.bufR), this.smoothR * 0.82);
    return [this.smoothL, this.smoothR];
  }

  destroy() {
    if (this.ctx) void this.ctx.close().catch(() => {});
  }
}
