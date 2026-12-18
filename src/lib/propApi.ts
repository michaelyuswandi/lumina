import { invoke } from "@tauri-apps/api/core";
import type { PropItem, PropRouting, SchedulePropCue } from "./propTypes";
import type { ProjectionSnapshot } from "./types";

export const propApi = {
  upsertProp: (prop: PropItem): Promise<ProjectionSnapshot> =>
    invoke("upsert_prop", { prop }),
  deleteProp: (propId: string): Promise<ProjectionSnapshot> =>
    invoke("delete_prop", { propId }),
  deletePropsMany: (propIds: string[]): Promise<ProjectionSnapshot> =>
    invoke("delete_props_many", { propIds }),
  duplicateProp: (propId: string): Promise<ProjectionSnapshot> =>
    invoke("duplicate_prop", { propId }),
  toggleProp: (propId: string, active?: boolean): Promise<ProjectionSnapshot> =>
    invoke("toggle_prop", { propId, active: active ?? null }),
  clearAllProps: (groupFilter?: string | null): Promise<ProjectionSnapshot> =>
    invoke("clear_all_props", { groupFilter: groupFilter ?? null }),
  updatePropRouting: (propId: string, routing: PropRouting): Promise<ProjectionSnapshot> =>
    invoke("update_prop_routing", { propId, routing }),
  reorderProps: (orderedIds: string[]): Promise<ProjectionSnapshot> =>
    invoke("reorder_props", { orderedIds }),
  setSchedulePropCues: (entryId: string, cues: SchedulePropCue[]): Promise<ProjectionSnapshot> =>
    invoke("set_schedule_prop_cues", { entryId, cues }),
};
