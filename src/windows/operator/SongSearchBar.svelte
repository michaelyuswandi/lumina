<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import type { IconName } from "../../components/ui/IconPaths";
  import type { SearchScope } from "../../lib/scheduleSearchApi";

  interface Props {
    query: string;
    scope: SearchScope;
    matchCount: number;
    onQueryChange: (val: string) => void;
    onScopeChange: (next: SearchScope) => void;
  }

  let { query, scope, matchCount, onQueryChange, onScopeChange }: Props = $props();

  const SCOPES: ReadonlyArray<{ id: SearchScope; icon?: IconName; label: string; title: string }> = [
    { id: "all", label: "All", title: "Smart search: Title, Lyrics & Author (supports t: l: a:)" },
    { id: "title", icon: "type", label: "", title: "Search Song Title only" },
    { id: "lyrics", icon: "file-text", label: "", title: "Search Lyrics only" },
    { id: "author", icon: "user", label: "", title: "Search Author only" },
  ];

  let placeholder = $derived(
    scope === "title" ? "Search titles (fuzzy)…"
      : scope === "lyrics" ? "Search lyrics (fuzzy)…"
        : scope === "author" ? "Search authors…"
          : "Search songs, lyrics, author…",
  );
</script>

<div class="sb-wrap">
  <Icon name="search" size={11} />
  <input
    class="sb-in"
    type="search"
    {placeholder}
    value={query}
    oninput={(e) => onQueryChange(e.currentTarget.value)}
    onkeydown={(e) => { if (e.key === "Escape" && query) { e.stopPropagation(); onQueryChange(""); } }}
  />
  {#if query}
    <button type="button" class="sb-clr" title="Clear search" aria-label="Clear search" onclick={() => onQueryChange("")}>×</button>
  {/if}
  <div class="sb-scopes" role="group" aria-label="Search scope">
    {#each SCOPES as s (s.id)}
      <button
        type="button"
        class="sb-btn"
        class:active={scope === s.id}
        title={s.title}
        aria-label={s.title}
        onclick={() => onScopeChange(s.id)}
      >
        {#if s.icon}<Icon name={s.icon} size={10} />{:else}{s.label}{/if}
      </button>
    {/each}
  </div>
</div>
<span class="match-cnt tabular">{matchCount} songs</span>

<style>
  .sb-wrap {
    display: flex;
    align-items: center;
    gap: 4px;
    flex: 1 1 0;
    max-width: 390px;
    min-width: 150px;
    height: 24px;
    padding: 0 3px 0 7px;
    border: 1px solid var(--border-strong);
    border-radius: 5px;
    background: var(--bg-well);
    color: var(--text-muted);
  }
  .sb-wrap:focus-within { border-color: var(--accent-preview); }
  .sb-in {
    flex: 1;
    min-width: 40px;
    height: 100%;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--text-primary);
    font-size: 11.5px;
    outline: none;
  }
  .sb-in::-webkit-search-cancel-button { display: none; }
  .sb-clr {
    width: 16px;
    height: 16px;
    padding: 0;
    border: none;
    border-radius: 3px;
    background: transparent;
    color: var(--text-muted);
    font-size: 13px;
    line-height: 1;
    cursor: pointer;
    flex-shrink: 0;
  }
  .sb-clr:hover { color: var(--text-primary); background: var(--bg-control); }
  .sb-scopes {
    display: inline-flex;
    align-items: center;
    gap: 1px;
    padding-left: 4px;
    border-left: 1px solid var(--border-hairline);
    flex-shrink: 0;
  }
  .sb-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    height: 18px;
    min-width: 18px;
    padding: 0 4px;
    border: none;
    border-radius: 3px;
    background: transparent;
    color: var(--text-muted);
    font-size: 9.5px;
    font-weight: 600;
    cursor: pointer;
  }
  .sb-btn:hover { color: var(--text-primary); background: var(--bg-row-hover); }
  .sb-btn.active { background: var(--badge-blue-bg); color: var(--badge-blue-fg); }
  .match-cnt { font-size: 10.5px; color: var(--text-muted); white-space: nowrap; flex-shrink: 0; }
</style>
