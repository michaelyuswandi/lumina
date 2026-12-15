import * as THREE from "three";
import { motionToFloat, symbolToFloat, type ShaderConfig } from "./shaderCatalog";
import { buildFragmentShader } from "./shaderGlsl";
import { emptyShaderTexture, getCachedEngineTexture, loadEngineTexture } from "./shaderTextures";

export const SHADER_VERT = `
  varying vec2 vUv;
  void main() {
    vUv = uv;
    gl_Position = vec4(position.xy, 0.0, 1.0);
  }
`;

export function createShaderMaterial(
  c: ShaderConfig,
  accTime: number,
  w = 1280,
  h = 720,
  alpha = 1.0,
  onTexLoaded?: (mat: THREE.ShaderMaterial, tex: THREE.Texture) => void,
): THREE.ShaderMaterial {
  const cachedTex = getCachedEngineTexture(c.engine, c.imageId);
  const m = new THREE.ShaderMaterial({
    vertexShader: SHADER_VERT,
    fragmentShader: buildFragmentShader(c.engine),
    uniforms: {
      uTime: { value: accTime },
      uRes: { value: new THREE.Vector2(w, h) },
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
      uAlpha: { value: alpha },
    },
    transparent: true,
    depthTest: false,
    depthWrite: false,
  });
  if (!cachedTex && onTexLoaded) {
    loadEngineTexture(c.engine, (tex) => onTexLoaded(m, tex), c.imageId);
  }
  return m;
}

export function syncMaterialUniforms(mat: THREE.ShaderMaterial, c: ShaderConfig): void {
  (mat.uniforms.uColor1.value as THREE.Color).setStyle(c.c1, THREE.LinearSRGBColorSpace);
  (mat.uniforms.uColor2.value as THREE.Color).setStyle(c.c2, THREE.LinearSRGBColorSpace);
  (mat.uniforms.uAccent.value as THREE.Color).setStyle(c.ac, THREE.LinearSRGBColorSpace);
  mat.uniforms.uIntensity.value = c.intensity;
  mat.uniforms.uScale.value = c.scale;
  mat.uniforms.uAngle.value = (c.angle * Math.PI) / 180;
  mat.uniforms.uBrightness.value = c.brightness;
  mat.uniforms.uContrast.value = c.contrast;
  mat.uniforms.uSaturation.value = c.saturation;
  mat.uniforms.uVariant.value = c.variant;
  mat.uniforms.uSymbol.value = symbolToFloat(c.symbol);
  mat.uniforms.uMotion.value = motionToFloat(c.imageMotion);
}
