export type DeviceKind = "phone" | "tablet" | "desktop";

export interface DetectedDevice {
  kind: DeviceKind;
  defaultName: string;
  isTouch: boolean;
}

export function detectRemoteDevice(): DetectedDevice {
  if (typeof navigator === "undefined" || typeof window === "undefined") {
    return { kind: "desktop", defaultName: "Laptop Op 2", isTouch: false };
  }

  const ua = navigator.userAgent || "";
  const touchPoints = navigator.maxTouchPoints ?? 0;
  const isTouch = touchPoints > 0 || "ontouchstart" in window;
  const minDim = Math.min(window.innerWidth || 1024, window.innerHeight || 768);

  const isIPadOS = /Macintosh/i.test(ua) && touchPoints > 1;
  const isExplicitTablet = /iPad|Tablet|PlayBook|Silk/i.test(ua) || (/Android/i.test(ua) && !/Mobile/i.test(ua));

  if (isIPadOS || isExplicitTablet) {
    return {
      kind: "tablet",
      defaultName: isIPadOS || /iPad/i.test(ua) ? "iPad" : "Tablet",
      isTouch: true,
    };
  }

  if (/iPhone|iPod/i.test(ua) || (/Android/i.test(ua) && /Mobile/i.test(ua)) || (isTouch && minDim < 600)) {
    return {
      kind: "phone",
      defaultName: /iPhone/i.test(ua) ? "iPhone" : "Phone",
      isTouch: true,
    };
  }

  if (isTouch && minDim >= 600) {
    return { kind: "tablet", defaultName: "Tablet", isTouch: true };
  }

  return { kind: "desktop", defaultName: "Laptop Op 2", isTouch };
}
