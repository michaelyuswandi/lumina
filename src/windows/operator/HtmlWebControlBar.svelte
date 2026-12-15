<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import { presentationApi } from "../../lib/presentationApi";
  import type { HtmlNavState, MediaAsset } from "../../lib/types";

  interface Props {
    asset: MediaAsset;
    mode: "preview" | "live";
    htmlNav?: HtmlNavState | null;
    interactive?: boolean;
    mirrorClicks?: boolean;
    onToggleInteractive?: () => void;
    onToggleMirror?: () => void;
    onPreviewCmd?: (action: string, extra?: { key?: string; url?: string }) => void;
  }

  let {
    asset,
    mode,
    htmlNav = null,
    interactive = false,
    mirrorClicks = false,
    onToggleInteractive,
    onToggleMirror,
    onPreviewCmd,
  }: Props = $props();

  let isExternalUrl = $derived(asset.path.startsWith("live://html/url:"));
  let browserWinActive = $derived(Boolean(htmlNav?.browserWindow));
  let urlDraft = $state("");
  let editingUrl = $state(false);

  function openUrlEdit() {
    urlDraft = htmlNav?.url || (isExternalUrl ? asset.path.slice("live://html/url:".length) : "");
    editingUrl = true;
  }

  function send(action: string, extra?: { url?: string; browserWindow?: boolean }) {
    if (mode === "preview" && onPreviewCmd) {
      onPreviewCmd(action, extra);
      return;
    }
    void presentationApi.controlLiveHtml({
      action,
      url: extra?.url ?? null,
      browserWindow: extra?.browserWindow ?? null,
    });
  }
</script>

<div class="html-bar">
  <div class="grp">
    <button class="hbtn" title="Prev HTML Slide / ArrowLeft" onclick={() => send("prev")}>
      <Icon name="chevron-left" size={11} />
    </button>
    <button class="hbtn" title="Next HTML Slide / ArrowRight" onclick={() => send("next")}>
      <Icon name="chevron-right" size={11} />
    </button>
    <button class="hbtn" title="Scroll Up" onclick={() => send("scrollUp")}>↑</button>
    <button class="hbtn" title="Scroll Down" onclick={() => send("scrollDown")}>↓</button>
    <button class="hbtn" title="Reload Page" onclick={() => send("reload")}>↻</button>
    {#if isExternalUrl && browserWinActive && mode === "live"}
      <button class="hbtn" title="Browser Back" onclick={() => send("back")}>←</button>
      <button class="hbtn" title="Browser Forward" onclick={() => send("forward")}>→</button>
    {/if}
  </div>

  <div class="grp">
    {#if mode === "preview"}
      <button
        class="hbtn"
        class:active={interactive}
        title="Interact directly inside Preview"
        onclick={onToggleInteractive}
      >Interact</button>
      <button
        class="hbtn"
        class:active={mirrorClicks}
        title="Mirror clicks in Preview onto Live Output"
        onclick={onToggleMirror}
      >Mirror</button>
    {:else if isExternalUrl}
      <button
        class="hbtn"
        class:active={browserWinActive}
        title="Open URL in Native Browser Window on Output display (bypasses iframe blocks)"
        onclick={() => send("navigate", { browserWindow: !browserWinActive })}
      >Browser Win</button>
      <button class="hbtn" title="Navigate to another URL" onclick={openUrlEdit}>URL</button>
    {/if}
  </div>
</div>

{#if editingUrl}
  <form
    class="url-row"
    onsubmit={(e) => {
      e.preventDefault();
      if (urlDraft.trim()) send("navigate", { url: urlDraft.trim() });
      editingUrl = false;
    }}
  >
    <input class="url-in" bind:value={urlDraft} placeholder="https://..." />
    <button class="hbtn active" type="submit">Go</button>
    <button class="hbtn" type="button" onclick={() => (editingUrl = false)}>×</button>
  </form>
{/if}

<style>
  .html-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    padding: 4px 6px;
    border: 1px solid var(--border-hairline);
    border-radius: 5px;
    background: var(--bg-well);
  }
  .grp { display: flex; align-items: center; gap: 3px; }
  .hbtn {
    height: 20px;
    min-width: 22px;
    padding: 0 6px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    border: 1px solid var(--border-hairline);
    border-radius: 4px;
    background: var(--bg-panel);
    color: var(--text-secondary);
    font-size: 10.5px;
    font-weight: 600;
    cursor: pointer;
  }
  .hbtn:hover { color: var(--text-primary); border-color: var(--border-strong); }
  .hbtn.active { background: var(--bg-row-selected); border-color: var(--accent-preview); color: var(--text-primary); }
  .url-row { display: flex; gap: 4px; align-items: center; }
  .url-in {
    flex: 1;
    height: 22px;
    padding: 0 7px;
    border: 1px solid var(--border-strong);
    border-radius: 4px;
    background: var(--bg-well);
    color: var(--text-primary);
    font-size: 11px;
  }
</style>
