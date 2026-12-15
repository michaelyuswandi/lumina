import type { ProjectionSnapshot } from "./types";

export interface EwScanReport { folderPath: string; totalFound: number; newCount: number; existingCount: number; sampleTitles: string[]; }
export interface ImportResult { added: number; updated: number; skipped: number; snapshot: ProjectionSnapshot; }
export interface StorageStats {
  dbPath: string; dbSizeBytes: number; mediaDir: string; mediaSizeBytes: number; externalMediaCount: number;
  songCount: number; videoClipCount: number; mediaCount: number; sampleCount: number;
  ephemeralSizeBytes: number; ephemeralCount: number;
}
export interface BibleVerse { version: string; book: string; bookOrder: number; chapter: number; verse: number; text: string; }
export interface BibleStatus { totalVerses: number; versions: string[]; }
export interface BibleBookInfo { book: string; bookOrder: number; chapters: number; }
export interface DisplayInfo { id: string; name: string; width: number; height: number; x: number; y: number; scaleFactor: number; isPrimary: boolean; }
export interface BundleExportReport { itemsCount: number; mediaCount: number; ephemeralCount: number; missingMediaCount: number; totalBytes: number; }
export interface BundleImportReport { itemsImported: number; mediaImported: number; ephemeralImported: number; snapshot: ProjectionSnapshot; }
