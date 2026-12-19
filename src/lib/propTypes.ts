import type { SlideElement, TransitionSpec } from "./presentationTypes";

export interface PropRouting {
  showOnProjector: boolean;
  showOnStream: boolean;
  showOnStage?: boolean;
  screenIds: string[];
}

export interface PropOverridePolicy {
  hideOnClearText: boolean;
  hideOnLogo: boolean;
  hideOnBlackout: boolean;
}

export interface PropItem {
  id: string;
  name: string;
  category: string;
  elements: SlideElement[];
  enterTransition: TransitionSpec;
  exitTransition: TransitionSpec | null;
  autoClearSec: number | null;
  mutexGroup: string | null;
  zOrder: number;
  routing: PropRouting;
  overridePolicy: PropOverridePolicy;
  hotkey: string | null;
  updatedAtMs: number;
}

export interface ActivePropState {
  propId: string;
  activatedAtEpochMs: number;
  expiresAtEpochMs: number | null;
  activationSeq: number;
}

export interface SchedulePropCue {
  propId: string;
  active: boolean;
}

export function createBlankProp(name = "New Prop"): PropItem {
  return {
    id: "",
    name,
    category: "Notice",
    elements: [],
    enterTransition: { kind: "fade", durationMs: 320, direction: "left" },
    exitTransition: null,
    autoClearSec: null,
    mutexGroup: null,
    zOrder: 0,
    routing: { showOnProjector: true, showOnStream: true, showOnStage: false, screenIds: [] },
    overridePolicy: { hideOnClearText: false, hideOnLogo: true, hideOnBlackout: true },
    hotkey: null,
    updatedAtMs: 0,
  };
}
