export type AudioEndMode = "next" | "loop" | "stop";
export type AudioChannelMode = "stereo" | "mono" | "leftOnly" | "rightOnly";

export interface AudioCueMarker {
  id: string;
  timeSec: number;
  label: string;
  color: string;
}

export type MediaScaleMode = "cover" | "contain" | "fill";
export type MediaAlignX = "left" | "center" | "right";
export type MediaAlignY = "top" | "center" | "bottom";

export interface AudioTrackMeta {
  durationSec?: number | null;
  trimStartSec?: number | null;
  trimEndSec?: number | null;
  fadeInMs?: number | null;
  fadeOutMs?: number | null;
  cueMarkers?: AudioCueMarker[];
  channelMode?: AudioChannelMode;
  gainL?: number | null;
  gainR?: number | null;
  playbackRate?: number | null;
  scaleMode?: MediaScaleMode | null;
  rotateDeg?: number | null;
  flipH?: boolean | null;
  flipV?: boolean | null;
  alignX?: MediaAlignX | null;
  alignY?: MediaAlignY | null;
  cropTop?: number | null;
  cropRight?: number | null;
  cropBottom?: number | null;
  cropLeft?: number | null;
  overlayColor?: string | null;
  overlayOpacity?: number | null;
  luxoraTimelineSync?: boolean;
  luxoraSyncOverride?: boolean | null;
  autoGainDb?: number | null;
}

export interface AudioPlaylist {
  id: string;
  name: string;
  trackIds: string[];
  fadeMs?: number | null;
}

export interface AudioDeckState {
  trackId: string | null;
  playing: boolean;
  looping: boolean;
  volume: number;
  fadeOutNonce: number;
  seekNonce: number;
  seekSeconds: number;
  queue: string[];
  queueIndex: number;
  repeatAll: boolean;
  endMode?: AudioEndMode;
  crossfadeMs?: number;
  activePlaylistId?: string | null;
}
