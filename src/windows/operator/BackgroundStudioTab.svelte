<script lang="ts">
  import { untrack } from "svelte";
  import BulkDeleteBar from "../../components/ui/BulkDeleteBar.svelte";
  import GridSizeControl from "../../components/ui/GridSizeControl.svelte";
  import { beginLuminaDrag } from "../../lib/drag";
  import { applyRangeClick, libSelectionKeys, pruneSelection } from "../../lib/rangeSelect";
  import {
    applyPaletteToPreset, BG_CATEGORIES, defaultShaderConfig, encodeShaderPreset, shaderCssPreview,
    type BgCategoryId, type StudioBgItem,
  } from "../../lib/shaderCatalog";
  import { BUILT_IN_BACKGROUNDS } from "../../lib/shaderPresets";
  import { getCachedShaderThumb, renderShaderThumbSync } from "../../lib/shaderThumb";
  import { loadGridSize, saveStoredStr, type GridSize } from "../../lib/split";
  import type { CustomBackground, MediaAsset, PresentationTemplate, ProjectionSnapshot } from "../../lib/types";
  import ShaderSceneOverlay from "../../lib/ShaderSceneOverlay.svelte";
  import ShaderBgCanvas from "../output/ShaderBgCanvas.svelte";
  import BackgroundStudioModal from "./BackgroundStudioModal.svelte";
  import LibraryRail, { type RailFilterItem } from "./LibraryRail.svelte";

  interface Props {
    customBackgrounds: CustomBackground[];
    globalBgPreset: string | null;
    hasPreviewItem: boolean;
    media?: MediaAsset[];
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    onApplyToSong: (preset: string) => void;
    onApplyGlobal: (preset: string | null) => void;
    onUpsertCustomBg: (bg: CustomBackground) => void;
    onDeleteCustomBg: (id: string) => void;
    onDeleteCustomBgsMany?: (ids: string[]) => void;
    onSaveWithStyle: (bg: CustomBackground, tpl: PresentationTemplate) => void;
  }

  let {
    customBackgrounds, globalBgPreset, hasPreviewItem, media = [], onSnapshot,
    onApplyToSong, onApplyGlobal, onUpsertCustomBg, onDeleteCustomBg, onDeleteCustomBgsMany, onSaveWithStyle,
  }: Props = $props();

  let activeFilter = $state<string>("all");
  let query = $state("");
  let gridSize = $state<GridSize>(loadGridSize("lumina.bgStudioGridSize", "m"));
  let hoveredId = $state<string | null>(null);
  let editorOpen = $state(false);
  let editingBg = $state<StudioBgItem | null>(null);
  let selectedPal = $state<Record<string, number>>({});
  let thumbs = $state<Record<string, string>>({});
  let selectedIds = $state<string[]>([]);
  let anchorId = $state<string | null>(null);
  let bulkBar = $state<{ triggerDelete: () => void } | null>(null);

  $effect(() => {
    const next = pruneSelection(untrack(() => selectedIds), customBackgrounds.map((b) => b.id));
    if (next) selectedIds = next;
  });

  const BG_GRID_MIN: Record<GridSize, number> = { xs: 118, s: 148, m: 184, l: 236 };
  const setGridSize = (sz: GridSize) => { gridSize = sz; saveStoredStr("lumina.bgStudioGridSize", sz); };

  let customItems = $derived<StudioBgItem[]>(
    customBackgrounds.map((b) => ({
      id: b.id, name: b.name, category: (BG_CATEGORIES.some((c) => c.id === b.category) ? b.category : "light") as BgCategoryId,
      preset: b.preset, isCustom: true, favorite: Boolean(b.favorite), textColor: b.textColor ?? null, scrimOpacity: b.scrimOpacity ?? null,
    })),
  );

  let allItems = $derived<StudioBgItem[]>([...customItems, ...BUILT_IN_BACKGROUNDS]);

  let railItems = $derived<RailFilterItem[]>([
    { id: "all", label: "All Shaders", icon: "sparkles", count: allItems.length },
    { id: "custom", label: "My Custom", icon: "palette", count: customItems.length, tone: "fav" },
    ...BG_CATEGORIES.map((c) => ({
      id: c.id,
      label: c.label,
      icon: (c.id === "scenic" ? "sun" : c.id === "light" ? "sun" : c.id === "particles" ? "sparkles" : c.id === "atmosphere" ? "layers" : c.id === "glass" ? "image" : c.id === "geometric" ? "layout-grid" : "moon") as "sparkles",
      count: allItems.filter((b) => b.category === c.id).length,
    })),
  ]);

  let filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    return allItems.filter((b) => {
      if (activeFilter === "custom" && !b.isCustom) return false;
      if (activeFilter !== "all" && activeFilter !== "custom" && b.category !== activeFilter) return false;
      if (q && !b.name.toLowerCase().includes(q) && !b.preset.toLowerCase().includes(q)) return false;
      return true;
    });
  });

  function activePresetFor(bg: StudioBgItem): string {
    const idx = selectedPal[bg.id] ?? 0;
    const pal = bg.palettes?.[idx];
    return pal ? applyPaletteToPreset(bg.preset, pal) : bg.preset;
  }

  $effect(() => {
    const needed = filtered.map((b) => activePresetFor(b)).filter((p) => !thumbs[p] && !getCachedShaderThumb(p));
    if (needed.length === 0) return;
    let cancelled = false;
    let i = 0;
    const step = () => {
      if (cancelled) return;
      const patch: Record<string, string> = {};
      for (let k = 0; k < 4 && i < needed.length; k++, i++) {
        const p = needed[i];
        const url = renderShaderThumbSync(p, (key, refreshed) => {
          if (!cancelled) thumbs = { ...thumbs, [key]: refreshed };
        });
        if (url) patch[p] = url;
      }
      if (Object.keys(patch).length > 0) thumbs = { ...thumbs, ...patch };
      if (i < needed.length) requestAnimationFrame(step);
    };
    const raf = requestAnimationFrame(step);
    return () => { cancelled = true; cancelAnimationFrame(raf); };
  });

  function pickPalette(bg: StudioBgItem, idx: number, e: MouseEvent) {
    e.stopPropagation();
    selectedPal = { ...selectedPal, [bg.id]: idx };
    const nextPreset = bg.palettes?.[idx] ? applyPaletteToPreset(bg.preset, bg.palettes[idx]) : bg.preset;
    if (!thumbs[nextPreset]) {
      const url = renderShaderThumbSync(nextPreset);
      if (url) thumbs = { ...thumbs, [nextPreset]: url };
    }
  }

  function openNew() { editingBg = null; editorOpen = true; }
  function openNewImageMotion() { editingBg = { id: "", name: "Custom Image + Motion", category: "scenic", preset: encodeShaderPreset(defaultShaderConfig("livingImage")) }; editorOpen = true; }
  function openEdit(item: StudioBgItem) { editingBg = { ...item, preset: activePresetFor(item) }; editorOpen = true; }
  function handleBgClick(bg: StudioBgItem, preset: string, e: MouseEvent) {
    const customSet = new Set(customItems.map((c) => c.id));
    const res = applyRangeClick(filtered.map((b) => b.id), selectedIds, anchorId, bg.id, e, (id) => customSet.has(id));
    selectedIds = res.selected;
    anchorId = res.anchorId;
    if (res.handled) return;
    if (hasPreviewItem) onApplyToSong(preset);
    else onApplyGlobal(preset);
  }
  function deleteSelectedCustom() {
    if (selectedIds.length === 0) return;
    const ids = [...selectedIds];
    selectedIds = [];
    if (onDeleteCustomBgsMany) onDeleteCustomBgsMany(ids);
    else ids.forEach((id) => onDeleteCustomBg(id));
  }
  const selectAllCustom = () => { selectedIds = filtered.filter((b) => b.isCustom).map((b) => b.id); };
</script>

<div class="bg-split">
  <LibraryRail items={railItems} activeId={activeFilter} onSelect={(id) => (activeFilter = id)} />

  <div class="bg-main" use:libSelectionKeys={{ hasSelection: selectedIds.length > 0, onSelectAll: selectAllCustom, onTriggerDelete: () => bulkBar?.triggerDelete() }}>
    <div class="bg-toolbar">
      <input class="search-input" type="search" placeholder="Search 50+ GPU shaders & custom backgrounds..." bind:value={query} />
      <span class="cnt tabular">{filtered.length}</span>
      <GridSizeControl value={gridSize} onChange={setGridSize} title="Background Card Size" />
      {#if globalBgPreset}
        <button type="button" class="btn btn-compact" onclick={() => onApplyGlobal(null)}>Clr Global</button>
      {/if}
      <button type="button" class="btn btn-compact" onclick={openNewImageMotion}>+ Image + Motion</button>
      <button type="button" class="btn btn-compact add-btn" onclick={openNew}>+ New Background</button>
    </div>

    <BulkDeleteBar bind:this={bulkBar} count={selectedIds.length} totalCount={filtered.filter((b) => b.isCustom).length} itemLabel="custom selected" onSelectAll={selectAllCustom} onClear={() => (selectedIds = [])} onDelete={deleteSelectedCustom} />

    <div class="scroll-area bg-scroll">
      <div class="bg-grid" style:--bg-min="{BG_GRID_MIN[gridSize]}px">
        {#each filtered as bg (bg.id)}
          {@const preset = activePresetFor(bg)}
          {@const isGlobal = globalBgPreset === preset}
          {@const thumbUrl = thumbs[preset] ?? getCachedShaderThumb(preset)}
          {@const palIdx = selectedPal[bg.id] ?? 0}
          <div class="bg-item">
            <div
              class="bg-card"
              class:is-global={isGlobal}
              class:is-multi-sel={selectedIds.includes(bg.id)}
              role="button"
              tabindex="0"
              onmouseenter={() => (hoveredId = bg.id)}
              onmouseleave={() => { if (hoveredId === bg.id) hoveredId = null; }}
              onpointerdown={(e) => beginLuminaDrag(e, { kind: "bgPreset", preset }, `BG: ${bg.name}`)}
              onclick={(e) => handleBgClick(bg, preset, e)}
              ondblclick={() => onApplyGlobal(preset)}
              onkeydown={(e) => { if (e.key === "Enter") onApplyGlobal(preset); }}
            >
              <div class="card-vis" style:background={shaderCssPreview(preset)}>
                {#if hoveredId === bg.id}
                  <ShaderBgCanvas {preset} />
                {:else if thumbUrl}
                  <img class="thumb-img" src={thumbUrl} alt={bg.name} />
                  <ShaderSceneOverlay {preset} />
                {/if}
                <div class="card-ov">
                  <div class="top-tags">
                    {#if isGlobal}<span class="tag live">GLOBAL</span>{/if}
                    {#if bg.isCustom}<span class="tag cust">CUSTOM</span>{/if}
                  </div>
                  <div class="card-acts">
                    {#if hasPreviewItem}
                      <button type="button" class="ov-btn" title="Apply to Preview Song" onclick={(e) => { e.stopPropagation(); onApplyToSong(preset); }}>Song</button>
                    {/if}
                    <button type="button" class="ov-btn" title="Set Global Background" onclick={(e) => { e.stopPropagation(); onApplyGlobal(preset); }}>Global</button>
                    <button type="button" class="ov-btn" title="Customize in Background Studio" onclick={(e) => { e.stopPropagation(); openEdit(bg); }}>Edit</button>
                    {#if bg.isCustom}
                      <button type="button" class="ov-btn del" title="Delete Custom Background" onclick={(e) => { e.stopPropagation(); onDeleteCustomBg(bg.id); }}>×</button>
                    {/if}
                  </div>
                </div>
              </div>
            </div>

            <div class="card-meta">
              {#if bg.palettes && bg.palettes.length > 0}
                <div class="swatches">
                  {#each bg.palettes as pal, idx (pal.name)}
                    <button
                      type="button"
                      class="sw-dot"
                      class:sel={palIdx === idx}
                      title={pal.name}
                      style:background="linear-gradient(135deg, {pal.c2} 45%, {pal.ac} 100%)"
                      onclick={(e) => pickPalette(bg, idx, e)}
                    ></button>
                  {/each}
                </div>
              {/if}
              <div class="card-name">{bg.name}</div>
            </div>
          </div>
        {:else}
          <div class="empty">No backgrounds match. Click <strong>+ New Background</strong> to craft one.</div>
        {/each}
      </div>
    </div>
  </div>
</div>

{#if editorOpen}
  <BackgroundStudioModal
    initial={editingBg}
    {hasPreviewItem}
    {media}
    {onSnapshot}
    onSave={onUpsertCustomBg}
    {onSaveWithStyle}
    {onApplyToSong}
    onApplyGlobal={(p) => onApplyGlobal(p)}
    onClose={() => (editorOpen = false)}
  />
{/if}

<style>
  .bg-split { display: flex; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .bg-main { display: flex; flex-direction: column; flex: 1; min-width: 0; min-height: 0; overflow: hidden; }
  .bg-toolbar { display: flex; align-items: center; gap: 6px; padding: 6px 10px; border-bottom: 1px solid var(--border-hairline); }
  .search-input { width: 0; flex: 1 1 0; max-width: 340px; min-width: 110px; height: 24px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 12px; outline: none; margin-right: auto; }
  .cnt { font-size: 10.5px; color: var(--text-muted); }
  .add-btn { border-color: var(--badge-purple-border); background: var(--badge-purple-bg); color: var(--badge-purple-fg); font-weight: 600; }
  .bg-scroll { flex: 1; min-height: 0; overflow-x: hidden; }
  .bg-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(var(--bg-min, 184px), 1fr)); gap: 10px; padding: 10px; }
  .bg-item { display: flex; flex-direction: column; gap: 5px; min-width: 0; }
  .bg-card { display: flex; flex-direction: column; border: 1px solid var(--border-strong); border-radius: 7px; overflow: hidden; background: var(--bg-well); cursor: grab; user-select: none; -webkit-user-select: none; touch-action: none; -webkit-user-drag: none; }
  .bg-card:hover { border-color: var(--accent-preview); }
  .bg-card.is-multi-sel { border-color: var(--accent-preview); box-shadow: 0 0 0 2px var(--accent-preview); }
  .bg-card.is-global { border-color: var(--accent-logo); box-shadow: 0 0 0 1px var(--accent-logo); }
  .card-vis { position: relative; aspect-ratio: 16 / 9; overflow: hidden; }
  .thumb-img { width: 100%; height: 100%; object-fit: cover; display: block; pointer-events: none; }
  .card-ov { position: absolute; inset: 0; padding: 5px; display: flex; flex-direction: column; justify-content: space-between; background: linear-gradient(to top, rgba(0, 0, 0, 0.65), transparent 55%); opacity: 0; transition: opacity 120ms ease; }
  .bg-card:hover .card-ov, .bg-card.is-global .card-ov { opacity: 1; }
  .top-tags { display: flex; gap: 3px; }
  .tag { font-family: var(--font-mono); font-size: 8px; font-weight: 700; padding: 1px 4px; border-radius: 3px; }
  .tag.live { background: rgba(16, 185, 129, 0.88); color: #fff; }
  .tag.cust { background: rgba(139, 92, 246, 0.88); color: #fff; }
  .card-acts { display: flex; justify-content: flex-end; gap: 3px; }
  .ov-btn { height: 18px; padding: 0 5px; border: 1px solid rgba(255, 255, 255, 0.28); border-radius: 3px; background: rgba(12, 14, 18, 0.85); color: #f8fafc; font-size: 9.5px; cursor: pointer; }
  .ov-btn:hover { background: var(--accent-preview); border-color: var(--accent-preview); }
  .ov-btn.del:hover { background: var(--accent-live); border-color: var(--accent-live); }
  .card-meta { display: flex; flex-direction: column; gap: 3px; padding: 0 2px; }
  .swatches { display: flex; align-items: center; gap: 5px; }
  .sw-dot { width: 13px; height: 13px; padding: 0; border-radius: 50%; border: 1px solid rgba(255, 255, 255, 0.25); cursor: pointer; transition: transform 100ms ease; }
  .sw-dot:hover { transform: scale(1.15); }
  .sw-dot.sel { outline: 2px solid var(--text-primary); outline-offset: 1px; }
  .card-name { font-size: 10.5px; font-weight: 600; letter-spacing: 0.03em; text-transform: uppercase; color: var(--text-secondary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .empty { grid-column: 1 / -1; padding: 24px 12px; text-align: center; font-size: 11.5px; color: var(--text-muted); }
</style>
