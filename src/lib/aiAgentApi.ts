import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "./ipc";
import type { ProjectionSnapshot } from "./types";

export interface AgentTaskItem {
  id: string;
  title: string;
  status: "pending" | "in_progress" | "done" | "failed" | string;
}

export interface AgentStepLog {
  stepId: string;
  tool: string;
  status: "running" | "done" | "failed" | "denied" | string;
  summary: string;
  detail?: string;
}

export interface AgentChatMessage {
  role: "user" | "assistant";
  content: string;
  runId?: string;
  steps?: AgentStepLog[];
  thoughts?: string[];
  contextNote?: string;
  canUndo?: boolean;
  undone?: boolean;
}

export interface AiAgentRunResult {
  reply: string;
  tasks: AgentTaskItem[];
  steps: AgentStepLog[];
  thoughts?: string[];
  contextNote?: string;
  canUndo?: boolean;
  aborted: boolean;
}

export interface AgentEventPayload {
  runId: string;
  kind: "plan" | "token" | "thought" | "step_start" | "step_done" | "approval_request" | "done" | "error";
  tasks?: AgentTaskItem[];
  step?: AgentStepLog;
  stepId?: string;
  tool?: string;
  summary?: string;
  detail?: string;
  text?: string;
  delta?: string;
  reply?: string;
  aborted?: boolean;
}

export const aiAgentApi = {
  run: (opts: {
    runId: string;
    messages: Array<{ role: string; content: string }>;
    allowLiveControl?: boolean;
  }) => invoke<AiAgentRunResult>("run_ai_agent", opts),
  stop: () => invoke<void>("stop_ai_agent"),
  approve: (approved: boolean) => invoke<void>("approve_ai_agent_action", { approved }),
  undo: (runId?: string) => invoke<ProjectionSnapshot>("undo_ai_agent_run", { runId: runId ?? null }),
  onEvent: (handler: (ev: AgentEventPayload) => void): Promise<UnlistenFn> => {
    if (!isTauriRuntime) return Promise.resolve(() => {});
    return listen<AgentEventPayload>("ai:agent-event", (e) => handler(e.payload));
  },
};
