import * as THREE from "three";
import { mediaUrl } from "./ipc";
import type { ShaderEngineId } from "./shaderCatalog";

export const ENGINE_ARTWORK_URL: Partial<Record<ShaderEngineId, string>> = {
  nativityManger: "/bg/nativity-manger.jpg",
};

const EMPTY_TEX = new THREE.DataTexture(new Uint8Array([0, 0, 0, 255]), 1, 1);
EMPTY_TEX.needsUpdate = true;

const texCache = new Map<string, THREE.Texture>();
const failedUrls = new Set<string>();
const loader = new THREE.TextureLoader();
loader.setCrossOrigin("anonymous");

export function emptyShaderTexture(): THREE.Texture {
  return EMPTY_TEX;
}

function resolveUrl(engine: ShaderEngineId, imageId?: string): string | null {
  if (engine === "livingImage" && imageId) {
    return imageId.startsWith("/bg/") ? imageId : mediaUrl(imageId);
  }
  return ENGINE_ARTWORK_URL[engine] ?? null;
}

export function getCachedEngineTexture(engine: ShaderEngineId, imageId?: string): THREE.Texture | null {
  const url = resolveUrl(engine, imageId);
  return url ? (texCache.get(url) ?? null) : null;
}

export function loadEngineTexture(
  engine: ShaderEngineId,
  onLoad: (tex: THREE.Texture) => void,
  imageId?: string,
): void {
  const url = resolveUrl(engine, imageId);
  if (!url) return;
  const cached = texCache.get(url);
  if (cached) {
    onLoad(cached);
    return;
  }
  if (failedUrls.has(url)) return;
  loader.load(
    url,
    (tex) => {
      tex.minFilter = THREE.LinearFilter;
      tex.magFilter = THREE.LinearFilter;
      tex.wrapS = THREE.ClampToEdgeWrapping;
      tex.wrapT = THREE.ClampToEdgeWrapping;
      tex.needsUpdate = true;
      texCache.set(url, tex);
      onLoad(tex);
    },
    undefined,
    () => {
      failedUrls.add(url);
    },
  );
}
