<script lang="ts">
  import type { HorizontalAlign, OutputScreen, ScreenLayout, StageWidget, TextAlignMode } from "../../lib/types";

  interface Props {
    screen: OutputScreen;
    layout: ScreenLayout;
    widget: StageWidget | null;
    onUpdateLayout: (patch: Partial<ScreenLayout>) => void;
    onUpdateWidget: (id: string, patch: Partial<StageWidget>) => void;
    onRemoveWidget: (id: string) => void;
  }

  let { screen, layout, widget, onUpdateLayout, onUpdateWidget, onRemoveWidget }: Props = $props();
  const num = (e: Event) => Number((e.currentTarget as HTMLInputElement).value);
  const str = (e: Event) => (e.currentTarget as HTMLInputElement | HTMLSelectElement).value;
</script>

<aside class="wi-panel">
  {#if widget}
    <div class="wi-head">
      <input class="wi-name" value={widget.label} onchange={(e) => onUpdateWidget(widget.id, { label: str(e) })} />
      <button class="wi-del" title="Remove widget" onclick={() => onRemoveWidget(widget.id)}>Del</button>
    </div>

    <div class="wi-sec">
      <div class="wi-lbl">Position &amp; Size (%)</div>
      <div class="wi-grid4 tabular">
        <label><span>X</span><input type="number" step="0.5" min="0" max="92" value={widget.xPct} oninput={(e) => onUpdateWidget(widget.id, { xPct: num(e) })} /></label>
        <label><span>Y</span><input type="number" step="0.5" min="0" max="96" value={widget.yPct} oninput={(e) => onUpdateWidget(widget.id, { yPct: num(e) })} /></label>
        <label><span>W</span><input type="number" step="0.5" min="8" max="100" value={widget.wPct} oninput={(e) => onUpdateWidget(widget.id, { wPct: num(e) })} /></label>
        <label><span>H</span><input type="number" step="0.5" min="4" max="100" value={widget.hPct} oninput={(e) => onUpdateWidget(widget.id, { hPct: num(e) })} /></label>
      </div>
    </div>

    <div class="wi-sec">
      <div class="wi-lbl">Typography &amp; Align</div>
      <div class="wi-row">
        <span>Font Size ({widget.fontSizePx}px)</span>
        <input type="range" min="12" max="160" step="2" value={widget.fontSizePx} oninput={(e) => onUpdateWidget(widget.id, { fontSizePx: num(e) })} />
      </div>
      <div class="wi-row">
        <span>Weight</span>
        <select value={String(widget.fontWeight)} onchange={(e) => onUpdateWidget(widget.id, { fontWeight: Number(str(e)) })}>
          <option value="400">Regular</option><option value="500">Medium</option>
          <option value="600">Semibold</option><option value="700">Bold</option><option value="800">Heavy</option>
        </select>
      </div>
      <div class="wi-row">
        <span>Align H / V</span>
        <div class="seg2">
          <select value={widget.alignH} onchange={(e) => onUpdateWidget(widget.id, { alignH: str(e) as HorizontalAlign })}>
            <option value="left">Left</option><option value="center">Center</option><option value="right">Right</option>
          </select>
          <select value={widget.alignV} onchange={(e) => onUpdateWidget(widget.id, { alignV: str(e) as TextAlignMode })}>
            <option value="top">Top</option><option value="center">Middle</option><option value="lower">Bottom</option>
          </select>
        </div>
      </div>
    </div>

    <div class="wi-sec">
      <div class="wi-lbl">Colors &amp; Card Style</div>
      <div class="wi-colors">
        <label><span>Text</span><input type="color" value={widget.textColor} oninput={(e) => onUpdateWidget(widget.id, { textColor: str(e) })} /></label>
        <label><span>Accent</span><input type="color" value={widget.accentColor} oninput={(e) => onUpdateWidget(widget.id, { accentColor: str(e) })} /></label>
        <label><span>Box BG</span><input type="color" value={widget.bgColor} oninput={(e) => onUpdateWidget(widget.id, { bgColor: str(e) })} /></label>
        <label><span>Border</span><input type="color" value={widget.borderColor} oninput={(e) => onUpdateWidget(widget.id, { borderColor: str(e) })} /></label>
      </div>
      <div class="wi-row"><span>BG Opacity ({Math.round(widget.bgOpacity * 100)}%)</span><input type="range" min="0" max="1" step="0.05" value={widget.bgOpacity} oninput={(e) => onUpdateWidget(widget.id, { bgOpacity: num(e) })} /></div>
      <div class="wi-row"><span>Padding ({widget.paddingPx}px)</span><input type="range" min="0" max="32" step="2" value={widget.paddingPx} oninput={(e) => onUpdateWidget(widget.id, { paddingPx: num(e) })} /></div>
      <div class="wi-row"><span>Radius ({widget.borderRadiusPx}px)</span><input type="range" min="0" max="24" step="2" value={widget.borderRadiusPx} oninput={(e) => onUpdateWidget(widget.id, { borderRadiusPx: num(e) })} /></div>
      <div class="wi-row"><span>Border ({widget.borderWidthPx}px)</span><input type="range" min="0" max="4" step="1" value={widget.borderWidthPx} oninput={(e) => onUpdateWidget(widget.id, { borderWidthPx: num(e) })} /></div>
    </div>

    <div class="wi-sec">
      <div class="wi-lbl">Widget Options</div>
      {#if widget.kind === "currentSlide" || widget.kind === "nextSlide"}
        <label class="wi-chk"><input type="checkbox" checked={Boolean(widget.autoFit)} onchange={(e) => onUpdateWidget(widget.id, { autoFit: e.currentTarget.checked })} /><span>Auto-fit Text Size (Full)</span></label>
        <label class="wi-chk"><input type="checkbox" checked={widget.showSectionTag} onchange={(e) => onUpdateWidget(widget.id, { showSectionTag: e.currentTarget.checked })} /><span>Show Header &amp; Verse Tag (V1/C)</span></label>
        <div class="wi-row"><span>Max Lines (0=All)</span><input class="wi-num" type="number" min="0" max="12" value={widget.maxLines} oninput={(e) => onUpdateWidget(widget.id, { maxLines: num(e) })} /></div>
      {:else if widget.kind === "clock"}
        <label class="wi-chk"><input type="checkbox" checked={widget.use24h} onchange={(e) => onUpdateWidget(widget.id, { use24h: e.currentTarget.checked })} /><span>24-Hour Clock</span></label>
        <label class="wi-chk"><input type="checkbox" checked={widget.showSeconds} onchange={(e) => onUpdateWidget(widget.id, { showSeconds: e.currentTarget.checked })} /><span>Show Seconds</span></label>
        <label class="wi-chk"><input type="checkbox" checked={widget.showDate} onchange={(e) => onUpdateWidget(widget.id, { showDate: e.currentTarget.checked })} /><span>Show Date</span></label>
      {:else if widget.kind === "timer"}
        <div class="wi-row"><span>Warn Below (sec)</span><input class="wi-num" type="number" min="15" max="600" step="15" value={widget.timerWarnSec} oninput={(e) => onUpdateWidget(widget.id, { timerWarnSec: num(e) })} /></div>
        <div class="wi-colors">
          <label><span>Warn</span><input type="color" value={widget.warnColor} oninput={(e) => onUpdateWidget(widget.id, { warnColor: str(e) })} /></label>
          <label><span>Expired</span><input type="color" value={widget.expiredColor} oninput={(e) => onUpdateWidget(widget.id, { expiredColor: str(e) })} /></label>
        </div>
      {:else if widget.kind === "schedule"}
        <div class="wi-row"><span>Max Rows ({widget.maxItems})</span><input type="range" min="2" max="10" step="1" value={widget.maxItems} oninput={(e) => onUpdateWidget(widget.id, { maxItems: num(e) })} /></div>
      {/if}
      <label class="wi-chk"><input type="checkbox" checked={widget.hideOnBlackout} onchange={(e) => onUpdateWidget(widget.id, { hideOnBlackout: e.currentTarget.checked })} /><span>Hide on FOH Blackout</span></label>
    </div>
  {:else}
    <div class="wi-head"><span class="wi-title">Screen Background &amp; Safe Area</span></div>
    {#if screen.role !== "obs"}
      <div class="wi-sec">
        <div class="wi-row">
          <span>Screen BG Color</span>
          <input type="color" value={layout.bgColor || "#07080b"} oninput={(e) => onUpdateLayout({ bgColor: str(e) })} />
        </div>
      </div>
    {/if}

    <div class="wi-sec">
      <div class="wi-lbl">Safe Area / Overscan Margin (%)</div>
      <div class="wi-grid4 tabular">
        <label><span>Top</span><input type="number" step="0.5" min="0" max="15" value={layout.safeTopPct} oninput={(e) => onUpdateLayout({ safeTopPct: num(e) })} /></label>
        <label><span>Right</span><input type="number" step="0.5" min="0" max="15" value={layout.safeRightPct} oninput={(e) => onUpdateLayout({ safeRightPct: num(e) })} /></label>
        <label><span>Bottom</span><input type="number" step="0.5" min="0" max="15" value={layout.safeBottomPct} oninput={(e) => onUpdateLayout({ safeBottomPct: num(e) })} /></label>
        <label><span>Left</span><input type="number" step="0.5" min="0" max="15" value={layout.safeLeftPct} oninput={(e) => onUpdateLayout({ safeLeftPct: num(e) })} /></label>
      </div>
    </div>

    {#if screen.role === "obs"}
      <div class="wi-sec">
        <div class="wi-lbl">OBS Lower-Third Styling</div>
        <div class="wi-row"><span>Bar Opacity ({Math.round(layout.lowerThirdBgOpacity * 100)}%)</span><input type="range" min="0" max="1" step="0.05" value={layout.lowerThirdBgOpacity} oninput={(e) => onUpdateLayout({ lowerThirdBgOpacity: num(e) })} /></div>
        <div class="wi-row"><span>Corner Radius ({layout.lowerThirdRadiusPx}px)</span><input type="range" min="0" max="24" step="2" value={layout.lowerThirdRadiusPx} oninput={(e) => onUpdateLayout({ lowerThirdRadiusPx: num(e) })} /></div>
        <div class="wi-row"><span>Shadow Blur ({layout.obsShadowPx})</span><input type="range" min="0" max="12" step="1" value={layout.obsShadowPx} oninput={(e) => onUpdateLayout({ obsShadowPx: num(e) })} /></div>
      </div>
    {/if}
    <p class="wi-hint">Click any widget on the canvas or left list to adjust its size, font, color, or alignment.</p>
  {/if}
</aside>

<style>
  .wi-panel { width: 280px; border-left: 1px solid #2b2f38; background: #191c22; overflow-y: auto; padding: 12px; display: flex; flex-direction: column; gap: 12px; flex-shrink: 0; }
  .wi-head { display: flex; align-items: center; gap: 6px; }
  .wi-title { font-size: 12.5px; font-weight: 700; color: #f1f5f9; }
  .wi-name { flex: 1; min-width: 0; height: 26px; padding: 0 8px; border: 1px solid #353b48; border-radius: 4px; background: #111318; color: #f1f5f9; font-size: 12px; font-weight: 600; }
  .wi-del { height: 26px; padding: 0 8px; border: 1px solid #7f1d1d; background: #2c1518; color: #fca5a5; border-radius: 4px; font-size: 11px; cursor: pointer; }
  .wi-sec { display: flex; flex-direction: column; gap: 7px; padding-top: 10px; border-top: 1px solid #262a33; }
  .wi-lbl { font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.06em; color: #8c95a6; }
  .wi-grid4 { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 5px; }
  .wi-grid4 label { display: flex; flex-direction: column; gap: 2px; font-size: 10px; color: #94a3b8; }
  .wi-grid4 input, .wi-num { width: 100%; height: 24px; padding: 0 5px; border: 1px solid #323744; border-radius: 4px; background: #111318; color: #e2e8f0; font-size: 11px; }
  .wi-num { width: 64px; }
  .wi-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; font-size: 11.5px; color: #cbd5e1; }
  .wi-row input[type="range"] { width: 110px; accent-color: #2563eb; }
  .wi-row select { height: 24px; padding: 0 6px; border: 1px solid #323744; border-radius: 4px; background: #111318; color: #e2e8f0; font-size: 11px; }
  .seg2 { display: flex; gap: 4px; }
  .wi-colors { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 6px; }
  .wi-colors label { display: flex; flex-direction: column; align-items: center; gap: 3px; font-size: 10px; color: #94a3b8; }
  .wi-colors input[type="color"] { width: 32px; height: 24px; border: 1px solid #353b48; border-radius: 4px; background: #111318; padding: 1px; cursor: pointer; }
  .wi-chk { display: flex; align-items: center; gap: 7px; font-size: 11.5px; color: #d1d5db; cursor: pointer; }
  .wi-hint { font-size: 11px; color: #7c8494; line-height: 1.4; margin: 4px 0 0; }
</style>
