import { invoke } from "@tauri-apps/api/core";

export interface AiProviderConfig {
  baseUrl: string;
  apiKey: string;
  model: string;
  allowLiveControl: boolean;
}

export interface AiProbeResult {
  ok: boolean;
  endpoint: string;
  models: string[];
  activeModel: string;
  modelVerified: boolean;
  message: string;
}

export interface AiProviderPreset {
  id: "openai" | "gemini" | "ollama" | "custom";
  label: string;
  baseUrl: string;
  hintModel: string;
  requiresKey: boolean;
}

export const AI_PROVIDER_PRESETS: readonly AiProviderPreset[] = [
  { id: "openai", label: "OpenAI", baseUrl: "https://api.openai.com/v1", hintModel: "gpt-4.1-mini", requiresKey: true },
  { id: "gemini", label: "Gemini", baseUrl: "https://generativelanguage.googleapis.com/v1beta/openai", hintModel: "gemini-2.5-flash", requiresKey: true },
  { id: "ollama", label: "Ollama (Lokal)", baseUrl: "http://localhost:11434/v1", hintModel: "qwen2.5:14b", requiresKey: false },
  { id: "custom", label: "Custom", baseUrl: "", hintModel: "", requiresKey: true },
];

const CACHE_KEY = "lumina_ai_provider_config";

export const EMPTY_AI_CONFIG: AiProviderConfig = {
  baseUrl: "",
  apiKey: "",
  model: "",
  allowLiveControl: false,
};

export function loadAiConfigCache(): AiProviderConfig {
  try {
    const raw = localStorage.getItem(CACHE_KEY);
    if (!raw) return { ...EMPTY_AI_CONFIG };
    const parsed = JSON.parse(raw) as Partial<AiProviderConfig>;
    return {
      baseUrl: parsed.baseUrl ?? "",
      apiKey: parsed.apiKey ?? "",
      model: parsed.model ?? "",
      allowLiveControl: Boolean(parsed.allowLiveControl),
    };
  } catch {
    return { ...EMPTY_AI_CONFIG };
  }
}

export function saveAiConfigCache(cfg: AiProviderConfig): void {
  try {
    localStorage.setItem(CACHE_KEY, JSON.stringify(cfg));
  } catch {
    /* ignore storage failures */
  }
}

export const aiConfigApi = {
  getConfig: async (): Promise<AiProviderConfig> => {
    const cfg = await invoke<AiProviderConfig>("get_ai_config");
    saveAiConfigCache(cfg);
    return cfg;
  },
  saveConfig: async (config: AiProviderConfig): Promise<AiProviderConfig> => {
    const saved = await invoke<AiProviderConfig>("save_ai_config", { config });
    saveAiConfigCache(saved);
    if (typeof window !== "undefined") {
      window.dispatchEvent(new CustomEvent("lumina:ai-config-updated", { detail: saved }));
    }
    return saved;
  },
  probeModels: (baseUrl: string, apiKey: string, selectedModel?: string): Promise<AiProbeResult> =>
    invoke<AiProbeResult>("probe_ai_models", {
      baseUrl,
      apiKey,
      selectedModel: selectedModel?.trim() || null,
    }),
};
