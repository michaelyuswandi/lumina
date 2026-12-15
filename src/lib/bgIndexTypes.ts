export type MediaCategoryTag = "motionBg" | "karaoke" | "sermonClip" | "countdown";
export type MediaBrightness = "dark" | "medium" | "bright";
export type WorshipMood = "worship" | "praise" | "solemn" | "celebration";
export type WorshipTempo = "slow" | "medium" | "fast";

export const CONTROLLED_THEMES = [
  "christmas",
  "easter",
  "cross",
  "fire",
  "water",
  "sky",
  "light",
  "nature",
  "prayer",
  "thanksgiving",
  "particles",
  "abstract",
] as const;

export const CONTROLLED_MOODS: WorshipMood[] = [
  "worship",
  "praise",
  "solemn",
  "celebration",
];

export const CONTROLLED_PALETTES = [
  "warm_gold",
  "deep_blue",
  "crimson",
  "amber_fire",
  "emerald",
  "dark_purple",
  "neutral_dark",
] as const;

export interface MediaIndexTag {
  category: MediaCategoryTag;
  mood: WorshipMood;
  tempo: WorshipTempo;
  themes: string[];
  palette: string;
  brightness: MediaBrightness;
  indexedAtMs: number;
  source: string;
}

export interface SongIndexTag {
  mood: WorshipMood;
  tempo: WorshipTempo;
  themes: string[];
  palette: string;
  seasonal?: string | null;
  indexedAtMs: number;
  source: string;
}

export interface AutoMatchReport {
  matchedVideos: number;
  matchedShaders: number;
  skipped: number;
  snapshot: import("./types").ProjectionSnapshot;
}
