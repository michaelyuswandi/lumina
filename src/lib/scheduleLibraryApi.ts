import { invoke } from "@tauri-apps/api/core";
import type { ProjectionSnapshot } from "./types";

export interface ActiveScheduleMeta {
  id: string | null;
  name: string | null;
  filePath: string | null;
}

export interface SavedScheduleMeta {
  id: string;
  name: string;
  updatedAtMs: number;
  itemCount: number;
}

export interface ScheduleLibraryState {
  active: ActiveScheduleMeta;
  items: SavedScheduleMeta[];
}

export interface ScheduleLoadResult extends ScheduleLibraryState {
  snapshot: ProjectionSnapshot;
}

export const scheduleLibraryApi = {
  getLibrary: () => invoke<ScheduleLibraryState>("get_schedule_library"),
  setActiveFilePath: (filePath: string | null) =>
    invoke<ActiveScheduleMeta>("set_active_schedule_file_path", { filePath }),
  saveToLibrary: (id: string | null, name: string) =>
    invoke<ScheduleLibraryState>("save_schedule_to_library", { id, name }),
  loadSaved: (id: string) => invoke<ScheduleLoadResult>("load_saved_schedule", { id }),
  renameSaved: (id: string, name: string) =>
    invoke<ScheduleLibraryState>("rename_saved_schedule", { id, name }),
  duplicateSaved: (id: string) =>
    invoke<ScheduleLibraryState>("duplicate_saved_schedule", { id }),
  deleteSaved: (id: string) => invoke<ScheduleLibraryState>("delete_saved_schedule", { id }),
  newBlank: () => invoke<ScheduleLoadResult>("new_blank_schedule"),
};
