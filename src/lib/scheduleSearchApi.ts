import { invoke } from "@tauri-apps/api/core";
import type { ProjectionSnapshot } from "./types";

export type SearchScope = "all" | "title" | "lyrics" | "author";

export interface SongMatchCandidate {
  itemId: string;
  title: string;
  kind: string;
  slideCount: number;
  score: number;
  matchedIn: string;
  matchedSnippet: string | null;
  isFuzzy?: boolean;
}

export interface ScheduleListMatchLine {
  lineIndex: number;
  rawLine: string;
  cleanedQuery: string;
  candidates: SongMatchCandidate[];
}

export const scheduleSearchApi = {
  smartSearchItems: (query: string, limit = 14, scope: SearchScope = "all") =>
    invoke<SongMatchCandidate[]>("smart_search_items", { query, limit, scope }),
  matchScheduleList: (rawText: string, limitPerLine = 5) =>
    invoke<ScheduleListMatchLine[]>("match_schedule_list", { rawText, limitPerLine }),
  addManyToSchedule: (itemIds: string[], index: number | null = null) =>
    invoke<ProjectionSnapshot>("add_many_to_schedule", { itemIds, index }),
};
