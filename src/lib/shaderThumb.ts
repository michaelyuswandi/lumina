import * as THREE from "three";
import { motionToFloat, parseShaderPreset, symbolToFloat } from "./shaderCatalog";
import { buildFragmentShader } from "./shaderGlsl";
import { emptyShaderTexture, getCachedEngineTexture, loadEngineTexture } from "./shaderTextures";

const thumbCache = new Map<string, string>();
let sharedRenderer: THREE.WebGLRenderer | null = null;
let sharedScene: THREE.Scene | null = null;
let sharedCam: THREE.OrthographicCamera | null = null;
let sharedGeo: THREE.PlaneGeometry | null = null;

function ensureRenderer() {
  if (sharedRenderer) return true;
  if (typeof document === "undefined") return false;
  try {
    sharedRenderer = new THREE.WebGLRenderer({ antialias: false, alpha: false, preserveDrawingBuffer: true, powerPreference: "low-power" });
    sharedRenderer.setSize(224, 126, false);
    sharedScene = new THREE.Scene();
    sharedCam = new THREE.OrthographicCamera(-1, 1, 1, -1, 0, 1);
    sharedGeo = new THREE.PlaneGeometry(2, 2);
    return true;
  } catch {
    return false;
  }
}

export function getCachedShaderThumb(preset: string): string | null {
  return thumbCache.get(preset) ?? null;
}

export function renderShaderThumbSync(preset: string): string | null {
  const hit = thumbCache.get(preset);
  if (hit) return hit;
  if (!ensureRenderer() || !sharedRenderer || !sharedScene || !sharedCam || !sharedGeo) return null;
  const c = parseShaderPreset(preset);
  const cachedTex = getCachedEngineTexture(c.engine, c.imageId);
  if (!cachedTex) {
    loadEngineTexture(c.engine, () => {
      thumbCache.delete(preset);
    }, c.imageId);
  }
  const mat = new THREE.ShaderMaterial({
    vertexShader: `varying vec2 vUv; void main() { vUv = uv; gl_Position = vec4(position.xy, 0.0, 1.0); }`,
    fragmentShader: buildFragmentShader(c.engine),
    uniforms: {
      uTime: { value: 2.6 },
      uRes: { value: new THREE.Vector2(224, 126) },
      uColor1: { value: new THREE.Color().setStyle(c.c1, THREE.LinearSRGBColorSpace) },
      uColor2: { value: new THREE.Color().setStyle(c.c2, THREE.LinearSRGBColorSpace) },
      uAccent: { value: new THREE.Color().setStyle(c.ac, THREE.LinearSRGBColorSpace) },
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
  const mesh = new THREE.Mesh(sharedGeo, mat);
  sharedScene.add(mesh);
  sharedRenderer.render(sharedScene, sharedCam);
  const dataUrl = sharedRenderer.domElement.toDataURL("image/jpeg", 0.82);
  sharedScene.remove(mesh);
  mat.dispose();
  if (thumbCache.size > 240) {
    const first = thumbCache.keys().next().value;
    if (first) thumbCache.delete(first);
  }
  thumbCache.set(preset, dataUrl);
  return dataUrl;
}
