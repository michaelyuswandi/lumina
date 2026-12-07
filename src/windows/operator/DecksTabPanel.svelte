<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import IconButton from "../../components/ui/IconButton.svelte";
  import { importPresentationFiles } from "../../lib/deckImport";
  import { beginLuminaDrag } from "../../lib/drag";
  import { pickPresentationFiles } from "../../lib/presentationApi";
  import type { PresentationItem, ProjectionSnapshot } from "../../lib/types";
  import AiDeckModal from "./AiDeckModal.svelte";

  interface Props {
    library: PresentationItem[];
    previewItemId: string | null;
    onPreviewItem: (itemId: string) => void;
    onGoLiveItem: (itemId: string) => void;
    onAddToSchedule: (itemId: string) => void;
    onNewDeck: () => void;
    onEditDeck: (item: PresentationItem) => void;
    onToggleFavorite: (itemId: string) => void;
    onContextItem: (item: PresentationItem, x: number, y: number) => void;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
  }

  let {
    library, previewItemId, onPreviewItem, onGoLiveItem, onAddToSchedule,
    onNewDeck, onEditDeck, onToggleFavorite, onContextItem, onSnapshot,
  }: Props = $props();

  let query = $state("");
  let importing = $state(false);
  let showAiModal = $state(false);
  let statusMsg = $state<string | null>(null);

  let decks = $derived(
    library.filter((i) => i.kind === "presentation" || i.kind === "image" || i.kind === "announcement"),
  );

  let filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    if (!q) return decks;
    return decks.filter(
      (d) =>
        d.title.toLowerCase().includes(q) ||
        d.author.toLowerCase().includes(q) ||
        d.slides.some(
          (s) =>
            s.lines.toLowerCase().includes(q) ||
            (s.elements ?? []).some((el) => el.text.toLowerCase().includes(q)),
        ),
    );
  });

  async function handleImport() {
    if (importing) return;
    try {
      const paths = await pickPresentationFiles();
      if (paths.length === 0) return;
      importing = true;
      const snap = await importPresentationFiles(paths, true, (msg) => { statusMsg = msg; });
      if (snap) onSnapshot(snap, `Imported presentation (${paths.length} file(s))`);
    } catch (err) {
      statusMsg = err instanceof Error ? err.message : String(err);
    } finally {
      importing = false;
      setTimeout(() => { if (!importing) statusMsg = null; }, 2200);
    }
  }
</script>

<div class="decks-wrap">
  <div class="decks-toolbar">
    <input class="search-input" type="search" placeholder="Search decks…" bind:value={query} />
    <IconButton icon="plus" label="New" tooltip="Create New Presentation Deck" onclick={onNewDeck} />
    <IconButton icon="sparkles" label="AI" tooltip="AI / Smart Deck Builder" variant="primary" onclick={() => (showAiModal = true)} />
    <IconButton icon="folder-input" label={importing ? "…" : "Import"} tooltip="Import PDF, PPTX, Images, or Video" disabled={importing} onclick={handleImport} />
  </div>

  {#if statusMsg}
    <div class="imp-status">{statusMsg}</div>
  {/if}

  <div class="scroll-area list">
    {#each filtered as deck (deck.id)}
      <div
        class="row"
        class:is-preview={previewItemId === deck.id}
        role="button"
        tabindex="0"
        onpointerdown={(e) => beginLuminaDrag(e, { kind: "item", itemId: deck.id }, deck.title)}
        onclick={() => onPreviewItem(deck.id)}
        ondblclick={() => onGoLiveItem(deck.id)}
        oncontextmenu={(e) => { e.preventDefault(); onContextItem(deck, e.clientX, e.clientY); }}
        onkeydown={(e) => { if (e.key === "Enter") onGoLiveItem(deck.id); }}
      >
        <button
          type="button"
          class="fav-btn"
          class:on={deck.isFavorite}
          title={deck.isFavorite ? "Remove Favorite" : "Favorite Deck"}
          onclick={(e) => { e.stopPropagation(); onToggleFavorite(deck.id); }}
        >
          <Icon name="star" size={12} filled={deck.isFavorite} />
        </button>
        <div class="meta">
          <div class="title">{deck.title}</div>
          <div class="sub tabular">
            {deck.slides.length}s
            <span class="tag" class:room={deck.sendToStream === false}>
              {deck.sendToStream === false ? "ROOM" : "STRM"}
            </span>
            {#if deck.loopEnabled}
              <span class="tag loop">
                <Icon name="repeat" size={9} /> {deck.loopIntervalSec ?? 8}s
              </span>
            {/if}
          </div>
        </div>
        <button
          type="button"
          class="row-edit-btn"
          title="Edit Deck"
          onclick={(e) => { e.stopPropagation(); onEditDeck(deck); }}
        >
          <Icon name="pencil" size={11} />
        </button>
        <button
          type="button"
          class="btn-icon"
          title="Add to Schedule"
          onclick={(e) => { e.stopPropagation(); onAddToSchedule(deck.id); }}
        >
          <Icon name="plus" size={12} />
        </button>
      </div>
    {:else}
      <div class="empty-note">
        No presentation decks yet. Click <strong>New</strong> or <strong>Import</strong> (.pdf, .pptx, images, videos).
      </div>
    {/each}
  </div>

  {#if showAiModal}
    <AiDeckModal onClose={() => (showAiModal = false)} {onSnapshot} />
  {/if}
</div>

<style>
  .decks-wrap { display: flex; flex-direction: column; flex: 1; min-height: 0; overflow: hidden; }
  .decks-toolbar { display: flex; align-items: center; gap: 4px; padding: 6px 8px; border-bottom: 1px solid var(--border-hairline); }
  .search-input { width: 0; flex: 1 1 0; min-width: 0; height: 25px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 12px; outline: none; }
  .imp-status { padding: 4px 8px; font-size: 10.5px; color: var(--badge-blue-fg); background: var(--badge-blue-bg); border-bottom: 1px solid var(--border-hairline); }
  .list { padding: 3px 0; overflow-x: hidden; }
  .row { display: flex; align-items: center; gap: 6px; min-width: 0; padding: 5px 8px; border-left: 2px solid transparent; cursor: grab; user-select: none; }
  .row:hover { background: var(--bg-row-hover); }
  .row.is-preview { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .fav-btn { width: 16px; height: 16px; padding: 0; border: none; background: transparent; color: var(--text-muted); cursor: pointer; flex-shrink: 0; opacity: 0.45; display: inline-flex; align-items: center; justify-content: center; }
  .fav-btn.on { color: #fbbf24; opacity: 1; }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { display: flex; align-items: center; gap: 4px; font-size: 10px; color: var(--text-secondary); margin-top: 1px; }
  .tag { display: inline-flex; align-items: center; gap: 2px; font-family: var(--font-mono); font-size: 9px; font-weight: 600; padding: 0 4px; border-radius: 3px; background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .tag.room { background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .tag.loop { background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .row-edit-btn { opacity: 0; width: 20px; height: 20px; padding: 0; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-secondary); cursor: pointer; flex-shrink: 0; display: inline-flex; align-items: center; justify-content: center; }
  .row:hover .row-edit-btn, .is-preview .row-edit-btn { opacity: 1; }
  .empty-note { padding: 24px 12px; text-align: center; font-size: 11px; color: var(--text-muted); line-height: 1.5; }
</style>
