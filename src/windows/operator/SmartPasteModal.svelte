<script lang="ts">
  import { tick } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import { api } from "../../lib/ipc";
  import { parseSmartPaste } from "../../lib/smartPaste";
  import type { ProjectionSnapshot } from "../../lib/types";

  interface Props {
    open: boolean;
    existingIds: string[];
    onClose: () => void;
    onSaved: (snap: ProjectionSnapshot, notice: string, newItemId?: string) => void;
  }

  let { open, existingIds, onClose, onSaved }: Props = $props();

  let rawText = $state("");
  let titleOverride = $state("");
  let authorOverride = $state("");
  let linesPerSlide = $state(2);
  let stripChords = $state(true);
  let saving = $state(false);
  let errorMsg = $state<string | null>(null);
  let textareaEl = $state<HTMLTextAreaElement | null>(null);

  let parsed = $derived(parseSmartPaste(rawText, { linesPerSlide, stripChords }));
  let effectiveTitle = $derived(titleOverride.trim() || parsed.title);
  let effectiveAuthor = $derived(authorOverride.trim() || parsed.author);

  $effect(() => {
    if (open) {
      errorMsg = null;
      void tick().then(() => textareaEl?.focus());
    }
  });

  async function pasteFromClipboard() {
    errorMsg = null;
    try {
      const clip = await navigator.clipboard.readText();
      if (clip) rawText = clip;
    } catch {
      errorMsg = "Clipboard access denied — paste manually with Cmd+V.";
    }
  }

  async function handleSave() {
    if (parsed.slides.length === 0 || saving) return;
    saving = true;
    errorMsg = null;
    const prevSet = new Set(existingIds);
    try {
      const snap = await api.upsertSong({
        id: null,
        title: effectiveTitle,
        author: effectiveAuthor,
        rawLyrics: parsed.rawLyrics,
        slides: parsed.slides,
        templateId: null,
        styleOverride: null,
        backgroundMediaId: null,
        backgroundPreset: null,
        applyToLive: false,
      });
      const count = parsed.slides.length;
      const savedTitle = effectiveTitle;
      const created = snap.library.find((item) => !prevSet.has(item.id));
      rawText = "";
      titleOverride = "";
      authorOverride = "";
      onSaved(snap, `Smart Paste: saved "${savedTitle}" (${count} slides)`, created?.id);
      onClose();
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    } finally {
      saving = false;
    }
  }

  function onWindowKeydown(e: KeyboardEvent) {
    if (!open) return;
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if ((e.metaKey || e.ctrlKey) && e.key === "Enter" && parsed.slides.length > 0 && !saving) {
      e.preventDefault();
      void handleSave();
    }
  }
</script>

<svelte:window onkeydown={onWindowKeydown} />

{#if open}
  <div class="sp-backdrop" role="presentation" onclick={onClose}>
    <div class="sp-modal" role="dialog" aria-modal="true" aria-label="Smart Paste Lyrics" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
      <div class="sp-head">
        <div class="sp-title-wrap">
          <Icon name="clipboard-paste" size={14} />
          <span>Smart Paste Lyrics</span>
          <span class="sp-badge tabular">{parsed.slides.length} slides</span>
        </div>
        <button class="btn-icon" title="Close (Esc)" aria-label="Close" onclick={onClose}><Icon name="x" size={14} /></button>
      </div>

      <div class="sp-controls">
        <label class="sp-field">
          <span>Title</span>
          <input class="sp-input" type="text" placeholder={parsed.title || "Auto-detected title..."} bind:value={titleOverride} />
        </label>
        <label class="sp-field">
          <span>Author</span>
          <input class="sp-input" type="text" placeholder={parsed.author || "Optional..."} bind:value={authorOverride} />
        </label>
        <div class="sp-field sp-field-fit">
          <span>Lines / Slide</span>
          <div class="seg" role="group" aria-label="Lines per slide">
            {#each [2, 3, 4] as n}
              <button class="seg-btn" class:active={linesPerSlide === n} onclick={() => (linesPerSlide = n)}>{n}</button>
            {/each}
          </div>
        </div>
        <label class="sp-check">
          <input type="checkbox" bind:checked={stripChords} />
          <span>Strip chords</span>
        </label>
      </div>

      <div class="sp-body">
        <div class="sp-pane">
          <div class="sp-pane-head">
            <span>Raw Lyrics (Paste from Google / Web)</span>
            <button class="btn btn-compact" onclick={pasteFromClipboard}><Icon name="clipboard-paste" size={11} /> Paste</button>
          </div>
          <textarea
            bind:this={textareaEl}
            class="sp-textarea"
            placeholder={"Paste lirik lagu di sini...\n\nContoh:\nVerse 1:\nAmazing grace how sweet the sound\nThat saved a wretch like me\nI once was lost, but now am found\nWas blind, but now I see"}
            bind:value={rawText}
          ></textarea>
        </div>

        <div class="sp-pane">
          <div class="sp-pane-head">
            <span>Auto-Split Preview</span>
            <span class="tabular">{parsed.slides.length} slides</span>
          </div>
          <div class="sp-preview scroll-area">
            {#each parsed.slides as slide, idx (slide.id)}
              <div class="sp-slide-card">
                <div class="sp-slide-head">
                  <span class="sp-slide-num tabular">#{idx + 1}</span>
                  <span class="sp-slide-lbl">{slide.label}</span>
                </div>
                <div class="sp-slide-lines">{slide.lines}</div>
              </div>
            {:else}
              <div class="sp-empty">Paste lirik di sebelah kiri untuk melihat hasil pemecahan otomatis per {linesPerSlide} baris.</div>
            {/each}
          </div>
        </div>
      </div>

      {#if errorMsg}
        <div class="sp-error">{errorMsg}</div>
      {/if}

      <div class="sp-foot">
        <span class="sp-hint">Cmd+Enter to save</span>
        <div class="sp-foot-btns">
          <button class="btn" onclick={onClose}>Cancel</button>
          <button class="btn btn-primary" disabled={parsed.slides.length === 0 || saving} onclick={handleSave}>
            {saving ? "Saving..." : `Save to Library (${parsed.slides.length} slides)`}
          </button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .sp-backdrop { position: fixed; inset: 0; background: var(--backdrop-scrim); display: flex; align-items: center; justify-content: center; z-index: 900; padding: 20px; }
  .sp-modal { width: min(860px, 100%); height: min(580px, 90vh); background: var(--bg-modal); border: 1px solid var(--border-strong); border-radius: 8px; display: flex; flex-direction: column; overflow: hidden; box-shadow: var(--shadow-modal); }
  .sp-head { display: flex; align-items: center; justify-content: space-between; padding: 10px 14px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-header); font-weight: 600; font-size: 13px; color: var(--text-primary); }
  .sp-title-wrap { display: flex; align-items: center; gap: 8px; }
  .sp-badge { font-size: 11px; font-weight: 600; padding: 1px 6px; border-radius: 4px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .sp-controls { display: flex; flex-wrap: wrap; align-items: flex-end; gap: 10px; padding: 10px 14px; border-bottom: 1px solid var(--border-hairline); background: var(--bg-header); }
  .sp-field { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); flex: 1; min-width: 140px; }
  .sp-field-fit { flex: 0 0 auto; min-width: auto; }
  .sp-input { height: 26px; padding: 0 8px; border-radius: 4px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-primary); font-size: 12px; outline: none; }
  .sp-input:focus { border-color: var(--accent-preview); }
  .sp-check { display: flex; align-items: center; gap: 6px; font-size: 11px; color: var(--text-secondary); height: 26px; cursor: pointer; }
  .sp-body { flex: 1; min-height: 0; display: grid; grid-template-columns: 1fr 1fr; gap: 1px; background: var(--border-hairline); }
  .sp-pane { display: flex; flex-direction: column; min-height: 0; background: var(--bg-panel); padding: 10px 12px; gap: 8px; }
  .sp-pane-head { display: flex; align-items: center; justify-content: space-between; font-size: 11px; font-weight: 600; color: var(--text-secondary); }
  .sp-textarea { flex: 1; min-height: 0; resize: none; padding: 10px; border-radius: 6px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-primary); font-family: var(--font-mono); font-size: 12px; line-height: 1.5; outline: none; }
  .sp-textarea:focus { border-color: var(--accent-preview); }
  .sp-preview { flex: 1; min-height: 0; display: flex; flex-direction: column; gap: 6px; padding-right: 4px; }
  .sp-slide-card { border: 1px solid var(--border-hairline); border-radius: 6px; padding: 7px 9px; background: var(--bg-well); }
  .sp-slide-head { display: flex; align-items: center; gap: 6px; font-size: 10px; color: var(--text-muted); margin-bottom: 3px; }
  .sp-slide-num { font-weight: 600; }
  .sp-slide-lbl { font-weight: 600; color: var(--badge-blue-fg); }
  .sp-slide-lines { font-size: 12px; line-height: 1.4; white-space: pre-wrap; color: var(--text-primary); }
  .sp-empty { font-size: 12px; color: var(--text-muted); padding: 24px 12px; text-align: center; }
  .sp-error { padding: 6px 14px; font-size: 11px; color: var(--badge-live-fg); background: var(--accent-live-soft); border-top: 1px solid var(--badge-live-border); }
  .sp-foot { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 10px 14px; border-top: 1px solid var(--border-hairline); background: var(--bg-header); }
  .sp-hint { font-size: 11px; color: var(--text-muted); }
  .sp-foot-btns { display: flex; gap: 8px; }
</style>
