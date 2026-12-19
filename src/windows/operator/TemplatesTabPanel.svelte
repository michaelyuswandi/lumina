<script lang="ts">
  import { untrack } from "svelte";
  import BulkDeleteBar from "../../components/ui/BulkDeleteBar.svelte";
  import GridSizeControl from "../../components/ui/GridSizeControl.svelte";
  import { beginLuminaDrag } from "../../lib/drag";
  import { fontStack } from "../../lib/ipc";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../lib/rangeSelect";
  import { loadGridSize, saveStoredStr, type GridSize } from "../../lib/split";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type { MediaAsset, PresentationTemplate, SlideTheme } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";
  import LibraryRail, { type RailFilterItem } from "./LibraryRail.svelte";

  type LibViewMode = "list" | "grid";
  type StyleFilter = "all" | "standard" | "lower" | "motion";
  type PreviewSample = "song" | "verse";

  interface Props {
    templates: PresentationTemplate[];
    media: MediaAsset[];
    theme: SlideTheme;
    activeTemplateId: string;
    hasPreviewItem: boolean;
    onSetActive: (templateId: string) => void;
    onApplyToPreview: (templateId: string) => void;
    onOpenEditor: (templateId?: string) => void;
    onDeleteMany?: (templateIds: string[]) => void;
  }

  let {
    templates, media, theme, activeTemplateId, hasPreviewItem,
    onSetActive, onApplyToPreview, onOpenEditor, onDeleteMany,
  }: Props = $props();

  let filter = $state<StyleFilter>("all");
  let previewSample = $state<PreviewSample>(localStorage.getItem("lumina.tplSample") === "verse" ? "verse" : "song");
  let viewMode = $state<LibViewMode>(localStorage.getItem("lumina.tplView") === "list" ? "list" : "grid");
  let gridSize = $state<GridSize>(loadGridSize("lumina.tplGridSize", "m"));
  const TPL_GRID_MIN: Record<GridSize, number> = { xs: 112, s: 142, m: 175, l: 235 };
  let selectedIds = $state<string[]>([]);
  let anchorId = $state<string | null>(null);
  let bulkBar = $state<{ triggerDelete: () => void } | null>(null);

  $effect(() => {
    const next = pruneSelection(untrack(() => selectedIds), templates.map((t) => t.id));
    if (next) selectedIds = next;
  });

  function setView(m: LibViewMode) { viewMode = m; localStorage.setItem("lumina.tplView", m); }
  function setSample(s: PreviewSample) { previewSample = s; localStorage.setItem("lumina.tplSample", s); }
  function setGridSize(sz: GridSize) { gridSize = sz; saveStoredStr("lumina.tplGridSize", sz); }

  let sampleText = $derived(
    previewSample === "verse"
      ? "Sebab begitu besar kasih Allah\nakan dunia ini (Yoh 3:16)"
      : "Besar Setia-Mu\nAllah Bapaku",
  );
  function bgTagFor(tpl: PresentationTemplate): { label: string; title: string; isBg: boolean } {
    if (tpl.backgroundMediaId) return { label: "MEDIA", title: "Includes custom image/video background", isBg: true };
    if (tpl.backgroundPreset?.startsWith("shader:")) return { label: "SHADER", title: "Includes shader background preset", isBg: true };
    if (tpl.backgroundPreset?.startsWith("grad:") || tpl.backgroundPreset?.startsWith("#")) return { label: "BG", title: "Includes custom color/gradient background", isBg: true };
    return { label: "TEXT", title: "Typography & layout (uses global or song background)", isBg: false };
  }

  let railItems = $derived<RailFilterItem[]>([
    { id: "all", label: "All Styles", icon: "palette", count: templates.length },
    { id: "standard", label: "Full / Center", icon: "align-center-v", count: templates.filter((t) => !t.lowerThirdBg && t.textAlign !== "lower").length },
    { id: "lower", label: "Lower Third", icon: "align-bottom", count: templates.filter((t) => t.lowerThirdBg || t.textAlign === "lower").length },
    { id: "motion", label: "Kinetic & 3D", icon: "sparkles", count: templates.filter((t) => t.renderMode && t.renderMode !== "flat").length },
  ]);

  let filteredTemplates = $derived.by(() =>
    templates.filter((t) => {
      if (filter === "standard") return !t.lowerThirdBg && t.textAlign !== "lower";
      if (filter === "lower") return t.lowerThirdBg || t.textAlign === "lower";
      if (filter === "motion") return Boolean(t.renderMode && t.renderMode !== "flat");
      return true;
    }),
  );

  function toPreviewStyle(tpl: PresentationTemplate): ResolvedRenderStyle {
    const bgAsset = tpl.backgroundMediaId ? (media.find((m) => m.id === tpl.backgroundMediaId) ?? null) : null;
    return {
      templateName: tpl.name, fontFamily: tpl.fontFamily, fontCss: fontStack(tpl.fontFamily),
      fontSizePx: tpl.fontSizePx, fontWeight: tpl.fontWeight, textColor: tpl.textColor,
      uppercase: tpl.uppercase, lineHeight: tpl.lineHeight, horizontalAlign: tpl.horizontalAlign,
      textAlign: tpl.textAlign, outlinePx: tpl.outlinePx, outlineColor: tpl.outlineColor,
      shadowStrength: tpl.shadowStrength, scrimOpacity: tpl.scrimOpacity, safeMarginPct: tpl.safeMarginPct,
      lowerThirdBg: tpl.lowerThirdBg, bgAsset, bgPreset: tpl.backgroundPreset,
      transitionMs: tpl.transitionMs ?? theme.transitionMs, bgFit: theme.bgFit ?? "cover",
      bgBlurPx: tpl.bgBlurPx ?? theme.bgBlurPx ?? 0, bgPlaybackRate: tpl.bgPlaybackRate ?? theme.bgPlaybackRate ?? 1.0,
      bgTransitionMs: tpl.bgTransitionMs ?? null,
      renderMode: tpl.renderMode ?? "flat", transitionType: tpl.transitionType ?? "fade",
      textFinish: tpl.textFinish ?? "solid", glowStrength: tpl.glowStrength ?? 0.35,
      depth3dPx: tpl.depth3dPx ?? 8, perspectiveTilt: tpl.perspectiveTilt ?? 0.25,
      particleAmount: tpl.particleAmount ?? 0, videoReactive: tpl.videoReactive ?? false,
      blendMode: tpl.blendMode ?? "normal", lineStaggerMs: tpl.lineStaggerMs ?? 45,
      exitStyle: tpl.exitStyle ?? "softFade", exitMs: tpl.exitMs ?? 320,
      idleMotion: tpl.idleMotion ?? "none",
    };
  }
  function handleTplClick(id: string, e: MouseEvent) {
    const res = applyRangeClick(filteredTemplates.map((t) => t.id), selectedIds, anchorId, id, e);
    selectedIds = res.selected;
    anchorId = res.anchorId;
    if (res.handled) return;
    if (hasPreviewItem) onApplyToPreview(id);
    else onSetActive(id);
  }
  function selectAllDeletable() {
    const vis = filteredTemplates.map((t) => t.id);
    if (vis.length >= templates.length && templates.length > 1) {
      const keepId = vis.includes(activeTemplateId) ? activeTemplateId : vis[0];
      selectedIds = vis.filter((id) => id !== keepId);
    } else if (templates.length > 1) {
      selectedIds = vis;
    }
  }
  function deleteSelected() {
    if (selectedIds.length === 0 || !onDeleteMany) return;
    const ids = [...selectedIds];
    selectedIds = [];
    onDeleteMany(ids);
  }
</script>

<div class="tpl-split">
  <LibraryRail items={railItems} activeId={filter} onSelect={(id) => (filter = id as StyleFilter)} />

  <div
    class="tpl-main"
    use:libSelectionKeys={{
      hasSelection: selectedIds.length > 0,
      onSelectAll: selectAllDeletable,
      onTriggerDelete: () => bulkBar?.triggerDelete(),
    }}
  >
    <div class="tpl-toolbar">
      <span class="hint" title="Decks with custom slide elements bypass Style motion, scrim, and transition settings">Applies to Songs &amp; Bible · Decks use own design</span>
      <div class="seg" role="group" aria-label="Style preview sample">
        <button class="seg-btn" class:active={previewSample === "song"} title="Preview with song lyric" onclick={() => setSample("song")}>Song</button>
        <button class="seg-btn" class:active={previewSample === "verse"} title="Preview with Bible verse" onclick={() => setSample("verse")}>Verse</button>
      </div>
      <div class="seg">
        <button class="seg-btn" class:active={viewMode === "grid"} onclick={() => setView("grid")}>Grid</button>
        <button class="seg-btn" class:active={viewMode === "list"} onclick={() => setView("list")}>List</button>
      </div>
      {#if viewMode === "grid"}<GridSizeControl value={gridSize} onChange={setGridSize} title="Style Thumbnail Size" />{/if}
      <button class="btn btn-compact" onclick={() => onOpenEditor()}>+ Edit / New</button>
    </div>

    {#if onDeleteMany}
      <BulkDeleteBar
        bind:this={bulkBar}
        count={selectedIds.length}
        totalCount={filteredTemplates.length}
        onSelectAll={selectAllDeletable}
        onClear={() => (selectedIds = [])}
        onDelete={deleteSelected}
      />
    {/if}

    <div class="scroll-area tpl-scroll">
      {#if viewMode === "grid"}
        <div class="tpl-grid" style:--tpl-min="{TPL_GRID_MIN[gridSize]}px">
          {#each filteredTemplates as tpl (tpl.id)}
            {@const isActive = tpl.id === activeTemplateId}
            {@const style = toPreviewStyle(tpl)}
            {@const bgTag = bgTagFor(tpl)}
            <div
              class="tpl-card"
              class:is-global={isActive}
              class:is-multi-sel={selectedIds.includes(tpl.id)}
              role="button"
              tabindex="0"
              onpointerdown={(e) => beginLuminaDrag(e, { kind: "template", templateId: tpl.id }, `Style: ${tpl.name}`)}
              onclick={(e) => handleTplClick(tpl.id, e)}
              ondblclick={() => onSetActive(tpl.id)}
              onkeydown={(e) => { if (e.key === "Enter") onSetActive(tpl.id); }}
            >
              <div class="card-stage">
                <StageCanvas {style} text={sampleText} playVideoBg={false} />
                <div class="card-overlay">
                  {#if isActive}<span class="global-badge">GLOBAL</span>{/if}
                  <div class="card-btns">
                    {#if hasPreviewItem}<button class="ov-btn" title="Apply to Previewed Item" onclick={(e) => { e.stopPropagation(); onApplyToPreview(tpl.id); }}>Apply</button>{/if}
                    {#if !isActive}<button class="ov-btn" title="Set Global Default" onclick={(e) => { e.stopPropagation(); onSetActive(tpl.id); }}>Global</button>{/if}
                    <button class="ov-btn" title="Edit Style" onclick={(e) => { e.stopPropagation(); onOpenEditor(tpl.id); }}>Edit</button>
                  </div>
                </div>
              </div>
              <div class="card-foot">
                <span class="name">{tpl.name}</span>
                <span class="bg-tag" class:is-bg={bgTag.isBg} title={bgTag.title}>{bgTag.label}</span>
                <span class="spec tabular">{tpl.fontSizePx}px</span>
              </div>
            </div>
          {/each}
        </div>
      {:else}
        <div class="tpl-list">
          {#each filteredTemplates as tpl (tpl.id)}
            {@const isActive = tpl.id === activeTemplateId}
            {@const style = toPreviewStyle(tpl)}
            {@const bgTag = bgTagFor(tpl)}
            <div
              class="row"
              class:is-global={isActive}
              class:is-multi-sel={selectedIds.includes(tpl.id)}
              role="button"
              tabindex="0"
              onpointerdown={(e) => beginLuminaDrag(e, { kind: "template", templateId: tpl.id }, `Style: ${tpl.name}`)}
              onclick={(e) => handleTplClick(tpl.id, e)}
              ondblclick={() => onSetActive(tpl.id)}
              onkeydown={(e) => { if (e.key === "Enter") onSetActive(tpl.id); }}
            >
              <div class="mini-stage"><StageCanvas {style} text="Aa" playVideoBg={false} /></div>
              <div class="meta">
                <div class="title">{tpl.name}{#if isActive}<span class="global-badge">GLOBAL</span>{/if}<span class="bg-tag" class:is-bg={bgTag.isBg} title={bgTag.title}>{bgTag.label}</span></div>
                <div class="sub">{tpl.fontFamily} • {tpl.fontSizePx}px • {tpl.textAlign}</div>
              </div>
              {#if hasPreviewItem}<button class="btn-mini" onclick={(e) => { e.stopPropagation(); onApplyToPreview(tpl.id); }}>Apply</button>{/if}
              <button class="btn-mini" onclick={(e) => { e.stopPropagation(); onOpenEditor(tpl.id); }}>Edit</button>
            </div>
          {/each}
        </div>
      {/if}
    </div>
  </div>
</div>

<style>
  .tpl-split { display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .tpl-main { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .tpl-toolbar { display: flex; align-items: center; gap: 6px; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); }
  .hint { flex: 1; min-width: 0; font-size: 11px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 4px; overflow: hidden; background: var(--bg-well); flex-shrink: 0; }
  .seg-btn { height: 22px; padding: 0 8px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .tpl-scroll { flex: 1; min-height: 0; overflow-x: hidden; }
  .tpl-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--tpl-min, 175px), 1fr)); gap: 9px; padding: 9px 10px; }
  .tpl-card { display: flex; flex-direction: column; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; background: var(--bg-well); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .tpl-card:hover { border-color: rgba(255, 255, 255, 0.35); }
  .tpl-card.is-multi-sel { border-color: var(--accent-preview); box-shadow: 0 0 0 2px var(--accent-preview); }
  .tpl-card.is-global { border-color: var(--accent-logo); box-shadow: 0 0 0 1px var(--accent-logo); }
  .card-stage { position: relative; aspect-ratio: 16 / 9; overflow: hidden; pointer-events: none; }
  .card-overlay { position: absolute; inset: 0; padding: 4px; display: flex; flex-direction: column; justify-content: space-between; align-items: flex-start; background: linear-gradient(to top, rgba(0, 0, 0, 0.55), transparent 55%); opacity: 0; transition: opacity 140ms ease; pointer-events: auto; }
  .tpl-card:hover .card-overlay, .tpl-card.is-global .card-overlay { opacity: 1; }
  .card-btns { display: flex; gap: 3px; align-self: flex-end; }
  .ov-btn { height: 18px; padding: 0 5px; border: 1px solid rgba(255, 255, 255, 0.25); border-radius: 3px; background: rgba(12, 14, 18, 0.85); color: #f8fafc; font-size: 9.5px; cursor: pointer; }
  .ov-btn:hover { background: var(--accent-preview); border-color: var(--accent-preview); }
  .card-foot { display: flex; align-items: center; justify-content: space-between; gap: 4px; padding: 4px 7px; font-size: 11px; }
  .name { flex: 1; min-width: 0; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .spec { font-size: 10px; color: var(--text-muted); }
  .tpl-list { padding: 3px 0; }
  .row { display: flex; align-items: center; gap: 8px; padding: 5px 10px; border-left: 2px solid transparent; border-bottom: 1px solid var(--border-hairline); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .row:hover { background: var(--bg-row-hover); }
  .row.is-multi-sel { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .row.is-global { border-left-color: var(--accent-logo); background: rgba(16, 185, 129, 0.08); }
  .mini-stage { position: relative; width: 48px; height: 27px; border-radius: 3px; overflow: hidden; border: 1px solid var(--border-hairline); flex-shrink: 0; pointer-events: none; }
  .meta { flex: 1; min-width: 0; pointer-events: none; }
  .title { display: flex; align-items: center; gap: 5px; font-size: 12px; font-weight: 500; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .sub { font-size: 10px; color: var(--text-secondary); }
  .global-badge { font-family: var(--font-mono); font-size: 8.5px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: rgba(16, 185, 129, 0.24); color: #a7f3d0; }
  .bg-tag { font-family: var(--font-mono); font-size: 8px; font-weight: 700; padding: 1px 4px; border-radius: 3px; background: var(--bg-control); color: var(--text-muted); border: 1px solid var(--border-hairline); flex-shrink: 0; }
  .bg-tag.is-bg { background: var(--badge-blue-bg); color: var(--badge-blue-fg); border-color: var(--badge-blue-border); }
</style>
