import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "./ipc";

export interface McpStatus {
  enabled: boolean;
  running: boolean;
  port: number;
  url: string;
  lanUrls: string[];
  bearerToken: string;
  allowLiveControl: boolean;
  allowLan: boolean;
  prepToolCount: number;
  liveToolCount: number;
  error: string | null;
  lastActivity: string | null;
}

export const mcpApi = {
  getStatus: () => invoke<McpStatus>("get_mcp_status"),
  updateConfig: (opts: { enabled: boolean; port: number; allowLiveControl: boolean; allowLan?: boolean }) =>
    invoke<McpStatus>("update_mcp_config", opts),
  regenerateToken: () => invoke<McpStatus>("regenerate_mcp_token"),
  onActivity: (handler: (message: string) => void): Promise<UnlistenFn> => {
    if (!isTauriRuntime) return Promise.resolve(() => {});
    return listen<string>("mcp:activity", (e) => handler(e.payload));
  },
};
