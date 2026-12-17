<script lang="ts">
  import { onMount, untrack } from "svelte";
  import * as THREE from "three";
  import {
    createDustParticleSystem,
    createFallbackSamplerTex,
    createVolumetricHalo,
    presetAccentColor,
  } from "../../lib/stage3dShaders";
  import { buildStageTextGroup, disposeTextGroup, setGroupOpacity } from "../../lib/stage3dText";
  import type { ResolvedRenderStyle } from "../../lib/style";

  interface Props {
    style: ResolvedRenderStyle;
    text: string;
    videoEl: HTMLVideoElement | null;
    pauseWhenHidden?: boolean;
    onFallback?: () => void;
  }

  let { style, text, videoEl, pauseWhenHidden = true, onFallback }: Props = $props();
  let canvasEl = $state<HTMLCanvasElement | null>(null);

  let controller: {
    applyStyleAndText: (s: ResolvedRenderStyle, txt: string) => void;
    setVideoEl: (v: HTMLVideoElement | null) => void;
  } | null = null;

  onMount(() => {
    const canvas = canvasEl;
    if (!canvas) return;
    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ canvas, alpha: true, antialias: true, powerPreference: "high-performance" });
    } catch {
      onFallback?.();
      return;
    }

    const onContextLost = (ev: Event) => {
      ev.preventDefault();
      onFallback?.();
    };
    canvas.addEventListener("webglcontextlost", onContextLost);

    const syncSize = () => {
      const w = Math.min(1920, Math.max(640, canvas.clientWidth || 1280));
      const h = Math.min(1080, Math.max(360, canvas.clientHeight || 720));
      renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
      renderer.setSize(w, h, false);
    };
    syncSize();
    const ro = new ResizeObserver(syncSize);
    ro.observe(canvas);

    const scene = new THREE.Scene();
    const camera = new THREE.PerspectiveCamera(38, 1280 / 720, 0.1, 40);
    camera.position.set(0, 0, 10);

    const ambient = new THREE.AmbientLight(0xffffff, 0.58);
    const keyLight = new THREE.DirectionalLight(0xfff8ee, 1.65);
    keyLight.position.set(3.5, 4.5, 6.5);
    const rimLight = new THREE.PointLight(0x93c5fd, 2.4, 26);
    rimLight.position.set(-4.5, -1.8, 5.5);
    const sweepLight = new THREE.DirectionalLight(0xe0f2fe, 0.9);
    sweepLight.position.set(-5, 2, 4);
    scene.add(ambient, keyLight, rimLight, sweepLight);

    const sampleCanvas = document.createElement("canvas");
    sampleCanvas.width = 4;
    sampleCanvas.height = 4;
    const sampleCtx = sampleCanvas.getContext("2d", { willReadFrequently: true });

    let fallbackTex = createFallbackSamplerTex(style.bgPreset);
    scene.environment = fallbackTex;
    let videoTex: THREE.VideoTexture | null = null;
    let activeVideoEl: HTMLVideoElement | null = null;
    let videoBlocked = false;
    const liveTint = presetAccentColor(style.bgPreset);

    const halo = createVolumetricHalo();
    const particles = createDustParticleSystem(72);
    scene.add(halo.mesh, particles.points);

    let activeGroup: THREE.Group | null = null;
    let outgoingGroup: THREE.Group | null = null;
    let currentKey = "";
    let transStartMs = 0;
    let latestStyle = untrack(() => style);
    let latestText = untrack(() => text);

    function applyStyleAndText(s: ResolvedRenderStyle, txt: string) {
      latestStyle = s;
      latestText = txt;
      const key = `${txt}|${s.fontFamily}|${s.fontSizePx}|${s.fontWeight}|${s.lineHeight}|${s.safeMarginPct}|${s.textColor}|${s.textFinish}|${s.depth3dPx}|${s.glowStrength}|${s.shadowStrength}|${s.outlinePx}|${s.outlineColor}|${s.lowerThirdBg}|${s.horizontalAlign}|${s.textAlign}|${s.uppercase}|${s.bgPreset}`;
      if (key === currentKey) return;
      const hadPrior = currentKey.length > 0;
      const textChanged = hadPrior && currentKey.split("|")[0] !== txt;
      currentKey = key;

      if (textChanged && activeGroup && s.transitionType !== "cut") {
        disposeTextGroup(scene, outgoingGroup);
        outgoingGroup = activeGroup;
        transStartMs = performance.now();
      } else {
        disposeTextGroup(scene, outgoingGroup);
        outgoingGroup = null;
        disposeTextGroup(scene, activeGroup);
      }
      activeGroup = txt.trim()
        ? buildStageTextGroup(s, txt, liveTint, () => onFallback?.())
        : null;
      if (activeGroup) {
        setGroupOpacity(activeGroup, textChanged && s.transitionType !== "cut" ? 0 : 1);
        scene.add(activeGroup);
      }
      if (textChanged) transStartMs = performance.now();
    }

    function setVideoEl(el: HTMLVideoElement | null) {
      if (el === activeVideoEl) return;
      activeVideoEl = el;
      videoBlocked = false;
      videoTex?.dispose();
      videoTex = null;
      scene.environment = fallbackTex;
    }

    controller = { applyStyleAndText, setVideoEl };
    applyStyleAndText(latestStyle, latestText);
    setVideoEl(untrack(() => videoEl));

    let rafId = 0;
    let paceTimer: ReturnType<typeof setTimeout> | null = null;
    let disposed = false;
    let docHidden = typeof document !== "undefined" ? document.hidden : false;
    const isPaused = () => pauseWhenHidden && docHidden;
    let frameCount = 0;
    let lastRenderMs = 0;
    const t0 = performance.now();
    const scheduleNext = () => {
      if (disposed || isPaused() || rafId || paceTimer) return;
      paceTimer = setTimeout(() => {
        paceTimer = null;
        if (!disposed && !isPaused()) rafId = requestAnimationFrame(renderFrame);
      }, 24);
    };
    const renderFrame = (now: number) => {
      rafId = 0;
      if (disposed || isPaused()) return;
      if (now - lastRenderMs < 32) {
        scheduleNext();
        return;
      }
      lastRenderMs = now;
      frameCount += 1;
      const t = (now - t0) / 1000;

      if (latestStyle.videoReactive && activeVideoEl && activeVideoEl.readyState >= 2 && !videoBlocked) {
        try {
          if (!videoTex) {
            videoTex = new THREE.VideoTexture(activeVideoEl);
            videoTex.minFilter = THREE.LinearFilter;
            videoTex.magFilter = THREE.LinearFilter;
            videoTex.mapping = THREE.EquirectangularReflectionMapping;
            videoTex.colorSpace = THREE.SRGBColorSpace;
            scene.environment = videoTex;
          } else {
            videoTex.needsUpdate = true;
          }
          if (sampleCtx && frameCount % 15 === 0) {
            sampleCtx.drawImage(activeVideoEl, 0, 0, 4, 4);
            const px = sampleCtx.getImageData(1, 1, 2, 2).data;
            const r = Math.min(255, Math.round((px[0] + px[4]) * 0.55) + 45);
            const g = Math.min(255, Math.round((px[1] + px[5]) * 0.55) + 45);
            const b = Math.min(255, Math.round((px[2] + px[6]) * 0.55) + 55);
            liveTint.lerp(new THREE.Color(r / 255, g / 255, b / 255), 0.14);
          }
        } catch {
          videoBlocked = true;
          scene.environment = fallbackTex;
          liveTint.copy(presetAccentColor(latestStyle.bgPreset));
        }
      } else {
        scene.environment = fallbackTex;
        liveTint.lerp(presetAccentColor(latestStyle.bgPreset), 0.08);
      }

      rimLight.color.copy(liveTint);
      rimLight.position.x = Math.sin(t * 0.45) * 4.8;
      rimLight.position.y = Math.cos(t * 0.32) * 2.5;
      sweepLight.position.x = Math.sin(t * 0.65) * 6.5;

      const tilt = latestStyle.perspectiveTilt;
      camera.position.x = Math.sin(t * 0.32) * 0.42 * tilt;
      camera.position.y = Math.cos(t * 0.25) * 0.22 * tilt;
      camera.lookAt(0, 0, 0);

      const dur = latestStyle.transitionType === "cut" ? 1 : Math.max(140, latestStyle.transitionMs || 380);
      const p = transStartMs === 0 ? 1 : Math.min(1, (now - transStartMs) / dur);
      const easeOut = 1 - Math.pow(1 - p, 3);
      const inOpacity = p >= 1 ? 1 : Math.min(1, p / 0.42);

      if (activeGroup) {
        setGroupOpacity(activeGroup, inOpacity);
        const tx = latestStyle.transitionType;
        if (tx === "cinemaTracking") {
          activeGroup.scale.set(1 + (1 - easeOut) * 0.07, 1 - (1 - easeOut) * 0.015, 1);
          activeGroup.position.set(0, 0, -(1 - easeOut) * 0.35);
        } else if (tx === "zoomDepth") {
          activeGroup.position.set(0, 0, (1 - easeOut) * 1.15);
          activeGroup.scale.setScalar(1 - (1 - easeOut) * 0.04);
        } else if (tx === "sweepWipe") {
          activeGroup.scale.setScalar(1);
          activeGroup.position.set(-(1 - easeOut) * 0.55, 0, -(1 - easeOut) * 0.25);
        } else if (tx === "slideUp" || tx === "blurRise" || tx === "staggerLines") {
          activeGroup.scale.setScalar(1);
          activeGroup.position.set(0, -(1 - easeOut) * 0.42, -(1 - easeOut) * 0.4);
        } else {
          activeGroup.scale.setScalar(1);
          activeGroup.position.set(0, 0, 0);
        }
      }
      if (outgoingGroup) {
        const outP = Math.min(1, p / 0.52);
        if (outP >= 1) {
          disposeTextGroup(scene, outgoingGroup);
          outgoingGroup = null;
        } else {
          setGroupOpacity(outgoingGroup, 1 - outP * outP);
          outgoingGroup.position.z = -outP * 1.25;
          outgoingGroup.position.y = outP * 0.14;
        }
      }

      const haloY = latestStyle.textAlign === "top" ? 1.8 : latestStyle.textAlign === "lower" ? -1.8 : 0;
      halo.update(t, haloY, latestStyle.glowStrength, 1 - p, liveTint);
      particles.update(t, latestStyle.particleAmount, liveTint);
      renderer.render(scene, camera);
      scheduleNext();
    };
    const onVis = () => {
      docHidden = document.hidden;
      if (isPaused()) {
        if (paceTimer) { clearTimeout(paceTimer); paceTimer = null; }
        if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
      } else if (!disposed && !rafId && !paceTimer) {
        rafId = requestAnimationFrame(renderFrame);
      }
    };
    document.addEventListener("visibilitychange", onVis);
    if (!isPaused()) rafId = requestAnimationFrame(renderFrame);

    return () => {
      disposed = true;
      controller = null;
      document.removeEventListener("visibilitychange", onVis);
      if (paceTimer) { clearTimeout(paceTimer); paceTimer = null; }
      if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
      ro.disconnect();
      canvas.removeEventListener("webglcontextlost", onContextLost);
      disposeTextGroup(scene, activeGroup);
      disposeTextGroup(scene, outgoingGroup);
      halo.dispose();
      particles.dispose();
      videoTex?.dispose();
      fallbackTex.dispose();
      renderer.dispose();
    };
  });

  $effect(() => { controller?.applyStyleAndText(style, text); });
  $effect(() => { controller?.setVideoEl(videoEl); });
</script>

<canvas
  bind:this={canvasEl}
  class="stage-3d-canvas"
  width="1280"
  height="720"
  style:mix-blend-mode={style.blendMode !== "normal" ? style.blendMode : undefined}
></canvas>

<style>
  .stage-3d-canvas { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
</style>
