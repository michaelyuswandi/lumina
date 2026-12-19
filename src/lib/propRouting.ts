import type { ActivePropState, PropItem } from "./propTypes";
import type { OutputScreen, OverrideMode, ProjectionSnapshot } from "./types";

export interface ResolvedActiveProp {
  prop: PropItem;
  active: ActivePropState;
}

export function isPropVisibleOnScreen(
  prop: PropItem,
  screen: OutputScreen,
  effectiveMode: OverrideMode,
): boolean {
  const { routing, overridePolicy } = prop;
  if (routing.screenIds.length > 0) {
    if (!routing.screenIds.includes(screen.id)) return false;
  } else {
    if (screen.role === "main" && !routing.showOnProjector) return false;
    if (screen.role === "obs" && !routing.showOnStream) return false;
    if ((screen.role === "singer" || screen.role === "backstage") && !routing.showOnStage) return false;
  }

  if (effectiveMode === "clearText" && overridePolicy.hideOnClearText) return false;
  if (effectiveMode === "logo" && overridePolicy.hideOnLogo) return false;
  if (effectiveMode === "blackout" && overridePolicy.hideOnBlackout) return false;
  return true;
}

export function resolveVisiblePropsForScreen(
  snapshot: ProjectionSnapshot | null | undefined,
  screen: OutputScreen | null | undefined,
): ResolvedActiveProp[] {
  if (!snapshot?.activeProps?.length || !snapshot.props?.length || !screen) return [];
  const effectiveMode: OverrideMode = screen.followOverrides ? snapshot.overrideMode : "live";
  const byId = new Map(snapshot.props.map((p) => [p.id, p]));

  const visible: ResolvedActiveProp[] = [];
  for (const active of snapshot.activeProps) {
    const prop = byId.get(active.propId);
    if (!prop) continue;
    if (isPropVisibleOnScreen(prop, screen, effectiveMode)) {
      visible.push({ prop, active });
    }
  }
  visible.sort((a, b) => a.prop.zOrder - b.prop.zOrder || a.active.activationSeq - b.active.activationSeq);
  return visible;
}

export function formatPropRoutingSummary(prop: PropItem, screens: OutputScreen[]): string {
  const { routing } = prop;
  if (routing.screenIds.length > 0) {
    const names = screens.filter((s) => routing.screenIds.includes(s.id)).map((s) => s.name);
    return names.length > 0 ? names.join(", ") : `${routing.screenIds.length} screen(s)`;
  }
  const parts: string[] = [];
  if (routing.showOnProjector) parts.push("Projector");
  if (routing.showOnStream) parts.push("Stream");
  if (routing.showOnStage) parts.push("Stage");
  if (parts.length === 0) return "No Output";
  if (parts.length === 1) return `${parts[0]} Only`;
  return parts.join(" & ");
}

export function formatPropRemainingSec(
  expiresAtEpochMs: number | null | undefined,
  nowMs: number,
): string | null {
  if (!expiresAtEpochMs) return null;
  const remSec = Math.max(0, Math.ceil((expiresAtEpochMs - nowMs) / 1000));
  const m = Math.floor(remSec / 60);
  const s = remSec % 60;
  return m > 0 ? `${m}:${String(s).padStart(2, "0")}` : `${s}s`;
}
