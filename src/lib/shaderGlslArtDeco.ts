export const ART_DECO_ENGINE_BODY: Record<string, string> = {
  artDecoFrame: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 c = vUv - 0.5;
    vec3 col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - abs(c.y) * 1.4));
    vec2 p = abs(c) * vec2(asp, 1.0);
    float outerBox = abs(sdBox(c, vec2(0.36, 0.30)));
    float innerBox = abs(sdBox(c, vec2(0.34, 0.28)));
    float shimmer = 0.65 + 0.35 * sin(t * 0.9 + (vUv.x + vUv.y) * 8.0 + uBeat * 1.4);
    float border = (exp(-outerBox * 260.0) + exp(-innerBox * 300.0) * 0.65) * shimmer;
    float diag = abs(sin((p.x + p.y) * 28.0 * uScale - t * 0.35));
    float motif = smoothstep(0.08, 0.01, diag) * step(0.0, sdBox(c, vec2(0.365, 0.305))) * 0.34;
    vec2 sp = abs(c - vec2(0.0, sign(c.y) * 0.41)) * vec2(asp, 1.0);
    float star = (exp(-abs(sp.x) * 48.0) * exp(-abs(sp.y) * 14.0) + exp(-abs(sp.y) * 48.0) * exp(-abs(sp.x) * 14.0)) * shimmer;
    col = mix(col, uColor1 * 0.72, smoothstep(0.005, -0.005, sdBox(c, vec2(0.34, 0.28))));
    col += uAccent * (border + motif + star * 0.85) * uIntensity;`,

  goldVerticalBars: `
    vec2 p = rot(vUv - 0.5, uAngle) + 0.5;
    float cols = (28.0 + uVariant * 14.0) * uScale;
    float id = floor(p.x * cols), lx = fract(p.x * cols) - 0.5;
    float h = hash(vec2(id, 3.7));
    float wave = 0.5 + 0.5 * sin(t * (1.1 + h * 1.4) + h * 6.2831 + p.y * 2.5);
    float bar = smoothstep(0.36, 0.04, abs(lx)) * pow(wave, 2.2);
    float vFade = smoothstep(0.0, 0.45, p.y) * smoothstep(1.0, 0.15, p.y);
    vec3 col = mix(uColor1, uColor2, 0.55 + 0.35 * vFade);
    col += uAccent * bar * (0.45 + 0.55 * vFade + uBeat * 0.75) * uIntensity;`,

  christmasTreeTiles: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 g = vec2(vUv.x * asp, vUv.y) * (4.5 * uScale) + vec2(t * 0.12, -t * 0.08);
    vec2 id = floor(g), lv = fract(g) - 0.5;
    float tree = abs(lv.x) - (0.34 - (lv.y + 0.35) * 0.48);
    float triLine = smoothstep(0.032, 0.008, abs(max(max(tree, -lv.y - 0.34), lv.y - 0.34)));
    float innerGrid = smoothstep(0.02, 0.005, abs(sin(lv.y * 26.0))) * step(max(tree, -lv.y - 0.34), 0.0) * 0.55;
    vec2 st = lv - vec2(0.0, 0.36);
    float star = exp(-abs(st.x) * 36.0) * exp(-abs(st.y) * 18.0) + exp(-abs(st.y) * 36.0) * exp(-abs(st.x) * 18.0);
    float pulse = 0.6 + 0.4 * sin(t * 1.1 + hash(id) * 6.2831 + uBeat * 1.5);
    vec3 col = mix(uColor1, uColor2, 0.5 + 0.3 * vUv.y);
    col += uAccent * (triLine + innerGrid + star * 0.85) * pulse * 0.82 * uIntensity;`,
};
