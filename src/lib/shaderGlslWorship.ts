export const WORSHIP_ENGINE_BODY: Record<string, string> = {
  sacredNightSky: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = (vUv - 0.5) * vec2(asp, 1.0);
    float radial = length(p);
    float c1 = fbm(p * 2.1 * uScale + vec2(t * 0.06, -t * 0.03));
    float c2 = fbm(p * 3.8 * uScale + c1 * 1.4 - vec2(t * 0.08, t * 0.04));
    float cloud = smoothstep(0.22, 0.88, c1 * 0.45 + c2 * 0.55);
    vec3 col = mix(uColor1 * 0.88, uColor2 * 1.12, cloud * 0.78 + 0.24 * (1.0 - vUv.y));
    float lyricCalm = mix(0.42, 1.0, smoothstep(0.10, 0.44, radial));
    float stars = 0.0;
    for (int i = 0; i < 3; i++) {
      float fi = float(i), sc = (7.5 + fi * 6.0) * uScale;
      vec2 g = p * sc + vec2(t * (0.04 + fi * 0.025), -t * (0.02 + fi * 0.015) + fi * 9.3);
      vec2 id = floor(g), lv = fract(g) - 0.5;
      float r = hash(id + fi * 13.7);
      vec2 off = (vec2(hash(id + 2.3), hash(id + 6.1)) - 0.5) * 0.65;
      float tw = 0.45 + 0.55 * sin(t * (1.1 + r * 2.4) + r * 18.0);
      float d = length(lv - off);
      stars += (smoothstep(0.11, 0.015, d) + exp(-d * 24.0) * 0.45) * step(0.62, r) * tw * (0.65 - fi * 0.14);
    }
    vec2 hp = p - vec2(0.0, 0.22);
    float halo = exp(-abs(length(hp) - 0.34 * uScale) * 9.0) * (0.24 + 0.12 * sin(t * 0.7)) * lyricCalm;
    float motes = 0.0;
    vec2 gp = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 14; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 2.13, fi * 4.71);
      vec2 mp = vec2(fract(hash(sd) + sin(t * 0.25 + fi) * 0.03) * asp, fract(hash(sd + 5.0) + t * (0.016 + 0.012 * mod(fi, 3.0))));
      motes += exp(-length(gp - mp) * 34.0) * (0.4 + 0.6 * sin(t * 1.2 + fi * 2.1));
    }
    col += uAccent * (stars * 0.72 * lyricCalm + halo + motes * 0.55 + cloud * 0.10) * uIntensity;`,

  angelicVeil: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 p = (vUv - 0.5) * vec2(asp, 1.0);
    float w = fbm(p * 2.4 * uScale + vec2(t * 0.07, -t * 0.05));
    vec3 col = mix(uColor1 * 0.85, uColor2 * 1.05, smoothstep(0.0, 1.0, 1.0 - vUv.y) * 0.65 + w * 0.35);
    float veil = 0.0;
    for (int i = 0; i < 5; i++) {
      float fi = float(i);
      float x = vUv.x * (2.6 + fi * 0.55) * uScale + t * (0.16 + fi * 0.04);
      float yc = 0.22 + fi * 0.14 + 0.12 * sin(x + w * 2.6 + fi * 1.3);
      veil += exp(-abs(vUv.y - yc) * (10.5 - fi * 0.8)) * (0.36 - fi * 0.04);
    }
    vec2 src = vec2(0.5 + sin(t * 0.2) * 0.14, 1.15);
    vec2 rp = vUv - src;
    float rays = pow(0.5 + 0.5 * sin(atan(rp.y, rp.x) * 18.0 + t * 0.4), 2.8) * smoothstep(1.5, 0.15, length(rp));
    float ring = exp(-abs(length(p) - 0.42 * uScale) * 11.0) * (0.28 + 0.14 * sin(t * 0.9 + atan(p.y, p.x) * 3.0));
    float calm = mix(0.40, 1.0, smoothstep(0.08, 0.40, abs(vUv.y - 0.5)));
    float dust = pow(noise(vUv * 58.0 + vec2(t * 0.12, -t * 0.16)), 11.0) * 2.4;
    col += uAccent * ((veil * 0.68 + rays * 0.46) * calm + ring * 0.55 + dust * 0.65) * uIntensity;`,

  royalJubilee: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 c = (vUv - 0.5) * vec2(asp, 1.0);
    float d = length(c), ang = atan(c.y, c.x);
    float calm = mix(0.30, 1.0, smoothstep(0.10, 0.48, d));
    float sweep = fbm(c * 2.6 * uScale + vec2(t * 0.18, -t * 0.14));
    vec3 col = mix(uColor1 * 0.90, uColor2 * 1.15, smoothstep(0.88, 0.05, d) * 0.72 + sweep * 0.35);
    vec2 sL = vec2(-0.68 * asp, 0.62), sR = vec2(0.68 * asp, 0.62);
    float beamL = pow(0.5 + 0.5 * sin(atan(c.y - sL.y, c.x - sL.x) * 14.0 + t * 0.85), 3.0);
    float beamR = pow(0.5 + 0.5 * sin(atan(c.y - sR.y, c.x - sR.x) * 14.0 - t * 0.78), 3.0);
    float beams = (beamL + beamR) * 0.42 * calm;
    float wave = exp(-abs(sin(d * 10.0 * uScale - t * 1.45 + sweep * 1.6)) * 7.0) * smoothstep(0.95, 0.18, d) * 0.34;
    float prisms = 0.0;
    vec2 gp = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 16; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 2.41, fi * 5.13);
      vec2 bp = vec2(fract(hash(sd) + sin(t * 0.35 + fi) * 0.04) * asp, fract(hash(sd + 3.0) + t * (0.045 + 0.03 * mod(fi, 3.0))));
      float hd = hexDist(gp - bp);
      float r = 0.032 + 0.022 * mod(fi, 3.0);
      float tw = 0.45 + 0.55 * sin(t * (1.8 + mod(fi, 4.0) * 0.5) + fi * 2.0);
      prisms += (smoothstep(r, r * 0.35, hd) * 0.24 + exp(-hd * 48.0) * 0.65) * tw;
    }
    col += uAccent * (beams + wave + prisms * 0.75 * calm + uBeat * 0.35 * beams) * uIntensity;`,

  triumphBurst: `
    float asp = uRes.x / max(uRes.y, 1.0);
    vec2 c = (vUv - 0.5) * vec2(asp, 1.0);
    float d = length(c), ang = atan(c.y, c.x);
    float calm = mix(0.28, 1.0, smoothstep(0.10, 0.46, d));
    vec3 col = mix(uColor2 * 1.10, uColor1 * 0.84, smoothstep(0.06, 0.85, d));
    float r1 = pow(0.5 + 0.5 * sin(ang * (12.0 * uScale) - t * 0.95), 3.2);
    float r2 = pow(0.5 + 0.5 * sin(ang * (24.0 * uScale) + t * 0.65), 4.0);
    float starburst = (r1 * 0.62 + r2 * 0.48) * smoothstep(0.95, 0.12, d) * calm;
    float ring1 = exp(-abs(d - 0.34 * uScale) * 14.0) * (0.45 + 0.25 * sin(ang * 4.0 - t * 1.8));
    float ring2 = exp(-abs(d - 0.48 * uScale) * 12.0) * (0.35 + 0.20 * sin(ang * 6.0 + t * 1.4));
    float flare = exp(-abs(c.y) * 28.0) * exp(-abs(c.x) * 1.7) * smoothstep(0.08, 0.30, abs(c.x)) * (0.55 + 0.30 * sin(t * 1.5));
    float embers = 0.0;
    vec2 gp = vec2(vUv.x * asp, vUv.y);
    for (int i = 0; i < 20; i++) {
      float fi = float(i);
      vec2 sd = vec2(fi * 3.17, fi * 1.91);
      float py = fract(hash(sd) + t * (0.06 + 0.04 * mod(fi, 3.0)));
      float px = fract(hash(sd + 5.0) + sin(t * 0.7 + fi) * 0.05) * asp;
      float tw = 0.5 + 0.5 * sin(t * 2.2 + fi * 1.7);
      embers += (exp(-length(gp - vec2(px, py)) * 46.0) + smoothstep(0.045, 0.01, length(gp - vec2(px, py))) * 0.20) * tw;
    }
    col += uAccent * (starburst * 0.78 + (ring1 + ring2) * 0.55 + flare * 0.65 + embers * 0.80 * calm + uBeat * 0.4 * starburst) * uIntensity;`,
};
