import * as THREE from "three";
import { Text as TroikaText, configureTextBuilder } from "troika-three-text";
import { resolve3dFontUrl } from "./stage3dFonts";
import { createTextPbrMaterial } from "./stage3dShaders";
import type { ResolvedRenderStyle } from "./style";

// Run Troika typesetting on the main thread so Tauri's strict CSP and tauri:// asset origin
// never block blob-worker importScripts or cross-origin font XHR in WKWebView/WebView2.
configureTextBuilder({ useWorker: false });

export const STAGE_WORLD_H = 6.886;
export const STAGE_WORLD_W = STAGE_WORLD_H * (1280 / 720);

export function setGroupOpacity(grp: THREE.Group | null, opacityScale: number) {
  if (!grp) return;
  const clamped = Math.max(0, Math.min(1, opacityScale));
  grp.traverse((obj) => {
    const baseOp = typeof obj.userData.baseOpacity === "number" ? obj.userData.baseOpacity : 1;
    const finalOp = baseOp * clamped;
    if (obj instanceof TroikaText) {
      obj.fillOpacity = finalOp;
      obj.outlineOpacity = finalOp;
    } else if (obj instanceof THREE.Mesh && obj.material && "opacity" in obj.material) {
      (obj.material as THREE.Material & { opacity: number }).opacity = finalOp;
    }
  });
}

export function disposeTextGroup(scene: THREE.Scene, grp: THREE.Group | null) {
  if (!grp) return;
  scene.remove(grp);
  grp.traverse((obj) => {
    if (obj instanceof TroikaText) {
      obj.dispose();
    } else if (obj instanceof THREE.Mesh) {
      obj.geometry?.dispose();
      if (Array.isArray(obj.material)) obj.material.forEach((m) => m.dispose());
      else obj.material?.dispose();
    }
  });
}

export function buildStageTextGroup(
  s: ResolvedRenderStyle,
  txt: string,
  liveTint: THREE.Color,
  onSyncError?: (err: Error) => void,
): THREE.Group {
  const grp = new THREE.Group();
  let failed = false;
  const handleSync = (err?: Error) => {
    if (err && !failed) {
      failed = true;
      onSyncError?.(err);
    }
  };
  const displayTxt = s.uppercase ? txt.toUpperCase() : txt;
  const fontUrl = resolve3dFontUrl(s.fontFamily, s.fontWeight);
  const worldFont = (s.fontSizePx / 720) * STAGE_WORLD_H;
  const marginW = STAGE_WORLD_W * (1 - (s.safeMarginPct * 2) / 100);
  const marginH = STAGE_WORLD_H * (1 - (s.safeMarginPct * 2) / 100);
  const posX = s.horizontalAlign === "left" ? -marginW / 2 : s.horizontalAlign === "right" ? marginW / 2 : 0;
  const posY = s.textAlign === "top" ? marginH / 2 : s.textAlign === "lower" ? -marginH / 2 : 0;
  const anchorY = s.textAlign === "top" ? "top" : s.textAlign === "lower" ? "bottom" : "middle";

  const configure = (node: TroikaText) => {
    node.text = displayTxt;
    node.font = fontUrl;
    node.fontSize = worldFont;
    node.lineHeight = s.lineHeight;
    node.maxWidth = marginW;
    node.textAlign = s.horizontalAlign;
    node.anchorX = s.horizontalAlign;
    node.anchorY = anchorY;
    node.position.set(posX, posY, 0);
  };

  if (s.lowerThirdBg) {
    const barGeo = new THREE.PlaneGeometry(marginW + 0.7, Math.min(2.3, worldFont * 3.1));
    const barMat = new THREE.MeshBasicMaterial({
      color: new THREE.Color("#07090e"),
      transparent: true,
      opacity: 0.76,
      depthWrite: false,
    });
    const bar = new THREE.Mesh(barGeo, barMat);
    bar.position.set(0, s.textAlign === "lower" ? posY + worldFont * 0.9 : posY, -0.42);
    bar.userData.baseOpacity = 0.76;
    bar.renderOrder = 1;
    grp.add(bar);
  }

  // Soft dark drop shadow behind text for high readability over bright motion backgrounds
  if (s.shadowStrength > 0.05) {
    const shadow = new TroikaText();
    configure(shadow);
    shadow.position.z = -0.26;
    shadow.position.y -= 0.055;
    shadow.color = "#000000";
    shadow.outlineWidth = worldFont * 0.055;
    shadow.outlineBlur = worldFont * 0.09;
    shadow.outlineColor = "#000000";
    const shOp = Math.min(0.75, s.shadowStrength * 0.7);
    shadow.userData.baseOpacity = shOp;
    shadow.fillOpacity = shOp;
    shadow.outlineOpacity = shOp;
    shadow.renderOrder = 2;
    shadow.sync(handleSync);
    grp.add(shadow);
  }

  const wantExtrude = s.textFinish === "depth3d" || s.textFinish === "reflectiveGlass";
  const sliceCount =
    wantExtrude && s.depth3dPx > 0.5 ? Math.min(10, Math.max(4, Math.round(s.depth3dPx / 1.8))) : 0;
  const nearCol = liveTint.clone().multiplyScalar(0.32).lerp(new THREE.Color("#1e293b"), 0.55);
  const farCol = new THREE.Color("#020617");
  const totalDepth = Math.min(0.24, (s.depth3dPx / 24) * 0.22);

  for (let i = sliceCount; i >= 1; i--) {
    const ratio = i / sliceCount;
    const slice = new TroikaText();
    configure(slice);
    slice.position.z = -ratio * totalDepth;
    slice.position.y -= ratio * 0.032;
    slice.color = nearCol.clone().lerp(farCol, ratio).getStyle();
    const op = Math.max(0.55, 0.96 - ratio * 0.34);
    slice.userData.baseOpacity = op;
    slice.fillOpacity = op;
    slice.renderOrder = 3;
    slice.sync(handleSync);
    grp.add(slice);
  }

  const front = new TroikaText();
  configure(front);
  front.outlineWidth = s.outlinePx > 0 ? (s.outlinePx / 720) * STAGE_WORLD_H : 0;
  front.outlineColor = s.outlineColor || "#000000";
  front.userData.baseOpacity = 1;
  front.material = createTextPbrMaterial(s.textColor, s.textFinish, s.glowStrength, liveTint);
  front.renderOrder = 5;
  front.sync(handleSync);
  grp.add(front);

  return grp;
}
