<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import * as THREE from "three";
  import { getBeatSnapshot } from "../../lib/audioBeat";
  import { parseShaderPreset, shaderCssPreview, type ShaderEngineId } from "../../lib/shaderCatalog";
  import { emptyShaderTexture, getCachedEngineTexture, loadEngineTexture } from "../../lib/shaderTextures";
  import { createShaderMaterial, syncMaterialUniforms } from "../../lib/shaderUniforms";
  import ShaderSceneOverlay from "../../lib/ShaderSceneOverlay.svelte";

  interface Props {
    preset: string;
    hidden?: boolean;
    transitionMs?: number;
    maxWidth?: number;
    targetFps?: number;
    pauseWhenHidden?: boolean;
  }

  let { preset, hidden = false, transitionMs = 0, maxWidth = 1280, targetFps = 60, pauseWhenHidden = true }: Props = $props();
  let hostEl = $state<HTMLDivElement | null>(null);

  let cfg = $derived(parseShaderPreset(preset));
  let mat: THREE.ShaderMaterial | null = null;
  let matPrev: THREE.ShaderMaterial | null = null;
  let mesh: THREE.Mesh | null = null;
  let meshPrev: THREE.Mesh | null = null;
  let scene: THREE.Scene | null = null;
  let camera: THREE.OrthographicCamera | null = null;
  let renderer: THREE.WebGLRenderer | null = null;
  let currentEngine: ShaderEngineId | null = null;
  let currentImageId = "";
  let lastPresetKey = "";
  let rafId = 0;
  let paceTimer: ReturnType<typeof setTimeout> | null = null;
  let docHidden = typeof document !== "undefined" ? document.hidden : false;
  let accTime = 0;
  let prevAccTime = 0;
  let lastFrameMs = 0;
  let lastDrawMs = 0;
  let fadeStartMs = 0;
  let fadeDurMs = 0;
  let currentSpeed = 0.65;
  let prevSpeed = 0.65;
  let currentAudioReactive = false;
  let webglFailed = $state(false);
  let renderW = 1280;
  let renderH = 720;

  function makeMat(c: ReturnType<typeof parseShaderPreset>, timeVal: number, alpha: number) {
    return createShaderMaterial(c, timeVal, renderW, renderH, alpha, (target, tex) => {
      if (mat === target || matPrev === target) {
        target.uniforms.uTex.value = tex;
        target.uniforms.uHasTex.value = 1.0;
      }
    });
  }

  function clearPrev() {
    if (meshPrev) meshPrev.visible = false;
    if (matPrev) {
      matPrev.dispose();
      matPrev = null;
    }
    fadeDurMs = 0;
  }

  const isPaused = () => hidden || (pauseWhenHidden && docHidden);

  function scheduleNext() {
    if (isPaused() || webglFailed || !renderer || !scene || !camera) return;
    if (targetFps >= 60) {
      rafId = requestAnimationFrame(tick);
      return;
    }
    const gap = Math.max(4, Math.floor(1000 / Math.max(10, targetFps)) - 6);
    paceTimer = setTimeout(() => {
      paceTimer = null;
      if (!isPaused() && !webglFailed && renderer && scene && camera) {
        rafId = requestAnimationFrame(tick);
      }
    }, gap);
  }

  let tick: (now: number) => void = () => {};

  function startLoop() {
    if (rafId || paceTimer || isPaused() || webglFailed || !renderer || !scene || !camera) return;
    lastFrameMs = performance.now();
    lastDrawMs = 0;
    tick = (now: number) => {
      rafId = 0;
      if (isPaused() || !renderer || !mat || !scene || !camera) return;
      const minInterval = targetFps < 60 ? 1000 / Math.max(10, targetFps) - 2 : 0;
      if (minInterval > 0 && lastDrawMs > 0 && now - lastDrawMs < minInterval) {
        scheduleNext();
        return;
      }
      lastDrawMs = now;
      const dt = Math.min(0.1, Math.max(0, (now - lastFrameMs) / 1000));
      lastFrameMs = now;
      accTime += dt * (currentSpeed * 1.8);
      mat.uniforms.uTime.value = accTime;

      if (matPrev && meshPrev?.visible) {
        prevAccTime += dt * (prevSpeed * 1.8);
        matPrev.uniforms.uTime.value = prevAccTime;
        const p = fadeDurMs > 0 ? Math.min(1, Math.max(0, (now - fadeStartMs) / fadeDurMs)) : 1;
        const smooth = p * p * (3 - 2 * p);
        mat.uniforms.uAlpha.value = smooth;
        if (p >= 1) clearPrev();
      } else {
        mat.uniforms.uAlpha.value = 1.0;
      }

      if (currentAudioReactive) {
        const snap = getBeatSnapshot();
        mat.uniforms.uBeat.value = snap.bass;
        mat.uniforms.uAudio.value = snap.energy;
      } else {
        mat.uniforms.uBeat.value = 0.0;
        mat.uniforms.uAudio.value = 0.0;
      }
      renderer.render(scene, camera);
      scheduleNext();
    };
    rafId = requestAnimationFrame(tick);
  }

  function stopLoop() {
    if (paceTimer) { clearTimeout(paceTimer); paceTimer = null; }
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
  }

  $effect(() => {
    const c = cfg;
    const presetKey = preset;
    const txMs = transitionMs;
    if (!mesh || !meshPrev || !mat) return;
    if (presetKey === lastPresetKey) return;
    const prevSpd = currentSpeed;
    lastPresetKey = presetKey;
    currentSpeed = c.speed;
    currentAudioReactive = c.audioReactive;

    if (txMs > 0) {
      if (matPrev) matPrev.dispose();
      matPrev = mat;
      matPrev.uniforms.uAlpha.value = 1.0;
      meshPrev.material = matPrev;
      meshPrev.visible = true;
      prevAccTime = accTime;
      prevSpeed = prevSpd;
      fadeStartMs = performance.now();
      fadeDurMs = txMs;
      mat = makeMat(c, accTime, 0.0);
      mesh.material = mat;
      currentEngine = c.engine;
      currentImageId = c.imageId;
      return;
    }

    clearPrev();
    if (currentEngine !== c.engine) {
      mat.dispose();
      mat = makeMat(c, accTime, 1.0);
      mesh.material = mat;
      currentEngine = c.engine;
      currentImageId = c.imageId;
      return;
    }
    if (currentImageId !== c.imageId) {
      currentImageId = c.imageId;
      const targetMat = mat;
      const cachedTex = getCachedEngineTexture(c.engine, c.imageId);
      if (cachedTex) {
        targetMat.uniforms.uTex.value = cachedTex;
        targetMat.uniforms.uHasTex.value = 1.0;
      } else {
        targetMat.uniforms.uTex.value = emptyShaderTexture();
        targetMat.uniforms.uHasTex.value = 0.0;
        loadEngineTexture(c.engine, (tex) => {
          if (mat === targetMat) {
            targetMat.uniforms.uTex.value = tex;
            targetMat.uniforms.uHasTex.value = 1.0;
          }
        }, c.imageId);
      }
    }
    syncMaterialUniforms(mat, c);
  });

  $effect(() => {
    if (hidden) stopLoop();
    else startLoop();
  });

  onMount(() => {
    if (!hostEl) return;
    try {
      renderer = new THREE.WebGLRenderer({ antialias: false, alpha: false, powerPreference: "default" });
    } catch {
      webglFailed = true;
      return;
    }
    scene = new THREE.Scene();
    camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
    renderer.setPixelRatio(1);
    hostEl.appendChild(renderer.domElement);

    const onContextLost = (ev: Event) => {
      ev.preventDefault();
      stopLoop();
      webglFailed = true;
    };
    renderer.domElement.addEventListener("webglcontextlost", onContextLost);

    const initCfg = parseShaderPreset(preset);
    lastPresetKey = preset;
    currentEngine = initCfg.engine;
    currentImageId = initCfg.imageId;
    currentSpeed = initCfg.speed;
    currentAudioReactive = initCfg.audioReactive;
    accTime = ((performance.now() * 0.001) * (initCfg.speed * 1.8)) % 1000;
    const geo = new THREE.PlaneGeometry(2, 2);
    mat = makeMat(initCfg, accTime, 1.0);
    meshPrev = new THREE.Mesh(geo, mat);
    meshPrev.visible = false;
    meshPrev.renderOrder = 0;
    mesh = new THREE.Mesh(geo, mat);
    mesh.renderOrder = 1;
    scene.add(meshPrev);
    scene.add(mesh);

    const syncSize = () => {
      if (!hostEl || !renderer || !mat) return;
      const w = Math.max(64, hostEl.clientWidth);
      const h = Math.max(64, hostEl.clientHeight);
      const dpr = Math.min(typeof window !== "undefined" ? (window.devicePixelRatio || 1) : 1, 2);
      renderW = Math.min(Math.round(w * dpr), maxWidth);
      renderH = Math.max(48, Math.round(renderW * (h / w)));
      renderer.setSize(renderW, renderH, false);
      (mat.uniforms.uRes.value as THREE.Vector2).set(renderW, renderH);
      if (matPrev) (matPrev.uniforms.uRes.value as THREE.Vector2).set(renderW, renderH);
    };
    syncSize();
    const ro = new ResizeObserver(syncSize);
    ro.observe(hostEl);
    const onVis = () => {
      docHidden = document.hidden;
      if (isPaused()) stopLoop();
      else startLoop();
    };
    document.addEventListener("visibilitychange", onVis);
    if (!isPaused()) startLoop();

    return () => {
      stopLoop();
      document.removeEventListener("visibilitychange", onVis);
      ro.disconnect();
      renderer?.domElement.removeEventListener("webglcontextlost", onContextLost);
      geo.dispose();
      clearPrev();
      mat?.dispose();
      renderer?.dispose();
      renderer?.domElement.remove();
      mat = null;
      mesh = null;
      meshPrev = null;
      scene = null;
      camera = null;
      renderer = null;
      currentEngine = null;
    };
  });

  onDestroy(stopLoop);
</script>

<div
  class="shader-host"
  bind:this={hostEl}
  style:background={webglFailed ? shaderCssPreview(preset) : undefined}
  style:filter={cfg.blur > 0 ? `blur(${cfg.blur}px)` : undefined}
  style:transform={cfg.blur > 0 ? "scale(1.06)" : undefined}
></div>
<ShaderSceneOverlay {preset} />
{#if cfg.dim > 0.01}
  <div class="shader-dim" style:opacity={cfg.dim}></div>
{/if}

<style>
  .shader-host, .shader-dim { position: absolute; inset: 0; width: 100%; height: 100%; pointer-events: none; }
  .shader-host { z-index: 0; }
  .shader-dim { z-index: 3; background: radial-gradient(circle at 50% 45%, rgba(0, 0, 0, 0.35), rgba(0, 0, 0, 0.92)); }
  .shader-host :global(canvas) { width: 100% !important; height: 100% !important; display: block; }
</style>
