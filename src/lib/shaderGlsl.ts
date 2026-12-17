import type { ShaderEngineId } from "./shaderCatalog";
import { ART_DECO_ENGINE_BODY } from "./shaderGlslArtDeco";
import { CHRISTMAS_ENGINE_BODY, CHRISTMAS_HELPERS_GLSL } from "./shaderGlslChristmas";
import { FESTIVE_ENGINE_BODY } from "./shaderGlslFestive";
import { EXTRA_ENGINE_BODY } from "./shaderGlslExtra";
import { SACRED_ENGINE_BODY } from "./shaderGlslSacred";
import { WORSHIP_ENGINE_BODY } from "./shaderGlslWorship";

const COMMON_GLSL = `
precision highp float;
uniform float uTime;
uniform vec2 uRes;
uniform vec3 uColor1;
uniform vec3 uColor2;
uniform vec3 uAccent;
uniform float uIntensity;
uniform float uScale;
uniform float uAngle;
uniform float uBrightness;
uniform float uContrast;
uniform float uSaturation;
uniform float uVariant;
uniform float uSymbol;
uniform sampler2D uTex;
uniform float uHasTex;
uniform float uBeat;
uniform float uAudio;
uniform float uMotion;
uniform float uAlpha;
varying vec2 vUv;

float hash(vec2 p) {
  return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453123);
}
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), f.x),
             mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), f.x), f.y);
}
float fbm(vec2 p) {
  float v = 0.0, a = 0.5;
  for (int i = 0; i < 4; i++) { v += a * noise(p); p *= 2.03; a *= 0.5; }
  return v;
}
vec2 rot(vec2 p, float a) {
  float c = cos(a), s = sin(a);
  return mat2(c, -s, s, c) * p;
}
float hexDist(vec2 p) {
  p = abs(p);
  return max(dot(p, normalize(vec2(1.0, 1.73205))), p.x);
}
float sdBox(vec2 p, vec2 b) {
  vec2 d = abs(p) - b;
  return length(max(d, 0.0)) + min(max(d.x, d.y), 0.0);
}
float drawCross(vec2 p, float s) {
  float v = sdBox(p - vec2(0.0, 0.09 * s), vec2(0.011 * s, 0.13 * s));
  float h = sdBox(p - vec2(0.0, 0.145 * s), vec2(0.065 * s, 0.011 * s));
  return smoothstep(0.004, -0.002, min(v, h));
}
float evalSymbol(vec2 p, float sym, float s) {
  if (sym < 0.5) return 0.0;
  if (sym < 1.5) return drawCross(p, s);
  if (sym < 2.5) {
    float c1 = drawCross(p, s);
    float c2 = drawCross(p - vec2(-0.11 * s, -0.02 * s), s * 0.72);
    float c3 = drawCross(p - vec2(0.11 * s, -0.02 * s), s * 0.72);
    return max(c1, max(c2, c3));
  }
  if (sym < 3.5) return smoothstep(0.01, -0.003, length(p * vec2(1.0, 0.7)) - 0.11 * s);
  if (sym < 4.5) {
    vec2 sp = p - vec2(0.0, 0.11 * s);
    float r1 = exp(-abs(sp.x) * (42.0 / s)) * exp(-abs(sp.y) * 10.0);
    float r2 = exp(-abs(sp.y) * (42.0 / s)) * exp(-abs(sp.x) * 10.0);
    return smoothstep(0.35, 0.75, r1 + r2 + exp(-length(sp) * (24.0 / s)));
  }
  if (sym < 5.5) {
    vec2 dp = p - vec2(0.0, 0.08 * s);
    float body = smoothstep(0.03 * s, 0.01 * s, length(dp * vec2(0.7, 1.3)));
    float wL = smoothstep(0.025 * s, 0.005 * s, length((dp - vec2(-0.07 * s, 0.05 * s)) * vec2(0.8, 1.8)));
    float wR = smoothstep(0.025 * s, 0.005 * s, length((dp - vec2(0.07 * s, 0.05 * s)) * vec2(0.8, 1.8)));
    return max(body, max(wL, wR));
  }
  vec2 cp = p - vec2(0.0, 0.08 * s);
  float ring = smoothstep(0.014 * s, 0.004 * s, abs(length(cp * vec2(0.85, 1.35)) - 0.09 * s));
  float thorns = smoothstep(0.012 * s, 0.004 * s, abs(sin(atan(cp.y, cp.x) * 7.0)) * 0.025 * s + abs(length(cp * vec2(0.85, 1.35)) - 0.095 * s) - 0.015 * s);
  return max(ring, thorns);
}
float crispStars(vec2 uv, float asp, float t, float sc, float drift) {
  float outS = 0.0; vec2 p = vec2(uv.x * asp, uv.y);
  for (int i = 0; i < 2; i++) {
    float fi = float(i);
    vec2 g = p * (sc * (1.0 + fi * 0.72)) + vec2(t * drift * (0.55 + fi * 0.35), -t * drift * (0.28 + fi * 0.22) + fi * 17.3);
    vec2 id = floor(g), lv = fract(g) - 0.5, off = (vec2(hash(id + 2.3), hash(id + 6.7)) - 0.5) * 0.68;
    float r = hash(id + fi * 19.7), d = length(lv - off), tw = 0.42 + 0.58 * sin(t * (1.3 + r * 2.8) + r * 21.0);
    outS += (smoothstep(0.09, 0.014, d) * 0.85 + exp(-d * 26.0) * 0.55) * step(0.68, r) * tw * (1.0 - fi * 0.28);
  }
  return outS;
}
float crispDust(vec2 uv, float asp, float t, float sc, float spd) {
  float outD = 0.0; vec2 p = vec2(uv.x * asp, uv.y);
  for (int i = 0; i < 2; i++) {
    float fi = float(i);
    vec2 g = p * (sc * (1.0 + fi * 0.65)) + vec2(sin(t * 0.35 + fi * 2.1) * 0.35, -t * spd * (0.7 + fi * 0.45) + fi * 11.3);
    vec2 id = floor(g), lv = fract(g) - 0.5, off = (vec2(hash(id + 3.1), hash(id + 8.9)) - 0.5) * 0.62;
    float r = hash(id + fi * 23.1), d = length(lv - off), tw = 0.45 + 0.55 * sin(t * (1.5 + r * 2.6) + r * 19.0);
    outD += (smoothstep(0.11, 0.016, d) * 0.75 + exp(-d * 22.0) * 0.45) * step(0.64, r) * tw * (0.9 - fi * 0.25);
  }
  return outD;
}
`;

const CORE_ENGINE_BODY: Record<string, string> = {
  bokeh: `
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 1.0, uvR.y));
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = vec2(uvR.x * asp, uvR.y);
    for (int i = 0; i < 18; i++) {
      float fi = float(i), layer = mod(fi, 3.0);
      vec2 sd = vec2(fi * 1.37, fi * 2.91);
      vec2 pos = vec2(fract(hash(sd) + t * (0.045 + 0.035 * layer)) * asp,
                      fract(hash(sd + 7.0) + sin(t * 0.55 + fi) * 0.08 + t * 0.028));
      float r = (0.045 + 0.04 * layer + 0.03 * hash(sd + 11.0)) * uScale;
      vec2 dv = p - pos;
      float d = uVariant > 1.5 ? hexDist(dv) : length(dv);
      float soft = uVariant > 0.5 && uVariant < 1.5 ? 0.65 : 0.22;
      float orb = smoothstep(r, r * soft, d) + smoothstep(r * 1.5, r * 0.1, d) * 0.22;
      col += mix(uAccent, uColor2 * 2.1, hash(sd + 17.0)) * orb * (0.14 + 0.08 * layer) * uIntensity;
    }`,
  rays: `
    vec2 src = vec2(0.5 + sin(uAngle) * 0.45, 0.5 + cos(uAngle) * 0.68);
    vec2 p = vUv - src;
    float ang = atan(p.y, p.x);
    float r1 = sin(ang * (12.0 * uScale) + t * 0.9) * 0.5 + 0.5;
    float r2 = sin(ang * (23.0 * uScale) - t * 0.65) * 0.5 + 0.5;
    float beam = pow(r1 * 0.55 + r2 * 0.45, uVariant > 0.5 ? 1.7 : 2.3) * smoothstep(1.65, 0.05, length(p));
    float dust = smoothstep(0.72, 0.96, noise(vUv * 18.0 + vec2(t * 0.35, -t * 0.42))) * beam;
    vec3 col = mix(uColor1, uColor2, 1.0 - vUv.y) + uAccent * (beam * 0.68 + dust * 0.55) * uIntensity;`,
  clouds: `
    vec2 q = rot(vUv - 0.5, uAngle) * uScale;
    float w1 = fbm(q * 2.2 + vec2(t * 0.12, t * 0.05));
    float w2 = fbm(q * 3.6 + w1 * (1.2 + uVariant * 0.4) - vec2(t * 0.14, -t * 0.06));
    float c = smoothstep(0.24, 0.88, w1 * 0.45 + w2 * 0.55);
    vec3 col = mix(mix(uColor1, uColor2, vUv.y), uAccent, pow(c, 1.4) * 0.68 * uIntensity);`,
  fluted: `
    vec2 p = rot(vUv - 0.5, uAngle) + 0.5;
    float ribs = (uVariant > 1.5 ? 64.0 : uVariant > 0.5 ? 24.0 : 40.0) * uScale;
    float rib = sin(p.x * ribs + sin(p.y * 3.2 + t * 0.95)) * 0.5 + 0.5;
    float w = fbm(vec2(p.x * 2.2 + t * 0.2, p.y * 2.4 - t * 0.12) * uScale);
    vec3 col = mix(uColor1, uColor2, w) + uAccent * (pow(rib, 4.0) * 0.42 + w * 0.18) * uIntensity;`,
  nebula: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot(vUv - 0.5, uAngle) * 2.3 * uScale;
    float w = fbm(p + vec2(sin(t * 0.28), cos(t * 0.22)) * 0.55);
    float n1 = fbm(p * 1.4 + w * (1.1 + uVariant * 0.35));
    float n2 = fbm(p * 2.2 - vec2(t * 0.16, t * 0.1) + n1);
    float stars = crispStars(vUv, asp, t, 14.0 * uScale, 0.08) * 0.95;
    vec3 col = uColor1 + uColor2 * smoothstep(0.2, 0.85, n1) * 1.1 * uIntensity
             + uAccent * (smoothstep(0.38, 0.9, n2) * 0.78 + stars) * uIntensity;`,
  gold: `
    vec2 p = rot(vUv - 0.5, uAngle) * uScale;
    float w = fbm(p * 2.8 + vec2(t * 0.14, -t * 0.1));
    float w2 = fbm(p * 4.5 + w * (1.5 + uVariant * 0.4));
    float sh = smoothstep(0.32, 0.82, sin(p.x * 6.0 + w2 * 6.5 + t * 0.85) * 0.5 + 0.5);
    vec3 col = mix(uColor1, uColor2, w) + uAccent * (pow(sh, 1.5) * 0.72) * uIntensity;`,
  aurora: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2 * 0.55, vUv.y);
    col += mix(uAccent, vec3(1.0), 0.4) * crispStars(vUv, asp, t, 15.0 * uScale, 0.06) * 0.65;
    vec2 p = rot(vUv - 0.5, uAngle * 0.35) + 0.5;
    float band = 0.0;
    for (int i = 0; i < 4; i++) {
      float fi = float(i);
      float x = p.x * (2.4 + fi * 0.8) * uScale + t * (0.28 + fi * 0.08);
      float yc = 0.42 + (0.16 + uVariant * 0.04) * sin(x + fbm(vec2(x * 0.55, t * 0.24)) * 2.0);
      band += exp(-abs(p.y - yc) * (7.5 - fi)) * (0.48 - fi * 0.07);
    }
    col += mix(uColor2 * 1.5, uAccent, smoothstep(0.2, 0.85, p.y)) * band * uIntensity;`,
  embers: `
    vec3 col = mix(uColor1, uColor2, pow(max(1.0 - uvR.y, 0.0), 1.5));
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = vec2(uvR.x * asp, uvR.y);
    for (int i = 0; i < 24; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 3.1, fi * 1.7);
      float py = fract(hash(sd) + (uVariant > 0.5 ? -1.0 : 1.0) * t * (0.045 + 0.055 * hash(sd + 2.0)));
      float px = fract(hash(sd + 5.0) + sin(t * 0.75 + fi * 2.0) * 0.06) * asp;
      float r = (0.008 + 0.018 * hash(sd + 9.0)) * uScale;
      col += uAccent * exp(-length(p - vec2(px, py)) / max(r, 0.003)) * 0.52 * uIntensity;
    }`,
  starfield: `
    vec3 col = mix(uColor1, uColor2, uvR.y * 0.75);
    vec2 p = rot(vUv - 0.5, uAngle) * vec2(uRes.x / max(uRes.y, 1.0), 1.0);
    for (int i = 0; i < 3; i++) {
      float fi = float(i), depth = fract(fi * 0.33 + t * 0.08), z = mix(3.5, 0.35, depth);
      vec2 g = p * z * 8.0 * uScale + vec2(fi * 13.7, uVariant > 0.5 ? -t * 0.25 : 0.0);
      vec2 id = floor(g), lv = fract(g) - 0.5;
      float rnd = hash(id);
      vec2 off = vec2(hash(id + 1.3), hash(id + 4.7)) - 0.5;
      float tw = 0.6 + 0.4 * sin(t * (1.4 + rnd * 2.5) + rnd * 15.0);
      col += uAccent * smoothstep(0.14, 0.01, length(lv - off * 0.6)) * step(0.55, rnd) * tw * depth * 0.95 * uIntensity;
    }`,
  ripples: `
    vec2 p = rot(vUv - 0.5, uAngle) * vec2(uRes.x / max(uRes.y, 1.0), 1.0) * 3.5 * uScale;
    vec2 id = floor(p), f = fract(p);
    float md = 1.0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
      vec2 nb = vec2(float(x), float(y));
      vec2 pt = 0.5 + 0.4 * sin(t * 0.7 + 6.2831 * vec2(hash(id + nb), hash(id + nb + 7.1)));
      md = min(md, length(nb + pt - f));
    }
    vec3 col = mix(uColor1, uColor2, 0.45 + 0.35 * vUv.y) + uAccent * pow(uVariant > 0.5 ? 1.0 - md : md, 2.6) * 0.75 * uIntensity;`,
  prism: `
    vec2 p = rot(vUv - 0.5, uAngle);
    float w = fbm(p * 3.0 + vec2(t * 0.09, -t * 0.06));
    float band = sin(p.x * (9.0 + uVariant * 4.0) * uScale + t * 0.42 + w * 2.8);
    vec3 spec = 0.5 + 0.5 * cos(vec3(0.0, 2.1, 4.2) + band * 2.2 + t * 0.3);
    vec3 col = mix(uColor1, uColor2, smoothstep(-0.5, 0.5, p.y)) + mix(uAccent, spec, 0.5) * pow(abs(band), 2.0) * 0.48 * uIntensity;`,
  marble: `
    vec2 p = rot(vUv - 0.5, uAngle) * 2.6 * uScale;
    float q = fbm(p + vec2(t * 0.12, -t * 0.09));
    float r = fbm(p + (2.0 + uVariant * 0.7) * vec2(q, fbm(p + vec2(1.7, 9.2) - t * 0.12)));
    float vein = pow(smoothstep(0.35, 0.85, sin(p.x * 3.2 + r * 6.5) * 0.5 + 0.5), 1.6);
    vec3 col = mix(uColor1, uColor2, r) + uAccent * vein * 0.52 * uIntensity;`,
  ribbon: `
    vec2 p = rot(vUv - 0.5, uAngle) + 0.5;
    vec3 col = mix(uColor1, uColor2 * 0.75, p.y);
    for (int i = 0; i < 5; i++) {
      float fi = float(i);
      float y = 0.22 + fi * 0.14 + 0.14 * sin(p.x * (2.8 + uVariant * 0.8) * uScale + t * (0.35 + fi * 0.1) + fi * 1.2);
      col += mix(uColor2 * 1.4, uAccent, fi / 4.0) * exp(-abs(p.y - y) * 16.0) * 0.38 * uIntensity;
    }`,
  topo: `
    vec2 p = rot(vUv - 0.5, uAngle) * 3.2 * uScale;
    float n = fbm(p + vec2(t * 0.11, t * 0.06));
    float line = abs(fract(n * (8.0 + uVariant * 4.0)) - 0.5);
    vec3 col = mix(uColor1, uColor2, n) + uAccent * smoothstep(0.09, 0.015, line) * 0.62 * uIntensity;`,
  hex: `
    vec2 p = rot(vUv - 0.5, uAngle) * vec2(uRes.x / max(uRes.y, 1.0), 1.0) * (7.0 * uScale);
    vec2 r = vec2(1.0, 1.732), h = r * 0.5;
    vec2 a = mod(p, r) - h, b = mod(p - h, r) - h;
    vec2 gv = dot(a, a) < dot(b, b) ? a : b;
    float pulse = 0.5 + 0.5 * sin(t * (0.85 + uVariant * 0.3) + hash(floor(p - gv)) * 6.28);
    vec3 col = mix(uColor1, uColor2, pulse * 0.7) + uAccent * smoothstep(0.42, 0.49, hexDist(gv)) * (0.35 + 0.55 * pulse + uBeat * 0.65) * uIntensity;`,
  bars: `
    vec2 p = rot(vUv - 0.5, uAngle);
    float b1 = sin(p.x * (14.0 + uVariant * 6.0) * uScale - t * 0.6) * 0.5 + 0.5;
    float b2 = sin(p.x * 6.0 * uScale + t * 0.32) * 0.5 + 0.5;
    vec3 col = mix(uColor1, uColor2, vUv.y) + uAccent * (pow(b1, 3.0) * 0.65 + pow(b2, 2.0) * 0.35) * (0.58 + uBeat * 0.55) * uIntensity;`,
  dots: `
    vec2 p = rot(vUv - 0.5, uAngle) * vec2(22.0, 12.0) * uScale;
    vec2 id = floor(p), gv = fract(p) - 0.5;
    float w = 0.5 + 0.5 * sin(id.x * (0.35 + uVariant * 0.15) + id.y * 0.4 - t * 1.05);
    vec3 col = mix(uColor1, uColor2, vUv.y * 0.85) + uAccent * smoothstep(0.16 + 0.18 * w + uBeat * 0.08, 0.04, length(gv)) * (0.3 + 0.6 * w + uBeat * 0.45) * uIntensity;`,
  grid: `
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.65, vUv.y));
    float hor = 0.54 + sin(uAngle) * 0.08;
    if (vUv.y < hor) {
      float z = 0.35 / max(hor - vUv.y, 0.015);
      vec2 f = abs(fract(vec2((vUv.x - 0.5) * z * uScale, z * 0.6 + t * 0.7)) - 0.5);
      col += uAccent * smoothstep(0.065, 0.01, min(f.x, f.y)) * smoothstep(hor, 0.05, vUv.y) * (0.75 + uBeat * 0.55) * uIntensity;
    } else { col += uAccent * exp(-(vUv.y - hor) * 12.0) * (0.45 + uBeat * 0.4) * uIntensity; }`,
  eclipse: `
    vec2 p = rot(vUv - 0.5, uAngle) * vec2(uRes.x / max(uRes.y, 1.0), 1.0);
    float d = length(p), rad = 0.27 * uScale;
    float ring = exp(-abs(d - rad) * 18.0) * (0.9 + 0.1 * sin(t * 1.1));
    float flare = exp(-abs(p.y) * 28.0) * exp(-abs(p.x) * 2.2);
    float corona = exp(-abs(d - rad) * 4.5) * (0.65 + 0.35 * fbm(vec2(atan(p.y, p.x) * 3.0, t * 0.65)));
    float tot = ring * 0.85 + corona * 0.45 + (uVariant > 0.5 ? flare * 0.9 : 0.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.95, 0.15, d)) + uAccent * tot * uIntensity;
    col = mix(col, uColor1 * 0.25, evalSymbol(p + vec2(0.0, 0.09 * uScale), uSymbol, uScale));`,
  ambient: `
    vec2 p = rot(vUv - 0.5, uAngle);
    float breath = 0.5 + 0.5 * sin(t * 0.9);
    float grad = smoothstep(-0.65, 0.65, p.y + sin(p.x * 2.2 + t * 0.45) * 0.18);
    float glow = smoothstep(0.9, 0.05, length(vUv - vec2(0.5 + sin(t * 0.45) * 0.15, 0.45)));
    vec3 col = mix(uColor1, uColor2, grad) + uAccent * glow * (0.24 + 0.18 * breath) * uIntensity;`,
};

export function buildFragmentShader(engine: ShaderEngineId): string {
  const body = FESTIVE_ENGINE_BODY[engine] ?? WORSHIP_ENGINE_BODY[engine] ?? ART_DECO_ENGINE_BODY[engine] ?? CHRISTMAS_ENGINE_BODY[engine] ?? SACRED_ENGINE_BODY[engine] ?? EXTRA_ENGINE_BODY[engine] ?? CORE_ENGINE_BODY[engine] ?? CORE_ENGINE_BODY.bokeh;
  return `${COMMON_GLSL}
${CHRISTMAS_HELPERS_GLSL}
void main() {
  float t = uTime;
  vec2 uvR = rot(vUv - 0.5, uAngle) + 0.5;
  ${body}
  col *= uBrightness;
  col = (col - 0.5) * uContrast + 0.5;
  float luma = dot(col, vec3(0.2126, 0.7152, 0.0722));
  col = mix(vec3(luma), col, uSaturation);
  col += (hash(vUv * uRes + fract(t)) - 0.5) * (1.0 / 255.0);
  gl_FragColor = vec4(clamp(col, 0.0, 1.0), clamp(uAlpha, 0.0, 1.0));
}`;
}
