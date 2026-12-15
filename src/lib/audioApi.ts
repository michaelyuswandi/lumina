import { invoke } from "@tauri-apps/api/core";
import type { AudioEndMode, AudioTrackMeta } from "./audioTypes";
import type { LiveProjectionUpdate, ProjectionSnapshot } from "./types";

export const audioApi = {
  reorderAudioQueue: (fromIndex: number, toIndex: number) =>
    invoke<LiveProjectionUpdate>("reorder_audio_queue", { fromIndex, toIndex }),
  shuffleAudioQueue: () =>
    invoke<LiveProjectionUpdate>("shuffle_audio_queue"),
  setAudioDeckPrefs: (opts: { endMode?: AudioEndMode; crossfadeMs?: number }) =>
    invoke<LiveProjectionUpdate>("set_audio_deck_prefs", {
      endMode: opts.endMode ?? null,
      crossfadeMs: opts.crossfadeMs ?? null,
    }),
  saveAudioPlaylist: (opts: {
    id?: string | null;
    name: string;
    trackIds: string[];
    fadeMs?: number | null;
  }) =>
    invoke<ProjectionSnapshot>("save_audio_playlist", {
      id: opts.id ?? null,
      name: opts.name,
      trackIds: opts.trackIds,
      fadeMs: opts.fadeMs ?? null,
    }),
  loadAudioPlaylist: (playlistId: string, autoPlay = false) =>
    invoke<ProjectionSnapshot>("load_audio_playlist", { playlistId, autoPlay }),
  deleteAudioPlaylist: (playlistId: string) =>
    invoke<ProjectionSnapshot>("delete_audio_playlist", { playlistId }),
  setAudioTrackMeta: (mediaId: string, meta: AudioTrackMeta) =>
    invoke<LiveProjectionUpdate>("set_audio_track_meta", { mediaId, meta }),
  readAudioBytes: (mediaId: string) =>
    invoke<ArrayBuffer>("read_audio_bytes", { mediaId }),
};
