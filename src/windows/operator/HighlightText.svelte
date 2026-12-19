<script lang="ts">
  import { highlightSegments } from "../../lib/searchHighlight";

  interface Props {
    text: string;
    query: string;
  }

  let { text, query }: Props = $props();
  let segs = $derived(query.trim() ? highlightSegments(text, query) : [{ text, hit: false }]);
</script>

{#each segs as seg, i (i)}{#if seg.hit}<mark class="hl" class:fuzzy={seg.fuzzy}>{seg.text}</mark>{:else}{seg.text}{/if}{/each}

<style>
  .hl {
    background: rgba(59, 130, 246, 0.28);
    color: inherit;
    border-radius: 2px;
    padding: 0 1px;
  }
  .hl.fuzzy {
    background: rgba(245, 158, 11, 0.26);
    text-decoration: underline dotted rgba(245, 158, 11, 0.75);
    text-underline-offset: 2px;
  }
</style>
