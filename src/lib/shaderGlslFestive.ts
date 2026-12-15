export const FESTIVE_ENGINE_BODY: Record<string, string> = {
  festiveConfetti: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = vec2(vUv.x * asp, vUv.y);
    vec2 c = vec2(0.5 * asp, 0.5);
    float rad = length((vUv - 0.5) * vec2(1.15, 1.0));
    vec3 col = mix(uColor2 * 0.92, uColor1, smoothstep(0.08, 0.92, rad));
    // Warm festive sweeping light ribbons along top & bottom edges
    for (int i = 0; i < 3; i++) {
      float fi = float(i);
      float freq = (2.2 + fi * 0.9) * uScale;
      float yTop = 0.84 - fi * 0.06 + 0.055 * sin(vUv.x * freq + t * (0.7 + fi * 0.22) + fi * 1.7);
      float yBot = 0.14 + fi * 0.05 + 0.045 * cos(vUv.x * freq - t * (0.65 + fi * 0.2) + fi * 2.3);
      float rib = exp(-abs(vUv.y - yTop) * 20.0) + exp(-abs(vUv.y - yBot) * 22.0);
      vec3 rCol = mod(fi, 2.0) < 0.5 ? uAccent : mix(uColor2 * 1.8, uAccent, 0.45);
      col += rCol * rib * (0.28 + 0.14 * uBeat) * uIntensity;
    }
    // 3-depth layered glowing celebration bokeh orbs
    for (int i = 0; i < 16; i++) {
      float fi = float(i);
      float layer = mod(fi, 3.0);
      vec2 sd = vec2(fi * 2.13, fi * 4.37);
      float px = fract(hash(sd) + sin(t * (0.18 + layer * 0.08) + fi) * 0.06 + t * (0.015 * (layer + 1.0))) * asp;
      float py = fract(hash(sd + 5.1) + t * (0.045 + 0.03 * layer));
      float r = (0.032 + 0.028 * layer + 0.018 * hash(sd + 9.2)) * uScale;
      float d = length(p - vec2(px, py));
      float orb = smoothstep(r, r * 0.18, d) * 0.55 + exp(-d / max(r * 0.9, 0.01)) * 0.25;
      float tw = 0.65 + 0.35 * sin(t * (1.6 + layer * 0.7) + fi * 2.4);
      vec3 oCol = mix(uAccent, vec3(1.0, 0.96, 0.84), hash(sd + 13.0) * 0.55);
      col += oCol * orb * tw * (0.16 + 0.06 * layer) * uIntensity;
    }
    // Twinkling diamond confetti sparkles
    for (int i = 0; i < 2; i++) {
      float fi = float(i);
      vec2 g = vec2(vUv.x * asp, vUv.y) * (10.0 + fi * 7.0) * uScale + vec2(sin(t * 0.45 + fi) * 0.4, -t * (0.35 + fi * 0.25));
      vec2 id = floor(g), lv = fract(g) - 0.5;
      float rnd = hash(id + fi * 19.3);
      vec2 off = (vec2(hash(id + 3.7), hash(id + 8.1)) - 0.5) * 0.55;
      vec2 q = rot(lv - off, t * (1.2 + rnd * 2.0) + rnd * 6.28);
      float dia = smoothstep(0.16, 0.02, abs(q.x) + abs(q.y) * 1.45);
      float spk = exp(-abs(q.x) * 24.0) * exp(-abs(q.y) * 6.0) + exp(-abs(q.y) * 24.0) * exp(-abs(q.x) * 6.0);
      float tw = 0.45 + 0.55 * sin(t * (2.5 + rnd * 3.0) + rnd * 17.0);
      col += mix(uAccent, vec3(1.0, 0.98, 0.9), 0.5) * (dia * 0.65 + spk * 0.45) * step(0.66, rnd) * tw * uIntensity;
    }
    // Subtle center vignette so lyrics stay crisp
    float centerDim = mix(0.80, 1.08, smoothstep(0.18, 0.72, rad));
    col *= centerDim;`,

  winterWonderland: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - vUv.y));
    // Soft flowing Christmas aurora ribbons across upper sky
    for (int i = 0; i < 3; i++) {
      float fi = float(i);
      float x = vUv.x * (2.2 + fi * 0.75) * uScale + t * (0.22 + fi * 0.07);
      float wv = fbm(vec2(x * 0.55, t * 0.18 + fi * 2.1));
      float yc = 0.62 + fi * 0.08 + 0.11 * sin(x + wv * 2.4);
      float band = exp(-abs(vUv.y - yc) * (8.5 - fi * 1.2)) * smoothstep(0.18, 0.78, vUv.y);
      vec3 aCol = mix(uColor2 * 1.75, uAccent, 0.35 + fi * 0.22);
      col += aCol * band * 0.42 * uIntensity;
    }
    // Gentle starlight god rays from upper center
    vec2 sp = vUv - vec2(0.5 + sin(uAngle) * 0.12, 1.08);
    float ang = atan(sp.y, sp.x);
    float rays = pow(sin(ang * 14.0 + t * 0.45) * 0.5 + 0.5, 2.6) * smoothstep(1.35, 0.15, length(sp));
    col += mix(uAccent, vec3(1.0, 0.96, 0.86), 0.45) * rays * 0.28 * uIntensity;
    // Crisp twinkling stars in upper sky
    float stars = pow(noise(vUv * 110.0), 16.0) * (0.6 + 0.4 * sin(t * 1.8 + vUv.x * 35.0)) * smoothstep(0.30, 0.85, vUv.y);
    col += mix(uAccent, vec3(1.0), 0.65) * stars * 1.8 * uIntensity;
    // 3-depth parallax snowfall (distant fine + mid crisp + soft foreground bokeh)
    float snFar = snowLayer(vUv, asp, t, 18.0 * uScale, 0.22, 1.3) * 0.35;
    float snMid = snowLayer(vUv, asp, t, 10.5 * uScale, 0.34, 4.7) * 0.62;
    float snNear = snowLayer(vUv, asp, t, 5.8 * uScale, 0.48, 8.9) * 0.50;
    vec3 snowCol = mix(vec3(0.92, 0.96, 1.0), uAccent, 0.22);
    col += snowCol * (snFar + snMid + snNear) * uIntensity;
    // Soft frost glow framing lower edges
    float edgeGlow = smoothstep(0.32, 0.0, vUv.y) * 0.22;
    col += mix(uColor2, uAccent, 0.35) * edgeGlow * uIntensity;`,

  bethlehemGlory: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - vUv.y));
    // Soft rolling midnight clouds
    float cld1 = fbm(vec2(vUv.x * 2.2 + t * 0.055, vUv.y * 3.6));
    float cld2 = fbm(vec2(vUv.x * 3.8 - t * 0.04, vUv.y * 5.0 + cld1 * 0.7));
    col += uColor2 * smoothstep(0.34, 0.88, cld1 * 0.55 + cld2 * 0.45) * 0.48;
    // Twinkling night sky stars
    float st = pow(noise(vUv * 120.0), 15.0) * (0.55 + 0.45 * sin(t * 1.5 + vUv.y * 40.0)) * smoothstep(0.18, 0.85, vUv.y);
    col += mix(uAccent, vec3(1.0), 0.55) * st * 1.65 * uIntensity;
    // Radiant Star of Bethlehem with volumetric rays & anamorphic lens flare
    vec2 starPos = vec2(0.5 + sin(uAngle) * 0.14, 0.82);
    vec2 sp = (vUv - starPos) * vec2(asp, 1.0);
    float sd = length(sp);
    float ang = atan(sp.y, sp.x);
    float r1 = sin(ang * 10.0 + t * 0.35) * 0.5 + 0.5;
    float r2 = sin(ang * 18.0 - t * 0.25) * 0.5 + 0.5;
    float volRays = pow(r1 * 0.6 + r2 * 0.4, 2.4) * exp(-sd * 1.95) * (0.75 + 0.25 * sin(t * 0.9));
    float core = exp(-sd * 18.0) + exp(-sd * 5.2) * 0.45;
    float crossV = exp(-abs(sp.x) * 34.0) * exp(-abs(sp.y) * 2.6);
    float crossH = exp(-abs(sp.y) * 44.0) * exp(-abs(sp.x) * 1.6);
    vec3 starCol = mix(uAccent, vec3(1.0, 0.97, 0.86), 0.48);
    col += starCol * (volRays * 0.52 + core * 0.92 + crossV * 0.78 + crossH * 0.85) * uIntensity;
    // Rising golden dust motes illuminated by the star
    for (int i = 0; i < 14; i++) {
      float fi = float(i);
      vec2 seed = vec2(fi * 3.7, fi * 1.9);
      float px = fract(hash(seed) + sin(t * 0.3 + fi) * 0.04) * asp;
      float py = fract(hash(seed + 4.2) + t * (0.025 + 0.03 * hash(seed + 8.1)));
      float d = length(vec2(vUv.x * asp, vUv.y) - vec2(px, py));
      float r = (0.008 + 0.012 * hash(seed + 11.4)) * uScale;
      col += starCol * exp(-d / max(r, 0.004)) * 0.34 * uIntensity;
    }
    // Gentle center scrim for lyric clarity
    float mid = length((vUv - vec2(0.5, 0.46)) * vec2(1.1, 1.3));
    col *= mix(0.84, 1.04, smoothstep(0.15, 0.68, mid));`,

  candlelightGlow: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = vec2(vUv.x * asp, vUv.y);
    // Deep warm sanctuary backdrop
    vec3 col = mix(uColor1, uColor2 * 0.88, smoothstep(0.92, 0.0, vUv.y));
    // Soft warm candle breath glowing from lower left & right corners (clean center)
    float breath = 0.82 + 0.18 * sin(t * 1.4) + 0.08 * sin(t * 3.1);
    float gL = exp(-length(p - vec2(0.14 * asp, 0.08)) * 2.4);
    float gR = exp(-length(p - vec2(0.86 * asp, 0.08)) * 2.4);
    float gC = exp(-length(p - vec2(0.50 * asp, -0.08)) * 2.1) * 0.65;
    vec3 warm = mix(uAccent, vec3(1.0, 0.86, 0.56), 0.38);
    col += warm * (gL + gR + gC) * 0.48 * breath * uIntensity;
    // Layered floating golden candle-bokeh orbs
    for (int i = 0; i < 18; i++) {
      float fi = float(i);
      float layer = mod(fi, 3.0);
      vec2 sd = vec2(fi * 1.91, fi * 3.47);
      float px = fract(hash(sd) + sin(t * (0.22 + layer * 0.08) + fi * 1.3) * 0.045) * asp;
      float py = fract(hash(sd + 6.3) + t * (0.018 + 0.016 * layer));
      float r = (0.028 + 0.032 * layer + 0.016 * hash(sd + 9.7)) * uScale;
      float d = length(p - vec2(px, py));
      float orb = smoothstep(r, r * 0.22, d) * 0.48 + exp(-d / max(r * 0.85, 0.01)) * 0.26;
      float fl = 0.70 + 0.30 * sin(t * (1.3 + layer * 0.55) + fi * 2.2);
      // Keep center softer so candle-light lyrics stay legible
      float edgeBoost = mix(0.52, 1.12, smoothstep(0.15, 0.62, length(vUv - 0.5)));
      col += mix(uAccent, vec3(1.0, 0.94, 0.78), 0.35) * orb * fl * edgeBoost * (0.14 + 0.05 * layer) * uIntensity;
    }
    // Delicate rising golden embers
    for (int i = 0; i < 12; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 4.3, fi * 2.7);
      float px = fract(hash(sd) + sin(t * 0.6 + fi * 1.7) * 0.05) * asp;
      float py = fract(hash(sd + 3.1) + t * (0.04 + 0.045 * hash(sd + 7.4)));
      float d = length(p - vec2(px, py));
      float spark = exp(-d / (0.008 * uScale)) * (0.6 + 0.4 * sin(t * 3.4 + fi * 2.9));
      col += vec3(1.0, 0.92, 0.72) * spark * 0.42 * uIntensity;
    }`,
};
