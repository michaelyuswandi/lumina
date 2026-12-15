import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import { isTauriRuntime } from "./ipc";
import type {
  PresentationItem,
  ProjectionSnapshot,
  TransitionConfig,
  TransitionSpec,
} from "./types";

let cachedSystemFonts: string[] | null = null;
export async function listSystemFonts(): Promise<string[]> {
  if (cachedSystemFonts) return cachedSystemFonts;
  if (!isTauriRuntime) return [];
  try {
    cachedSystemFonts = await invoke<string[]>("list_system_fonts");
    return cachedSystemFonts;
  } catch {
    return [];
  }
}

export const presentationApi = {
  upsertPresentationDeck: (item: PresentationItem, addToSchedule = false, applyToLive = false) =>
    invoke<ProjectionSnapshot>("upsert_presentation_deck", { item, addToSchedule, applyToLive }),

  updateDeckSettings: (
    itemId: string,
    opts: {
      sendToStream?: boolean;
      loopEnabled?: boolean;
      loopIntervalSec?: number;
      transition?: TransitionSpec | null;
    },
  ) =>
    invoke<ProjectionSnapshot>("update_deck_settings", {
      itemId,
      sendToStream: opts.sendToStream ?? null,
      loopEnabled: opts.loopEnabled ?? null,
      loopIntervalSec: opts.loopIntervalSec ?? null,
      transition: opts.transition === undefined ? null : opts.transition,
    }),

  toggleSlideStream: (itemId: string, slideIndex: number, sendToStream: boolean | null) =>
    invoke<ProjectionSnapshot>("toggle_slide_stream", { itemId, slideIndex, sendToStream }),

  setSlideTransitions: (
    itemId: string,
    slideIndex: number,
    opts: { transitionIn?: TransitionSpec | null; transitionOut?: TransitionSpec | null },
  ) =>
    invoke<ProjectionSnapshot>("set_slide_transitions", {
      itemId,
      slideIndex,
      transitionIn: opts.transitionIn === undefined ? null : opts.transitionIn,
      transitionOut: opts.transitionOut === undefined ? null : opts.transitionOut,
    }),

  updateTransitionsConfig: (config: TransitionConfig) =>
    invoke<ProjectionSnapshot>("update_transitions_config", { config }),

  createPresentationFromMedia: (title: string, mediaIds: string[], addToSchedule = true) =>
    invoke<ProjectionSnapshot>("create_presentation_from_media", { title, mediaIds, addToSchedule }),

  savePdfDeckToLibrary: (
    deckId: string,
    title: string,
    slideMediaIds: string[],
    addToSchedule = true,
  ) => invoke<ProjectionSnapshot>("save_pdf_deck_to_library", { deckId, title, slideMediaIds, addToSchedule }),

  importPptxDeck: (filePath: string, addToSchedule = true) =>
    invoke<ProjectionSnapshot>("import_pptx_deck", { filePath, addToSchedule }),

  importKeynoteDeck: (filePath: string, addToSchedule = true) =>
    invoke<ProjectionSnapshot>("import_keynote_deck", { filePath, addToSchedule }),

  importDeckMediaFiles: (paths: string[], addToSchedule = true) =>
    invoke<ProjectionSnapshot>("import_deck_media_files", { paths, addToSchedule }),

  aiChatCompletion: (opts: {
    baseUrl: string;
    apiKey: string;
    model: string;
    systemPrompt: string;
    userPrompt: string;
  }) => invoke<string>("ai_chat_completion", opts),

  aiListModels: (baseUrl: string, apiKey: string) =>
    invoke<string[]>("ai_list_models", { baseUrl, apiKey }),

  createHtmlSlideDeck: (
    name: string,
    source: string,
    addToSchedule = true,
    browserWindow = false,
  ) => invoke<ProjectionSnapshot>("create_html_slide_deck", { name, source, addToSchedule, browserWindow }),

  controlLiveHtml: (opts: {
    action: string;
    slideIndex?: number | null;
    xPct?: number | null;
    yPct?: number | null;
    key?: string | null;
    url?: string | null;
    browserWindow?: boolean | null;
  }) =>
    invoke("control_live_html", {
      action: opts.action,
      slideIndex: opts.slideIndex ?? null,
      xPct: opts.xPct ?? null,
      yPct: opts.yPct ?? null,
      key: opts.key ?? null,
      url: opts.url ?? null,
      browserWindow: opts.browserWindow ?? null,
    }),

  reportHtmlDeckMeta: (mediaId: string, totalSlides: number, currentSlide: number) =>
    invoke("report_html_deck_meta", { mediaId, totalSlides, currentSlide }),

  importMotionLyricPack: (
    title: string,
    paths: string[],
    blendMode: "alpha" | "screen" | "lighten",
    autoTranscodeAlpha = true,
    addToSchedule = true,
  ) =>
    invoke<ProjectionSnapshot>("import_motion_lyric_pack", {
      title,
      paths,
      blendMode,
      autoTranscodeAlpha,
      addToSchedule,
    }),

  updateSlideForeground: (
    itemId: string,
    slideIndex: number,
    opts: {
      foregroundMediaId?: string | null;
      foregroundBlendMode?: "alpha" | "screen" | "lighten" | null;
      foregroundLoop?: boolean | null;
    },
  ) =>
    invoke<ProjectionSnapshot>("update_slide_foreground", {
      itemId,
      slideIndex,
      foregroundMediaId: opts.foregroundMediaId === undefined ? null : (opts.foregroundMediaId ?? ""),
      foregroundBlendMode: opts.foregroundBlendMode === undefined ? null : (opts.foregroundBlendMode ?? ""),
      foregroundLoop: opts.foregroundLoop === undefined ? null : opts.foregroundLoop,
    }),
};

export async function pickMotionLyricVideos(): Promise<string[]> {
  const selected = await open({
    title: "Select Motion Lyric Videos (Alpha .mov/.webm or Black-BG .mp4)",
    multiple: true,
    filters: [
      { name: "Motion Lyric Videos", extensions: ["mp4", "mov", "webm", "m4v"] },
    ],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function pickPresentationFiles(): Promise<string[]> {
  const selected = await open({
    title: "Import Presentation (PDF, PowerPoint, Keynote, Images, or Video)",
    multiple: true,
    filters: [
      {
        name: "Presentations & Slide Media",
        extensions: ["pdf", "pptx", "key", "html", "htm", "png", "jpg", "jpeg", "webp", "mp4", "mov", "m4v", "webm"],
      },
      { name: "HTML Slides (.html)", extensions: ["html", "htm"] },
      { name: "PDF Slides (.pdf)", extensions: ["pdf"] },
      { name: "PowerPoint (.pptx)", extensions: ["pptx"] },
      { name: "Apple Keynote (.key)", extensions: ["key"] },
      { name: "Images & Videos", extensions: ["png", "jpg", "jpeg", "webp", "mp4", "mov", "m4v", "webm"] },
    ],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}
