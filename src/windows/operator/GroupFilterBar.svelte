<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";

  interface Props {
    collections: string[];
    activeFilter: string;
    favCount: number;
    onSelect: (filter: string) => void;
    onCreate: (name: string) => void;
    onDelete: (name: string) => void;
  }

  let { collections, activeFilter, favCount, onSelect, onCreate, onDelete }: Props = $props();
  let adding = $state(false);
  let draftName = $state("");

  function submit() {
    const clean = draftName.trim();
    if (clean) onCreate(clean);
    draftName = "";
    adding = false;
  }
</script>

<div class="group-bar">
  <button class="g-chip" class:active={activeFilter === "__all"} onclick={() => onSelect("__all")}>
    All
  </button>
  <button class="g-chip" class:active={activeFilter === "__fav"} title="Favorites" onclick={() => onSelect("__fav")}>
    <Icon name="star" size={10} filled={true} /> <span>{favCount}</span>
  </button>
  {#each collections as col (col)}
    <div class="g-pill" class:active={activeFilter === col}>
      <button class="g-name" onclick={() => onSelect(col)}>{col}</button>
      <button
        class="g-del"
        title="Delete group"
        onclick={(e) => {
          e.stopPropagation();
          if (activeFilter === col) onSelect("__all");
          onDelete(col);
        }}
      >
        ×
      </button>
    </div>
  {/each}

  {#if adding}
    <form
      class="g-form"
      onsubmit={(e) => {
        e.preventDefault();
        submit();
      }}
    >
      <input
        class="g-in"
        type="text"
        placeholder="Group…"
        bind:value={draftName}
        onkeydown={(e) => {
          if (e.key === "Escape") adding = false;
        }}
      />
      <button class="g-ok" type="submit">Add</button>
    </form>
  {:else}
    <button class="g-chip add-btn" onclick={() => (adding = true)}>+ Group</button>
  {/if}
</div>

<style>
  .group-bar { display: flex; align-items: center; gap: 4px; padding: 4px 8px; overflow-x: auto; border-bottom: 1px solid var(--border-hairline); scrollbar-width: none; }
  .group-bar::-webkit-scrollbar { display: none; }
  .g-chip,
  .g-pill { display: inline-flex; align-items: center; height: 20px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10.5px; flex-shrink: 0; }
  .g-chip { padding: 0 7px; gap: 3px; cursor: pointer; }
  .g-chip:hover,
  .g-pill:hover { color: var(--text-primary); }
  .g-chip.active,
  .g-pill.active { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .g-name { border: none; background: transparent; padding: 0 4px 0 7px; font-size: 10.5px; color: inherit; cursor: pointer; }
  .g-del { border: none; background: transparent; padding: 0 5px 0 1px; font-size: 11px; color: var(--text-muted); cursor: pointer; opacity: 0.6; }
  .g-del:hover { opacity: 1; color: var(--accent-live); }
  .add-btn { border-style: dashed; }
  .g-form { display: inline-flex; gap: 3px; flex-shrink: 0; }
  .g-in { width: 74px; height: 20px; padding: 0 5px; border: 1px solid var(--accent-preview); border-radius: 4px; background: var(--bg-well); font-size: 10.5px; outline: none; }
  .g-ok { height: 20px; padding: 0 6px; border: 1px solid var(--badge-blue-border); border-radius: 4px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-size: 10px; cursor: pointer; }
</style>
