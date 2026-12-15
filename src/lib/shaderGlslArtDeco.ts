export const ART_DECO_ENGINE_BODY: Record<string, string> = {
  artDecoFrame: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 c = vUv - 0.5;
    float radial = length(c * vec2(asp * 0.72, 1.0));
    float breath = 0.5 + 0.5 * sin(t * 0.85 + radial * 3.0);
    vec3 col = mix(uColor2 * (0.95 + 0.24 * breath), uColor1 * 0.72, smoothstep(0.08, 0.84, radial));
    vec2 p = abs(c) * vec2(asp, 1.0);
    float outerBox = abs(sdBox(c, vec2(0.382, 0.320)));
    float innerBox = abs(sdBox(c, vec2(0.354, 0.292)));
    float stepBox = abs(sdBox(c, vec2(0.410, 0.348)));
    float sweep = 0.58 + 0.42 * sin(atan(c.y, c.x) * 2.0 - t * 1.5 + uBeat * 1.6);
    float shimmer = 0.74 + 0.26 * sin(t * 1.35 + (vUv.x - vUv.y) * 5.5);
    float border = (exp(-outerBox * 260.0) + exp(-innerBox * 310.0) * 0.72 + exp(-stepBox * 340.0) * 0.42) * sweep * shimmer;
    float cornerMask = step(0.0, sdBox(c, vec2(0.384, 0.322)));
    float diag = abs(sin((p.x + p.y) * 20.0 * uScale - t * 0.95));
    float motif = smoothstep(0.09, 0.008, diag) * cornerMask * 0.44;
    vec2 cp = vec2(abs(c.x) - 0.402, abs(c.y) - 0.340) * vec2(asp, 1.0);
    float cornerStar = (exp(-abs(cp.x) * 48.0) * exp(-abs(cp.y) * 14.0) + exp(-abs(cp.y) * 48.0) * exp(-abs(cp.x) * 14.0)) * sweep;
    vec2 sp = abs(c - vec2(0.0, sign(c.y) * 0.424)) * vec2(asp, 1.0);
    float topStar = (exp(-abs(sp.x) * 44.0) * exp(-abs(sp.y) * 12.0) + exp(-abs(sp.y) * 44.0) * exp(-abs(sp.x) * 12.0)) * shimmer;
    float innerFill = smoothstep(0.008, -0.008, sdBox(c, vec2(0.350, 0.288)));
    vec3 centerAura = mix(uColor1 * (0.64 + 0.14 * breath), uColor2 * 0.62, exp(-radial * 3.1) * 0.45);
    col = mix(col, centerAura, innerFill);
    float sparks = 0.0;
    vec2 gp = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 16; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 2.31, fi * 4.17);
      vec2 pos = vec2(fract(hash(sd) + t * (0.022 + 0.016 * mod(fi, 3.0)) + sin(t * 0.5 + fi) * 0.02) * asp,
                      fract(hash(sd + 7.0) + t * (0.036 + 0.022 * hash(sd + 3.0))));
      float tw = 0.45 + 0.55 * sin(t * (1.7 + mod(fi, 4.0) * 0.55) + fi * 2.1);
      sparks += (exp(-length(gp - pos) * (48.0 + 18.0 * mod(fi, 2.0))) + exp(-length(gp - pos) * 13.0) * 0.16) * tw;
    }
    col += uAccent * (border + motif + (cornerStar + topStar) * 0.9 + sparks * 0.92) * uIntensity;`,

  goldVerticalBars: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = rot(vUv - 0.5, uAngle) + 0.5;
    float cols = (22.0 + uVariant * 12.0) * uScale;
    float driftX = p.x * cols + t * 0.32;
    float id = floor(driftX), lx = fract(driftX) - 0.5;
    float h = hash(vec2(id, 3.7));
    float wave = 0.5 + 0.5 * sin(t * (1.55 + h * 1.4) + h * 6.2831 + p.y * 2.2);
    float sweep = 0.55 + 0.45 * sin(p.x * 5.0 - t * 1.2);
    float crispBar = smoothstep(0.28, 0.02, abs(lx)) * pow(wave, 2.2) * sweep;
    float softShaft = smoothstep(0.50, 0.0, abs(lx)) * pow(wave, 1.3) * 0.44;
    float centerCalm = 0.56 + 0.44 * smoothstep(0.12, 0.46, abs(vUv.y - 0.5));
    float vFade = smoothstep(0.0, 0.38, p.y) * smoothstep(1.0, 0.12, p.y);
    float topGlow = exp(-length((vUv - vec2(0.5 + sin(t * 0.4) * 0.14, 0.95)) * vec2(1.05, 1.6)) * 2.3) * 0.42;
    float bokeh = 0.0;
    vec2 gp = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 10; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 3.13, fi * 5.71);
      vec2 bp = vec2(fract(hash(sd) + sin(t * 0.22 + fi) * 0.03) * asp, fract(hash(sd + 4.0) + t * (0.025 + 0.015 * mod(fi, 3.0))));
      bokeh += smoothstep(0.075, 0.015, length(gp - bp)) * (0.35 + 0.45 * sin(t * 1.3 + fi * 1.9));
    }
    vec3 col = mix(uColor1 * 0.92, uColor2, 0.48 + 0.36 * vFade);
    col += uAccent * ((crispBar + softShaft) * centerCalm * (0.48 + 0.55 * vFade + uBeat * 0.7) + topGlow + bokeh * 0.24) * uIntensity;`,

  christmasTreeTiles: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 g = vec2(vUv.x * asp, vUv.y) * (4.0 * uScale) + vec2(t * 0.22, -t * 0.12);
    vec2 id = floor(g), lv = fract(g) - 0.5;
    float tree = abs(lv.x) - (0.34 - (lv.y + 0.35) * 0.48);
    float triLine = smoothstep(0.036, 0.007, abs(max(max(tree, -lv.y - 0.34), lv.y - 0.34)));
    float innerGrid = smoothstep(0.022, 0.005, abs(sin(lv.y * 24.0))) * step(max(tree, -lv.y - 0.34), 0.0) * 0.52;
    vec2 st = lv - vec2(0.0, 0.36);
    float star = exp(-abs(st.x) * 34.0) * exp(-abs(st.y) * 16.0) + exp(-abs(st.y) * 34.0) * exp(-abs(st.x) * 16.0);
    float wave = 0.65 + 0.35 * sin(vUv.x * 4.2 + vUv.y * 2.6 - t * 1.45);
    float pulse = (0.58 + 0.42 * sin(t * 1.45 + hash(id) * 6.2831 + uBeat * 1.5)) * wave;
    float lyricBand = mix(0.28, 1.0, smoothstep(0.08, 0.35, abs(vUv.y - 0.5)));
    float radialGlow = exp(-length((vUv - 0.5) * vec2(asp * 0.7, 1.0)) * 2.4) * 0.26;
    vec3 col = mix(uColor1 * 0.82, uColor2, 0.46 + 0.32 * vUv.y) + uColor2 * radialGlow;
    col += uAccent * (triLine + innerGrid + star * 1.05) * pulse * lyricBand * 0.88 * uIntensity;`,

  gloriaStarburst: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 c = (vUv - 0.5) * vec2(asp, 1.0);
    float d = length(c), ang = atan(c.y, c.x);
    float radialCalm = mix(0.32, 1.0, smoothstep(0.08, 0.48, d));
    vec3 col = mix(uColor2 * (0.95 + 0.16 * sin(t * 0.7)), uColor1 * 0.86, smoothstep(0.05, 0.78, d));
    float ray1 = pow(0.5 + 0.5 * sin(ang * (10.0 * uScale) - t * 0.55), 3.0);
    float ray2 = pow(0.5 + 0.5 * sin(ang * (18.0 * uScale) + t * 0.38), 4.0);
    float rays = (ray1 * 0.6 + ray2 * 0.45) * smoothstep(0.92, 0.08, d) * radialCalm;
    float anamorphic = exp(-abs(c.y) * 26.0) * exp(-abs(c.x) * 1.9) * (0.45 + 0.35 * sin(t * 1.1)) * smoothstep(0.06, 0.32, abs(c.x));
    float ringGlow = exp(-abs(d - 0.36 * uScale) * 10.0) * (0.32 + 0.18 * sin(t * 1.3 + ang * 2.0));
    float sparks = 0.0;
    vec2 gp = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 18; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 2.71, fi * 4.93);
      float py = fract(hash(sd + 3.0) + t * (0.04 + 0.03 * mod(fi, 3.0)));
      float px = fract(hash(sd) + sin(t * 0.45 + fi) * 0.04) * asp;
      float tw = 0.45 + 0.55 * sin(t * (1.5 + mod(fi, 4.0) * 0.5) + fi * 2.3);
      sparks += (exp(-length(gp - vec2(px, py)) * 44.0) + smoothstep(0.055, 0.015, length(gp - vec2(px, py))) * 0.18) * tw;
    }
    col += uAccent * (rays * 0.65 + anamorphic * 0.6 + ringGlow * 0.55 + sparks * 0.82 * radialCalm + uBeat * 0.25 * rays) * uIntensity;`,

  celestialCathedral: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 q = rot(vUv - 0.5, uAngle * 0.25) * uScale;
    float mist1 = fbm(q * 2.3 + vec2(t * 0.09, -t * 0.05));
    float mist2 = fbm(q * 3.8 + mist1 * 1.35 - vec2(t * 0.11, t * 0.06));
    float mist = smoothstep(0.24, 0.88, mist1 * 0.45 + mist2 * 0.55);
    vec3 col = mix(uColor1 * 0.88, uColor2 * 1.08, mist * 0.85 + 0.25 * (1.0 - vUv.y));
    vec2 srcL = vec2(0.28 + sin(t * 0.22) * 0.08, 1.12);
    vec2 srcR = vec2(0.72 - sin(t * 0.19) * 0.08, 1.12);
    vec2 pL = vUv - srcL, pR = vUv - srcR;
    float bL = pow(0.5 + 0.5 * sin(atan(pL.y, pL.x) * 14.0 + t * 0.5), 2.8) * smoothstep(1.55, 0.15, length(pL));
    float bR = pow(0.5 + 0.5 * sin(atan(pR.y, pR.x) * 16.0 - t * 0.42), 2.8) * smoothstep(1.55, 0.15, length(pR));
    float lyricCalm = mix(0.45, 1.0, smoothstep(0.08, 0.36, abs(vUv.y - 0.5)));
    float dust = 0.0;
    vec2 gp = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 18; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 1.93, fi * 5.17);
      vec2 pos = vec2(fract(hash(sd) + t * (0.018 + 0.015 * mod(fi, 3.0))) * asp,
                      fract(hash(sd + 7.0) + t * (0.028 + 0.02 * hash(sd + 2.0)) + sin(t * 0.4 + fi) * 0.02));
      float tw = 0.4 + 0.6 * sin(t * (1.4 + mod(fi, 4.0) * 0.5) + fi * 1.7);
      dust += (exp(-length(gp - pos) * (46.0 + 16.0 * mod(fi, 2.0))) + exp(-length(gp - pos) * 12.0) * 0.14) * tw;
    }
    col += uAccent * ((bL + bR) * 0.42 * lyricCalm + mist * 0.14 + dust * 0.85) * uIntensity;`,
};
