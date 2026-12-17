export const EXTRA_ENGINE_BODY: Record<string, string> = {
  paintedHill: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = (vUv - vec2(0.5, 0.34)) * vec2(asp, 1.0);
    vec3 sky = mix(uColor2, uColor1, smoothstep(0.05, 0.92, vUv.y));
    float dSun = length(p);
    float ring = floor(dSun * (8.0 * uScale)) / (8.0 * uScale);
    float sunDisc = smoothstep(0.24, 0.23, dSun);
    float halo = smoothstep(0.75, 0.1, ring) * (0.42 + 0.18 * sin(dSun * 22.0 - t * 1.1));
    vec3 col = sky + uAccent * (sunDisc * 0.85 + halo * 0.65) * uIntensity;
    float cld1 = fbm(vec2(vUv.x * 2.5 + t * 0.12, vUv.y * 5.0 + sin(t * 0.25) * 0.15));
    float cldMask = smoothstep(0.45, 0.72, cld1) * smoothstep(0.25, 0.65, vUv.y) * smoothstep(0.95, 0.55, vUv.y);
    col = mix(col, mix(uColor2, uAccent, 0.45), cldMask * 0.45);
    float hillY = 0.26 + 0.065 * cos((vUv.x - 0.5) * 3.1) + 0.008 * fbm(vec2(vUv.x * 12.0, 1.0));
    float hill = smoothstep(hillY + 0.006, hillY - 0.004, vUv.y);
    float sym = evalSymbol((vUv - vec2(0.5, hillY + 0.04)) * vec2(asp, 1.0), uSymbol, uScale);
    col = mix(col, uColor1 * 0.35, max(hill, sym));`,
  doorway: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = (vUv - vec2(0.5, 0.54)) * vec2(asp, 1.0);
    float dw = 0.14 * uScale, dh = 0.34 * uScale;
    float box = sdBox(p, vec2(dw, dh));
    float portal = (uSymbol > 2.5 && uSymbol < 3.5) ? smoothstep(0.015, -0.01, length(p * vec2(1.0, 0.55)) - 0.17 * uScale) : smoothstep(0.01, -0.005, box);
    float glow = exp(-max(box, 0.0) * (7.0 - uVariant * 1.5)) * 0.75;
    float floorMask = smoothstep(0.22, 0.18, vUv.y);
    float refl = exp(-abs(vUv.x - 0.5) * 9.0) * floorMask * (0.45 + 0.18 * sin(vUv.y * 40.0 - t * 1.4));
    vec3 col = mix(uColor1, uColor2 * 0.7, glow * 0.5) + uAccent * (portal * 1.25 + glow * 0.55 + refl * 0.5) * uIntensity;
    if (uSymbol > 0.5 && (uSymbol < 2.5 || uSymbol > 3.5)) {
      col = mix(col, uColor1 * 0.25, evalSymbol(p + vec2(0.0, 0.08 * uScale), uSymbol, uScale));
    }`,
  shatteredSun: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot((vUv - 0.5) * vec2(asp, 1.0), uAngle);
    float d = length(p), ang = atan(p.y, p.x);
    float streak = fbm(vec2(ang * 14.0, d * 4.0 - t * 0.65));
    float disc = smoothstep(0.32 * uScale, 0.12 * uScale, d + (streak - 0.5) * 0.22);
    float rays = smoothstep(0.45, 0.85, noise(vec2(p.x * 16.0 + p.y * 8.0, t * 0.55))) * smoothstep(0.9, 0.15, d);
    vec3 col = mix(uColor1, uColor2, 1.0 - vUv.y) + uAccent * (disc * 0.95 + rays * 0.45) * uIntensity;
    if (uSymbol > 0.5) {
      col = mix(col, uColor1 * 0.25, evalSymbol((vUv - 0.5) * vec2(asp, 1.0) + vec2(0.0, 0.08 * uScale), uSymbol, uScale));
    }`,
  columns: `
    vec2 p = rot(vUv - 0.5, uAngle) + 0.5;
    float nCols = (8.0 + uVariant * 4.0) * uScale;
    float wave = sin(p.x * nCols * 3.14159 + sin(t * 0.85 + p.x * 4.0) * 0.45) * 0.5 + 0.5;
    float colGlow = pow(wave, 3.2) * (0.7 + 0.3 * sin(p.x * 12.0 - t * 1.1));
    float vFade = smoothstep(0.0, 0.35, p.y) * smoothstep(1.0, 0.25, p.y);
    vec3 col = mix(uColor1, uColor2, vFade * 0.6) + uAccent * colGlow * (0.55 + 0.45 * vFade) * uIntensity;`,
  lightRings: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = (vUv - 0.5) * vec2(asp, 1.0);
    float d = length(p), a = atan(p.y, p.x);
    vec3 col = mix(uColor1, uColor2 * 0.65, smoothstep(0.85, 0.1, d));
    for (int i = 0; i < 6; i++) {
      float fi = float(i);
      float r = (0.14 + fi * 0.065) * uScale;
      float spd = (0.4 + 0.25 * hash(vec2(fi, 1.0))) * (mod(fi, 2.0) < 0.5 ? 1.0 : -1.0);
      float arc = uVariant > 0.5 ? (0.65 + 0.35 * sin(a * (3.0 + mod(fi, 2.0)) + t * spd + fi)) : smoothstep(-0.2, 0.7, sin(a * (2.0 + mod(fi, 3.0)) + t * spd + fi));
      float ring = exp(-abs(d - r) * (38.0 - fi * 3.0)) * arc;
      vec3 tint = mix(uAccent, uColor2 * 1.9, mod(fi, 2.0));
      col += tint * ring * (0.75 + uBeat * 0.65) * uIntensity;
    }`,
  neonFrames: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot((vUv - 0.5) * vec2(asp, 1.0), uAngle * 0.25);
    vec3 col = mix(uColor1, uColor2 * 0.45, smoothstep(0.9, 0.1, length(p)));
    for (int i = 0; i < 5; i++) {
      float fi = float(i);
      float z = fract(fi * 0.2 + t * 0.18);
      float sc = mix(0.08, 0.75, z) * uScale;
      float b = abs(sdBox(p, vec2(sc * 0.75, sc)));
      float line = exp(-b * 55.0) * smoothstep(0.0, 0.2, z) * smoothstep(1.0, 0.7, z);
      col += mix(uColor2 * 2.0, uAccent, mod(fi, 2.0)) * line * 0.85 * uIntensity;
    }`,
  iridescence: `
    vec2 p = rot(vUv - 0.5, uAngle) * 2.4 * uScale;
    float w = fbm(p + vec2(t * 0.18, -t * 0.12));
    float ph = p.y * 4.5 + w * 5.0 + t * 0.85;
    vec3 holo = 0.5 + 0.5 * cos(vec3(0.0, 2.09, 4.18) + ph + uVariant);
    vec3 col = mix(uColor1, uColor2, 0.5 + 0.5 * sin(w * 4.0)) + mix(uAccent, holo, 0.65) * 0.48 * uIntensity;`,
  floodlights: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 g = rot(vUv - 0.5, uAngle) * vec2(asp, 1.0) * ((uVariant > 0.5 ? 7.0 : 5.0) * uScale) + 0.5;
    vec2 id = floor(g), lv = fract(g) - 0.5;
    float pulse = 0.55 + 0.45 * sin(t * (0.9 + hash(id) * 1.2) + hash(id + 3.1) * 6.28);
    float d = length(lv);
    float bulb = smoothstep(0.24, 0.04, d) + exp(-d * 5.5) * 0.45;
    vec3 col = mix(uColor1, uColor2, vUv.y) + uAccent * bulb * (pulse + uBeat * 0.75) * 0.85 * uIntensity;`,
  goldSparkle: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot(vUv - 0.5, uAngle) + 0.5;
    float flow = fbm(p * vec2(2.6, 3.2) * uScale + vec2(t * 0.16, -t * 0.1));
    float ribbon = exp(-abs(sin(p.y * 6.0 + flow * 6.5 + t * 0.75)) * 5.5);
    float dust = crispDust(vUv, asp, t, 12.0 * uScale, 0.22);
    vec3 col = mix(uColor1, uColor2, flow) + uAccent * (ribbon * 0.55 + dust * (0.45 + ribbon * 0.85)) * uIntensity;`,
  filmGrain: `
    vec3 col = mix(uColor1, uColor2, smoothstep(0.95, 0.1, length(vUv - 0.5)));
    float gr = (hash(vUv * uRes + fract(t * 17.0)) - 0.5) * 0.14;
    float speck = step(0.996, noise(vUv * 26.0 + floor(t * 12.0) * 7.3)) * 0.45;
    float scratch = smoothstep(0.0025, 0.0, abs(vUv.x - hash(vec2(floor(t * 6.0), 3.0)))) * step(0.6, sin(t * 3.0)) * 0.25;
    col += uAccent * (speck + scratch) * uIntensity + gr;`,
  lightWall: `
    vec2 p = rot(vUv - 0.5, uAngle) + 0.5;
    vec2 gridDims = uVariant > 1.5 ? vec2(6.0, 4.0) : vec2(5.0, 4.0);
    vec2 g = p * gridDims * uScale;
    vec2 id = floor(g), lv = fract(g) - 0.5;
    float ph = hash(id + 1.3) * 6.2831;
    float spd = 0.55 + 0.75 * hash(id + 4.7);
    float rawWave = (uVariant > 0.5 && uVariant < 1.5)
      ? sin(t * 1.1 - id.x * 0.65 - id.y * 0.45)
      : sin(t * spd + ph);
    float lit = pow(0.5 + 0.5 * rawWave, 2.8);
    float beatBoost = uBeat * (0.55 + 0.45 * hash(id + 6.1));
    float effLit = clamp(lit * (0.85 + 0.4 * uAudio) + beatBoost, 0.0, 1.35);
    float hueShift = 0.5 + 0.5 * sin(t * 0.45 + hash(id + 9.2) * 6.2831 + uBeat * 1.2);
    float panelBox = sdBox(lv, vec2(0.455, 0.435));
    float innerMask = smoothstep(0.012, -0.012, panelBox);
    float edgeGlow = exp(-abs(panelBox) * 28.0) * 0.45;
    float centerSoft = exp(-length(lv * vec2(0.85, 1.1)) * 1.35);
    vec3 baseTile = mix(uColor1, uColor2, 0.42 + 0.2 * hash(id + 2.1));
    vec3 litCol = mix(uColor2 * 1.5, uAccent, 0.45 + 0.55 * hueShift);
    vec3 panelCol = mix(baseTile, litCol, effLit * (0.65 + 0.35 * centerSoft) * uIntensity);
    panelCol += litCol * edgeGlow * (0.25 + 0.75 * effLit) * uIntensity;
    vec3 col = mix(uColor1 * 0.35, panelCol, innerMask);
    col += litCol * exp(-max(panelBox, 0.0) * 14.0) * effLit * 0.32 * uIntensity;`,
};
