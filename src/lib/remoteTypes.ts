export type RemoteRole = "clicker" | "assistant" | "full";

export interface RemoteConfig {
  enabled: boolean;
  liveLocked: boolean;
  clickerPin: string;
  assistantPin: string;
  fullPin: string;
  allowPropsControl?: boolean;
}

export interface RemoteSessionInfo {
  id: string;
  deviceName: string;
  role: RemoteRole;
  connectedAtMs: number;
  lastSeenMs: number;
}

export interface WebServerStatus {
  running: boolean;
  port: number;
  lanIps: string[];
  activeClients: number;
  error: string | null;
}
