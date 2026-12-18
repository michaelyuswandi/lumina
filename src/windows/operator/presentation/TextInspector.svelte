<script lang="ts">
  import { onMount } from "svelte";
  import ColorPickerPopover from "../../../components/ui/ColorPickerPopover.svelte";
  import IconButton from "../../../components/ui/IconButton.svelte";
  import { listSystemFonts } from "../../../lib/presentationApi";
  import type { HorizontalAlign, SlideElement } from "../../../lib/types";

  interface Props {
    element: SlideElement;
    copiedTextStyle: Partial<SlideElement> | null;
    onUpdateElement: (patch: Partial<SlideElement>) => void;
    onCopyStyle: () => void;
    onPasteStyle: () => void;
  }

  let { element, copiedTextStyle, onUpdateElement, onCopyStyle, onPasteStyle }: Props = $props();
  let shadowOn = $derived(element.textShadowEnabled ?? true);
  let systemFonts = $state<string[]>([]);

  onMount(() => {
    void listSystemFonts().then((list) => { systemFonts = list; });
  });
</script>

<label class="f">
  <span>Text</span>
  <textarea class="txt-area" rows="3" value={element.text} oninput={(e) => onUpdateElement({ text: e.currentTarget.value })}></textarea>
</label>

<div class="row-2">
  <label class="f"><span>Font</span>
    <select value={element.fontFamily} onchange={(e) => onUpdateElement({ fontFamily: e.currentTarget.value })}>
      <optgroup label="Curated">
        <option value="system">System UI</option>
        <option value="geometric">Geometric (Montserrat)</option>
        <option value="serif">Editorial Serif</option>
        <option value="classicSerif">Engraved Serif (Cinzel)</option>
        <option value="condensed">Condensed (Oswald)</option>
      </optgroup>
      {#if systemFonts.length > 0}
        <optgroup label="System Fonts">
          {#each systemFonts as f (f)}<option value={f}>{f}</option>{/each}
        </optgroup>
      {/if}
    </select>
  </label>
  <label class="f"><span>Size (px)</span>
    <input type="number" min="14" max="180" value={element.fontSizePx} oninput={(e) => onUpdateElement({ fontSizePx: Number(e.currentTarget.value) || 36 })} />
  </label>
</div>

<div class="row-2">
  <label class="f"><span>Weight</span>
    <select value={element.fontWeight} onchange={(e) => onUpdateElement({ fontWeight: Number(e.currentTarget.value) || 600 })}>
      <option value={400}>Regular</option><option value={600}>SemiBold</option><option value={700}>Bold</option><option value={800}>ExtraBold</option>
    </select>
  </label>
  <div class="f"><span>Style</span>
    <div class="seg-align">
      <IconButton icon="italic" tooltip="Italic" variant="ghost" active={Boolean(element.italic)} onclick={() => onUpdateElement({ italic: !element.italic })} />
      <IconButton icon="underline" tooltip="Underline" variant="ghost" active={Boolean(element.underline)} onclick={() => onUpdateElement({ underline: !element.underline })} />
      <IconButton icon="case-upper" tooltip="Uppercase" variant="ghost" active={element.textTransform === "uppercase"} onclick={() => onUpdateElement({ textTransform: element.textTransform === "uppercase" ? "none" : "uppercase" })} />
    </div>
  </div>
</div>

<div class="row-2">
  <div class="f"><span>Horizontal</span>
    <div class="seg-align">
      <IconButton icon="text-left" tooltip="Align Left" variant="ghost" active={element.align === "left"} onclick={() => onUpdateElement({ align: "left" as HorizontalAlign })} />
      <IconButton icon="text-center" tooltip="Align Center" variant="ghost" active={element.align === "center"} onclick={() => onUpdateElement({ align: "center" as HorizontalAlign })} />
      <IconButton icon="text-right" tooltip="Align Right" variant="ghost" active={element.align === "right"} onclick={() => onUpdateElement({ align: "right" as HorizontalAlign })} />
    </div>
  </div>
  <div class="f"><span>Vertical</span>
    <div class="seg-align">
      <IconButton icon="align-top" tooltip="Top" variant="ghost" active={element.verticalAlign === "top"} onclick={() => onUpdateElement({ verticalAlign: "top" })} />
      <IconButton icon="align-center-v" tooltip="Middle" variant="ghost" active={!element.verticalAlign || element.verticalAlign === "center"} onclick={() => onUpdateElement({ verticalAlign: "center" })} />
      <IconButton icon="align-bottom" tooltip="Bottom" variant="ghost" active={element.verticalAlign === "bottom"} onclick={() => onUpdateElement({ verticalAlign: "bottom" })} />
    </div>
  </div>
</div>

<div class="row-2">
  <label class="f"><span>Line Height</span>
    <input type="number" min="0.8" max="2.5" step="0.05" value={element.lineHeight ?? 1.24} oninput={(e) => onUpdateElement({ lineHeight: Number(e.currentTarget.value) || 1.24 })} />
  </label>
  <label class="f"><span>Letter Space (em)</span>
    <input type="number" min="-0.06" max="0.4" step="0.01" value={element.letterSpacingEm ?? 0} oninput={(e) => onUpdateElement({ letterSpacingEm: Number(e.currentTarget.value) || 0 })} />
  </label>
</div>

<div class="row-2">
  <div class="f"><span>Text Color</span>
    <ColorPickerPopover value={element.color} defaultHex="#ffffff" onChange={(c) => onUpdateElement({ color: c ?? "#ffffff" })} />
  </div>
  <div class="f"><span>Box BG</span>
    <ColorPickerPopover value={element.bgColor} gradient={element.fillGradient} allowClear={true} allowGradient={true} defaultHex="#0f172a" onChange={(c, g) => onUpdateElement({ bgColor: c, fillGradient: g ?? null })} />
  </div>
</div>

<div class="row-2">
  <label class="f"><span>Outline (px)</span>
    <input type="number" min="0" max="10" step="0.5" value={element.textOutlinePx ?? 0} oninput={(e) => onUpdateElement({ textOutlinePx: Number(e.currentTarget.value) || 0 })} />
  </label>
  <div class="f"><span>Outline Color</span>
    <ColorPickerPopover value={element.textOutlineColor ?? "#000000"} defaultHex="#000000" onChange={(c) => onUpdateElement({ textOutlineColor: c ?? "#000000" })} />
  </div>
</div>

<div class="row-2">
  <label class="chk"><input type="checkbox" checked={shadowOn} onchange={(e) => onUpdateElement({ textShadowEnabled: e.currentTarget.checked })} /><span>Text Shadow</span></label>
  <label class="f"><span class="tabular">Glass Blur ({Math.round(element.backdropBlurPx ?? 0)}px)</span>
    <input type="range" min="0" max="24" step="1" value={element.backdropBlurPx ?? 0} oninput={(e) => onUpdateElement({ backdropBlurPx: Number(e.currentTarget.value) })} />
  </label>
</div>

{#if shadowOn}
  <div class="row-2">
    <label class="f"><span class="tabular">Shadow Blur ({Math.round(element.textShadowBlur ?? 16)}px)</span>
      <input type="range" min="0" max="36" step="2" value={element.textShadowBlur ?? 16} oninput={(e) => onUpdateElement({ textShadowBlur: Number(e.currentTarget.value) })} />
    </label>
    <div class="f"><span>Shadow Color</span>
      <ColorPickerPopover value={element.textShadowColor ?? "rgba(0,0,0,0.85)"} defaultHex="#000000" onChange={(c) => onUpdateElement({ textShadowColor: c ?? "rgba(0,0,0,0.85)" })} />
    </div>
  </div>
{/if}

<div class="row-2">
  <label class="f"><span>Padding (px)</span>
    <input type="number" min="0" max="60" value={element.paddingPx} oninput={(e) => onUpdateElement({ paddingPx: Number(e.currentTarget.value) || 0 })} />
  </label>
  <label class="f"><span>Radius (px)</span>
    <input type="number" min="0" max="48" value={element.borderRadiusPx} oninput={(e) => onUpdateElement({ borderRadiusPx: Number(e.currentTarget.value) || 0 })} />
  </label>
</div>

<div class="row-3">
  <label class="f"><span>List</span>
    <select value={element.listStyle ?? "none"} onchange={(e) => onUpdateElement({ listStyle: e.currentTarget.value as "none" | "bullet" | "numbered" })}>
      <option value="none">Plain</option><option value="bullet">Bullets</option><option value="numbered">Numbered</option>
    </select>
  </label>
  <label class="f"><span>Scroll</span>
    <select value={element.scrollDir ?? "none"} onchange={(e) => onUpdateElement({ scrollDir: e.currentTarget.value as "none" | "up" | "left" })}>
      <option value="none">Static</option><option value="up">Scroll Up</option><option value="left">Ticker Left</option>
    </select>
  </label>
  <label class="f"><span>Box Shadow</span>
    <select value={element.boxShadow ?? "none"} onchange={(e) => onUpdateElement({ boxShadow: e.currentTarget.value as SlideElement["boxShadow"] })}>
      <option value="none">None</option><option value="soft">Soft</option><option value="medium">Medium</option><option value="dramatic">Dramatic</option>
    </select>
  </label>
</div>

<div class="row-2">
  <IconButton icon="paintbrush" label="Copy Style" tooltip="Copy Text Style" onclick={onCopyStyle} />
  <IconButton icon="clipboard-paste" label="Paste Style" tooltip="Paste Text Style" disabled={!copiedTextStyle} onclick={onPasteStyle} />
</div>

<style>
  .f { display: flex; flex-direction: column; gap: 3px; font-size: 11px; color: var(--text-secondary); }
  .f input, .f select, .txt-area { padding: 4px 6px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-well); color: var(--text-primary); font-size: 11.5px; }
  .row-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; align-items: end; }
  .row-3 { display: grid; grid-template-columns: 1fr 1fr 1fr; gap: 5px; }
  .seg-align { display: flex; justify-content: space-around; gap: 2px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); padding: 2px; }
  .chk { display: flex; align-items: center; gap: 5px; font-size: 11px; color: var(--text-primary); padding-bottom: 4px; }
</style>
