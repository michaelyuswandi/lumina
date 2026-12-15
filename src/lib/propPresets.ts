import { createDefaultElement } from "./presentationTypes";
import { createBlankProp, type PropItem } from "./propTypes";

export interface PropPresetSpec {
  id: string;
  name: string;
  category: string;
  description: string;
  build: () => PropItem;
}

export const PROP_PRESETS: PropPresetSpec[] = [
  {
    id: "preset-logo-bug",
    name: "Stream Logo Bug",
    category: "Branding",
    description: "Corner badge on livestream only (hidden on room projector).",
    build: () => {
      const p = createBlankProp("Stream Logo Bug");
      p.category = "Branding";
      p.mutexGroup = "corner-bug";
      p.routing = { showOnProjector: false, showOnStream: true, screenIds: [] };
      const bg = createDefaultElement("shape", 1);
      bg.xPct = 80; bg.yPct = 4.5; bg.wPct = 16; bg.hPct = 8.5;
      bg.shapeKind = "pill"; bg.fillColor = "rgba(15, 23, 42, 0.72)";
      bg.strokeColor = "rgba(255, 255, 255, 0.22)"; bg.strokeWidthPx = 1.5;
      bg.backdropBlurPx = 8;
      const txt = createDefaultElement("text", 2);
      txt.xPct = 80; txt.yPct = 4.5; txt.wPct = 16; txt.hPct = 8.5;
      txt.text = "LIVE • GEREJA"; txt.fontSizePx = 20; txt.paddingPx = 6;
      p.elements = [bg, txt];
      return p;
    },
  },
  {
    id: "preset-countdown",
    name: "Pre-Service Countdown",
    category: "Countdown",
    description: "Floating 5-minute countdown card in bottom-right corner.",
    build: () => {
      const p = createBlankProp("Pre-Service Countdown");
      p.category = "Countdown";
      p.enterTransition = { kind: "push", durationMs: 420, direction: "up" };
      p.exitTransition = { kind: "fade", durationMs: 320, direction: "down" };
      p.overridePolicy = { hideOnClearText: false, hideOnLogo: false, hideOnBlackout: true };
      const box = createDefaultElement("shape", 1);
      box.xPct = 69; box.yPct = 77; box.wPct = 27; box.hPct = 17;
      box.fillColor = "rgba(9, 13, 22, 0.85)"; box.strokeColor = "rgba(255, 255, 255, 0.18)";
      box.strokeWidthPx = 1.5; box.backdropBlurPx = 10;
      const lbl = createDefaultElement("text", 2);
      lbl.xPct = 70; lbl.yPct = 78.5; lbl.wPct = 25; lbl.hPct = 5.5;
      lbl.text = "IBADAH SEGERA DIMULAI"; lbl.fontSizePx = 15; lbl.color = "#93c5fd"; lbl.paddingPx = 2;
      const tmr = createDefaultElement("timer", 3);
      tmr.xPct = 70; tmr.yPct = 83.5; tmr.wPct = 25; tmr.hPct = 9.5;
      tmr.fontSizePx = 44; tmr.timerDurationSec = 300;
      p.elements = [box, lbl, tmr];
      return p;
    },
  },
  {
    id: "preset-speaker-lt",
    name: "Speaker Lower-Third",
    category: "Notice",
    description: "Auto-clears after 12s with exclusive lower-third group.",
    build: () => {
      const p = createBlankProp("Speaker Lower-Third");
      p.category = "Notice";
      p.mutexGroup = "lower-third";
      p.autoClearSec = 12;
      p.enterTransition = { kind: "push", durationMs: 400, direction: "right" };
      p.exitTransition = { kind: "fade", durationMs: 280, direction: "left" };
      const bar = createDefaultElement("shape", 1);
      bar.xPct = 6; bar.yPct = 77; bar.wPct = 42; bar.hPct = 15;
      bar.fillColor = "rgba(15, 23, 42, 0.86)"; bar.strokeColor = "rgba(59, 130, 246, 0.65)";
      bar.strokeWidthPx = 2; bar.backdropBlurPx = 10;
      const nameEl = createDefaultElement("text", 2);
      nameEl.xPct = 8; nameEl.yPct = 78.2; nameEl.wPct = 38; nameEl.hPct = 7;
      nameEl.text = "Pdt. Nama Pembicara"; nameEl.fontSizePx = 28; nameEl.align = "left"; nameEl.paddingPx = 4;
      const roleEl = createDefaultElement("text", 3);
      roleEl.xPct = 8; roleEl.yPct = 84.8; roleEl.wPct = 38; roleEl.hPct = 6;
      roleEl.text = "Tema Khotbah • {{serviceDate}}"; roleEl.fontSizePx = 17; roleEl.fontWeight = 500;
      roleEl.color = "#93c5fd"; roleEl.align = "left"; roleEl.paddingPx = 4;
      p.elements = [bar, nameEl, roleEl];
      return p;
    },
  },
  {
    id: "preset-qr-offering",
    name: "QR Offering / Info",
    category: "Notice",
    description: "30s auto-clear QR corner card for giving or registration.",
    build: () => {
      const p = createBlankProp("QR Offering / Info");
      p.category = "Notice";
      p.mutexGroup = "corner-info";
      p.autoClearSec = 30;
      const qr = createDefaultElement("qrCode", 1);
      qr.xPct = 4; qr.yPct = 62; qr.wPct = 17; qr.hPct = 31;
      qr.qrValue = "https://example.org/giving"; qr.qrCaption = "Scan Persembahan";
      p.elements = [qr];
      return p;
    },
  },
  {
    id: "preset-room-notice",
    name: "Room Notice Banner",
    category: "Notice",
    description: "Projector-only top banner (car plate / nursery alert), auto-clears 20s.",
    build: () => {
      const p = createBlankProp("Room Notice Banner");
      p.category = "Notice";
      p.autoClearSec = 20;
      p.routing = { showOnProjector: true, showOnStream: false, screenIds: [] };
      const bar = createDefaultElement("shape", 1);
      bar.xPct = 18; bar.yPct = 3.5; bar.wPct = 64; bar.hPct = 8.5;
      bar.shapeKind = "pill"; bar.fillColor = "rgba(180, 83, 9, 0.9)";
      bar.strokeColor = "rgba(253, 224, 71, 0.55)"; bar.strokeWidthPx = 1.5;
      const txt = createDefaultElement("text", 2);
      txt.xPct = 20; txt.yPct = 3.5; txt.wPct = 60; txt.hPct = 8.5;
      txt.text = "Info Parkir: Pemilik B 1234 ABC mohon ke lobi"; txt.fontSizePx = 22; txt.paddingPx = 6;
      p.elements = [bar, txt];
      return p;
    },
  },
  {
    id: "preset-teaching-pip",
    name: "Teaching Split-Screen (PiP)",
    category: "Composition",
    description: "Reusable camera PiP + live slide preview for sermon stream.",
    build: () => {
      const p = createBlankProp("Teaching Split-Screen");
      p.category = "Composition";
      p.routing = { showOnProjector: false, showOnStream: true, screenIds: [] };
      const bg = createDefaultElement("shape", 1);
      bg.xPct = 0; bg.yPct = 0; bg.wPct = 100; bg.hPct = 100;
      bg.shapeKind = "rect"; bg.fillColor = "#090d16"; bg.borderRadiusPx = 0; bg.strokeWidthPx = 0;
      const prog = createDefaultElement("programPreview", 2);
      prog.xPct = 3.5; prog.yPct = 11; prog.wPct = 61; prog.hPct = 68; prog.borderRadiusPx = 12;
      const cam = createDefaultElement("liveInput", 3);
      cam.xPct = 67; cam.yPct = 11; cam.wPct = 29.5; cam.hPct = 68; cam.borderRadiusPx = 12;
      cam.strokeColor = "rgba(255,255,255,0.22)"; cam.strokeWidthPx = 2;
      const title = createDefaultElement("text", 4);
      title.xPct = 3.5; title.yPct = 83; title.wPct = 93; title.hPct = 10;
      title.text = "{{liveTitle}} • {{clock}}"; title.fontSizePx = 26; title.align = "left";
      p.elements = [bg, prog, cam, title];
      return p;
    },
  },
];
