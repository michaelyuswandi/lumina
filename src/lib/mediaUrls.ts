const isWindows = navigator.userAgent.includes("Windows");
export const isTauriRuntime =
  typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export function mediaUrl(assetId: string | null | undefined): string | null {
  if (!assetId) return null;
  if (!isTauriRuntime) return `/api/media/${assetId}`;
  return isWindows
    ? `http://media.localhost/asset/${assetId}`
    : `media://localhost/asset/${assetId}`;
}

export function thumbUrl(assetId: string | null | undefined): string | null {
  if (!assetId) return null;
  if (!isTauriRuntime) return `/api/thumb/${assetId}`;
  return isWindows
    ? `http://media.localhost/thumb/${assetId}`
    : `media://localhost/thumb/${assetId}`;
}

export function fontStack(key: string): string {
  switch (key) {
    case "serif":
      return '"Merriweather", "New York", Georgia, "Times New Roman", serif';
    case "geometric":
      return '"Montserrat", "Avenir Next", "Segoe UI", sans-serif';
    case "condensed":
      return '"DIN Condensed", "Oswald", "Arial Narrow", "Helvetica Neue", sans-serif';
    case "system":
    case "":
      return 'var(--font-display)';
    default:
      return `"${key.replace(/"/g, "")}", var(--font-display)`;
  }
}
