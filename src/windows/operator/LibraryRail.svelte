<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "../../components/ui/Icon.svelte";
  import type { IconName } from "../../components/ui/IconPaths";

  export interface RailFilterItem {
    id: string;
    label: string;
    icon?: IconName;
    count?: number | string;
    tone?: "default" | "fav" | "live";
  }

  interface Props {
    items: RailFilterItem[];
    activeId: string;
    onSelect: (id: string) => void;
    sectionTitle?: string;
    collections?: string[];
    activeCollection?: string;
    onSelectCollection?: (id: string) => void;
    onCreateCollection?: (name: string) => void;
    onDeleteCollection?: (name: string) => void;
    footer?: Snippet;
  }

  let {
    items,
    activeId,
    onSelect,
    sectionTitle = "Collections",
    collections,
    activeCollection,
    onSelectCollection,
    onCreateCollection,
    onDeleteCollection,
    footer,
  }: Props = $props();

  let adding = $state(false);
  let draftName = $state("");

  function submit() {
    const clean = draftName.trim();
    if (clean && onCreateCollection) onCreateCollection(clean);
    draftName = "";
    adding = false;
  }
</script>

<aside class="lib-rail">
  <div class="rail-scroll scroll-area">
    <div class="rail-group">
      {#each items as item (item.id)}
        <button
          type="button"
          class="rail-item"
          class:active={activeId === item.id}
          onclick={() => onSelect(item.id)}
        >
          {#if item.icon}
            <span class="r-ico" class:fav={item.tone === "fav"} class:live={item.tone === "live"}>
              <Icon name={item.icon} size={12} filled={item.tone === "fav"} />
            </span>
          {/if}
          <span class="r-lbl">{item.label}</span>
          {#if item.count !== undefined && item.count !== ""}
            <span class="r-cnt tabular">{item.count}</span>
          {/if}
        </button>
      {/each}
    </div>

    {#if collections && onSelectCollection}
      <div class="rail-sec-hdr">
        <span>{sectionTitle}</span>
        {#if onCreateCollection && !adding}
          <button type="button" class="rail-add-ico" title="New Group" onclick={() => (adding = true)}>
            <Icon name="plus" size={11} />
          </button>
        {/if}
      </div>

      <div class="rail-group">
        {#each collections as col (col)}
          <div class="rail-col-row" class:active={activeCollection === col}>
            <button type="button" class="rail-col-btn" onclick={() => onSelectCollection(col)}>
              <Icon name="folder-open" size={11} />
              <span class="r-lbl">{col}</span>
            </button>
            {#if onDeleteCollection}
              <button
                type="button"
                class="rail-del"
                title="Delete group"
                onclick={(e) => {
                  e.stopPropagation();
                  if (activeCollection === col) onSelectCollection("__all");
                  onDeleteCollection(col);
                }}
              >
                ×
              </button>
            {/if}
          </div>
        {/each}

        {#if adding}
          <form class="rail-form" onsubmit={(e) => { e.preventDefault(); submit(); }}>
            <input
              class="rail-in"
              type="text"
              placeholder="Folder name…"
              bind:value={draftName}
              onkeydown={(e) => { if (e.key === "Escape") adding = false; }}
            />
            <button class="rail-ok" type="submit">Add</button>
          </form>
        {:else if onCreateCollection}
          <button type="button" class="rail-new-btn" onclick={() => (adding = true)}>
            <Icon name="plus" size={11} />
            <span>Add folder</span>
          </button>
        {/if}
      </div>
    {/if}
  </div>

  {#if footer}
    <div class="rail-footer">
      {@render footer()}
    </div>
  {/if}
</aside>

<style>
  .lib-rail { display: flex; flex-direction: column; width: 196px; flex-shrink: 0; min-height: 0; border-right: 1px solid var(--border-hairline); background: var(--bg-well); user-select: none; -webkit-user-select: none; }
  .rail-scroll { padding: 6px; display: flex; flex-direction: column; gap: 6px; }
  .rail-group { display: flex; flex-direction: column; gap: 2px; }
  .rail-item, .rail-col-row { flex-shrink: 0; display: flex; align-items: center; gap: 6px; width: 100%; height: 26px; padding: 0 7px; border: 1px solid transparent; border-radius: 5px; background: transparent; color: var(--text-secondary); font-size: 11.5px; font-weight: 500; text-align: left; cursor: pointer; }
  .rail-item:hover, .rail-col-row:hover { background: var(--bg-row-hover); color: var(--text-primary); }
  .rail-item.active, .rail-col-row.active { background: var(--bg-row-selected); border-color: var(--badge-blue-border); color: var(--text-primary); font-weight: 600; }
  .r-ico { display: inline-flex; align-items: center; justify-content: center; color: var(--text-muted); flex-shrink: 0; }
  .rail-item.active .r-ico { color: var(--accent-preview); }
  .r-ico.fav { color: #f59e0b; }
  .r-ico.live { color: var(--accent-live); }
  .r-lbl { flex: 1; min-width: 0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .r-cnt { font-size: 10px; color: var(--text-muted); flex-shrink: 0; }
  .rail-item.active .r-cnt { color: var(--badge-blue-fg); }
  .rail-sec-hdr { display: flex; align-items: center; justify-content: space-between; padding: 6px 7px 2px; font-size: 10px; font-weight: 700; letter-spacing: 0.05em; text-transform: uppercase; color: var(--text-muted); border-top: 1px solid var(--border-hairline); margin-top: 2px; }
  .rail-add-ico { display: inline-flex; align-items: center; justify-content: center; width: 18px; height: 18px; border: none; border-radius: 4px; background: transparent; color: var(--text-secondary); cursor: pointer; }
  .rail-add-ico:hover { background: var(--bg-control); color: var(--text-primary); }
  .rail-col-row { padding: 0 4px 0 7px; }
  .rail-col-btn { flex: 1; min-width: 0; height: 100%; display: flex; align-items: center; gap: 6px; border: none; background: transparent; color: inherit; font: inherit; text-align: left; cursor: pointer; padding: 0; }
  .rail-del { border: none; background: transparent; color: var(--text-muted); font-size: 12px; width: 18px; height: 18px; border-radius: 3px; cursor: pointer; opacity: 0; flex-shrink: 0; }
  .rail-col-row:hover .rail-del { opacity: 0.75; }
  .rail-del:hover { opacity: 1 !important; color: var(--accent-live); background: var(--bg-control); }
  .rail-new-btn { flex-shrink: 0; display: flex; align-items: center; justify-content: center; gap: 5px; height: 26px; margin-top: 2px; border: 1px dashed var(--border-strong); border-radius: 5px; background: transparent; color: var(--text-secondary); font-size: 11px; cursor: pointer; }
  .rail-new-btn:hover { color: var(--text-primary); border-color: var(--accent-preview); background: var(--bg-row-hover); }
  .rail-form { display: flex; gap: 4px; margin-top: 2px; }
  .rail-in { flex: 1; min-width: 0; height: 24px; padding: 0 6px; border: 1px solid var(--accent-preview); border-radius: 4px; background: var(--bg-panel); color: var(--text-primary); font-size: 11px; outline: none; }
  .rail-ok { height: 24px; padding: 0 7px; border: 1px solid var(--badge-blue-border); border-radius: 4px; background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-size: 10.5px; cursor: pointer; }
  .rail-footer { padding: 6px; border-top: 1px solid var(--border-hairline); background: var(--bg-panel); }
</style>
