<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import type { BgFitMode, SlideTheme, TextAlignMode } from "../../lib/types";

  interface StyleOverrideInfo {
    itemId: string;
    label: string;
    canResetTemplate: boolean;
  }

  interface Props {
    theme: SlideTheme;
    overrideInfo?: StyleOverrideInfo | null;
    onResetItemTemplate?: (itemId: string) => void;
    onUpdateTheme: (theme: SlideTheme, persist?: boolean) => void;
    onOpenTemplates: () => void;
    onOpenSettings: () => void;
  }

  let {
    theme,
    overrideInfo = null,
    onResetItemTemplate,
    onUpdateTheme,
    onOpenTemplates,
    onOpenSettings,
  }: Props = $props();

  const bgRates = [0.5, 0.75, 1, 1.25];
  const THROTTLE_MS = 50;

  let draft = $state<SlideTheme>(untrack(() => ({ ...theme })));
  let dragging = $state(false);
  let lastEmitAt = 0;
  let pendingTimer: ReturnType<typeof setTimeout> | null = null;
  let pendingTheme: SlideTheme | null = null;

  $effect(() => {
    const incoming = theme;
    if (!untrack(() => dragging)) {
      draft = { ...incoming };
    }
  });

  function clearPending() {
    if (pendingTimer) {
      clearTimeout(pendingTimer);
      pendingTimer = null;
    }
    pendingTheme = null;
  }

  function scheduleLiveUpdate(next: SlideTheme) {
    draft = next;
    dragging = true;
    const now = performance.now();
    const elapsed = now - lastEmitAt;
    if (elapsed >= THROTTLE_MS) {
      clearPending();
      lastEmitAt = now;
      onUpdateTheme(next, false);
      return;
    }
    pendingTheme = next;
    if (!pendingTimer) {
      pendingTimer = setTimeout(() => {
        pendingTimer = null;
        if (pendingTheme) {
          const toSend = pendingTheme;
          pendingTheme = null;
          lastEmitAt = performance.now();
          onUpdateTheme(toSend, false);
        }
      }, THROTTLE_MS - elapsed);
    }
  }

  function commitUpdate(next: SlideTheme) {
    clearPending();
    dragging = false;
    draft = next;
    lastEmitAt = performance.now();
    onUpdateTheme(next, true);
  }

  onDestroy(() => {
    if (pendingTheme) {
      const toSend = pendingTheme;
      clearPending();
      onUpdateTheme(toSend, true);
    } else {
      clearPending();
    }
  });
</script>

<section class="theme-strip">
  <div class="pane-header">
    <span title="Adjustments persist to the active Global Style">Quick Display · Global</span>
    <div class="hdr-acts">
      <button class="more-btn" onclick={onOpenTemplates}>Styles…</button>
      <button class="more-btn" onclick={onOpenSettings}>More…</button>
    </div>
  </div>
  {#if overrideInfo}
    <div class="override-banner" title="Quick Display mengatur tema global. Lagu aktif saat ini memakai style sendiri.">
      <span class="override-text">{overrideInfo.label}</span>
      {#if overrideInfo.canResetTemplate && onResetItemTemplate}
        <button
          type="button"
          class="override-btn"
          onclick={() => onResetItemTemplate(overrideInfo.itemId)}
        >
          Pakai Global
        </button>
      {/if}
    </div>
  {/if}
  <div class="theme-grid">
    <label class="ctrl">
      <span>Size</span>
      <input
        type="range"
        min="34"
        max="84"
        step="2"
        value={draft.fontSizePx}
        oninput={(e) => scheduleLiveUpdate({ ...draft, fontSizePx: Number(e.currentTarget.value) })}
        onchange={(e) => commitUpdate({ ...draft, fontSizePx: Number(e.currentTarget.value) })}
      />
      <span class="val tabular">{draft.fontSizePx}px</span>
    </label>
    <label class="ctrl">
      <span>Dim</span>
      <input
        type="range"
        min="0"
        max="0.85"
        step="0.05"
        value={draft.scrimOpacity}
        oninput={(e) => scheduleLiveUpdate({ ...draft, scrimOpacity: Number(e.currentTarget.value) })}
        onchange={(e) => commitUpdate({ ...draft, scrimOpacity: Number(e.currentTarget.value) })}
      />
      <span class="val tabular">{Math.round(draft.scrimOpacity * 100)}%</span>
    </label>
    <label class="ctrl">
      <span>BG Blur</span>
      <input
        type="range"
        min="0"
        max="12"
        step="1"
        value={draft.bgBlurPx ?? 0}
        oninput={(e) => scheduleLiveUpdate({ ...draft, bgBlurPx: Number(e.currentTarget.value) })}
        onchange={(e) => commitUpdate({ ...draft, bgBlurPx: Number(e.currentTarget.value) })}
      />
      <span class="val tabular">{draft.bgBlurPx ?? 0}px</span>
    </label>
    <div class="align-row">
      <span>Align</span>
      <div class="seg">
        {#each ["top", "center", "lower"] as pos (pos)}
          <button
            class="seg-btn"
            class:active={draft.textAlign === pos}
            onclick={() => commitUpdate({ ...draft, textAlign: pos as TextAlignMode })}
          >
            {pos === "top" ? "Top" : pos === "center" ? "Center" : "Lower"}
          </button>
        {/each}
      </div>
    </div>
    <div class="align-row">
      <span>Motion BG</span>
      <div class="row-right">
        <div class="seg" title="Background Fit Mode">
          {#each [
            { id: "cover", label: "Fill" },
            { id: "contain", label: "Fit" },
          ] as f (f.id)}
            <button
              class="seg-btn"
              class:active={(draft.bgFit ?? "cover") === f.id}
              onclick={() => commitUpdate({ ...draft, bgFit: f.id as BgFitMode })}
            >
              {f.label}
            </button>
          {/each}
        </div>
        <select
          class="rate-select tabular"
          title="Motion Background Loop Speed"
          value={String(draft.bgPlaybackRate ?? 1)}
          onchange={(e) =>
            commitUpdate({ ...draft, bgPlaybackRate: Number(e.currentTarget.value) })}
        >
          {#each bgRates as r (r)}
            <option value={String(r)}>{r}x</option>
          {/each}
        </select>
      </div>
    </div>
  </div>
</section>

<style>
  .theme-strip { border-top: 1px solid var(--border-hairline); }
  .hdr-acts { display: flex; gap: 10px; }
  .more-btn { border: none; background: transparent; color: var(--accent-preview); font-size: 11px; text-transform: none; cursor: pointer; padding: 0; }
  .more-btn:hover { text-decoration: underline; }
  .override-banner {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
    padding: 5px 12px;
    background: rgba(245, 158, 11, 0.1);
    border-bottom: 1px solid rgba(245, 158, 11, 0.25);
    font-size: 10.5px;
    color: #fbbf24;
  }
  .override-text { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .override-btn {
    flex-shrink: 0;
    height: 19px;
    padding: 0 7px;
    border: 1px solid rgba(245, 158, 11, 0.45);
    border-radius: 4px;
    background: rgba(245, 158, 11, 0.16);
    color: #fde68a;
    font-size: 10px;
    font-weight: 600;
    cursor: pointer;
  }
  .override-btn:hover { background: rgba(245, 158, 11, 0.28); }
  .theme-grid { padding: 8px 12px 10px; display: flex; flex-direction: column; gap: 6px; }
  .ctrl, .align-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 11.5px; color: var(--text-secondary); }
  .ctrl input { flex: 1; min-width: 0; accent-color: var(--accent-preview); }
  .val { width: 34px; text-align: right; font-family: var(--font-mono); font-size: 10.5px; }
  .row-right { display: flex; align-items: center; gap: 5px; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-well); }
  .seg-btn { height: 22px; padding: 0 8px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .rate-select { height: 22px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 10.5px; outline: none; }
</style>
