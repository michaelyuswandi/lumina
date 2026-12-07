import * as THREE from "three";
import type { TextFinishStyle } from "./types";

export function presetAccentColor(preset: string): THREE.Color {
  if (preset.includes("emerald")) return new THREE.Color("#6ee7b7");
  if (preset.includes("gold") || preset.includes("amber")) return new THREE.Color("#fde68a");
  if (preset.includes("ocean")) return new THREE.Color("#93c5fd");
  if (preset.startsWith("#") || preset.startsWith("grad:#")) {
    const hex = preset.replace(/^grad:/, "");
    try { return new THREE.Color(hex); } catch { /* fallback */ }
  }
  return new THREE.Color("#bae6fd");
}

export function createFallbackSamplerTex(preset: string): THREE.DataTexture {
  const c = presetAccentColor(preset);
  const r = Math.round(c.r * 255);
  const g = Math.round(c.g * 255);
  const b = Math.round(c.b * 255);
  const colors = new Uint8Array([
    24, 38, 72, 255, r, g, b, 255,
    14, 20, 38, 255, Math.min(255, r + 55), Math.min(255, g + 55), Math.min(255, b + 55), 255,
  ]);
  const tex = new THREE.DataTexture(colors, 2, 2, THREE.RGBAFormat);
  tex.minFilter = THREE.LinearFilter;
  tex.magFilter = THREE.LinearFilter;
  tex.mapping = THREE.EquirectangularReflectionMapping;
  tex.colorSpace = THREE.SRGBColorSpace;
  tex.needsUpdate = true;
  return tex;
}

export function createTextPbrMaterial(
  baseHex: string,
  finish: TextFinishStyle,
  glowStrength: number,
  tint: THREE.Color,
): THREE.MeshStandardMaterial {
  const col = new THREE.Color(baseHex || "#ffffff");
  const isGlass = finish === "reflectiveGlass";
  const isGrad = finish === "gradient";
  const isGlow = finish === "glow";
  const isDepth = finish === "depth3d";
  const emissiveCol = isGlass || isGrad ? col.clone().lerp(tint, 0.42) : col;

  return new THREE.MeshStandardMaterial({
    color: col,
    emissive: emissiveCol,
    emissiveIntensity: isGlow
      ? 0.48 + glowStrength * 0.42
      : isGlass
        ? 0.24 + glowStrength * 0.2
        : isGrad
          ? 0.32 + glowStrength * 0.22
          : isDepth
            ? 0.34
            : 0.42,
    metalness: isGlass ? 0.65 : isGrad ? 0.38 : isDepth ? 0.22 : 0.08,
    roughness: isGlass ? 0.12 : isGrad ? 0.24 : isDepth ? 0.34 : 0.48,
    envMapIntensity: isGlass ? 2.1 : isGrad ? 1.35 : isDepth ? 0.9 : 0.4,
    transparent: true,
    opacity: 1,
  });
}

export function createVolumetricHalo(): {
  mesh: THREE.Mesh;
  update: (t: number, y: number, glowStrength: number, cueBoost: number, tint: THREE.Color) => void;
  dispose: () => void;
} {
  const geo = new THREE.PlaneGeometry(13.2, 4.4);
  const mat = new THREE.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    uniforms: {
      uTime: { value: 0 },
      uOpacity: { value: 0.18 },
      uColor: { value: new THREE.Color("#93c5fd") },
    },
    vertexShader: `
      varying vec2 vUv;
      void main() { vUv = uv; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0); }
    `,
    fragmentShader: `
      uniform float uTime;
      uniform float uOpacity;
      uniform vec3 uColor;
      varying vec2 vUv;
      void main() {
        vec2 d = (vUv - vec2(0.5)) * vec2(1.9, 2.4);
        float dist = length(d);
        float falloff = exp(-dist * dist * 2.8) * smoothstep(1.1, 0.2, dist);
        float sweep = 0.9 + 0.1 * sin(uTime * 0.8 + vUv.x * 4.0);
        gl_FragColor = vec4(uColor, falloff * uOpacity * sweep);
      }
    `,
  });
  const mesh = new THREE.Mesh(geo, mat);
  mesh.position.set(0, 0, -0.85);
  mesh.renderOrder = 0;
  return {
    mesh,
    update(t: number, y: number, glowStrength: number, cueBoost: number, tint: THREE.Color) {
      mat.uniforms.uTime.value = t;
      mat.uniforms.uOpacity.value = Math.min(0.28, glowStrength * 0.22 + cueBoost * 0.12);
      (mat.uniforms.uColor.value as THREE.Color).lerp(tint, 0.08);
      mesh.position.y = y;
      mesh.visible = glowStrength > 0.05 || cueBoost > 0.02;
    },
    dispose() {
      geo.dispose();
      mat.dispose();
    },
  };
}

export function createDustParticleSystem(count: number): {
  points: THREE.Points;
  update: (t: number, amount: number, tint: THREE.Color) => void;
  dispose: () => void;
} {
  const pos = new Float32Array(count * 3);
  const seeds = new Float32Array(count * 2);
  for (let i = 0; i < count; i++) {
    pos[i * 3] = (Math.random() - 0.5) * 14.5;
    pos[i * 3 + 1] = (Math.random() - 0.5) * 8.2;
    // Keep all particles behind text so they never obscure lyric legibility
    pos[i * 3 + 2] = -(0.65 + Math.random() * 2.6);
    seeds[i * 2] = 0.3 + Math.random() * 0.9;
    seeds[i * 2 + 1] = Math.random() * 6.283;
  }
  const geo = new THREE.BufferGeometry();
  geo.setAttribute("position", new THREE.BufferAttribute(pos, 3));
  geo.setAttribute("aSeed", new THREE.BufferAttribute(seeds, 2));

  const mat = new THREE.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    blending: THREE.AdditiveBlending,
    uniforms: {
      uTime: { value: 0 },
      uAmount: { value: 0.4 },
      uTint: { value: new THREE.Color("#dbeafe") },
    },
    vertexShader: `
      attribute vec2 aSeed;
      uniform float uTime;
      varying float vAlpha;
      void main() {
        vec3 p = position;
        p.y = mod(p.y + uTime * 0.075 * aSeed.x + 4.1, 8.2) - 4.1;
        p.x += sin(uTime * 0.2 * aSeed.x + aSeed.y) * 0.26;
        vec4 mv = modelViewMatrix * vec4(p, 1.0);
        gl_PointSize = clamp((10.0 + 11.0 * aSeed.x) / -mv.z, 1.5, 11.0);
        vAlpha = 0.16 + 0.28 * (0.5 + 0.5 * sin(uTime * 0.9 + aSeed.y));
        gl_Position = projectionMatrix * mv;
      }
    `,
    fragmentShader: `
      uniform float uAmount;
      uniform vec3 uTint;
      varying float vAlpha;
      void main() {
        float d = length(gl_PointCoord - vec2(0.5));
        float soft = exp(-d * d * 18.0) * smoothstep(0.5, 0.12, d);
        gl_FragColor = vec4(uTint, soft * vAlpha * uAmount);
      }
    `,
  });

  const points = new THREE.Points(geo, mat);
  points.renderOrder = 1;
  return {
    points,
    update(t: number, amount: number, tint: THREE.Color) {
      mat.uniforms.uTime.value = t;
      mat.uniforms.uAmount.value = amount;
      (mat.uniforms.uTint.value as THREE.Color).lerp(tint, 0.06);
      points.visible = amount > 0.02;
    },
    dispose() {
      geo.dispose();
      mat.dispose();
    },
  };
}
