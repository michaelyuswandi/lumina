<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import * as THREE from "three";
  import { motionToFloat, parseShaderPreset, shaderCssPreview, symbolToFloat, type ShaderEngineId } from "../../lib/shaderCatalog";
  import { buildFragmentShader } from "../../lib/shaderGlsl";
  import { getBeatSnapshot } from "../../lib/audioBeat";
  import { emptyShaderTexture, getCachedEngineTexture, loadEngineTexture } from "../../lib/shaderTextures";
  import ShaderSceneOverlay from "../../lib/ShaderSceneOverlay.svelte";

  interface Props {
    preset: string;
    hidden?: boolean;
  }

  let { preset, hidden = false }: Props = $props();
  let hostEl = $state<HTMLDivElement | null>(null);

  const VERT = `
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = vec4(position.xy, 0.0, 1.0);
    }
  `;

  let cfg = $derived(parseShaderPreset(preset));
  let mat: THREE.ShaderMaterial | null = null;
  let mesh: THREE.Mesh | null = null;
  let scene: THREE.Scene | null = null;
  let camera: THREE.OrthographicCamera | null = null;
  let renderer: THREE.WebGLRenderer | null = null;
  let currentEngine: ShaderEngineId | null = null;
  let currentImageId = "";
  let rafId = 0;
  let accTime = 0;
  let lastFrameMs = 0;
  let currentSpeed = 0.65;
  let currentAudioReactive = false;
  let webglFailed = $state(false);

  function makeMaterial(c: ReturnType<typeof parseShaderPreset>, w = 1280, h = 720) {
    const cachedTex = getCachedEngineTexture(c.engine, c.imageId);
    const m = new THREE.ShaderMaterial({
      vertexShader: VERT,
      fragmentShader: buildFragmentShader(c.engine),
      uniforms: {
        uTime: { value: accTime },
        uRes: { value: new THREE.Vector2(w, h) },
        uColor1: { value: new THREE.Color(c.c1) },
        uColor2: { value: new THREE.Color(c.c2) },
        uAccent: { value: new THREE.Color(c.ac) },
        uIntensity: { value: c.intensity },
        uScale: { value: c.scale },
        uAngle: { value: (c.angle * Math.PI) / 180 },
        uBrightness: { value: c.brightness },
        uContrast: { value: c.contrast },
        uSaturation: { value: c.saturation },
        uVariant: { value: c.variant },
        uSymbol: { value: symbolToFloat(c.symbol) },
        uTex: { value: cachedTex ?? emptyShaderTexture() },
        uHasTex: { value: cachedTex ? 1.0 : 0.0 },
        uBeat: { value: 0.0 },
        uAudio: { value: 0.0 },
        uMotion: { value: motionToFloat(c.imageMotion) },
      },
      depthTest: false,
      depthWrite: false,
    });
    if (!cachedTex) {
      loadEngineTexture(c.engine, (tex) => {
        if (mat === m) {
          m.uniforms.uTex.value = tex;
          m.uniforms.uHasTex.value = 1.0;
        }
      }, c.imageId);
    }
    return m;
  }

  function startLoop() {
    if (rafId || hidden || webglFailed || !renderer || !scene || !camera) return;
    lastFrameMs = performance.now();
    const tick = (now: number) => {
      if (hidden || !renderer || !mat || !scene || !camera) {
        rafId = 0;
        return;
      }
      const dt = Math.min(0.1, Math.max(0, (now - lastFrameMs) / 1000));
      lastFrameMs = now;
      accTime += dt * (currentSpeed * 1.8);
      mat.uniforms.uTime.value = accTime;
      if (currentAudioReactive) {
        const snap = getBeatSnapshot();
        mat.uniforms.uBeat.value = snap.bass;
        mat.uniforms.uAudio.value = snap.energy;
      } else {
        mat.uniforms.uBeat.value = 0.0;
        mat.uniforms.uAudio.value = 0.0;
      }
      renderer.render(scene, camera);
      rafId = requestAnimationFrame(tick);
    };
    rafId = requestAnimationFrame(tick);
  }

  function stopLoop() {
    if (rafId) {
      cancelAnimationFrame(rafId);
      rafId = 0;
    }
  }

  $effect(() => {
    const c = cfg;
    currentSpeed = c.speed;
    currentAudioReactive = c.audioReactive;
    if (!mesh || !mat) return;
    if (currentEngine !== c.engine) {
      const prevRes = mat.uniforms.uRes.value as THREE.Vector2;
      mat.dispose();
      mat = makeMaterial(c, prevRes.x, prevRes.y);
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
    (mat.uniforms.uColor1.value as THREE.Color).set(c.c1);
    (mat.uniforms.uColor2.value as THREE.Color).set(c.c2);
    (mat.uniforms.uAccent.value as THREE.Color).set(c.ac);
    mat.uniforms.uIntensity.value = c.intensity;
    mat.uniforms.uScale.value = c.scale;
    mat.uniforms.uAngle.value = (c.angle * Math.PI) / 180;
    mat.uniforms.uBrightness.value = c.brightness;
    mat.uniforms.uContrast.value = c.contrast;
    mat.uniforms.uSaturation.value = c.saturation;
    mat.uniforms.uVariant.value = c.variant;
    mat.uniforms.uSymbol.value = symbolToFloat(c.symbol);
    mat.uniforms.uMotion.value = motionToFloat(c.imageMotion);
  });

  $effect(() => {
    if (hidden) stopLoop();
    else startLoop();
  });

  onMount(() => {
    if (!hostEl) return;
    try {
      renderer = new THREE.WebGLRenderer({ antialias: false, alpha: false, powerPreference: "low-power" });
    } catch {
      webglFailed = true;
      return;
    }
    scene = new THREE.Scene();
    camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    hostEl.appendChild(renderer.domElement);

    const onContextLost = (ev: Event) => {
      ev.preventDefault();
      stopLoop();
      webglFailed = true;
    };
    renderer.domElement.addEventListener("webglcontextlost", onContextLost);

    const initCfg = parseShaderPreset(preset);
    currentEngine = initCfg.engine;
    currentImageId = initCfg.imageId;
    currentSpeed = initCfg.speed;
    currentAudioReactive = initCfg.audioReactive;
    mat = makeMaterial(initCfg);
    const geo = new THREE.PlaneGeometry(2, 2);
    mesh = new THREE.Mesh(geo, mat);
    scene.add(mesh);

    const syncSize = () => {
      if (!hostEl || !renderer || !mat) return;
      const w = Math.max(64, hostEl.clientWidth);
      const h = Math.max(64, hostEl.clientHeight);
      renderer.setSize(w, h, false);
      (mat.uniforms.uRes.value as THREE.Vector2).set(w, h);
    };
    syncSize();
    const ro = new ResizeObserver(syncSize);
    ro.observe(hostEl);
    if (!hidden) startLoop();

    return () => {
      stopLoop();
      ro.disconnect();
      renderer?.domElement.removeEventListener("webglcontextlost", onContextLost);
      geo.dispose();
      mat?.dispose();
      renderer?.dispose();
      renderer?.domElement.remove();
      mat = null;
      mesh = null;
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
  .shader-host, .shader-dim {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .shader-host {
    z-index: 0;
  }
  .shader-dim {
    z-index: 3;
    background: radial-gradient(circle at 50% 45%, rgba(0, 0, 0, 0.35), rgba(0, 0, 0, 0.92));
  }
  .shader-host :global(canvas) {
    width: 100% !important;
    height: 100% !important;
    display: block;
  }
</style>
