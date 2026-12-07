<script lang="ts">
  import { beginLuminaDrag } from "../../lib/drag";
  import { fontStack } from "../../lib/ipc";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type { MediaAsset, PresentationTemplate, SlideTheme } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";

  type LibViewMode = "list" | "grid";

  interface Props {
    templates: PresentationTemplate[];
    media: MediaAsset[];
    theme: SlideTheme;
    activeTemplateId: string;
    hasPreviewItem: boolean;
    onSetActive: (templateId: string) => void;
    onApplyToPreview: (templateId: string) => void;
    onOpenEditor: (templateId?: string) => void;
  }

  let {
    templates,
    media,
    theme,
    activeTemplateId,
    hasPreviewItem,
    onSetActive,
    onApplyToPreview,
    onOpenEditor,
  }: Props = $props();

  let viewMode = $state<LibViewMode>(
    localStorage.getItem("lumina.tplView") === "list" ? "list" : "grid",
  );

  function setView(m: LibViewMode) {
    viewMode = m;
    localStorage.setItem("lumina.tplView", m);
  }

  function toPreviewStyle(tpl: PresentationTemplate): ResolvedRenderStyle {
    const bgAsset = tpl.backgroundMediaId
      ? (media.find((m) => m.id === tpl.backgroundMediaId) ?? null)
      : null;
    return {
      templateName: tpl.name,
      fontFamily: tpl.fontFamily,
      fontCss: fontStack(tpl.fontFamily),
      fontSizePx: tpl.fontSizePx,
      fontWeight: tpl.fontWeight,
      textColor: tpl.textColor,
      uppercase: tpl.uppercase,
      lineHeight: tpl.lineHeight,
      horizontalAlign: tpl.horizontalAlign,
      textAlign: tpl.textAlign,
      outlinePx: tpl.outlinePx,
      outlineColor: tpl.outlineColor,
      shadowStrength: tpl.shadowStrength,
      scrimOpacity: tpl.scrimOpacity,
      safeMarginPct: tpl.safeMarginPct,
      lowerThirdBg: tpl.lowerThirdBg,
      bgAsset,
      bgPreset: tpl.backgroundPreset,
      transitionMs: tpl.transitionMs ?? theme.transitionMs,
      bgFit: theme.bgFit ?? "cover",
      bgBlurPx: theme.bgBlurPx ?? 0,
      bgPlaybackRate: theme.bgPlaybackRate ?? 1.0,
      renderMode: tpl.renderMode ?? "flat",
      transitionType: tpl.transitionType ?? "fade",
      textFinish: tpl.textFinish ?? "solid",
      glowStrength: tpl.glowStrength ?? 0.35,
      depth3dPx: tpl.depth3dPx ?? 8,
      perspectiveTilt: tpl.perspectiveTilt ?? 0.25,
      particleAmount: tpl.particleAmount ?? 0,
      videoReactive: tpl.videoReactive ?? false,
      blendMode: tpl.blendMode ?? "normal",
      lineStaggerMs: tpl.lineStaggerMs ?? 45,
    };
  }
</script>

<div class="tpl-toolbar">
  <span class="hint">Drag to Song or click to set</span>
  <div class="seg">
    <button class="seg-btn" class:active={viewMode === "grid"} onclick={() => setView("grid")}>Grid</button>
    <button class="seg-btn" class:active={viewMode === "list"} onclick={() => setView("list")}>List</button>
  </div>
  <button class="btn btn-compact" onclick={() => onOpenEditor()}>+ Edit / New</button>
</div>

<div class="scroll-area tpl-scroll">
  {#if viewMode === "grid"}
    <div class="tpl-grid">
      {#each templates as tpl (tpl.id)}
        {@const isActive = tpl.id === activeTemplateId}
        {@const style = toPreviewStyle(tpl)}
        <div
          class="tpl-card"
          class:is-global={isActive}
          role="button"
          tabindex="0"
          onpointerdown={(e) => beginLuminaDrag(e, { kind: "template", templateId: tpl.id }, `Template: ${tpl.name}`)}
          onclick={() => (hasPreviewItem ? onApplyToPreview(tpl.id) : onSetActive(tpl.id))}
          ondblclick={() => onSetActive(tpl.id)}
          onkeydown={(e) => { if (e.key === "Enter") onSetActive(tpl.id); }}
        >
          <div class="card-stage">
            <StageCanvas {style} text={"Besar Setia-Mu\nAllah Bapaku"} playVideoBg={false} />
            <div class="card-overlay">
              {#if isActive}<span class="global-badge">GLOBAL</span>{/if}
              <div class="card-btns">
                {#if hasPreviewItem}
                  <button class="ov-btn" title="Apply to Previewed Song" onclick={(e) => { e.stopPropagation(); onApplyToPreview(tpl.id); }}>Apply</button>
                {/if}
                {#if !isActive}
                  <button class="ov-btn" title="Set Global Default" onclick={(e) => { e.stopPropagation(); onSetActive(tpl.id); }}>Global</button>
                {/if}
                <button class="ov-btn" title="Edit Template" onclick={(e) => { e.stopPropagation(); onOpenEditor(tpl.id); }}>Edit</button>
              </div>
            </div>
          </div>
          <div class="card-foot">
            <span class="name">{tpl.name}</span>
            <span class="spec tabular">{tpl.fontSizePx}px</span>
          </div>
        </div>
      {/each}
    </div>
  {:else}
    <div class="tpl-list">
      {#each templates as tpl (tpl.id)}
        {@const isActive = tpl.id === activeTemplateId}
        {@const style = toPreviewStyle(tpl)}
        <div
          class="row"
          class:is-global={isActive}
          role="button"
          tabindex="0"
          onpointerdown={(e) => beginLuminaDrag(e, { kind: "template", templateId: tpl.id }, `Template: ${tpl.name}`)}
          onclick={() => (hasPreviewItem ? onApplyToPreview(tpl.id) : onSetActive(tpl.id))}
          ondblclick={() => onSetActive(tpl.id)}
          onkeydown={(e) => { if (e.key === "Enter") onSetActive(tpl.id); }}
        >
          <div class="mini-stage">
            <StageCanvas {style} text="Aa" playVideoBg={false} />
          </div>
          <div class="meta">
            <div class="title">
              {tpl.name}
              {#if isActive}<span class="global-badge">GLOBAL</span>{/if}
            </div>
            <div class="sub">{tpl.fontFamily} • {tpl.fontSizePx}px • {tpl.textAlign}</div>
          </div>
          {#if hasPreviewItem}
            <button class="btn-mini" onclick={(e) => { e.stopPropagation(); onApplyToPreview(tpl.id); }}>Apply</button>
          {/if}
          <button class="btn-mini" onclick={(e) => { e.stopPropagation(); onOpenEditor(tpl.id); }}>Edit</button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .tpl-toolbar { display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-bottom: 1px solid var(--border-hairline); }
  .hint { flex: 1; min-width: 0; font-size: 10.5px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .seg-btn { height: 22px; padding: 0 7px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .tpl-scroll { flex: 1; min-height: 0; overflow-x: hidden; }
  .tpl-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 8px; padding: 8px; }
  .tpl-card { display: flex; flex-direction: column; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; background: var(--bg-well); cursor: grab; user-select: none; -webkit-user-select: none; }
  .tpl-card:hover { border-color: rgba(255, 255, 255, 0.35); }
  .tpl-card.is-global { border-color: var(--accent-logo); box-shadow: 0 0 0 1px var(--accent-logo); }
  .card-stage { position: relative; aspect-ratio: 16 / 9; overflow: hidden; pointer-events: none; }
  .card-overlay { position: absolute; inset: 0; padding: 4px; display: flex; flex-direction: column; justify-content: space-between; align-items: flex-start; background: linear-gradient(to top, rgba(0, 0, 0, 0.55), transparent 55%); opacity: 0; transition: opacity 140ms ease; pointer-events: auto; }
  .tpl-card:hover .card-overlay, .tpl-card.is-global .card-overlay { opacity: 1; }
  .card-btns { display: flex; gap: 3px; align-self: flex-end; }
  .ov-btn { height: 18px; padding: 0 5px; border: 1px solid rgba(255, 255, 255, 0.25); border-radius: 3px; background: rgba(12, 14, 18, 0.85); color: #f8fafc; font-size: 9.5px; cursor: pointer; }
  .ov-btn:hover { background: var(--accent-preview); border-color: var(--accent-preview); }
  .card-foot { display: flex; align-items: center; justify-content: space-between; gap: 4px; padding: 4px 6px; font-size: 11px; }
  .name { flex: 1; min-width: 0; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .spec { font-size: 10px; color: var(--text-muted); }
  .tpl-list { padding: 3px 0; }
  .row { display: flex; align-items: center; gap: 7px; padding: 5px 8px; border-left: 2px solid transparent; cursor: grab; user-select: none; -webkit-user-select: none; }
  .row:hover { background: var(--bg-row-hover); }
  .row.is-global { border-left-color: var(--accent-logo); background: rgba(16, 185, 129, 0.08); }
  .mini-stage { position: relative; width: 44px; height: 25px; border-radius: 3px; overflow: hidden; border: 1px solid var(--border-hairline); flex-shrink: 0; pointer-events: none; }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { display: flex; align-items: center; gap: 5px; font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 10px; color: var(--text-secondary); }
  .global-badge { font-family: var(--font-mono); font-size: 8.5px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: rgba(16, 185, 129, 0.24); color: #a7f3d0; }
</style>
