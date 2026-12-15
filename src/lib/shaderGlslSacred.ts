export const SACRED_ENGINE_BODY: Record<string, string> = {
  bethlehemStar: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 starPos = vec2(0.5 + sin(uAngle) * 0.16, 0.68);
    vec2 p = (vUv - starPos) * vec2(asp, 1.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, vUv.y));
    float d = length(p);
    float crossRay = exp(-abs(p.x) * (24.0 / uScale)) * exp(-abs(p.y) * 2.6)
                   + exp(-abs(p.y) * (28.0 / uScale)) * exp(-abs(p.x) * 3.2);
    float diagRay = (exp(-abs(p.x + p.y) * 26.0) + exp(-abs(p.x - p.y) * 26.0)) * exp(-d * 4.5) * 0.45;
    float core = exp(-d * (14.0 / uScale)) * (0.9 + 0.1 * sin(t * 1.4));
    float halo = exp(-d * 3.6) * (0.4 + 0.15 * sin(t * 0.8 - d * 10.0));
    float stars = pow(noise(vUv * 85.0 + vec2(0.0, t * 0.05)), 15.0) * 1.5;
    float snow = 0.0;
    for (int i = 0; i < 16; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 2.3, fi * 5.7);
      float sy = fract(hash(sd) - t * (0.04 + 0.03 * mod(fi, 3.0)));
      float sx = fract(hash(sd + 3.0) + sin(t * 0.6 + fi) * 0.03);
      snow += smoothstep(0.012, 0.002, length((vUv - vec2(sx, sy)) * vec2(asp, 1.0))) * 0.45;
    }
    col += uAccent * (core + crossRay * 0.85 + diagRay + halo * 0.65 + stars + snow) * uIntensity;
    if (uSymbol > 0.5) {
      float sym = evalSymbol((vUv - vec2(0.5, 0.24)) * vec2(asp, 1.0), uSymbol, uScale);
      col = mix(col, uColor1 * 0.25, sym * 0.85);
    }`,
  snowfall: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot(vUv - 0.5, uAngle * 0.15) * vec2(asp, 1.0);
    float mist = fbm(vec2(vUv.x * 2.4 + t * 0.08, vUv.y * 3.0)) * smoothstep(0.65, 0.0, vUv.y);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.9, 1.0 - vUv.y)) + uColor2 * mist * 0.45;
    for (int i = 0; i < 3; i++) {
      float fi = float(i), sc = (6.0 + fi * 4.5) * uScale;
      vec2 g = p * sc + vec2(sin(t * 0.35 + fi) * 0.4, t * (0.35 + fi * 0.18));
      vec2 id = floor(g), lv = fract(g) - 0.5;
      float rnd = hash(id + fi * 11.3);
      vec2 off = (vec2(hash(id + 1.7), hash(id + 4.9)) - 0.5) * 0.65;
      float r = mix(0.14, 0.06, fi / 2.0) * (0.7 + 0.5 * rnd);
      float flake = smoothstep(r, r * (uVariant > 0.5 ? 0.2 : 0.45), length(lv - off));
      col += mix(uAccent, vec3(1.0), 0.35) * flake * step(0.45, rnd) * (0.55 - fi * 0.12) * uIntensity;
    }`,
  candlelight: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = (vUv - vec2(0.5, 0.32)) * vec2(asp, 1.0);
    float sway = sin(t * 1.9) * 0.015 + sin(t * 3.7) * 0.007;
    vec2 fp = vec2(p.x - sway * smoothstep(0.0, 0.2, p.y + 0.1), p.y * 0.72);
    float d = length(fp);
    float flame = exp(-length(fp * vec2(2.6, 1.15) - vec2(0.0, 0.06)) * (12.0 / uScale));
    float aura = exp(-d * (3.2 / uScale)) * (0.65 + 0.15 * sin(t * 2.4));
    vec3 col = mix(uColor1, uColor2 * 0.75, smoothstep(0.95, 0.05, d));
    for (int i = 0; i < 10; i++) {
      float fi = float(i);
      vec2 bp = vec2(fract(hash(vec2(fi, 2.0)) + sin(t * 0.2 + fi) * 0.04) * asp,
                     fract(hash(vec2(fi, 7.0)) + t * 0.025));
      float bd = length(vUv * vec2(asp, 1.0) - bp);
      col += uAccent * smoothstep(0.08 * uScale, 0.01, bd) * 0.16 * uIntensity;
    }
    col += mix(uAccent, vec3(1.0, 0.95, 0.8), flame) * (flame * 1.1 + aura * 0.65) * uIntensity;`,
  stainedGlass: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot(vUv - 0.5, uAngle) * vec2(asp, 1.0) * (3.2 * uScale);
    vec2 id = floor(p), f = fract(p);
    float md = 8.0, md2 = 8.0;
    vec2 cellId = id;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
      vec2 nb = vec2(float(x), float(y));
      vec2 pt = 0.5 + 0.36 * sin(t * 0.35 + 6.2831 * vec2(hash(id + nb), hash(id + nb + 5.3)));
      float d = length(nb + pt - f);
      if (d < md) { md2 = md; md = d; cellId = id + nb; }
      else if (d < md2) { md2 = d; }
    }
    float lead = smoothstep(0.025, 0.08, md2 - md);
    float tintRnd = hash(cellId + 9.1);
    float shimmer = 0.65 + 0.35 * sin(t * 0.6 + tintRnd * 6.28);
    vec3 glass = mix(mix(uColor1, uColor2, tintRnd), uAccent, pow(tintRnd, 2.0) * shimmer);
    float beam = exp(-abs(vUv.x - 0.5 + (vUv.y - 0.5) * 0.35 + sin(t * 0.25) * 0.12) * 3.5);
    vec3 col = glass * lead * (0.75 + 0.55 * beam * uIntensity);`,
  livingWater: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot(vUv - 0.5, uAngle) * vec2(asp, 1.0);
    float w1 = sin(p.x * 8.0 * uScale + t * 0.85 + fbm(p * 3.0 + t * 0.18) * 3.5);
    float w2 = cos(p.y * 12.0 * uScale - t * 0.65 + p.x * 3.0);
    float wave = (w1 * 0.5 + w2 * 0.5) * 0.5 + 0.5;
    float glint = pow(wave, 3.5) * smoothstep(0.95, 0.1, length(p * vec2(0.7, 1.1)));
    vec3 col = mix(uColor1, uColor2, smoothstep(-0.5, 0.5, p.y) * 0.7 + wave * 0.25)
             + uAccent * (glint * 0.75 + wave * 0.16) * uIntensity;`,
};
