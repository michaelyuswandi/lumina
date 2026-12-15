<script lang="ts">
  import Icon from "../../components/ui/Icon.svelte";
  import IconButton from "../../components/ui/IconButton.svelte";
  import type { PresentationItem } from "../../lib/types";

  interface Props {
    item: PresentationItem | null;
    linkedAudioName: string | null;
    confirmDeleteId: string | null;
    onEditSong: (item: PresentationItem) => void;
    onEditDeck: (item: PresentationItem) => void;
    onDeleteSong: (itemId: string) => void;
    onConfirmDelete: (itemId: string) => void;
    onClearItemBg: (itemId: string) => void;
    onClearItemAudio: (itemId: string) => void;
    onToggleDeckStream: (item: PresentationItem) => void;
    onSetDeckLoop: (item: PresentationItem, sec: number) => void;
    onOpenTransitions: () => void;
  }

  let {
    item, linkedAudioName, confirmDeleteId,
    onEditSong, onEditDeck, onDeleteSong, onConfirmDelete,
    onClearItemBg, onClearItemAudio, onToggleDeckStream, onSetDeckLoop, onOpenTransitions,
  }: Props = $props();

  let isPres = $derived(item?.kind === "presentation" || item?.kind === "image" || item?.kind === "announcement");
</script>

{#if item}
  {#if isPres}
    <button
      class="btn btn-compact"
      class:stream-on={item.sendToStream !== false}
      title="Toggle whether this deck appears on Livestream / OBS / NDI"
      onclick={() => onToggleDeckStream(item)}
    >
      <Icon name={item.sendToStream === false ? "eye-off" : "cast"} size={11} />
      <span>{item.sendToStream === false ? "Room Only" : "Stream ON"}</span>
    </button>

    <select
      class="loop-sel tabular"
      title="Deck auto-loop interval"
      value={item.loopEnabled ? (item.loopIntervalSec ?? 8) : 0}
      onchange={(e) => onSetDeckLoop(item, Number(e.currentTarget.value))}
    >
      <option value={0}>Loop: Off</option>
      <option value={5}>Loop: 5s</option>
      <option value={8}>Loop: 8s</option>
      <option value={12}>Loop: 12s</option>
      <option value={20}>Loop: 20s</option>
    </select>
  {/if}

  <button class="btn btn-compact" title="Transitions & Motion" onclick={onOpenTransitions}>
    <Icon name="zap" size={11} />
    <span>Transitions</span>
  </button>

  {#if item.audioMediaId && item.kind !== "video" && item.kind !== "live"}
    <button
      class="btn btn-compact aud-unlink-btn"
      title="Unlink audio track"
      onclick={() => onClearItemAudio(item.id)}
    >
      <span>♪ {linkedAudioName ?? "Linked Audio"}</span>
      <Icon name="x" size={10} />
    </button>
  {/if}

  {#if (item.backgroundMediaId || item.backgroundPreset?.startsWith("shader:")) && item.kind !== "presentation" && item.kind !== "live"}
    <button class="btn btn-compact" title="Clear Item Background" onclick={() => onClearItemBg(item.id)}>
      <Icon name="x" size={11} />
      <span>BG</span>
    </button>
  {/if}

  {#if item.kind !== "video" && item.kind !== "live"}
    <IconButton
      icon="pencil"
      tooltip={isPres ? "Edit Deck" : "Edit Song"}
      onclick={() => (isPres ? onEditDeck(item) : onEditSong(item))}
    />
    {#if confirmDeleteId === item.id}
      <button class="btn btn-compact danger-btn" onclick={() => onDeleteSong(item.id)}>
        <Icon name="check" size={11} />
        <span>Confirm</span>
      </button>
    {:else}
      <IconButton
        icon="trash"
        tooltip="Delete Item"
        variant="danger"
        onclick={() => onConfirmDelete(item.id)}
      />
    {/if}
  {/if}
{/if}

<style>
  .stream-on { border-color: var(--badge-green-border); background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .loop-sel { height: 22px; padding: 0 4px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .aud-unlink-btn { max-width: 150px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; border-color: var(--badge-blue-border); color: var(--badge-blue-fg); }
  .danger-btn { border-color: var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); }
</style>
