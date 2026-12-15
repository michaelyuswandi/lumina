import { invoke } from "@tauri-apps/api/core";
import type { ProjectionSnapshot } from "./types";
import type { AutoMatchReport, MediaIndexTag, SongIndexTag, WorshipTempo } from "./bgIndexTypes";

export function saveMediaIndexTags(
  entries: [string, MediaIndexTag][],
  applyGroups = true,
): Promise<ProjectionSnapshot> {
  return invoke("save_media_index_tags", { entries, applyGroups });
}

export function saveSongIndexTags(
  entries: [string, SongIndexTag][],
  applyGroups = true,
): Promise<ProjectionSnapshot> {
  return invoke("save_song_index_tags", { entries, applyGroups });
}

export function setSongTempo(itemId: string, tempo: WorshipTempo): Promise<ProjectionSnapshot> {
  return invoke("set_song_tempo", { itemId, tempo });
}

export function autoMatchScheduleBackgrounds(
  overwriteExisting = false,
  allowShaderFallback = true,
): Promise<AutoMatchReport> {
  return invoke("auto_match_schedule_backgrounds", { overwriteExisting, allowShaderFallback });
}

export function aiVisionCompletion(params: {
  baseUrl: string;
  apiKey: string;
  model: string;
  systemPrompt: string;
  userPrompt: string;
  imageDataUrls?: string[] | null;
}): Promise<string> {
  return invoke("ai_chat_completion", {
    baseUrl: params.baseUrl,
    apiKey: params.apiKey,
    model: params.model,
    systemPrompt: params.systemPrompt,
    userPrompt: params.userPrompt,
    imageDataUrls: params.imageDataUrls ?? null,
  });
}
