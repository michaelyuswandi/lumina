import * as THREE from "three";
import { parseShaderPreset } from "./shaderCatalog";
import { createShaderMaterial } from "./shaderUniforms";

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
    sharedRenderer.setClearColor(0x000000, 1);
    sharedRenderer.setSize(320, 180, false);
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

export function renderShaderThumbSync(
  preset: string,
  onTexRefresh?: (preset: string, dataUrl: string) => void,
): string | null {
  const hit = thumbCache.get(preset);
  if (hit) return hit;
  if (!ensureRenderer() || !sharedRenderer || !sharedScene || !sharedCam || !sharedGeo) return null;
  const c = parseShaderPreset(preset);
  const mat = createShaderMaterial(c, 2.6, 320, 180, 1.0, () => {
    thumbCache.delete(preset);
    const refreshed = renderShaderThumbSync(preset);
    if (refreshed) onTexRefresh?.(preset, refreshed);
  });
  mat.transparent = false;
  const mesh = new THREE.Mesh(sharedGeo, mat);
  sharedScene.add(mesh);
  sharedRenderer.render(sharedScene, sharedCam);
  const dataUrl = sharedRenderer.domElement.toDataURL("image/jpeg", 0.86);
  sharedScene.remove(mesh);
  mat.dispose();
  if (thumbCache.size > 240) {
    const first = thumbCache.keys().next().value;
    if (first) thumbCache.delete(first);
  }
  thumbCache.set(preset, dataUrl);
  return dataUrl;
}
