import { open, save } from "@tauri-apps/plugin-dialog";
import type { MediaKind } from "./types";

export async function pickMediaFiles(kind: MediaKind | "all"): Promise<string[]> {
  if (kind === "all") {
    const selected = await open({
      multiple: true,
      filters: [
        {
          name: "All Media (Video, Image, Audio)",
          extensions: [
            "mp4", "mov", "m4v", "webm", "mkv", "wmv", "avi",
            "png", "jpg", "jpeg", "webp",
            "mp3", "wav", "m4a", "aac", "ogg", "flac",
          ],
        },
        { name: "Videos", extensions: ["mp4", "mov", "m4v", "webm", "mkv", "wmv", "avi"] },
        { name: "Images", extensions: ["png", "jpg", "jpeg", "webp"] },
        { name: "Audio", extensions: ["mp3", "wav", "m4a", "aac", "ogg", "flac"] },
      ],
    });
    if (!selected) return [];
    return Array.isArray(selected) ? selected : [selected];
  }
  const filterMap: Record<MediaKind, { name: string; extensions: string[] }> = {
    bgVideo: { name: "Video Backgrounds", extensions: ["mp4", "mov", "m4v", "webm", "mkv", "wmv"] },
    bgImage: { name: "Image Backgrounds", extensions: ["png", "jpg", "jpeg", "webp"] },
    clipVideo: { name: "Video Clips", extensions: ["mp4", "mov", "m4v", "webm", "mkv", "wmv"] },
    audio: { name: "Audio Files", extensions: ["mp3", "wav", "m4a", "aac", "ogg", "flac"] },
    logo: {
      name: "Church Logo (Image or Video)",
      extensions: ["png", "jpg", "jpeg", "webp", "svg", "mp4", "mov", "m4v", "webm", "mkv", "wmv"],
    },
    liveInput: { name: "HTML Web Page", extensions: ["html", "htm"] },
  };
  const selected = await open({ multiple: kind !== "logo", filters: [filterMap[kind]] });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function pickDirectory(title: string): Promise<string | null> {
  const selected = await open({ directory: true, multiple: false, title });
  return typeof selected === "string" ? selected : null;
}

export async function pickExportBundlePath(): Promise<string | null> {
  return save({
    title: "Export Portable Service Bundle (.lumina)",
    defaultPath: "sunday-service.lumina",
    filters: [{ name: "Lumina Service Bundle", extensions: ["lumina"] }],
  });
}

export async function pickSaveSchedulePath(): Promise<string | null> {
  return save({
    title: "Save Lumina Schedule JSON",
    defaultPath: "sunday-service.lumina.json",
    filters: [{ name: "Lumina Schedule JSON", extensions: ["json"] }],
  });
}

export async function pickOpenSchedulePath(): Promise<string | null> {
  const res = await open({
    title: "Open Service Bundle (.lumina) or Schedule (.json)",
    multiple: false,
    filters: [
      { name: "Lumina Service Bundle / Schedule", extensions: ["lumina", "json"] },
      { name: "Portable Bundle (.lumina)", extensions: ["lumina"] },
      { name: "Schedule JSON (.json)", extensions: ["json"] },
    ],
  });
  return typeof res === "string" ? res : null;
}

export async function pickSongFiles(): Promise<string[]> {
  const selected = await open({
    title: "Select Song Files to Import",
    multiple: true,
    filters: [
      {
        name: "All Supported Song Formats",
        extensions: [
          "txt", "usr",
          "cho", "chopro", "chordpro", "crd",
          "show", "json",
          "xml", "opensong",
          "sng",
          "pro", "pro5", "pro6", "probundle",
          "vpc",
        ],
      },
      { name: "SongSelect / Text (.txt, .usr)", extensions: ["txt", "usr"] },
      { name: "ChordPro (.cho, .chordpro, .crd)", extensions: ["cho", "chopro", "chordpro", "crd"] },
      { name: "FreeShow (.show, .json)", extensions: ["show", "json"] },
      { name: "OpenLyrics / OpenSong (.xml, .opensong)", extensions: ["xml", "opensong"] },
      { name: "ProPresenter 5/6/7 (.pro, .pro5, .pro6, .proBundle)", extensions: ["pro", "pro5", "pro6", "probundle"] },
      { name: "SongBeamer / VideoPsalm (.sng, .vpc)", extensions: ["sng", "vpc"] },
      { name: "All Files (incl. OpenSong)", extensions: ["*"] },
    ],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function pickOpenLpDbFile(): Promise<string | null> {
  const res = await open({
    title: "Select OpenLP Database (songs.sqlite)",
    multiple: false,
    filters: [{ name: "OpenLP SQLite Database", extensions: ["sqlite", "db"] }],
  });
  return typeof res === "string" ? res : null;
}

export async function pickTxtSongFiles(): Promise<string[]> {
  return pickSongFiles();
}

export async function pickBackupDbPath(): Promise<string | null> {
  return save({
    title: "Export Lumina Database Backup",
    defaultPath: "lumina-backup.db",
    filters: [{ name: "SQLite Database", extensions: ["db"] }],
  });
}

export async function pickRestoreDbPath(): Promise<string | null> {
  const res = await open({
    title: "Restore Lumina Database (.db)",
    multiple: false,
    filters: [{ name: "SQLite Database Backup", extensions: ["db", "sqlite", "bak"] }],
  });
  return typeof res === "string" ? res : null;
}

export async function pickFullBackupZipPath(): Promise<string | null> {
  return save({
    title: "Export Full Backup (Database + Media)",
    defaultPath: "lumina-full-backup.zip",
    filters: [{ name: "ZIP Full Backup", extensions: ["zip"] }],
  });
}

export async function pickBibleFile(): Promise<string | null> {
  const res = await open({
    title: "Import Bible File (XML / XML.GZ / JSON / TXT)",
    multiple: false,
    filters: [{ name: "Bible Data", extensions: ["xml", "gz", "json", "txt", "tsv"] }],
  });
  return typeof res === "string" ? res : null;
}

export async function pickPdfFiles(): Promise<string[]> {
  const selected = await open({
    title: "Add PDF Presentation to Schedule",
    multiple: true,
    filters: [{ name: "PDF Presentation", extensions: ["pdf"] }],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function pickHtmlFile(): Promise<string | null> {
  const res = await open({
    title: "Select Local HTML Page",
    multiple: false,
    filters: [{ name: "HTML Web Page", extensions: ["html", "htm"] }],
  });
  return typeof res === "string" ? res : null;
}
