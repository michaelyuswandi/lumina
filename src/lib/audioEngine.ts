import { WebAudioMixer } from "./audioGraph";
import type { AudioDeckState, AudioEndMode, AudioTrackMeta } from "./audioTypes";

export interface EngineCallbacks {
  onTime: (currentTime: number, duration: number) => void;
  onLevels: (left: number, right: number) => void;
  onDuration: (trackId: string, duration: number) => void;
  onNext: () => void;
  onStop: () => void;
}

export class DualAudioEngine {
  private slots: [HTMLAudioElement, HTMLAudioElement];
  private activeSlot = 0;
  private mixer = new WebAudioMixer();
  private rafId: number | null = null;
  private fadingSlot: number | null = null;
  private crossfadeTimer: ReturnType<typeof setTimeout> | null = null;
  private manualFading = false;
  private lastTrackId: string | null = null;
  private lastSrc: string | null = null;
  private lastSeekNonce = 0;
  private lastFadeNonce = 0;
  private endTriggeredForTrack: string | null = null;
  private fadeOutStartedForTrack: string | null = null;
  private reportedDurations = new Set<string>();
  private currentDeck: AudioDeckState | null = null;
  private currentMeta: AudioTrackMeta | undefined;
  private cb: EngineCallbacks;

  private lastDuck = 1;
  private lastNorm = 1;

  constructor(cb: EngineCallbacks) {
    this.cb = cb;
    this.slots = [this.makeAudio(0), this.makeAudio(1)];
  }

  private trimBounds(dur: number): { trimIn: number; effEnd: number } {
    const trimIn = Math.max(0, this.currentMeta?.trimStartSec ?? 0);
    const rawOut = this.currentMeta?.trimEndSec;
    const effEnd = rawOut && rawOut > trimIn + 0.1 ? (dur > 0 ? Math.min(dur, rawOut) : rawOut) : dur;
    return { trimIn, effEnd };
  }

  private snapToTrimIn(el: HTMLAudioElement) {
    const trimIn = Math.max(0, this.currentMeta?.trimStartSec ?? 0);
    if (trimIn > 0 && el.readyState >= 1 && el.currentTime < trimIn - 0.15) {
      try { el.currentTime = trimIn; } catch {}
    }
  }

  private makeAudio(slotIdx: number): HTMLAudioElement {
    const el = document.createElement("audio");
    el.crossOrigin = "anonymous";
    el.preload = "auto";
    const onReady = () => {
      if (slotIdx !== this.activeSlot) return;
      const dur = Number.isFinite(el.duration) ? el.duration : 0;
      this.snapToTrimIn(el);
      this.cb.onTime(el.currentTime, dur);
      if (dur > 0 && this.lastTrackId && !this.reportedDurations.has(this.lastTrackId)) {
        if (!this.currentMeta?.durationSec || Math.abs(this.currentMeta.durationSec - dur) > 0.5) {
          this.reportedDurations.add(this.lastTrackId);
          this.cb.onDuration(this.lastTrackId, dur);
        }
      }
    };
    el.addEventListener("loadedmetadata", onReady);
    el.addEventListener("canplay", () => { if (slotIdx === this.activeSlot) this.snapToTrimIn(el); });
    el.addEventListener("ended", () => { if (slotIdx === this.activeSlot) this.handleEndReached(); });
    el.addEventListener("error", () => {
      if (el.crossOrigin) { el.removeAttribute("crossorigin"); if (el.src) { el.load(); if (this.currentDeck?.playing && slotIdx === this.activeSlot) void el.play().catch(() => {}); } }
    });
    return el;
  }

  sync(deck: AudioDeckState, src: string | null, meta: AudioTrackMeta | undefined, fadeMs: number, duckFactor = 1, autoGainEnabled = true) {
    this.currentDeck = deck;
    this.currentMeta = meta;
    if (deck.playing) this.mixer.ensure(this.slots);
    this.mixer.setChannelRouting(meta?.channelMode ?? "stereo", meta?.gainL ?? 1, meta?.gainR ?? 1);

    const prevTrack = this.lastTrackId;
    const trackChanged = deck.trackId !== prevTrack || src !== this.lastSrc;
    const crossfadeSec = Math.max(0, (deck.crossfadeMs ?? 0) / 1000);
    const prevEl = this.slots[this.activeSlot];
    const shouldCrossfade = trackChanged && deck.playing && crossfadeSec > 0.05 && prevTrack !== null && !prevEl.paused;

    if (trackChanged) {
      this.lastTrackId = deck.trackId;
      this.lastSrc = src;
      this.endTriggeredForTrack = null;
      this.fadeOutStartedForTrack = null;
      this.manualFading = false;

      if (shouldCrossfade) {
        const oldSlot = this.activeSlot;
        this.activeSlot = oldSlot === 0 ? 1 : 0;
        this.fadingSlot = oldSlot;
        this.mixer.setSlotGain(this.slots, oldSlot, 0, crossfadeSec, deck.volume);
        if (this.crossfadeTimer) clearTimeout(this.crossfadeTimer);
        this.crossfadeTimer = setTimeout(() => {
          this.slots[oldSlot].pause(); this.slots[oldSlot].removeAttribute("src"); this.slots[oldSlot].load();
          this.fadingSlot = null;
        }, crossfadeSec * 1000 + 80);
      } else { this.slots[this.activeSlot === 0 ? 1 : 0].pause(); }

      const nextEl = this.slots[this.activeSlot];
      if (src) { nextEl.src = src; nextEl.load(); }
      else { nextEl.pause(); nextEl.removeAttribute("src"); nextEl.load(); this.cb.onTime(0, 0); }
    }

    const el = this.slots[this.activeSlot];
    if (!this.manualFading) {
      const normFactor = autoGainEnabled && meta?.autoGainDb != null
        ? Math.pow(10, Math.max(-12, Math.min(9, meta.autoGainDb)) / 20)
        : 1;
      const duckChanged = Math.abs(duckFactor - this.lastDuck) > 0.05;
      const normChanged = Math.abs(normFactor - this.lastNorm) > 0.02;
      this.lastDuck = duckFactor;
      this.lastNorm = normFactor;
      this.mixer.setMasterVolume(this.slots, this.activeSlot, deck.volume * duckFactor * normFactor, duckChanged || normChanged ? 0.16 : 0.02);
    }

    if (deck.seekNonce !== this.lastSeekNonce) {
      this.lastSeekNonce = deck.seekNonce;
      if (src && Number.isFinite(deck.seekSeconds)) {
        el.currentTime = Math.max(Math.max(0, meta?.trimStartSec ?? 0), deck.seekSeconds);
      }
    }

    if (deck.fadeOutNonce !== this.lastFadeNonce) {
      this.lastFadeNonce = deck.fadeOutNonce;
      if (deck.playing && src) this.runManualFadeOut(Math.max(300, fadeMs || 1400));
    }

    if (deck.playing && src) {
      this.snapToTrimIn(el);
      const fadeInSec = Math.max(shouldCrossfade ? crossfadeSec : 0, (meta?.fadeInMs ?? 0) / 1000);
      if (trackChanged) {
        if (fadeInSec > 0.02) {
          this.mixer.setSlotGain(this.slots, this.activeSlot, 0, 0, deck.volume);
          this.mixer.setSlotGain(this.slots, this.activeSlot, 1, fadeInSec, deck.volume);
        } else {
          this.mixer.setSlotGain(this.slots, this.activeSlot, 1, 0, deck.volume);
        }
      } else if (!this.manualFading && this.fadeOutStartedForTrack !== deck.trackId) {
        this.mixer.setSlotGain(this.slots, this.activeSlot, 1, 0, deck.volume);
      }
      if (el.paused) void el.play().catch(() => {});
      this.startLoop();
    } else {
      el.pause();
      if (!trackChanged) this.snapToTrimIn(el);
      if (this.fadingSlot !== null) this.slots[this.fadingSlot].pause();
      this.stopLoop();
      this.cb.onLevels(0, 0);
    }
  }

  seek(sec: number, clampTrim = true) {
    const el = this.slots[this.activeSlot];
    if (!el.src) return;
    this.endTriggeredForTrack = null;
    this.fadeOutStartedForTrack = null;
    const dur = Number.isFinite(el.duration) ? el.duration : 0;
    const { trimIn, effEnd } = this.trimBounds(dur);
    let target = Math.max(0, sec);
    if (clampTrim) {
      if (trimIn > 0) target = Math.max(trimIn, target);
      if (effEnd > trimIn + 0.2) target = Math.min(effEnd - 0.08, target);
    }
    el.currentTime = target;
    this.cb.onTime(el.currentTime, dur);
  }

  stopImmediate() {
    for (const s of this.slots) {
      s.pause();
      s.currentTime = Math.max(0, this.currentMeta?.trimStartSec ?? 0);
    }
    this.manualFading = false;
    this.stopLoop();
    this.cb.onLevels(0, 0);
    const el = this.slots[this.activeSlot];
    this.cb.onTime(el.currentTime, Number.isFinite(el.duration) ? el.duration : 0);
  }

  private runManualFadeOut(durationMs: number) {
    this.manualFading = true;
    const el = this.slots[this.activeSlot];
    this.mixer.rampMasterToZero(durationMs / 1000);
    const startTime = performance.now();
    const startVol = el.volume;
    const tick = (now: number) => {
      if (!this.manualFading) return;
      const p = Math.min(1, (now - startTime) / durationMs);
      if (!this.mixer.ctx) el.volume = Math.max(0, startVol * (1 - p));
      if (p < 1 && !el.paused) {
        requestAnimationFrame(tick);
      } else {
        this.manualFading = false;
        el.pause();
        el.currentTime = Math.max(0, this.currentMeta?.trimStartSec ?? 0);
        this.mixer.setMasterVolume(this.slots, this.activeSlot, this.currentDeck?.volume ?? 0.85);
        this.cb.onStop();
      }
    };
    requestAnimationFrame(tick);
  }

  private effectiveMode(): AudioEndMode {
    const d = this.currentDeck;
    if (!d) return "next";
    return d.looping ? "loop" : (d.endMode ?? "next");
  }

  private handleEndReached() {
    const d = this.currentDeck;
    const key = `${d?.trackId ?? ""}:${d?.queueIndex ?? 0}`;
    if (this.endTriggeredForTrack === key) return;
    this.endTriggeredForTrack = key;
    const mode = this.effectiveMode();
    const el = this.slots[this.activeSlot];
    const trimIn = Math.max(0, this.currentMeta?.trimStartSec ?? 0);

    if (mode === "loop") {
      this.endTriggeredForTrack = null;
      this.fadeOutStartedForTrack = null;
      el.currentTime = trimIn;
      const fadeInSec = (this.currentMeta?.fadeInMs ?? 0) / 1000;
      const vol = d?.volume ?? 0.85;
      if (fadeInSec > 0.02) {
        this.mixer.setSlotGain(this.slots, this.activeSlot, 0, 0, vol);
        this.mixer.setSlotGain(this.slots, this.activeSlot, 1, fadeInSec, vol);
      } else {
        this.mixer.setSlotGain(this.slots, this.activeSlot, 1, 0, vol);
      }
      void el.play().catch(() => {});
      return;
    }

    if (mode === "next" && d && (d.queue.length > 1 || (d.queue.length === 1 && d.repeatAll))) {
      this.cb.onNext();
      return;
    }
    el.pause();
    el.currentTime = trimIn;
    this.cb.onStop();
  }

  private startLoop() {
    if (this.rafId !== null) return;
    const step = () => {
      this.rafId = requestAnimationFrame(step);
      const el = this.slots[this.activeSlot];
      const dur = Number.isFinite(el.duration) ? el.duration : (this.currentMeta?.durationSec ?? 0);
      this.cb.onTime(el.currentTime, dur);

      if (dur > 0 && !el.paused && !this.manualFading) {
        this.snapToTrimIn(el);
        const { trimIn, effEnd } = this.trimBounds(dur);
        const remaining = effEnd - el.currentTime;
        const d = this.currentDeck;
        const canAdvance = Boolean(d && (d.queue.length > 1 || (d.queue.length === 1 && d.repeatAll)));
        const xfadeSec = this.effectiveMode() === "next" && canAdvance ? Math.max(0, (d?.crossfadeMs ?? 0) / 1000) : 0;
        const fadeOutSec = (this.currentMeta?.fadeOutMs ?? 0) / 1000;

        if (xfadeSec > 0.05 && remaining <= xfadeSec && remaining > 0) {
          this.handleEndReached();
        } else if (fadeOutSec > 0.05 && remaining <= fadeOutSec && this.fadeOutStartedForTrack !== this.lastTrackId) {
          this.fadeOutStartedForTrack = this.lastTrackId;
          this.mixer.setSlotGain(this.slots, this.activeSlot, 0, Math.max(0.05, remaining), d?.volume ?? 0.85);
        } else if (effEnd > trimIn + 0.1 && remaining <= 0.05) {
          this.handleEndReached();
        }
      }
      const [l, r] = this.mixer.readLevels(el, this.currentDeck?.volume ?? 0.85);
      this.cb.onLevels(l, r);
    };
    this.rafId = requestAnimationFrame(step);
  }

  private stopLoop() {
    if (this.rafId !== null) {
      cancelAnimationFrame(this.rafId);
      this.rafId = null;
    }
  }

  destroy() {
    this.stopLoop();
    if (this.crossfadeTimer) clearTimeout(this.crossfadeTimer);
    for (const s of this.slots) { s.pause(); s.removeAttribute("src"); }
    this.mixer.destroy();
  }
}
