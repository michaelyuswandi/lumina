export const CHRISTMAS_HELPERS_GLSL = `
float sdSeg(vec2 p, vec2 a, vec2 b) {
  vec2 pa = p - a, ba = b - a;
  float h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.0001), 0.0, 1.0);
  return length(pa - ba * h);
}
float sdPineTree(vec2 p, float h, float w) {
  float d = 1e5;
  for (int i = 0; i < 6; i++) {
    float fi = float(i) / 5.0;
    float ty = h * (0.14 + fi * 0.72);
    float tw = w * mix(1.0, 0.28, fi);
    float th = h * 0.24;
    vec2 q = p - vec2(0.0, ty);
    float edge = abs(q.x) - tw * clamp(1.0 - q.y / th, 0.0, 1.0);
    float ruff = sin(q.x * 55.0 + fi * 9.0) * 0.004 * w;
    float tier = max(max(edge + ruff, -q.y), q.y - th);
    d = min(d, tier);
  }
  float trunk = sdBox(p - vec2(0.0, h * 0.07), vec2(w * 0.14, h * 0.08));
  return min(d, trunk);
}
float snowLayer(vec2 uv, float asp, float t, float sc, float spd, float seed) {
  vec2 g = vec2(uv.x * asp, uv.y) * sc + vec2(sin(t * 0.4 + seed) * 0.35, t * spd);
  vec2 id = floor(g), lv = fract(g) - 0.5;
  float r = hash(id + seed * 13.7);
  vec2 off = (vec2(hash(id + 2.1), hash(id + 5.7)) - 0.5) * 0.65;
  return smoothstep(0.11, 0.02, length(lv - off)) * step(0.55, r);
}
`;

export const CHRISTMAS_ENGINE_BODY: Record<string, string> = {
  nativityManger: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col;
    if (uHasTex > 0.5) {
      float zoom = (1.045 + 0.032 * sin(t * 0.16)) * clamp(uScale, 0.85, 1.55);
      vec2 pan = vec2(sin(t * 0.12) * 0.015, cos(t * 0.10) * 0.008);
      vec2 tuv = clamp((vUv - 0.5) / zoom + 0.5 + pan, 0.002, 0.998);
      vec3 art = texture2D(uTex, tuv).rgb;
      float luma = dot(art, vec3(0.2126, 0.7152, 0.0722));
      float warmMask = smoothstep(0.42, 0.92, luma);
      float pulse = 0.22 + 0.24 * sin(t * 1.45 + tuv.x * 8.0) + 0.12 * sin(t * 2.6 - tuv.y * 10.0);
      vec3 palGrad = mix(uColor1, mix(uColor2, uAccent, smoothstep(0.35, 0.95, luma)), smoothstep(0.05, 0.85, luma));
      float tintAmt = uVariant > 0.5 && uVariant < 1.5 ? 0.52 : uVariant > 1.5 ? 0.24 : 0.14;
      col = mix(art, palGrad * 1.35, tintAmt);
      if (uVariant > 1.5) col *= mix(0.68, 1.0, smoothstep(0.75, 0.28, vUv.y));
      col += mix(uAccent, vec3(1.0, 0.94, 0.78), 0.45) * warmMask * pulse * 0.65 * uIntensity;
      vec2 sp = (tuv - vec2(0.5 + sin(uAngle) * 0.06, 0.86)) * vec2(asp, 1.0);
      float starShimmer = (exp(-abs(sp.x) * 34.0) * exp(-abs(sp.y) * 3.2) + exp(-length(sp) * 9.0)) * (0.55 + 0.45 * sin(t * 1.8));
      col += mix(uAccent, vec3(1.0, 0.96, 0.82), 0.5) * starShimmer * 0.48 * uIntensity;
    } else {
      col = mix(uColor1, uColor2, smoothstep(0.0, 0.94, 1.0 - vUv.y));
      float cld1 = fbm(vec2(vUv.x * 2.4 + t * 0.06, vUv.y * 4.2));
      col += uColor2 * smoothstep(0.38, 0.85, cld1) * smoothstep(0.24, 0.88, vUv.y) * 0.4;
      vec2 sp = (vUv - vec2(0.5 + sin(uAngle) * 0.14, 0.82)) * vec2(asp, 1.0);
      float star = exp(-length(sp) * 16.0) + exp(-abs(sp.x) * 32.0) * exp(-abs(sp.y) * 2.8) + exp(-abs(sp.y) * 36.0) * exp(-abs(sp.x) * 4.2);
      col += uAccent * star * uIntensity;
    }
    float sn = snowLayer(vUv, asp, t, 7.5, 0.22, 1.0) * 0.5 + snowLayer(vUv, asp, t, 14.0, 0.34, 3.0) * 0.3;
    float dust = pow(noise(vUv * 55.0 + vec2(t * 0.12, -t * 0.16)), 12.0) * 2.2 * smoothstep(0.65, 0.05, vUv.y);
    col += mix(uAccent, vec3(1.0), 0.6) * (sn + dust * 0.45) * uIntensity;`,

  christmasTree: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - vUv.y));
    for (int i = 0; i < 10; i++) {
      float fi = float(i);
      vec2 bp = vec2(fract(hash(vec2(fi, 3.1)) + sin(t * 0.15 + fi) * 0.04) * asp, fract(hash(vec2(fi, 8.2)) + t * 0.015));
      col += uAccent * smoothstep(0.11, 0.015, length(vec2(vUv.x * asp, vUv.y) - bp)) * 0.14 * uIntensity;
    }
    float snowGround = smoothstep(0.12 + 0.025 * cos((vUv.x - 0.5) * 4.0), 0.09, vUv.y);
    col = mix(col, mix(uColor2, uAccent, 0.25) * 0.65, snowGround * 0.7);
    float treeMask = 0.0;
    float lights = 0.0;
    float topStar = 0.0;
    vec2 p = vec2((vUv.x - 0.5) * asp, vUv.y);
    if (uVariant < 0.5) {
      vec2 tp = (p - vec2(0.0, 0.08)) / max(uScale, 0.5);
      float td = sdPineTree(tp, 0.74, 0.34);
      treeMask = smoothstep(0.006, -0.004, td);
      vec2 st = tp - vec2(0.0, 0.74);
      topStar = (exp(-length(st) * 20.0) + exp(-abs(st.x) * 38.0) * exp(-abs(st.y) * 9.0) + exp(-abs(st.y) * 38.0) * exp(-abs(st.x) * 9.0));
      for (int i = 0; i < 18; i++) {
        float fi = float(i), row = floor(fi / 3.0), colIdx = mod(fi, 3.0) - 1.0;
        float ly = 0.18 + row * 0.088 + 0.02 * sin(fi * 2.1);
        float maxW = mix(0.24, 0.045, row / 5.5);
        float lx = colIdx * maxW * 0.78 + sin(fi * 4.3) * 0.035;
        float tw = 0.45 + 0.55 * sin(t * (1.4 + mod(fi, 4.0) * 0.55) + fi * 2.7);
        lights += exp(-length(tp - vec2(lx, ly)) * 34.0) * tw;
      }
    } else {
      for (int k = 0; k < 2; k++) {
        float side = k == 0 ? -1.0 : 1.0;
        vec2 tp = (p - vec2(side * (0.56 * asp * 0.5), 0.06)) / max(uScale, 0.5);
        float td = sdPineTree(tp, 0.68, 0.30);
        treeMask = max(treeMask, smoothstep(0.006, -0.004, td));
        vec2 st = tp - vec2(0.0, 0.68);
        topStar += exp(-length(st) * 22.0) + exp(-abs(st.x) * 40.0) * exp(-abs(st.y) * 11.0);
        for (int i = 0; i < 10; i++) {
          float fi = float(i) + float(k) * 11.0, row = floor(float(i) / 2.0);
          float ly = 0.16 + row * 0.095;
          float lx = (mod(float(i), 2.0) * 2.0 - 1.0) * mix(0.16, 0.04, row / 4.5) + sin(fi * 3.1) * 0.03;
          float tw = 0.45 + 0.55 * sin(t * (1.5 + mod(fi, 3.0) * 0.6) + fi * 1.9);
          lights += exp(-length(tp - vec2(lx, ly)) * 36.0) * tw;
        }
      }
    }
    vec3 pineCol = mix(uColor1 * 0.35, uColor2 * 0.55, smoothstep(0.08, 0.8, vUv.y));
    col = mix(col, pineCol, treeMask);
    col += mix(uAccent, vec3(1.0, 0.96, 0.82), 0.35) * (lights * 0.95 + topStar * 1.15) * uIntensity;
    float sn = snowLayer(vUv, asp, t, 7.0, 0.28, 2.0) * 0.55 + snowLayer(vUv, asp, t, 13.0, 0.42, 5.0) * 0.3;
    col += mix(uAccent, vec3(1.0), 0.6) * sn * uIntensity;`,

  christmasOrnaments: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 1.0, 1.0 - vUv.y));
    for (int i = 0; i < 12; i++) {
      float fi = float(i);
      vec2 bp = vec2(fract(hash(vec2(fi, 4.1)) + t * 0.012) * asp, fract(hash(vec2(fi, 9.3)) + sin(t * 0.2 + fi) * 0.04));
      col += uAccent * smoothstep(0.12, 0.015, length(vec2(vUv.x * asp, vUv.y) - bp)) * 0.16 * uIntensity;
    }
    vec2 p = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 5; i++) {
      float fi = float(i);
      if (uVariant > 0.5 && i == 2) continue;
      float ax = (i == 0 ? 0.12 : i == 1 ? 0.26 : i == 2 ? 0.50 : i == 3 ? 0.74 : 0.88) * asp;
      float len = (i == 0 ? 0.30 : i == 1 ? 0.46 : i == 2 ? 0.24 : i == 3 ? 0.42 : 0.27);
      float rad = (i == 1 || i == 3 ? 0.088 : 0.072) * uScale;
      float sway = sin(t * (0.85 + fi * 0.18) + fi * 1.7) * 0.065;
      vec2 anchor = vec2(ax, 1.02);
      vec2 center = anchor + vec2(sin(sway), -cos(sway)) * len;
      float cord = smoothstep(0.004, 0.001, sdSeg(p, anchor, center + vec2(0.0, rad)));
      col = mix(col, mix(uAccent, vec3(1.0), 0.35), cord * 0.75);
      vec2 lp = p - center;
      float cap = smoothstep(0.004, -0.002, sdBox(lp - vec2(0.0, rad + 0.012), vec2(rad * 0.24, 0.014)));
      col = mix(col, uAccent * 0.95, cap);
      float d = length(lp);
      col += uAccent * exp(-max(d - rad, 0.0) * 14.0) * 0.22 * uIntensity;
      if (d < rad) {
        vec2 n2 = lp / max(rad, 0.001);
        float nz = sqrt(max(0.0, 1.0 - dot(n2, n2)));
        vec3 N = vec3(n2, nz);
        vec3 L = normalize(vec3(-0.45, 0.55, 0.7));
        float diff = max(dot(N, L), 0.0);
        float spec = pow(max(dot(reflect(-L, N), vec3(0.0, 0.0, 1.0)), 0.0), 26.0);
        float rim = pow(1.0 - nz, 2.8);
        float stripe = smoothstep(0.14, 0.04, abs(n2.y - sin(n2.x * 5.0) * 0.08));
        vec3 baseB = mod(fi, 2.0) < 0.5 ? mix(uColor2 * 1.6, uAccent, 0.25) : mix(uAccent, uColor2 * 1.4, 0.35);
        vec3 bauble = baseB * (0.28 + 0.85 * diff) + uAccent * (stripe * 0.45 + rim * 0.5) + vec3(1.0, 0.97, 0.9) * spec * 0.95;
        col = mix(col, bauble, smoothstep(rad, rad - 0.004, d));
      }
    }
    float dust = pow(noise(vUv * 60.0 + vec2(t * 0.2, -t * 0.15)), 12.0) * 2.2;
    col += uAccent * dust * uIntensity;`,

  christmasGarland: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - vUv.y));
    float sn = snowLayer(vUv, asp, t, 8.0, 0.26, 4.0) * 0.45 + snowLayer(vUv, asp, t, 15.0, 0.4, 7.0) * 0.25;
    col += mix(uAccent, vec3(1.0), 0.5) * sn * uIntensity;
    float sag = (0.14 + 0.012 * sin(t * 0.9)) * uScale;
    float archX = fract(vUv.x * 2.0);
    float curveY = 0.98 - sag * sin(archX * 3.14159);
    float distGar = abs(vUv.y - curveY);
    float pineNoise = fbm(vec2(vUv.x * 28.0, vUv.y * 24.0)) * 0.055 * uScale;
    if (uVariant < 1.5) {
      float garMask = smoothstep(0.055 * uScale + pineNoise, 0.015, distGar) * smoothstep(0.55, 0.72, vUv.y);
      vec3 pineCol = mix(uColor1 * 0.4, mix(uColor2, vec3(0.06, 0.22, 0.14), 0.5), 0.5 + 0.5 * fbm(vUv * 40.0));
      col = mix(col, pineCol, garMask);
    }
    float wireSag = (0.20 + 0.016 * sin(t * 1.1 + 0.8)) * uScale;
    float wireY = 0.97 - wireSag * sin(archX * 3.14159);
    float wire = smoothstep(0.004, 0.001, abs(vUv.y - wireY));
    col = mix(col, uColor1 * 0.3, wire * 0.8);
    vec2 p = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 14; i++) {
      float fi = float(i);
      float bx = (fi + 0.5) / 14.0;
      float by = 0.97 - wireSag * sin(fract(bx * 2.0) * 3.14159) - 0.018;
      float d = length(p - vec2(bx * asp, by));
      float tw = 0.62 + 0.38 * sin(t * (1.6 + mod(fi, 4.0) * 0.45) + fi * 2.1);
      float bulb = exp(-d * 42.0) + exp(-d * 11.0) * 0.55;
      col += mix(uAccent, vec3(1.0, 0.95, 0.8), 0.35) * bulb * tw * uIntensity;
    }`,

  candleSanctuary: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2 * 0.8, smoothstep(0.0, 0.9, 1.0 - vUv.y));
    for (int i = 0; i < 8; i++) {
      float fi = float(i);
      float bx = (0.08 + fi * 0.12) * asp;
      float by = 0.26 + 0.08 * sin(fi * 2.3);
      float fl = 0.65 + 0.35 * sin(t * (2.2 + mod(fi, 3.0) * 0.5) + fi * 1.9);
      col += uAccent * exp(-length(vec2(vUv.x * asp, vUv.y) - vec2(bx, by)) * 6.5) * 0.24 * fl * uIntensity;
    }
    vec2 p = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 5; i++) {
      float fi = float(i);
      if (uVariant > 0.5 && uVariant < 1.5 && i == 2) continue;
      float cx = (0.14 + fi * 0.18) * asp;
      float ch = (i == 2 ? 0.22 : (i == 1 || i == 3 ? 0.18 : 0.15)) * uScale;
      float cw = 0.024 * uScale;
      if (uVariant < 1.5) {
        float wax = smoothstep(0.003, -0.002, sdBox(p - vec2(cx, ch * 0.5), vec2(cw, ch * 0.5)));
        float topGlow = exp(-length(p - vec2(cx, ch)) * 12.0);
        vec3 waxCol = mix(uColor2 * 0.7, mix(uAccent, vec3(1.0, 0.95, 0.85), 0.5), topGlow);
        col = mix(col, waxCol, wax);
      }
      float sway = sin(t * (2.3 + fi * 0.4) + fi * 2.1) * 0.008 + sin(t * 5.1 + fi) * 0.003;
      vec2 fp = p - vec2(cx + sway, ch + 0.036 * uScale);
      float flame = exp(-length(fp * vec2(2.8, 1.15)) * (26.0 / uScale));
      float core = exp(-length(fp * vec2(3.2, 1.5) + vec2(0.0, 0.012)) * (38.0 / uScale));
      float aura = exp(-length(fp) * (5.5 / uScale)) * (0.72 + 0.15 * sin(t * 3.1 + fi));
      col += (uAccent * (aura * 0.55 + flame * 0.95) + vec3(1.0, 0.96, 0.85) * core * 0.9) * uIntensity;
    }`,

  bethlehemCity: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - vUv.y));
    float cld = fbm(vec2(vUv.x * 2.4 + t * 0.055, vUv.y * 4.2));
    col += uColor2 * smoothstep(0.45, 0.85, cld) * smoothstep(0.32, 0.85, vUv.y) * 0.35;
    col += uAccent * pow(noise(vUv * 105.0), 15.0) * (0.65 + 0.35 * sin(t * 1.3 + vUv.x * 30.0)) * smoothstep(0.32, 0.72, vUv.y);
    vec2 starPos = vec2(0.5 + sin(uAngle) * 0.18, 0.79);
    vec2 sp = (vUv - starPos) * vec2(asp, 1.0);
    float sd = length(sp);
    float star = exp(-sd * 16.0) + exp(-abs(sp.x) * 30.0) * exp(-abs(sp.y) * 2.8) + exp(-abs(sp.y) * 34.0) * exp(-abs(sp.x) * 4.0) + exp(-sd * 3.8) * 0.42;
    col += uAccent * star * uIntensity;
    float baseLine = uVariant > 0.5 ? 0.16 : 0.22;
    float hillY = baseLine + 0.045 * cos((vUv.x - 0.5) * 3.8) + 0.012 * sin(vUv.x * 11.0);
    float bx = vUv.x * 14.0 * uScale;
    float bid = floor(bx), blx = fract(bx) - 0.5;
    float bh = 0.03 + 0.075 * hash(vec2(bid, 2.3)) * smoothstep(0.55, 0.12, abs(vUv.x - 0.5));
    float bTop = hillY + bh;
    float hasDome = step(0.62, hash(vec2(bid, 7.1)));
    float dome = hasDome * sqrt(max(0.0, 0.14 - blx * blx)) * 0.09;
    float cityH = max(hillY, bTop + dome) * step(abs(blx), 0.44) + hillY * (1.0 - step(abs(blx), 0.44));
    float cityMask = smoothstep(cityH + 0.004, cityH - 0.003, vUv.y);
    float cityGlow = exp(-abs(vUv.y - hillY) * 10.0) * smoothstep(0.55, 0.08, abs(vUv.x - 0.5));
    col += uAccent * cityGlow * 0.35 * uIntensity;
    col = mix(col, uColor1 * 0.22, cityMask);
    vec2 wg = vec2(vUv.x * 56.0 * uScale, vUv.y * 32.0);
    vec2 wid = floor(wg), wlv = fract(wg) - 0.5;
    float isWin = step(0.74, hash(wid + 4.1)) * step(abs(wlv.x), 0.18) * step(abs(wlv.y), 0.22);
    float winFlick = 0.72 + 0.28 * sin(t * 1.4 + hash(wid) * 12.0);
    float inBldg = step(vUv.y, bTop - 0.012) * step(hillY + 0.006, vUv.y) * step(abs(blx), 0.36);
    col += mix(uAccent, vec3(1.0, 0.92, 0.72), 0.4) * isWin * inBldg * winFlick * 0.95 * uIntensity;
    float fgHill = smoothstep(baseLine - 0.06 + 0.025 * sin(vUv.x * 5.0 + 1.4), baseLine - 0.07, vUv.y);
    col = mix(col, uColor1 * 0.12, fgHill);`,
  livingImage: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col;
    if (uHasTex > 0.5) {
      float zoom = (1.035 + 0.03 * sin(t * 0.18)) * clamp(uScale, 0.85, 1.6);
      vec2 pan = vec2(sin(t * 0.13) * 0.014, cos(t * 0.11) * 0.008);
      vec2 tuv = clamp((vUv - 0.5) / zoom + 0.5 + pan, 0.002, 0.998);
      vec3 art = texture2D(uTex, tuv).rgb;
      float luma = dot(art, vec3(0.2126, 0.7152, 0.0722));
      vec3 palGrad = mix(uColor1, mix(uColor2, uAccent, smoothstep(0.35, 0.95, luma)), smoothstep(0.05, 0.85, luma));
      float tintAmt = uVariant > 0.5 && uVariant < 1.5 ? 0.45 : uVariant > 1.5 ? 0.22 : 0.0;
      col = mix(art, palGrad * 1.3, tintAmt);
      if (uVariant > 1.5) col *= mix(0.66, 1.0, smoothstep(0.75, 0.28, vUv.y));
      col += mix(uAccent, vec3(1.0, 0.96, 0.86), 0.4) * smoothstep(0.5, 0.95, luma) * (0.12 + 0.16 * sin(t * 1.3) + uBeat * 0.35) * uIntensity;
    } else {
      col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - vUv.y));
    }
    if (uMotion > 0.5 && uMotion < 1.5) {
      float sn = snowLayer(vUv, asp, t, 7.5, 0.24, 1.0) * 0.55 + snowLayer(vUv, asp, t, 14.0, 0.38, 3.0) * 0.32;
      col += mix(uAccent, vec3(1.0), 0.65) * sn * uIntensity;
    } else if (uMotion >= 1.5 && uMotion < 2.5) {
      float dust1 = pow(noise(vUv * 45.0 + vec2(t * 0.16, -t * 0.22)), 11.0) * 3.2;
      float dust2 = pow(noise(vUv * 75.0 - vec2(t * 0.12, t * 0.18)), 13.0) * 2.5;
      col += mix(uAccent, vec3(1.0, 0.94, 0.78), 0.4) * (dust1 + dust2) * (0.7 + uBeat * 0.6) * uIntensity;
    } else if (uMotion >= 2.5 && uMotion < 3.5) {
      vec2 p = vec2(vUv.x * asp, vUv.y);
      for (int i = 0; i < 12; i++) {
        float fi = float(i), layer = mod(fi, 3.0);
        vec2 sd = vec2(fi * 1.7, fi * 3.1);
        vec2 pos = vec2(fract(hash(sd) + t * (0.02 + 0.015 * layer)) * asp, fract(hash(sd + 5.0) + sin(t * 0.35 + fi) * 0.06 + t * 0.015));
        float r = 0.05 + 0.04 * layer;
        col += uAccent * smoothstep(r, r * 0.25, length(p - pos)) * (0.14 + 0.06 * layer + uBeat * 0.15) * uIntensity;
      }
    } else if (uMotion >= 3.5 && uMotion < 4.5) {
      vec2 src = vec2(0.5 + sin(uAngle) * 0.35, 1.08);
      vec2 rp = vUv - src;
      float ang = atan(rp.y, rp.x);
      float b1 = sin(ang * 14.0 + t * 0.55) * 0.5 + 0.5;
      float b2 = sin(ang * 25.0 - t * 0.35) * 0.5 + 0.5;
      float beam = pow(b1 * 0.55 + b2 * 0.45, 2.2) * smoothstep(1.5, 0.1, length(rp));
      col += mix(uAccent, vec3(1.0, 0.96, 0.85), 0.35) * beam * (0.42 + uBeat * 0.35) * uIntensity;
    } else if (uMotion >= 4.5 && uMotion < 5.5) {
      vec2 p = vec2(vUv.x * asp, vUv.y);
      for (int i = 0; i < 18; i++) {
        float fi = float(i);
        vec2 sd = vec2(fi * 3.1, fi * 1.7);
        float py = fract(hash(sd) + t * (0.06 + 0.05 * hash(sd + 2.0)));
        float px = fract(hash(sd + 5.0) + sin(t * 0.8 + fi * 2.0) * 0.05) * asp;
        col += uAccent * exp(-length(p - vec2(px, py)) / 0.016) * (0.48 + uBeat * 0.4) * uIntensity;
      }
    } else if (uMotion >= 5.5) {
      float stars = pow(noise(vUv * 95.0), 14.0) * (0.7 + 0.5 * sin(t * 1.8 + vUv.x * 35.0));
      float glints = pow(noise(vUv * 42.0 + vec2(0.0, t * 0.08)), 16.0) * 2.4;
      col += mix(uAccent, vec3(1.0), 0.5) * (stars + glints) * (0.8 + uBeat * 0.6) * uIntensity;
    }`,
};
