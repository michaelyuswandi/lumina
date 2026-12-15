import type { OverrideMode } from "./types";

export type MacroStep =
  | { kind: "setOverride"; mode: OverrideMode }
  | { kind: "audio"; action: string; mediaId?: string | null }
  | { kind: "setTemplate"; templateId: string }
  | { kind: "stageTimer"; action: string; durationSec?: number | null }
  | { kind: "stageAlert"; active: boolean; text?: string | null }
  | { kind: "previewSection"; sectionTitle: string; autoLive: boolean }
  | { kind: "setProp"; propId: string; active: boolean }
  | { kind: "clearAllProps"; groupFilter?: string | null }
  | { kind: "luxoraCue"; cue: import("./luxoraTypes").LuxoraCue }
  | { kind: "video"; action: string }
  | { kind: "goLiveItem"; itemId: string };

export interface ActionMacro {
  id: string;
  name: string;
  color: string;
  icon: string;
  steps: MacroStep[];
}
