export const LIVING_IMAGE_GLSL = `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec3 col;
    float warmMask = 0.0;
    float skyMask = smoothstep(0.24, 0.78, vUv.y);
    if (uHasTex > 0.5) {
      float zoom = (1.06 + 0.055 * sin(t * 0.34)) * clamp(uScale, 0.85, 1.6);
      vec2 pan = vec2(sin(t * 0.28) * 0.028, cos(t * 0.22) * 0.016);
      vec2 tuv = clamp((vUv - 0.5) / zoom + 0.5 + pan, 0.002, 0.998);
      vec3 art = texture2D(uTex, tuv).rgb;
      float luma = dot(art, vec3(0.2126, 0.7152, 0.0722));
      float warmth = clamp((art.r - art.b) * 1.9, 0.0, 1.0);
      float coolness = clamp((art.b - art.r) * 1.9, 0.0, 1.0);
      warmMask = warmth * smoothstep(0.30, 0.86, luma);
      skyMask = smoothstep(0.22, 0.70, vUv.y) * (0.40 + 0.60 * coolness);
      vec3 palGrad = mix(uColor1, mix(uColor2, uAccent, smoothstep(0.35, 0.95, luma)), smoothstep(0.05, 0.85, luma));
      float tintAmt = uVariant > 0.5 && uVariant < 1.5 ? 0.42 : uVariant > 1.5 ? 0.12 : 0.0;
      col = mix(art, palGrad * 1.25, tintAmt);
      if (uVariant > 1.5) col *= mix(0.76, 1.0, smoothstep(0.06, 0.56, vUv.y));
      col += mix(uAccent, vec3(1.0, 0.96, 0.86), 0.4) * smoothstep(0.46, 0.94, luma) * (0.14 + 0.20 * sin(t * 1.5) + uBeat * 0.38) * uIntensity;
    } else {
      col = mix(uColor1, uColor2, smoothstep(0.0, 0.95, 1.0 - vUv.y));
    }
    if (uMotion > 0.5 && uMotion < 1.5) {
      float sn = snowLayer(vUv, asp, t, 7.5, 0.24, 1.0) * 0.55 + snowLayer(vUv, asp, t, 14.0, 0.38, 3.0) * 0.32;
      col += mix(uAccent, vec3(1.0), 0.65) * sn * uIntensity;
    } else if (uMotion >= 1.5 && uMotion < 2.5) {
      vec2 swayUv = vec2(vUv.x + sin(t * 0.22 + vUv.y * 3.0) * 0.015, vUv.y);
      float dust = crispDust(swayUv, asp, t, 10.5 * uScale, 0.18);
      col += mix(uAccent, vec3(1.0, 0.94, 0.78), 0.4) * dust * (0.85 + uBeat * 0.6) * uIntensity;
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
      vec2 src = vec2(0.5 + sin(uAngle) * 0.35, 1.05);
      vec2 rp = vUv - src;
      float ang = atan(rp.y, rp.x);
      float b1 = sin(ang * 14.0 + t * 0.50) * 0.5 + 0.5;
      float b2 = sin(ang * 25.0 - t * 0.32) * 0.5 + 0.5;
      float beam = pow(b1 * 0.55 + b2 * 0.45, 2.2) * smoothstep(1.5, 0.08, length(rp));
      float motes = crispDust(vUv, asp, t, 11.0 * uScale, 0.14) * (0.28 + beam * 1.15);
      col += mix(uAccent, vec3(1.0, 0.96, 0.85), 0.38) * (beam * 0.40 + motes * 0.62 + uBeat * 0.25 * beam) * uIntensity;
    } else if (uMotion >= 4.5 && uMotion < 5.5) {
      vec2 p = vec2(vUv.x * asp, vUv.y);
      for (int i = 0; i < 18; i++) {
        float fi = float(i);
        vec2 sd = vec2(fi * 3.1, fi * 1.7);
        float py = fract(hash(sd) + t * (0.06 + 0.05 * hash(sd + 2.0)));
        float px = fract(hash(sd + 5.0) + sin(t * 0.8 + fi * 2.0) * 0.05) * asp;
        col += uAccent * exp(-length(p - vec2(px, py)) / 0.016) * (0.48 + uBeat * 0.4) * uIntensity;
      }
    } else if (uMotion >= 5.5 && uMotion < 6.5) {
      vec3 goldCol = mix(uAccent, vec3(1.0, 0.96, 0.86), 0.48);
      float stars = crispStars(vUv, asp, t, 12.0 * uScale, 0.08) * (0.25 + 0.85 * skyMask);
      float glints = crispDust(vUv, asp, t, 7.5 * uScale, 0.16) * (0.55 + 0.45 * skyMask);
      float orbs = 0.0;
      vec2 p = vec2(vUv.x * asp, vUv.y);
      for (int i = 0; i < 10; i++) {
        float fi = float(i);
        vec2 sd = vec2(fi * 2.3 + 1.1, fi * 4.1 + 0.7);
        float drift = t * (0.025 + 0.015 * hash(sd));
        vec2 pos = vec2(fract(hash(sd) + drift) * asp, fract(hash(sd + 3.0) + sin(t * 0.42 + fi) * 0.05 + drift * 0.35));
        float tw = 0.55 + 0.45 * sin(t * (1.8 + hash(sd + 7.0)) + fi * 2.1);
        float d = length(p - pos);
        orbs += (smoothstep(0.036, 0.004, d) * 0.34 + exp(-d * 62.0) * 0.72) * tw;
      }
      float warmPulse = warmMask * (0.22 + 0.22 * sin(t * 1.8 + vUv.x * 6.0));
      col += goldCol * ((stars * 1.1 + glints * 1.15 + orbs * 0.85) * (0.88 + uBeat * 0.5) + warmPulse) * uIntensity;
    } else if (uMotion >= 6.5 && uMotion < 7.5) {
      vec2 src = vec2(0.5 + sin(uAngle) * 0.34, 0.92 + cos(uAngle) * 0.10);
      vec2 rp = (vUv - src) * vec2(asp, 1.0);
      float dist = length(rp);
      float ang = atan(rp.y, rp.x);
      float b1 = sin(ang * 11.0 + t * 0.65) * 0.5 + 0.5;
      float b2 = sin(ang * 20.0 - t * 0.42) * 0.5 + 0.5;
      float sweep = 0.75 + 0.25 * sin(dist * 7.0 - t * 1.6);
      float beam = pow(b1 * 0.56 + b2 * 0.44, 2.0) * smoothstep(1.65, 0.06, dist) * sweep;
      float aura = exp(-dist * 3.1) * (0.36 + 0.20 * sin(t * 1.4));
      vec2 diagUv = vec2(vUv.x - vUv.y * 0.16, vUv.y);
      float dust = crispDust(diagUv, asp, t, 8.5 * uScale, -0.22) * (0.35 + 1.25 * beam + 0.65 * aura);
      float rayOrbs = 0.0;
      vec2 p = vec2(vUv.x * asp, vUv.y);
      vec2 srcAsp = vec2(src.x * asp, src.y);
      for (int i = 0; i < 12; i++) {
        float fi = float(i);
        vec2 sd = vec2(fi * 1.9, fi * 3.7);
        float prog = fract(hash(sd) + t * (0.048 + 0.025 * hash(sd + 2.0)));
        float spread = mix(-0.18, 0.58, hash(sd + 5.0)) + sin(t * 0.55 + fi) * 0.04;
        vec2 dir = normalize(vec2(spread, -1.0));
        vec2 pos = srcAsp + dir * (prog * 1.12);
        float fade = sin(prog * 3.14159);
        float d = length(p - pos);
        rayOrbs += (smoothstep(0.032, 0.004, d) * 0.36 + exp(-d * 68.0) * 0.75) * fade;
      }
      float skyStars = crispStars(vUv, asp, t, 12.0 * uScale, 0.07) * skyMask * 0.55;
      col += mix(uAccent, vec3(1.0, 0.96, 0.84), 0.42) * (beam * 0.58 + aura * 0.62 + dust * 0.85 + rayOrbs * 0.95 + skyStars) * uIntensity;
    } else if (uMotion >= 7.5) {
      float flicker = 0.28 + 0.22 * sin(t * 2.1 + vUv.x * 7.0) + 0.12 * sin(t * 3.7 - vUv.y * 9.0);
      float warmGlow = warmMask * flicker;
      vec2 riseUv = vec2(vUv.x + sin(t * 0.45 + vUv.y * 4.0) * 0.018, vUv.y);
      float lowerMask = 1.0 - smoothstep(0.12, 0.68, vUv.y);
      float riseMask = 0.32 + 0.95 * smoothstep(0.12, 0.78, warmMask + lowerMask * 0.45);
      float goldDust = crispDust(riseUv, asp, -t, 9.0 * uScale, 0.22) * riseMask;
      float embers = 0.0;
      vec2 p = vec2(vUv.x * asp, vUv.y);
      for (int i = 0; i < 12; i++) {
        float fi = float(i);
        vec2 sd = vec2(fi * 2.7 + 0.5, fi * 1.3 + 2.1);
        float py = fract(hash(sd) * 0.75 + t * (0.055 + 0.035 * hash(sd + 2.0)));
        float px = clamp(0.18 + 0.68 * hash(sd + 4.0) + sin(t * 0.9 + fi * 1.7) * 0.045, 0.04, 0.96) * asp;
        float fade = smoothstep(0.0, 0.18, py) * (1.0 - smoothstep(0.55, 0.92, py));
        float d = length(p - vec2(px, py));
        embers += (smoothstep(0.034, 0.004, d) * 0.38 + exp(-d * 64.0) * 0.80) * fade;
      }
      float archStars = crispStars(vUv, asp, t, 12.5 * uScale, 0.07) * skyMask * 0.85;
      col += mix(uAccent, vec3(1.0, 0.93, 0.74), 0.38) * (warmGlow * 0.95 + goldDust * 0.88 + embers * 0.95 + archStars) * uIntensity;
    }`;
