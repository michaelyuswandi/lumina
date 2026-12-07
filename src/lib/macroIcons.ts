import type { IconName } from "../components/ui/IconPaths";

export const MACRO_ICON_OPTIONS: Array<{ key: string; icon: IconName; label: string }> = [
  { key: "zap", icon: "zap", label: "Trigger" },
  { key: "timer", icon: "timer", label: "Pre-Service / Timer" },
  { key: "music", icon: "music", label: "Worship / Audio" },
  { key: "book-open", icon: "book-open", label: "Sermon / Bible" },
  { key: "sparkles", icon: "sparkles", label: "Closing / Props" },
  { key: "video", icon: "video", label: "Media / Video" },
];

const LEGACY_EMOJI_TO_ICON: Record<string, IconName> = {
  "⚡": "zap",
  "⏳": "timer",
  "🎵": "music",
  "📖": "book-open",
  "✨": "sparkles",
  "🎬": "video",
};

/** Resolve stored macro icon (legacy emoji or IconName) into a vector IconName. */
export function resolveMacroIconName(raw: string | null | undefined): IconName {
  if (!raw) return "zap";
  if (raw in LEGACY_EMOJI_TO_ICON) return LEGACY_EMOJI_TO_ICON[raw];
  const found = MACRO_ICON_OPTIONS.find((o) => o.key === raw);
  return found ? found.icon : "zap";
}
