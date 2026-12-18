<script lang="ts">
  import ColorPickerPopover from "../../../components/ui/ColorPickerPopover.svelte";
  import type { SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    onUpdateElement: (patch: Partial<SlideElement>) => void;
  }

  let { element, onUpdateElement }: Props = $props();
  let mode = $derived(element.timerMode ?? "countdown");
</script>

<div class="row-2">
  <label class="f"><span>Mode</span>
    <select value={mode} onchange={(e) => onUpdateElement({ timerMode: e.currentTarget.value as SlideElement["timerMode"] })}>
      <option value="countdown">Countdown</option>
      <option value="targetTime">Target Time</option>
      <option value="clock">Live Clock</option>
    </select>
  </label>
  <label class="f"><span>Format</span>
    <select value={element.timerFormat ?? "mm:ss"} onchange={(e) => onUpdateElement({ timerFormat: e.currentTarget.value as SlideElement["timerFormat"] })}>
      {#if mode === "clock"}
        <option value="mm:ss">24h (HH:MM)</option>
        <option value="hh:mm:ss">24h (HH:MM:SS)</option>
        <option value="clock12">12h (AM/PM)</option>
      {:else}
        <option value="mm:ss">MM:SS</option>
        <option value="hh:mm:ss">HH:MM:SS</option>
      {/if}
    </select>
  </label>
</div>

{#if mode === "countdown"}
  <label class="f"><span>Duration (seconds)</span>
    <input type="number" min="5" max="36000" value={element.timerDurationSec ?? 300} oninput={(e) => onUpdateElement({ timerDurationSec: Math.max(1, Number(e.currentTarget.value) || 60) })} />
  </label>
{:else if mode === "targetTime"}
  <label class="f"><span>Target Time (HH:MM)</span>
    <input type="time" value={element.timerTargetHhmm ?? "09:00"} oninput={(e) => onUpdateElement({ timerTargetHhmm: e.currentTarget.value })} />
  </label>
{/if}

{#if mode !== "clock"}
  <label class="f"><span>End Text (at 00:00)</span>
    <input placeholder="Starting Soon…" value={element.timerEndText ?? ""} oninput={(e) => onUpdateElement({ timerEndText: e.currentTarget.value })} />
  </label>
{/if}

<div class="row-2">
  <label class="f"><span>Font</span>
    <select value={element.fontFamily} onchange={(e) => onUpdateElement({ fontFamily: e.currentTarget.value })}>
      <option value="geometric">Geometric</option>
      <option value="system">System UI</option>
      <option value="condensed">Condensed</option>
      <option value="serif">Serif</option>
      <option value="classicSerif">Engraved Serif</option>
    </select>
  </label>
  <label class="f"><span>Size (px)</span>
    <input type="number" min="20" max="220" value={element.fontSizePx} oninput={(e) => onUpdateElement({ fontSizePx: Number(e.currentTarget.value) || 72 })} />
  </label>
</div>

<div class="row-2">
  <div class="f"><span>Text Color</span>
    <ColorPickerPopover value={element.color} defaultHex="#ffffff" onChange={(c) => onUpdateElement({ color: c ?? "#ffffff" })} />
  </div>
  <div class="f"><span>Box BG</span>
    <ColorPickerPopover value={element.bgColor} allowClear={true} defaultHex="#0f172a" onChange={(c) => onUpdateElement({ bgColor: c })} />
  </div>
</div>

<style>
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .f select { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
</style>
