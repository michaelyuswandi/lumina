export const LIVING_IMAGE_GLSL = `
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
    }`;
