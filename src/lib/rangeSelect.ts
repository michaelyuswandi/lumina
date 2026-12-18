export interface RangeClickOutcome {
  selected: string[];
  anchorId: string | null;
  handled: boolean;
}

/**
 * Computes multi-select / range-select state for Shift+Click and Cmd/Ctrl+Click.
 * Plain clicks return `handled: false` so the caller can perform its primary action.
 */
export function applyRangeClick(
  orderedIds: readonly string[],
  selected: readonly string[],
  anchorId: string | null,
  clickedId: string,
  e: { shiftKey?: boolean; metaKey?: boolean; ctrlKey?: boolean },
  isSelectable?: (id: string) => boolean,
): RangeClickOutcome {
  const canPick = (id: string) => !isSelectable || isSelectable(id);
  const mod = Boolean(e.metaKey || e.ctrlKey);

  if (e.shiftKey) {
    const fallback = anchorId && orderedIds.includes(anchorId)
      ? anchorId
      : selected.find((id) => orderedIds.includes(id)) ?? clickedId;
    const i1 = orderedIds.indexOf(fallback);
    const i2 = orderedIds.indexOf(clickedId);
    if (i1 >= 0 && i2 >= 0) {
      const [lo, hi] = i1 <= i2 ? [i1, i2] : [i2, i1];
      const range = orderedIds.slice(lo, hi + 1).filter(canPick);
      const next = mod ? Array.from(new Set([...selected, ...range])) : range;
      return { selected: next, anchorId: fallback, handled: true };
    }
  }

  if (mod) {
    if (!canPick(clickedId)) return { selected: [...selected], anchorId, handled: true };
    const exists = selected.includes(clickedId);
    const next = exists ? selected.filter((id) => id !== clickedId) : [...selected, clickedId];
    return { selected: next, anchorId: clickedId, handled: true };
  }

  return { selected: [], anchorId: clickedId, handled: false };
}

export function pruneSelection(selected: readonly string[], validIds: readonly string[]): string[] | null {
  if (selected.length === 0) return null;
  const set = new Set(validIds);
  const next = selected.filter((id) => set.has(id));
  return next.length === selected.length ? null : next;
}

export function isSelectionEditableTarget(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null;
  if (!el) return false;
  const tag = el.tagName;
  if (tag === "TEXTAREA" || tag === "SELECT" || el.isContentEditable) return true;
  if (tag === "INPUT") {
    const type = (el as HTMLInputElement).type;
    return type !== "button" && type !== "submit" && type !== "checkbox";
  }
  return false;
}

export interface LibSelectionKeyOpts {
  hasSelection: boolean;
  onSelectAll: () => void;
  onTriggerDelete: () => void;
}

/**
 * Handles Cmd/Ctrl+A (select all) and Delete/Backspace inside a library pane.
 */
export function handleLibSelectionKey(
  e: KeyboardEvent,
  opts: LibSelectionKeyOpts,
): boolean {
  if (isSelectionEditableTarget(e.target)) return false;
  if ((e.metaKey || e.ctrlKey) && !e.altKey && !e.shiftKey && e.key.toLowerCase() === "a") {
    e.preventDefault();
    e.stopPropagation();
    opts.onSelectAll();
    return true;
  }
  if (opts.hasSelection && (e.key === "Backspace" || e.key === "Delete") && !e.metaKey && !e.ctrlKey && !e.altKey) {
    e.preventDefault();
    e.stopPropagation();
    opts.onTriggerDelete();
    return true;
  }
  return false;
}

export function libSelectionKeys(node: HTMLElement, opts: LibSelectionKeyOpts) {
  let current = opts;
  const onKeydown = (e: KeyboardEvent) => { handleLibSelectionKey(e, current); };
  node.addEventListener("keydown", onKeydown);
  return {
    update(next: LibSelectionKeyOpts) { current = next; },
    destroy() { node.removeEventListener("keydown", onKeydown); },
  };
}
