<script lang="ts">
  import { renderAgentMarkdown } from "../../lib/agentMarkdown";

  interface Props {
    text: string;
    streaming?: boolean;
  }

  let { text, streaming = false }: Props = $props();
  let html = $derived(renderAgentMarkdown(text));
</script>

<div class="ag-md" class:streaming={streaming}>
  {@html html}
</div>

<style>
  .ag-md { font-size: 12px; line-height: 1.5; color: var(--text-primary); word-break: break-word; }
  .ag-md :global(p) { margin: 0 0 6px; }
  .ag-md :global(p:last-child) { margin-bottom: 0; }
  .ag-md :global(h1), .ag-md :global(h2), .ag-md :global(h3), .ag-md :global(h4) {
    margin: 8px 0 4px; font-weight: 700; line-height: 1.3; color: var(--text-primary);
  }
  .ag-md :global(h1) { font-size: 13.5px; }
  .ag-md :global(h2) { font-size: 13px; }
  .ag-md :global(h3), .ag-md :global(h4) { font-size: 12px; }
  .ag-md :global(ul), .ag-md :global(ol) { margin: 4px 0 6px; padding-left: 18px; }
  .ag-md :global(li) { margin: 2px 0; }
  .ag-md :global(code) {
    padding: 1px 4px; border-radius: 3px; background: var(--bg-panel);
    border: 1px solid var(--border-hairline); font-family: var(--font-mono); font-size: 11px;
  }
  .ag-md :global(pre) {
    margin: 6px 0; padding: 7px 9px; border-radius: 5px; background: var(--bg-panel);
    border: 1px solid var(--border-hairline); overflow-x: auto;
  }
  .ag-md :global(pre code) { padding: 0; border: none; background: transparent; font-size: 10.5px; }
  .ag-md :global(blockquote) {
    margin: 6px 0; padding: 3px 8px; border-left: 2px solid var(--accent-preview);
    color: var(--text-secondary); background: rgba(255, 255, 255, 0.02);
  }
  .ag-md :global(hr) { border: none; border-top: 1px solid var(--border-hairline); margin: 7px 0; }
  .ag-md :global(a) { color: var(--accent-preview); text-decoration: underline; }
  .ag-md.streaming::after {
    content: "▍"; display: inline-block; margin-left: 2px; color: var(--accent-preview);
    animation: ag-blink 0.9s steps(2, start) infinite;
  }
  @keyframes ag-blink { to { visibility: hidden; } }
</style>
