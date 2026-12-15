import type {
  MediaAsset,
  MotionTransitionKind,
  PresentationItem,
  Slide,
  TransitionConfig,
  TransitionDirection,
  TransitionScope,
  TransitionSpec,
} from "./types";

export const DEFAULT_TRANSITION_CONFIG: TransitionConfig = {
  lyrics: { kind: "fade", durationMs: 240, direction: "left" },
  scripture: { kind: "fade", durationMs: 300, direction: "left" },
  presentations: { kind: "crossfade", durationMs: 480, direction: "left" },
  media: { kind: "crossfade", durationMs: 600, direction: "left" },
  liveInput: { kind: "cut", durationMs: 150, direction: "left" },
  songChange: { kind: "fade", durationMs: 800, direction: "left" },
  songChangeGapMs: 180,
  background: { kind: "crossfade", durationMs: 1000, direction: "left" },
  favorites: [
    { id: "fav-quick-fade", name: "Quick Lyrics Fade", spec: { kind: "fade", durationMs: 240, direction: "left" } },
    { id: "fav-worship-cross", name: "Worship Crossfade", spec: { kind: "crossfade", durationMs: 1200, direction: "left" } },
    { id: "fav-announce-wipe", name: "Announcement Wipe", spec: { kind: "wipe", durationMs: 650, direction: "left" } },
    { id: "fav-sermon-push", name: "Sermon Push", spec: { kind: "push", durationMs: 500, direction: "left" } },
    { id: "fav-cinema-blur", name: "Cinema Blur Fade", spec: { kind: "blurFade", durationMs: 700, direction: "left" } },
  ],
};

export interface TransitionOptionMeta {
  kind: MotionTransitionKind;
  label: string;
  defaultMs: number;
  hasDirection: boolean;
}

export const TRANSITION_OPTIONS: TransitionOptionMeta[] = [
  { kind: "cut", label: "Cut", defaultMs: 80, hasDirection: false },
  { kind: "fade", label: "Fade", defaultMs: 320, hasDirection: false },
  { kind: "crossfade", label: "Crossfade", defaultMs: 520, hasDirection: false },
  { kind: "zoom", label: "Zoom", defaultMs: 460, hasDirection: false },
  { kind: "push", label: "Push", defaultMs: 480, hasDirection: true },
  { kind: "wipe", label: "Wipe", defaultMs: 560, hasDirection: true },
  { kind: "door", label: "Door", defaultMs: 540, hasDirection: false },
  { kind: "blurFade", label: "Blur Fade", defaultMs: 560, hasDirection: false },
  { kind: "ripple", label: "Ripple", defaultMs: 640, hasDirection: false },
];

export const DIRECTION_OPTIONS: Array<{ dir: TransitionDirection; glyph: string; label: string }> = [
  { dir: "topLeft", glyph: "↖", label: "Top Left" },
  { dir: "up", glyph: "↑", label: "Up" },
  { dir: "topRight", glyph: "↗", label: "Top Right" },
  { dir: "left", glyph: "←", label: "Left" },
  { dir: "right", glyph: "→", label: "Right" },
  { dir: "bottomLeft", glyph: "↙", label: "Bottom Left" },
  { dir: "down", glyph: "↓", label: "Down" },
  { dir: "bottomRight", glyph: "↘", label: "Bottom Right" },
];

export function workspaceScopeForItem(
  item: Pick<PresentationItem, "kind"> | null | undefined,
  bgAsset: Pick<MediaAsset, "kind"> | null | undefined,
): TransitionScope {
  if (bgAsset?.kind === "liveInput") return "liveInput";
  const k = item?.kind ?? "song";
  if (k === "scripture") return "scripture";
  if (k === "presentation" || k === "announcement") return "presentations";
  if (k === "video" || k === "image") return "media";
  return "lyrics";
}

export function specForScope(config: TransitionConfig | null | undefined, scope: TransitionScope): TransitionSpec {
  const cfg = config ?? DEFAULT_TRANSITION_CONFIG;
  return cfg[scope] ?? DEFAULT_TRANSITION_CONFIG[scope] ?? DEFAULT_TRANSITION_CONFIG.presentations;
}

export function resolveSlideTransition(
  item: Pick<PresentationItem, "kind" | "transition"> | null | undefined,
  prevSlide: Pick<Slide, "transitionOut"> | null | undefined,
  nextSlide: Pick<Slide, "transitionIn"> | null | undefined,
  config: TransitionConfig | null | undefined,
  bgAsset: Pick<MediaAsset, "kind"> | null | undefined = null,
): { enter: TransitionSpec; exit: TransitionSpec; scope: TransitionScope } {
  const scope = workspaceScopeForItem(item, bgAsset);
  const base = specForScope(config, scope);
  const enter = nextSlide?.transitionIn ?? item?.transition ?? base;
  const exit = prevSlide?.transitionOut ?? enter;
  return { enter, exit, scope };
}

export function directionVector(dir: TransitionDirection): { x: number; y: number } {
  switch (dir) {
    case "left": return { x: 100, y: 0 };
    case "right": return { x: -100, y: 0 };
    case "up": return { x: 0, y: 100 };
    case "down": return { x: 0, y: -100 };
    case "topLeft": return { x: 100, y: 100 };
    case "topRight": return { x: -100, y: 100 };
    case "bottomLeft": return { x: 100, y: -100 };
    case "bottomRight": return { x: -100, y: -100 };
  }
}

export function wipeClipFrom(dir: TransitionDirection): string {
  switch (dir) {
    case "left": return "inset(0 0 0 100%)";
    case "right": return "inset(0 100% 0 0)";
    case "up": return "inset(100% 0 0 0)";
    case "down": return "inset(0 0 100% 0)";
    case "topLeft": return "inset(100% 0 0 100%)";
    case "topRight": return "inset(100% 100% 0 0)";
    case "bottomLeft": return "inset(0 0 100% 100%)";
    case "bottomRight": return "inset(0 100% 100% 0)";
  }
}

export function formatTransitionSummary(spec: TransitionSpec | null | undefined): string {
  if (!spec) return "Default";
  const opt = TRANSITION_OPTIONS.find((o) => o.kind === spec.kind);
  const label = opt?.label ?? spec.kind;
  if (spec.kind === "cut") return label;
  const sec = spec.durationMs >= 1000 ? `${(spec.durationMs / 1000).toFixed(1)}s` : `${spec.durationMs}ms`;
  return opt?.hasDirection ? `${label} (${spec.direction}, ${sec})` : `${label} (${sec})`;
}
