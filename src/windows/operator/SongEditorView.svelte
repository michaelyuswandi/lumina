<script lang="ts">
  import { untrack } from "svelte";
  import { loadStoredNum, saveStoredNum, startSplitDrag } from "../../lib/split";
  import {
    cleanStyleOverride, mergeSimpleLyricsWithSlideMeta, parseRawToSlidesClient,
    resolveItemStyle, slideIndexAtCursor,
  } from "../../lib/style";
  import type { PresentationItem, ProjectionSnapshot, Slide, SongStyleOverride } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";
  import AdvancedSlideList from "./AdvancedSlideList.svelte";
  import SimpleLyricsEditor from "./SimpleLyricsEditor.svelte";
  import SongLuxoraBox from "./SongLuxoraBox.svelte";
  import SongStylePanel from "./SongStylePanel.svelte";
  import SplitHandle from "./SplitHandle.svelte";
  import StyleTemplateBox from "./StyleTemplateBox.svelte";

  type EditorMode = "simple" | "advanced";
  type StyleScope = "song" | "slide";

  interface Props {
    snapshot: ProjectionSnapshot;
    editingItem: PresentationItem | null;
    isCurrentlyLive: boolean;
    onBack: () => void;
    onOpenTemplates: () => void;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    onSave: (opts: {
      id: string | null; title: string; author: string; rawLyrics: string;
      slides: Slide[] | null; templateId: string | null; styleOverride: SongStyleOverride | null;
      backgroundMediaId: string | null; backgroundPreset: string | null; applyToLive: boolean;
    }) => void;
  }

  let { snapshot, editingItem, isCurrentlyLive, onBack, onOpenTemplates, onSnapshot, onSave }: Props = $props();

  let editorMode = $state<EditorMode>("simple");
  let styleScope = $state<StyleScope>("song");
  let title = $state("");
  let author = $state("");
  let rawLyrics = $state("");
  let slides = $state<Slide[]>([]);
  let selectedSlideIdx = $state(0);
  let templateId = $state<string | null>(null);
  let backgroundMediaId = $state<string | null>(null);
  let backgroundPreset = $state("slate-amber");
  let songOv = $state<SongStyleOverride>({});
  let cursorPos = $state(0);
  let replaySeq = $state(0);
  let showShaderEd = $state(false);
  let edLeftW = $state(loadStoredNum("lumina.edLeftW", 440, 280, 680));
  let edRightW = $state(loadStoredNum("lumina.edRightW", 360, 300, 520));

  $effect(() => {
    const item = editingItem;
    untrack(() => {
      if (item) {
        title = item.title;
        author = item.author;
        slides = item.slides.map((s) => ({
          ...s,
          styleOverride: s.styleOverride ? { ...s.styleOverride } : null,
        }));
        rawLyrics = item.slides.map((s) => `[${s.label}]\n${s.lines}`).join("\n\n");
        templateId = item.templateId ?? null;
        backgroundMediaId = item.backgroundMediaId ?? null;
        backgroundPreset = item.backgroundPreset || "slate-amber";
        songOv = item.styleOverride ? { ...item.styleOverride } : {};
      } else {
        title = "";
        author = "";
        rawLyrics = "[Verse 1]\nLine 1\nLine 2\n\n[Chorus]\nChorus line 1\nChorus line 2";
        slides = parseRawToSlidesClient(rawLyrics);
        templateId = null;
        backgroundMediaId = null;
        backgroundPreset = "slate-amber";
        songOv = {};
      }
      selectedSlideIdx = 0;
      cursorPos = 0;
      styleScope = "song";
    });
  });

  function switchMode(next: EditorMode) {
    if (next === editorMode) return;
    if (next === "advanced") {
      slides = mergeSimpleLyricsWithSlideMeta(rawLyrics, slides);
      selectedSlideIdx = Math.min(selectedSlideIdx, Math.max(0, slides.length - 1));
      styleScope = "slide";
    } else {
      rawLyrics = slides.map((s) => `[${s.label}]\n${s.lines}`).join("\n\n");
      styleScope = "song";
    }
    editorMode = next;
  }

  let cursorPreview = $derived(slideIndexAtCursor(rawLyrics, cursorPos));
  let activeSlide = $derived(editorMode === "advanced" ? (slides[selectedSlideIdx] ?? null) : null);
  let previewSlide = $derived(activeSlide ?? slides[cursorPreview.index] ?? null);
  let previewText = $derived(editorMode === "advanced" ? (activeSlide?.lines ?? "") : cursorPreview.text);
  let previewNum = $derived(editorMode === "advanced" ? selectedSlideIdx + 1 : cursorPreview.index + 1);

  function applySlidePatch(patch: Partial<Slide>) {
    slides = slides.map((s, i) => (i === selectedSlideIdx ? { ...s, ...patch } : s));
  }

  function handleBackgroundChange(id: string | null) {
    if (styleScope === "slide" && activeSlide) applySlidePatch({ backgroundMediaId: id });
    else backgroundMediaId = id;
  }

  function handleOverrideChange(next: SongStyleOverride) {
    if (styleScope === "slide" && activeSlide) applySlidePatch({ styleOverride: cleanStyleOverride(next) });
    else songOv = next;
  }

  function handleResetStyle() {
    if (styleScope === "slide" && activeSlide) {
      applySlidePatch({ backgroundMediaId: null, backgroundPreset: null, styleOverride: null });
    } else {
      songOv = {};
      backgroundMediaId = null;
    }
  }

  let previewStyle = $derived(
    resolveItemStyle(
      { templateId, styleOverride: cleanStyleOverride(songOv), backgroundMediaId, backgroundPreset },
      snapshot,
      activeSlide,
    ),
  );

  function submit(applyToLive: boolean) {
    if (!title.trim()) return;
    const finalSlides = editorMode === "advanced" ? slides : mergeSimpleLyricsWithSlideMeta(rawLyrics, slides);
    onSave({
      id: editingItem?.id ?? null,
      title,
      author,
      rawLyrics,
      slides: finalSlides,
      templateId,
      styleOverride: cleanStyleOverride(songOv),
      backgroundMediaId,
      backgroundPreset,
      applyToLive,
    });
  }
</script>

<section class="editor-view" aria-label="Song Editor">
  <header class="editor-bar">
    <div class="bar-left">
      <button type="button" class="btn back-btn" onclick={onBack}>← Back to Show</button>
      <span class="bar-sep"></span>
      <span class="bar-title">{editingItem ? `Edit: ${editingItem.title}` : "New Song"}</span>
      <div class="seg" role="group" aria-label="Editor mode">
        <button type="button" class="seg-btn" class:active={editorMode === "simple"} onclick={() => switchMode("simple")}>Simple</button>
        <button type="button" class="seg-btn" class:active={editorMode === "advanced"} onclick={() => switchMode("advanced")}>Advanced</button>
      </div>
    </div>

    <div class="bar-right">
      {#if isCurrentlyLive}
        <span class="live-hint">Song is LIVE — "Save" keeps screen untouched</span>
      {/if}
      <button type="button" class="btn" onclick={onBack}>Cancel</button>
      <button type="button" class="btn save-btn" disabled={!title.trim()} onclick={() => submit(false)}>
        Save Song
      </button>
      {#if isCurrentlyLive}
        <button type="button" class="btn live-push-btn" disabled={!title.trim()} onclick={() => submit(true)}>
          Save &amp; Update Live
        </button>
      {/if}
    </div>
  </header>

  <div
    class="editor-grid"
    style:grid-template-columns="{edLeftW}px 5px minmax(260px, 1fr) 5px {edRightW}px"
  >
    <div class="left-col">
      <div class="meta-row">
        <label class="field"><span>Title</span><input type="text" required placeholder="Song title..." bind:value={title} /></label>
        <label class="field"><span>Author</span><input type="text" placeholder="Writer..." bind:value={author} /></label>
      </div>

      {#if editorMode === "simple"}
        <SimpleLyricsEditor {rawLyrics} onChange={(next) => (rawLyrics = next)} onCursorChange={(pos) => (cursorPos = pos)} />
      {:else}
        <AdvancedSlideList {slides} selectedIndex={selectedSlideIdx} onSelect={(idx) => (selectedSlideIdx = idx)} onChangeSlides={(next) => (slides = next)} />
      {/if}
    </div>

    <SplitHandle axis="x" label="Resize lyrics and preview" onDragStart={(e) => startSplitDrag("x", e, edLeftW, 280, 680, 1, (v) => (edLeftW = v), (v) => saveStoredNum("lumina.edLeftW", v))} />

    <div class="mid-col scroll-area">
      <div class="preview-head">
        <span>Proportional 16:9 Preview</span>
        <span class="preview-meta">
          <button type="button" class="replay-btn" title="Replay entrance motion" onclick={() => (replaySeq += 1)}>▶ Replay</button>
          <span class="tabular">Slide {previewNum}</span>
        </span>
      </div>
      <div class="preview-stage">
        {#key `${previewNum}|${replaySeq}`}
          <StageCanvas style={previewStyle} text={previewText} slide={previewSlide} transitions={snapshot.transitions ?? null} animateMotion={true} allow3d={true} />
        {/key}
      </div>

      {#if editorMode === "advanced" && activeSlide}
        <div class="seg scope-seg">
          <button type="button" class="seg-btn" class:active={styleScope === "song"} onclick={() => (styleScope = "song")}>Song Style</button>
          <button type="button" class="seg-btn" class:active={styleScope === "slide"} onclick={() => (styleScope = "slide")}>This Slide ({activeSlide.label}){activeSlide.backgroundMediaId || activeSlide.backgroundPreset || activeSlide.styleOverride ? " ●" : ""}</button>
        </div>
      {/if}

      {#key `${styleScope}|${selectedSlideIdx}|${activeSlide?.id ?? "song"}`}
        <StyleTemplateBox
          isSlideScope={editorMode === "advanced" && styleScope === "slide"}
          templates={snapshot.templates}
          activeTemplateId={snapshot.activeTemplateId}
          media={snapshot.media}
          {templateId}
          backgroundMediaId={styleScope === "slide" && activeSlide ? activeSlide.backgroundMediaId : backgroundMediaId}
          backgroundPreset={styleScope === "slide" && activeSlide ? (activeSlide.backgroundPreset ?? "") : backgroundPreset}
          effectivePreset={previewStyle.bgPreset}
          {showShaderEd}
          onToggleShaderEd={() => (showShaderEd = !showShaderEd)}
          onChangeTemplate={(id) => (templateId = id)}
          onChangeBackground={handleBackgroundChange}
          onChangePreset={(p) => { if (styleScope === "slide" && activeSlide) applySlidePatch({ backgroundPreset: p || null }); else backgroundPreset = p; }}
          onManageTemplates={onOpenTemplates}
        />
      {/key}
    </div>

    <SplitHandle axis="x" label="Resize preview and style" onDragStart={(e) => startSplitDrag("x", e, edRightW, 300, 520, -1, (v) => (edRightW = v), (v) => saveStoredNum("lumina.edRightW", v))} />

    <div class="right-col scroll-area">
      {#key `${styleScope}|${selectedSlideIdx}|${activeSlide?.id ?? "song"}`}
        <SongStylePanel
          scopeLabel={styleScope === "slide" ? `Slide ${selectedSlideIdx + 1} (${activeSlide?.label ?? ""}) Override` : "Per-Song Style Override"}
          hasBgOverride={(styleScope === "slide" && activeSlide ? (activeSlide.backgroundMediaId !== null || Boolean(activeSlide.backgroundPreset)) : backgroundMediaId !== null)}
          resolved={previewStyle}
          ov={styleScope === "slide" && activeSlide ? (activeSlide.styleOverride ?? {}) : songOv}
          onChangeOverride={handleOverrideChange}
          onResetOverrides={handleResetStyle}
        />
      {/key}
      {#if editingItem && snapshot.luxoraConfig?.enabled}
        <SongLuxoraBox cueKey={styleScope === "slide" && activeSlide ? `slide:${editingItem.id}:${activeSlide.id}` : `item:${editingItem.id}`} scopeLabel={styleScope === "slide" && activeSlide ? `Slide: ${activeSlide.label}` : "Song Default"} item={editingItem} {activeSlide} {snapshot} {onSnapshot} />
      {/if}
    </div>
  </div>
</section>
<style>
  .editor-view { display: flex; flex-direction: column; min-width: 0; min-height: 0; background: var(--bg-panel); overflow: hidden; }
  .editor-bar { display: flex; align-items: center; justify-content: space-between; gap: 12px; height: 42px; padding: 0 12px; background: var(--bg-well); border-bottom: 1px solid var(--border-hairline); flex-shrink: 0; }
  .bar-left, .bar-right { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .back-btn { font-weight: 600; background: var(--bg-control); border-color: var(--border-strong); flex-shrink: 0; }
  .bar-sep { width: 1px; height: 18px; background: var(--border-hairline); }
  .bar-title { font-weight: 600; font-size: 13px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 280px; }
  .seg { display: inline-flex; border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-panel); flex-shrink: 0; }
  .seg-btn { height: 24px; padding: 0 10px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 11px; font-weight: 500; cursor: pointer; }
  .seg-btn:last-child { border-right: none; }
  .seg-btn.active { background: var(--bg-control-hover); color: var(--text-primary); }
  .scope-seg { align-self: flex-start; flex-shrink: 0; }
  .live-hint { font-size: 11px; color: var(--accent-clear); white-space: nowrap; }
  .save-btn { background: var(--accent-preview); border-color: var(--accent-preview); color: #ffffff; font-weight: 600; }
  .save-btn:hover:not(:disabled), .live-push-btn:hover:not(:disabled) { filter: brightness(1.08); }
  .live-push-btn { background: var(--accent-live); border-color: var(--accent-live); color: #ffffff; font-weight: 600; }
  .editor-grid { flex: 1; min-height: 0; display: grid; overflow: hidden; }
  .left-col { display: flex; flex-direction: column; gap: 8px; padding: 12px; min-height: 0; }
  .meta-row { display: grid; grid-template-columns: 1.4fr 1fr; gap: 8px; }
  .field { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .field input { height: 28px; padding: 0 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); font-size: 12.5px; outline: none; }
  .mid-col, .right-col { display: flex; flex-direction: column; gap: 10px; padding: 12px; min-height: 0; }
  .preview-head { display: flex; justify-content: space-between; align-items: center; flex-shrink: 0; font-size: 11px; font-weight: 600; color: var(--text-secondary); text-transform: uppercase; letter-spacing: 0.04em; }
  .preview-meta { display: inline-flex; align-items: center; gap: 8px; }
  .replay-btn { height: 20px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 4px; background: var(--bg-control); color: var(--text-primary); font-size: 10px; font-weight: 600; text-transform: none; cursor: pointer; }
  .replay-btn:hover { background: var(--bg-control-hover); }
  .preview-stage { position: relative; aspect-ratio: 16 / 9; width: 100%; border: 1px solid var(--border-strong); border-radius: 6px; overflow: hidden; flex-shrink: 0; }
</style>
