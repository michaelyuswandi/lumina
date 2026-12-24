export const TARGET_SAMPLE_RATE = 16000;
const RING_SECONDS = 2.6;
const RING_CAPACITY = Math.floor(TARGET_SAMPLE_RATE * RING_SECONDS);

const ringBuffer = new Float32Array(RING_CAPACITY);
let ringWritePos = 0;
let ringFilled = 0;

export function getRingFilled(): number {
  return ringFilled;
}

export function resetRing(): void {
  ringBuffer.fill(0);
  ringWritePos = 0;
  ringFilled = 0;
}

export function pushResampled(mono: Float32Array, srcRate: number): void {
  if (srcRate <= 0 || mono.length === 0) return;
  const ratio = srcRate / TARGET_SAMPLE_RATE;
  const outLen = Math.max(1, Math.floor(mono.length / ratio));
  for (let i = 0; i < outLen; i++) {
    const srcPos = i * ratio;
    const idx = Math.floor(srcPos);
    const frac = srcPos - idx;
    const s0 = mono[idx] ?? 0;
    const s1 = mono[Math.min(idx + 1, mono.length - 1)] ?? s0;
    const sample = s0 + (s1 - s0) * frac;
    ringBuffer[ringWritePos] = sample;
    ringWritePos = (ringWritePos + 1) % RING_CAPACITY;
    if (ringFilled < RING_CAPACITY) ringFilled++;
  }
}

export function extractRecentSamples(): Float32Array {
  const count = ringFilled;
  const out = new Float32Array(count);
  if (count === 0) return out;
  const start = (ringWritePos - count + RING_CAPACITY) % RING_CAPACITY;
  const firstPart = Math.min(count, RING_CAPACITY - start);
  out.set(ringBuffer.subarray(start, start + firstPart), 0);
  if (firstPart < count) {
    out.set(ringBuffer.subarray(0, count - firstPart), firstPart);
  }
  return out;
}

export function encodeWavBase64(samples: Float32Array, sampleRate: number): string {
  const numSamples = samples.length;
  const dataSize = numSamples * 2;
  const buffer = new ArrayBuffer(44 + dataSize);
  const view = new DataView(buffer);

  const writeStr = (offset: number, s: string) => {
    for (let i = 0; i < s.length; i++) view.setUint8(offset + i, s.charCodeAt(i));
  };

  writeStr(0, "RIFF");
  view.setUint32(4, 36 + dataSize, true);
  writeStr(8, "WAVE");
  writeStr(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); // PCM
  view.setUint16(22, 1, true); // Mono
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  writeStr(36, "data");
  view.setUint32(40, dataSize, true);

  let offset = 44;
  for (let i = 0; i < numSamples; i++) {
    const clamped = Math.max(-1, Math.min(1, samples[i]));
    view.setInt16(offset, clamped < 0 ? clamped * 0x8000 : clamped * 0x7fff, true);
    offset += 2;
  }

  const bytes = new Uint8Array(buffer);
  let binary = "";
  const chunk = 0x8000;
  for (let i = 0; i < bytes.length; i += chunk) {
    binary += String.fromCharCode(...bytes.subarray(i, i + chunk));
  }
  return btoa(binary);
}

export function selectChannelIndex(channelMode: string): number | null {
  if (channelMode === "ch1") return 0;
  if (channelMode === "ch2") return 1;
  if (channelMode === "ch3") return 2;
  if (channelMode === "ch4") return 3;
  return null;
}

export function downmixAndRms(inp: AudioBuffer, pickedCh: number | null): { mono: Float32Array; rms: number } {
  const len = inp.length;
  const mono = new Float32Array(len);
  if (pickedCh !== null && pickedCh < inp.numberOfChannels) {
    mono.set(inp.getChannelData(pickedCh));
  } else {
    const nCh = inp.numberOfChannels;
    for (let c = 0; c < nCh; c++) {
      const data = inp.getChannelData(c);
      for (let i = 0; i < len; i++) mono[i] += data[i] / nCh;
    }
  }
  let sumSq = 0;
  for (let i = 0; i < len; i++) sumSq += mono[i] * mono[i];
  return { mono, rms: Math.sqrt(sumSq / Math.max(1, len)) };
}
