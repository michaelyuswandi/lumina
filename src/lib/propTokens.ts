import type { ProjectionSnapshot } from "./types";

export const PROP_TEXT_TOKENS = [
  { token: "{{clock}}", label: "Clock (HH:MM)" },
  { token: "{{clockSec}}", label: "Clock (HH:MM:SS)" },
  { token: "{{stageTimer}}", label: "Stage Timer" },
  { token: "{{liveTitle}}", label: "Live Item Title" },
  { token: "{{nextTitle}}", label: "Next Schedule Title" },
  { token: "{{serviceDate}}", label: "Today's Date" },
] as const;

function pad2(n: number): string {
  return String(n).padStart(2, "0");
}

function formatStageTimer(snapshot: ProjectionSnapshot, nowMs: number): string {
  const sc = snapshot.stageControl;
  let rem = sc.timerRemainingSec;
  if (sc.timerRunning && sc.timerTargetEpochMs) {
    rem = Math.max(0, Math.ceil((sc.timerTargetEpochMs - nowMs) / 1000));
  }
  const h = Math.floor(rem / 3600);
  const m = Math.floor((rem % 3600) / 60);
  const s = rem % 60;
  return h > 0 ? `${h}:${pad2(m)}:${pad2(s)}` : `${pad2(m)}:${pad2(s)}`;
}

function findNextScheduleTitle(snapshot: ProjectionSnapshot): string {
  const liveId = snapshot.live.item?.id;
  const items = snapshot.schedule.filter((e) => !e.sectionHeader);
  if (items.length === 0) return "";
  const idx = liveId ? items.findIndex((e) => e.itemId === liveId) : -1;
  const nextEntry = idx >= 0 ? items[idx + 1] : items[0];
  if (!nextEntry) return "";
  const found =
    nextEntry.inlineItem ?? snapshot.library.find((i) => i.id === nextEntry.itemId);
  return found?.title ?? "";
}

export function resolvePropTextTokens(
  raw: string,
  snapshot: ProjectionSnapshot | null | undefined,
  nowMs: number,
): string {
  if (!raw || !raw.includes("{{")) return raw;
  const d = new Date(nowMs);
  const clock = `${pad2(d.getHours())}:${pad2(d.getMinutes())}`;
  const clockSec = `${clock}:${pad2(d.getSeconds())}`;
  const serviceDate = d.toLocaleDateString(undefined, {
    weekday: "short",
    day: "numeric",
    month: "short",
    year: "numeric",
  });
  const stageTimer = snapshot ? formatStageTimer(snapshot, nowMs) : "00:00";
  const liveTitle = snapshot?.live.item?.title ?? "";
  const nextTitle = snapshot ? findNextScheduleTitle(snapshot) : "";

  return raw
    .replaceAll("{{clock}}", clock)
    .replaceAll("{{clockSec}}", clockSec)
    .replaceAll("{{stageTimer}}", stageTimer)
    .replaceAll("{{liveTitle}}", liveTitle)
    .replaceAll("{{nextTitle}}", nextTitle)
    .replaceAll("{{serviceDate}}", serviceDate);
}
