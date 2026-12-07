<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import * as THREE from "three";

  interface Props {
    preset: string;
    hidden?: boolean;
  }

  let { preset, hidden = false }: Props = $props();
  let hostEl = $state<HTMLDivElement | null>(null);

  const MODE_MAP: Record<string, number> = {
    "shader:bokeh": 0,
    "shader:rays": 1,
    "shader:clouds": 2,
    "shader:fluted": 3,
    "shader:nebula": 4,
    "shader:gold": 5,
  };

  const VERT = `
    varying vec2 vUv;
    void main() {
      vUv = uv;
      gl_Position = vec4(position.xy, 0.0, 1.0);
    }
  `;

  const FRAG = `
    precision mediump float;
    uniform float uTime;
    uniform vec2 uRes;
    uniform int uMode;
    varying vec2 vUv;

    float hash(vec2 p) {
      return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
    }

    float noise(vec2 p) {
      vec2 i = floor(p);
      vec2 f = fract(p);
      f = f * f * (3.0 - 2.0 * f);
      float a = hash(i);
      float b = hash(i + vec2(1.0, 0.0));
      float c = hash(i + vec2(0.0, 1.0));
      float d = hash(i + vec2(1.0, 1.0));
      return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
    }

    float fbm(vec2 p) {
      float v = 0.0;
      float a = 0.5;
      for (int i = 0; i < 4; i++) {
        v += a * noise(p);
        p *= 2.02;
        a *= 0.5;
      }
      return v;
    }

    vec3 renderBokeh(vec2 uv, float t) {
      vec3 col = mix(vec3(0.04, 0.05, 0.12), vec3(0.11, 0.07, 0.18), uv.y);
      for (int i = 0; i < 12; i++) {
        float fi = float(i);
        vec2 seed = vec2(fi * 1.37, fi * 2.91);
        vec2 pos = vec2(
          fract(hash(seed) + t * (0.015 + 0.01 * hash(seed + 3.0))),
          fract(hash(seed + 7.0) + sin(t * 0.25 + fi) * 0.08)
        );
        pos.x *= uRes.x / max(uRes.y, 1.0);
        vec2 p = uv;
        p.x *= uRes.x / max(uRes.y, 1.0);
        float r = 0.06 + 0.08 * hash(seed + 11.0);
        float d = length(p - pos);
        float ring = smoothstep(r, r * 0.35, d) * 0.32;
        vec3 tint = mix(vec3(0.95, 0.65, 0.25), vec3(0.35, 0.65, 1.0), hash(seed + 17.0));
        col += tint * ring;
      }
      return col;
    }

    vec3 renderRays(vec2 uv, float t) {
      vec2 p = uv - vec2(0.25, 1.15);
      float ang = atan(p.y, p.x);
      float ray = sin(ang * 14.0 + t * 0.45) * 0.5 + 0.5;
      float ray2 = sin(ang * 23.0 - t * 0.32) * 0.5 + 0.5;
      float beam = pow(ray * 0.6 + ray2 * 0.4, 2.2) * smoothstep(1.6, 0.1, length(p));
      vec3 base = mix(vec3(0.03, 0.05, 0.09), vec3(0.09, 0.14, 0.22), 1.0 - uv.y);
      return base + vec3(0.88, 0.72, 0.42) * beam * 0.55;
    }

    vec3 renderClouds(vec2 uv, float t) {
      float n1 = fbm(uv * vec2(2.4, 1.8) + vec2(t * 0.04, t * 0.015));
      float n2 = fbm(uv * vec2(4.2, 3.1) - vec2(t * 0.06, -t * 0.02));
      float c = smoothstep(0.32, 0.85, n1 * 0.65 + n2 * 0.35);
      vec3 sky = mix(vec3(0.04, 0.06, 0.14), vec3(0.14, 0.10, 0.24), uv.y);
      return mix(sky, vec3(0.45, 0.52, 0.78), c * 0.55);
    }

    vec3 renderFluted(vec2 uv, float t) {
      float rib = sin(uv.x * 48.0 + sin(uv.y * 3.0 + t * 0.5)) * 0.5 + 0.5;
      float wave = fbm(vec2(uv.x * 2.0 + t * 0.08, uv.y * 2.5 - t * 0.05));
      vec3 c1 = vec3(0.04, 0.08, 0.14);
      vec3 c2 = vec3(0.16, 0.42, 0.58);
      vec3 c3 = vec3(0.85, 0.68, 0.36);
      vec3 col = mix(c1, c2, wave);
      return col + c3 * pow(rib, 4.0) * 0.22 * wave;
    }

    vec3 renderNebula(vec2 uv, float t) {
      vec2 p = uv * 2.2 - 1.1;
      float n = fbm(p + vec2(sin(t * 0.12), cos(t * 0.1)) * 0.4);
      float n2 = fbm(p * 1.8 - vec2(t * 0.07, t * 0.05) + n);
      vec3 col = vec3(0.03, 0.02, 0.08);
      col += vec3(0.18, 0.32, 0.82) * smoothstep(0.25, 0.85, n);
      col += vec3(0.68, 0.22, 0.58) * smoothstep(0.4, 0.92, n2) * 0.65;
      return col;
    }

    vec3 renderGold(vec2 uv, float t) {
      float w = fbm(vec2(uv.x * 3.0 + t * 0.05, uv.y * 2.4 - t * 0.04));
      float sheen = smoothstep(0.42, 0.78, sin(uv.x * 6.0 + w * 5.0 + t * 0.35) * 0.5 + 0.5);
      vec3 dark = vec3(0.05, 0.04, 0.03);
      vec3 gold = vec3(0.76, 0.55, 0.20);
      return mix(dark, gold, sheen * 0.58 + w * 0.22);
    }

    void main() {
      vec3 col = vec3(0.05);
      if (uMode == 0) col = renderBokeh(vUv, uTime);
      else if (uMode == 1) col = renderRays(vUv, uTime);
      else if (uMode == 2) col = renderClouds(vUv, uTime);
      else if (uMode == 3) col = renderFluted(vUv, uTime);
      else if (uMode == 4) col = renderNebula(vUv, uTime);
      else col = renderGold(vUv, uTime);
      gl_FragColor = vec4(col, 1.0);
    }
  `;

  let mat: THREE.ShaderMaterial | null = null;
  let renderer: THREE.WebGLRenderer | null = null;
  let rafId = 0;

  $effect(() => {
    if (mat) mat.uniforms.uMode.value = MODE_MAP[preset] ?? 0;
  });

  onMount(() => {
    if (!hostEl) return;
    const scene = new THREE.Scene();
    const camera = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
    renderer = new THREE.WebGLRenderer({ antialias: false, alpha: false, powerPreference: "low-power" });
    renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 1.5));
    hostEl.appendChild(renderer.domElement);

    mat = new THREE.ShaderMaterial({
      vertexShader: VERT,
      fragmentShader: FRAG,
      uniforms: {
        uTime: { value: 0 },
        uRes: { value: new THREE.Vector2(1280, 720) },
        uMode: { value: MODE_MAP[preset] ?? 0 },
      },
      depthTest: false,
      depthWrite: false,
    });
    const geo = new THREE.PlaneGeometry(2, 2);
    scene.add(new THREE.Mesh(geo, mat));

    const syncSize = () => {
      if (!hostEl || !renderer || !mat) return;
      const w = Math.max(64, hostEl.clientWidth);
      const h = Math.max(64, hostEl.clientHeight);
      renderer.setSize(w, h, false);
      mat.uniforms.uRes.value.set(w, h);
    };
    syncSize();
    const ro = new ResizeObserver(syncSize);
    ro.observe(hostEl);

    const start = performance.now();
    const tick = () => {
      rafId = requestAnimationFrame(tick);
      if (hidden || !renderer || !mat) return;
      mat.uniforms.uTime.value = (performance.now() - start) / 1000;
      renderer.render(scene, camera);
    };
    tick();

    return () => {
      cancelAnimationFrame(rafId);
      ro.disconnect();
      geo.dispose();
      mat?.dispose();
      renderer?.dispose();
      renderer?.domElement.remove();
      mat = null;
      renderer = null;
    };
  });

  onDestroy(() => {
    if (rafId) cancelAnimationFrame(rafId);
  });
</script>

<div class="shader-host" bind:this={hostEl}></div>

<style>
  .shader-host {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
  }
  .shader-host :global(canvas) {
    width: 100% !important;
    height: 100% !important;
    display: block;
  }
</style>
