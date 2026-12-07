<script lang="ts">
  import { autoSplitLyrics } from "../../lib/style";

  interface Props {
    rawLyrics: string;
    onChange: (next: string) => void;
    onCursorChange: (pos: number) => void;
  }

  let { rawLyrics, onChange, onCursorChange }: Props = $props();
  let textareaEl = $state<HTMLTextAreaElement | null>(null);

  function insertSection(tag: string) {
    const snippet = (rawLyrics.trim().length > 0 ? "\n\n" : "") + `[${tag}]\n`;
    const next = rawLyrics + snippet;
    onChange(next);
    queueMicrotask(() => {
      if (textareaEl) {
        textareaEl.focus();
        onCursorChange(next.length);
      }
    });
  }
</script>

<div class="tool-strip">
  {#each ["Verse 1", "Chorus", "Bridge", "Tag"] as sec (sec)}
    <button type="button" class="btn btn-compact" onclick={() => insertSection(sec)}>
      + {sec}
    </button>
  {/each}
  <span class="sep-v"></span>
  <button
    type="button"
    class="btn btn-compact"
    title="Split long blocks into 2-line slides"
    onclick={() => onChange(autoSplitLyrics(rawLyrics, 2))}
  >
    Split 2L
  </button>
  <button
    type="button"
    class="btn btn-compact"
    title="Split long blocks into 4-line slides"
    onclick={() => onChange(autoSplitLyrics(rawLyrics, 4))}
  >
    Split 4L
  </button>
</div>

<textarea
  bind:this={textareaEl}
  class="lyrics-box"
  value={rawLyrics}
  oninput={(e) => {
    onChange(e.currentTarget.value);
    onCursorChange(e.currentTarget.selectionStart ?? 0);
  }}
  onclick={(e) => onCursorChange(e.currentTarget.selectionStart ?? 0)}
  onkeyup={(e) => onCursorChange(e.currentTarget.selectionStart ?? 0)}
></textarea>

<style>
  .tool-strip { display: flex; align-items: center; flex-wrap: wrap; gap: 5px; }
  .sep-v { width: 1px; height: 16px; background: var(--border-hairline); margin: 0 2px; }
  .lyrics-box {
    flex: 1;
    min-height: 0;
    width: 100%;
    padding: 10px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg-well);
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.45;
    resize: none;
    outline: none;
  }
</style>
