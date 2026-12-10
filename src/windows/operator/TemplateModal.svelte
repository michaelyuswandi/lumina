<script lang="ts">
  import { fontStack } from "../../lib/ipc";
  import { SHADER_ENGINES } from "../../lib/shaderCatalog";
  import type { ResolvedRenderStyle } from "../../lib/style";
  import type {
    HorizontalAlign,
    PresentationTemplate,
    ProjectionSnapshot,
    TextAlignMode,
  } from "../../lib/types";
  import StageCanvas from "../output/StageCanvas.svelte";
  import TemplateFxPanel from "./TemplateFxPanel.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    initialTemplateId?: string | null;
    onClose: () => void;
    onSaveTemplate: (tpl: PresentationTemplate) => void;
    onDeleteTemplate: (id: string) => void;
    onSetActive: (id: string) => void;
  }

  type DragMode = "none" | "move" | "margin-l" | "margin-r" | "margin-t" | "margin-b" | "font";

  let { snapshot, initialTemplateId = null, onClose, onSaveTemplate, onDeleteTemplate, onSetActive }: Props = $props();
  let selectedId = $state("");
  let loadedId = $state("");
  let draft = $state<PresentationTemplate | null>(null);
  let showGuides = $state(true);

  const samplePresets = [
    { label: "2 Lines", text: "Besar setia-Mu, Allah Bapaku\nBesar kasih-Mu berlimpah-limpah" },
    { label: "Chorus", text: "Dari pulau dan benua\nTerdengar selalu t'rus" },
    { label: "Long Verse", text: "Tiada berubah kasih setia-Mu\nDari kekal sampai selamanya\nKunyanyikan syukur bagi nama-Mu\nS'gala kemuliaan bagi-Mu" },
  ];
  let sampleIdx = $state(0);
  let useCustomSample = $state(false);
  let customSample = $state("Besar setia-Mu, Allah Bapaku\nBesar kasih-Mu berlimpah-limpah");
  let transitionPulse = $state(0);

  let stageEl = $state<HTMLDivElement | null>(null);
  let dragMode = $state<DragMode>("none");
  let dragStartY = 0;
  let dragStartFont = 52;
  let hudLabel = $state("");
  let pendingNewPrevIds = $state<Set<string> | null>(null);

  function isTemplateModified(a: PresentationTemplate, b: PresentationTemplate): boolean {
    return (
      a.name !== b.name ||
      a.fontFamily !== b.fontFamily ||
      a.fontSizePx !== b.fontSizePx ||
      a.fontWeight !== b.fontWeight ||
      a.textColor !== b.textColor ||
      a.uppercase !== b.uppercase ||
      a.lineHeight !== b.lineHeight ||
      a.horizontalAlign !== b.horizontalAlign ||
      a.textAlign !== b.textAlign ||
      a.outlinePx !== b.outlinePx ||
      a.outlineColor !== b.outlineColor ||
      a.shadowStrength !== b.shadowStrength ||
      a.scrimOpacity !== b.scrimOpacity ||
      a.safeMarginPct !== b.safeMarginPct ||
      a.lowerThirdBg !== b.lowerThirdBg ||
      (a.backgroundMediaId ?? null) !== (b.backgroundMediaId ?? null) ||
      a.backgroundPreset !== b.backgroundPreset ||
      (a.renderMode ?? "flat") !== (b.renderMode ?? "flat") ||
      (a.transitionType ?? "fade") !== (b.transitionType ?? "fade") ||
      (a.textFinish ?? "solid") !== (b.textFinish ?? "solid") ||
      (a.glowStrength ?? 0.35) !== (b.glowStrength ?? 0.35) ||
      (a.depth3dPx ?? 8) !== (b.depth3dPx ?? 8) ||
      (a.perspectiveTilt ?? 0.25) !== (b.perspectiveTilt ?? 0.25) ||
      (a.particleAmount ?? 0.45) !== (b.particleAmount ?? 0.45) ||
      (a.videoReactive ?? true) !== (b.videoReactive ?? true) ||
      (a.blendMode ?? "normal") !== (b.blendMode ?? "normal") ||
      (a.transitionMs ?? 380) !== (b.transitionMs ?? 380) ||
      (a.lineStaggerMs ?? 45) !== (b.lineStaggerMs ?? 45)
    );
  }

  $effect(() => {
    if (pendingNewPrevIds) {
      const created = snapshot.templates.find((t) => !pendingNewPrevIds!.has(t.id));
      if (created) {
        pendingNewPrevIds = null;
        selectedId = created.id;
        loadedId = created.id;
        draft = { ...created };
        return;
      }
    }
    if (initialTemplateId && snapshot.templates.some((t) => t.id === initialTemplateId) && !selectedId) {
      selectedId = initialTemplateId;
    } else if (!selectedId || !snapshot.templates.some((t) => t.id === selectedId)) {
      selectedId = snapshot.activeTemplateId;
    }
    if (selectedId && (selectedId !== loadedId || !draft)) {
      const found = snapshot.templates.find((t) => t.id === selectedId);
      if (found) {
        draft = { ...found };
        loadedId = selectedId;
      }
    }
  });

  let savedSource = $derived(snapshot.templates.find((t) => t.id === selectedId) ?? null);
  let isDirty = $derived(
    Boolean(draft && savedSource && isTemplateModified(draft, savedSource)),
  );

  let activeSampleText = $derived.by(() => {
    const base = useCustomSample ? customSample : samplePresets[sampleIdx % samplePresets.length].text;
    // Append zero-width space toggling on manual Test Transition so StageCanvas retriggers animation cleanly
    return transitionPulse % 2 === 1 ? `${base}\u200B` : base;
  });

  let bgMedia = $derived(
    snapshot.media.filter((m) => m.kind !== "audio" && m.kind !== "logo"),
  );
  let customBgs = $derived(snapshot.customBackgrounds ?? []);
  const classicPresets = new Set(["slate-amber", "deep-ocean", "charcoal-emerald", "obsidian-gold", "pure-black"]);
  const shaderPresetIds = new Set(SHADER_ENGINES.map((e) => `shader:${e.id}`));
  let isGrad = $derived(Boolean(draft?.backgroundPreset.startsWith("grad:#")));
  let isSolid = $derived(Boolean(draft?.backgroundPreset.startsWith("#")));
  let isUnlistedPreset = $derived(
    Boolean(
      draft &&
      !isGrad &&
      !isSolid &&
      !classicPresets.has(draft.backgroundPreset) &&
      !shaderPresetIds.has(draft.backgroundPreset) &&
      !customBgs.some((cb) => cb.preset === draft?.backgroundPreset),
    ),
  );
  let pHex = $derived(
    draft && isGrad ? draft.backgroundPreset.slice(5) : draft && isSolid ? draft.backgroundPreset : "#1e3a5f",
  );

  let previewStyle = $derived.by<ResolvedRenderStyle | null>(() => {
    if (!draft) return null;
    const bgAsset = draft.backgroundMediaId
      ? (snapshot.media.find((m) => m.id === draft?.backgroundMediaId) ?? null)
      : null;
    return {
      templateName: draft.name,
      fontFamily: draft.fontFamily,
      fontCss: fontStack(draft.fontFamily),
      fontSizePx: draft.fontSizePx,
      fontWeight: draft.fontWeight,
      textColor: draft.textColor,
      uppercase: draft.uppercase,
      lineHeight: draft.lineHeight,
      horizontalAlign: draft.horizontalAlign,
      textAlign: draft.textAlign,
      outlinePx: draft.outlinePx,
      outlineColor: draft.outlineColor,
      shadowStrength: draft.shadowStrength,
      scrimOpacity: draft.scrimOpacity,
      safeMarginPct: draft.safeMarginPct,
      lowerThirdBg: draft.lowerThirdBg,
      bgAsset,
      bgPreset: draft.backgroundPreset,
      transitionMs: draft.transitionMs ?? snapshot.theme.transitionMs,
      bgFit: snapshot.theme.bgFit ?? "cover",
      bgBlurPx: snapshot.theme.bgBlurPx ?? 0,
      bgPlaybackRate: snapshot.theme.bgPlaybackRate ?? 1.0,
      renderMode: draft.renderMode ?? "flat",
      transitionType: draft.transitionType ?? "fade",
      textFinish: draft.textFinish ?? "solid",
      glowStrength: draft.glowStrength ?? 0.35,
      depth3dPx: draft.depth3dPx ?? 8,
      perspectiveTilt: draft.perspectiveTilt ?? 0.25,
      particleAmount: draft.particleAmount ?? 0.45,
      videoReactive: draft.videoReactive ?? true,
      blendMode: draft.blendMode ?? "normal",
      lineStaggerMs: draft.lineStaggerMs ?? 45,
    };
  });

  function selectTemplate(t: PresentationTemplate) {
    selectedId = t.id;
    loadedId = t.id;
    draft = { ...t };
  }

  function createNew(fromCurrent: boolean) {
    const base = fromCurrent && draft ? draft : snapshot.templates[0];
    const next: PresentationTemplate = {
      ...base,
      id: "",
      name: fromCurrent && draft ? `${draft.name} Copy` : "New Template",
    };
    pendingNewPrevIds = new Set(snapshot.templates.map((t) => t.id));
    onSaveTemplate(next);
  }

  function handleSave() {
    if (!draft) return;
    onSaveTemplate(draft);
  }

  function testTransition() {
    if (useCustomSample) {
      transitionPulse += 1;
    } else {
      sampleIdx = (sampleIdx + 1) % samplePresets.length;
    }
  }

  const hLabel = (h: HorizontalAlign) => (h === "left" ? "Left" : h === "right" ? "Right" : "Center");
  const vLabel = (v: TextAlignMode) => (v === "top" ? "Top" : v === "lower" ? "Lower" : "Middle");

  function beginDrag(mode: DragMode, e: PointerEvent) {
    if (!draft || !stageEl) return;
    e.preventDefault();
    e.stopPropagation();
    dragMode = mode;
    dragStartY = e.clientY;
    dragStartFont = draft.fontSizePx;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    updateDrag(e);
  }

  function updateDrag(e: PointerEvent) {
    if (dragMode === "none" || !draft || !stageEl) return;
    const rect = stageEl.getBoundingClientRect();
    const nx = Math.min(1, Math.max(0, (e.clientX - rect.left) / rect.width));
    const ny = Math.min(1, Math.max(0, (e.clientY - rect.top) / rect.height));

    if (dragMode === "move") {
      const nextH: HorizontalAlign = nx < 0.34 ? "left" : nx > 0.66 ? "right" : "center";
      const nextV: TextAlignMode = ny < 0.34 ? "top" : ny > 0.66 ? "lower" : "center";
      if (draft.horizontalAlign !== nextH) draft.horizontalAlign = nextH;
      if (draft.textAlign !== nextV) draft.textAlign = nextV;
      hudLabel = `Snap: ${hLabel(nextH)} • ${vLabel(nextV)}`;
    } else if (dragMode === "margin-l" || dragMode === "margin-r" || dragMode === "margin-t" || dragMode === "margin-b") {
      let pct = draft.safeMarginPct;
      if (dragMode === "margin-l") pct = Math.round(nx * 100);
      else if (dragMode === "margin-r") pct = Math.round((1 - nx) * 100);
      else if (dragMode === "margin-t") pct = Math.round(ny * 100);
      else if (dragMode === "margin-b") pct = Math.round((1 - ny) * 100);
      draft.safeMarginPct = Math.min(14, Math.max(3, pct));
      hudLabel = `Safe Margin: ${draft.safeMarginPct}%`;
    } else if (dragMode === "font") {
      const dy = e.clientY - dragStartY;
      const raw = dragStartFont + Math.round(dy * 0.25);
      const snapped = Math.round(Math.min(88, Math.max(28, raw)) / 2) * 2;
      draft.fontSizePx = snapped;
      hudLabel = `Font Size: ${snapped}px`;
    }
  }

  function endDrag(e: PointerEvent) {
    if (dragMode === "none") return;
    try {
      (e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId);
    } catch {
      // Ignore if pointer already released
    }
    dragMode = "none";
    hudLabel = "";
  }

  const alignRows: TextAlignMode[] = ["top", "center", "lower"];
  const alignCols: HorizontalAlign[] = ["left", "center", "right"];
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div
    class="tpl-modal"
    role="dialog"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={(e) => {
      if (e.key === "Escape") onClose();
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        e.preventDefault();
        handleSave();
      }
    }}
  >
    <header class="head">
      <div class="head-left">
        <span>Presentation Templates Studio</span>
        {#if isDirty}
          <span class="dirty-pill">Unsaved</span>
        {/if}
      </div>
      <button class="btn-icon" onclick={onClose} aria-label="Close">×</button>
    </header>

    <div class="tpl-body">
      <!-- LEFT COLUMN: Template List -->
      <aside class="tpl-list">
        <div class="list-actions">
          <button class="btn btn-compact" onclick={() => createNew(false)}>+ New</button>
          <button class="btn btn-compact" onclick={() => createNew(true)}>Duplicate</button>
        </div>
        <div class="scroll-area list-scroll">
          {#each snapshot.templates as t (t.id)}
            <button
              class="tpl-row"
              class:selected={selectedId === t.id}
              onclick={() => selectTemplate(t)}
            >
              <span class="tpl-name">{t.name}</span>
              {#if t.id === snapshot.activeTemplateId}
                <span class="global-badge">GLOBAL</span>
              {/if}
            </button>
          {/each}
        </div>
      </aside>

      {#if draft && previewStyle}
        <!-- CENTER COLUMN: Sticky Interactive 16:9 Canvas -->
        <section class="stage-col">
          <div class="stage-toolbar">
            <span class="stage-hint">Drag text to snap (9 zones) • Drag dashed edges for margin • Drag corner for font size</span>
            <div class="stage-tools">
              <button
                type="button"
                class="tool-chip"
                class:active={showGuides}
                onclick={() => (showGuides = !showGuides)}
              >
                Guides {showGuides ? "ON" : "OFF"}
              </button>
              <button type="button" class="tool-chip primary" onclick={testTransition}>
                ▶ Test Transition
              </button>
            </div>
          </div>

          <div class="stage-wrap">
            <div class="stage-preview" bind:this={stageEl}>
              <StageCanvas style={previewStyle} text={activeSampleText} allow3d={true} />

              <!-- Interactive Drag & Snap Overlay -->
              <div
                class="stage-overlay"
                role="presentation"
                class:dragging={dragMode !== "none"}
                class:guides-hidden={!showGuides && dragMode === "none"}
                onpointerdown={(e) => beginDrag("move", e)}
                onpointermove={updateDrag}
                onpointerup={endDrag}
                onpointercancel={endDrag}
              >
                <!-- Center Crosshair Guides -->
                {#if showGuides || dragMode === "move"}
                  <div class="guide-v" class:snapped={draft.horizontalAlign === "center"}></div>
                  <div class="guide-h" class:snapped={draft.textAlign === "center"}></div>
                {/if}

                <!-- 9-Zone Snap Grid (Highlighted while dragging move) -->
                {#if dragMode === "move"}
                  <div class="snap-grid">
                    {#each alignRows as v}
                      {#each alignCols as h}
                        <div
                          class="snap-cell"
                          class:active={draft.horizontalAlign === h && draft.textAlign === v}
                        >
                          <span>{hLabel(h)} · {vLabel(v)}</span>
                        </div>
                      {/each}
                    {/each}
                  </div>
                {/if}

                <!-- Safe Margin Interactive Frame -->
                <div class="safe-frame" style={`inset: ${draft.safeMarginPct}%;`}>
                  <div
                    class="edge-handle edge-t"
                    role="presentation"
                    title="Drag to adjust Safe Margin"
                    onpointerdown={(e) => beginDrag("margin-t", e)}
                    onpointermove={updateDrag}
                    onpointerup={endDrag}
                    onpointercancel={endDrag}
                  ></div>
                  <div
                    class="edge-handle edge-b"
                    role="presentation"
                    title="Drag to adjust Safe Margin"
                    onpointerdown={(e) => beginDrag("margin-b", e)}
                    onpointermove={updateDrag}
                    onpointerup={endDrag}
                    onpointercancel={endDrag}
                  ></div>
                  <div
                    class="edge-handle edge-l"
                    role="presentation"
                    title="Drag to adjust Safe Margin"
                    onpointerdown={(e) => beginDrag("margin-l", e)}
                    onpointermove={updateDrag}
                    onpointerup={endDrag}
                    onpointercancel={endDrag}
                  ></div>
                  <div
                    class="edge-handle edge-r"
                    role="presentation"
                    title="Drag to adjust Safe Margin"
                    onpointerdown={(e) => beginDrag("margin-r", e)}
                    onpointermove={updateDrag}
                    onpointerup={endDrag}
                    onpointercancel={endDrag}
                  ></div>

                  <!-- Corner Handle: Font Size -->
                  <div
                    class="font-handle"
                    role="presentation"
                    title="Drag up/down to resize font ({draft.fontSizePx}px)"
                    onpointerdown={(e) => beginDrag("font", e)}
                    onpointermove={updateDrag}
                    onpointerup={endDrag}
                    onpointercancel={endDrag}
                  >
                    <span>Aa</span>
                  </div>
                </div>

                {#if hudLabel}
                  <div class="drag-hud">{hudLabel}</div>
                {/if}
              </div>
            </div>
          </div>

          <!-- Sample Lyric Tester Bar -->
          <div class="sample-bar">
            <div class="sample-tabs">
              <span class="sample-lbl">Preview Text:</span>
              {#each samplePresets as p, i}
                <button
                  type="button"
                  class="tool-chip"
                  class:active={!useCustomSample && sampleIdx === i}
                  onclick={() => {
                    useCustomSample = false;
                    sampleIdx = i;
                  }}
                >
                  {p.label}
                </button>
              {/each}
              <button
                type="button"
                class="tool-chip"
                class:active={useCustomSample}
                onclick={() => (useCustomSample = true)}
              >
                Custom
              </button>
              <span class="status-meta">
                {hLabel(draft.horizontalAlign)} · {vLabel(draft.textAlign)} | {draft.fontSizePx}px | Margin {draft.safeMarginPct}%
              </span>
            </div>
            {#if useCustomSample}
              <textarea
                class="sample-input"
                rows="2"
                bind:value={customSample}
                placeholder="Ketik contoh lirik di sini untuk menguji tata letak & animasi..."
              ></textarea>
            {/if}
          </div>
        </section>

        <!-- RIGHT COLUMN: Scrollable Inspector + Sticky Footer -->
        <aside class="inspector-col">
          <div class="inspector-scroll">
            <!-- Section 1: Typography -->
            <div class="sec">
              <div class="sec-title">Typography</div>
              <label class="f">
                <span>Template Name</span>
                <input type="text" bind:value={draft.name} />
              </label>

              <label class="f">
                <span>Font Family &amp; Weight</span>
                <div class="inline">
                  <select bind:value={draft.fontFamily}>
                    <option value="system">System Sans</option>
                    <option value="geometric">Modern Geometric</option>
                    <option value="serif">Classic Serif</option>
                    <option value="condensed">Bold Condensed</option>
                  </select>
                  <select class="wt-sel" bind:value={draft.fontWeight}>
                    <option value={500}>500</option>
                    <option value={600}>600</option>
                    <option value={700}>700</option>
                    <option value={800}>800</option>
                  </select>
                </div>
              </label>

              <div class="two-col">
                <label class="f">
                  <span>Size ({draft.fontSizePx}px)</span>
                  <input type="range" min="28" max="88" step="2" bind:value={draft.fontSizePx} />
                </label>
                <label class="f">
                  <span>Line Height ({draft.lineHeight.toFixed(2)})</span>
                  <input type="range" min="1.05" max="1.65" step="0.05" bind:value={draft.lineHeight} />
                </label>
              </div>

              <label class="f">
                <span>Color &amp; Style</span>
                <div class="inline">
                  <input type="color" class="color-in" bind:value={draft.textColor} />
                  <label class="chk"><input type="checkbox" bind:checked={draft.uppercase} /> CAPS</label>
                  <label class="chk"><input type="checkbox" bind:checked={draft.lowerThirdBg} /> Lower Bar</label>
                </div>
              </label>
            </div>

            <!-- Section 2: Position & Readability -->
            <div class="sec">
              <div class="sec-title">Position &amp; Readability</div>
              <div class="pos-row">
                <div class="align-matrix" role="group" aria-label="Text alignment grid">
                  {#each alignRows as v}
                    {#each alignCols as h}
                      <button
                        type="button"
                        class="align-dot"
                        class:active={draft.horizontalAlign === h && draft.textAlign === v}
                        title={`${hLabel(h)} · ${vLabel(v)}`}
                        onclick={() => {
                          if (!draft) return;
                          draft.horizontalAlign = h;
                          draft.textAlign = v;
                        }}
                      ></button>
                    {/each}
                  {/each}
                </div>
                <div class="pos-sliders">
                  <label class="f">
                    <span>Safe Margin ({draft.safeMarginPct}%)</span>
                    <input type="range" min="3" max="14" step="1" bind:value={draft.safeMarginPct} />
                  </label>
                  <label class="f">
                    <span>Background Dim ({Math.round(draft.scrimOpacity * 100)}%)</span>
                    <input type="range" min="0" max="0.85" step="0.05" bind:value={draft.scrimOpacity} />
                  </label>
                </div>
              </div>

              <label class="f">
                <span>Outline ({draft.outlinePx}px) &amp; Shadow ({Math.round(draft.shadowStrength * 100)}%)</span>
                <div class="inline">
                  <input type="range" min="0" max="3.5" step="0.5" bind:value={draft.outlinePx} />
                  <input type="color" class="color-in" bind:value={draft.outlineColor} />
                  <input type="range" min="0" max="1" step="0.05" bind:value={draft.shadowStrength} />
                </div>
              </label>
            </div>

            <!-- Section 3: Motion & FX -->
            <TemplateFxPanel
              {draft}
              onChange={(patch) => {
                if (draft) draft = { ...draft, ...patch };
              }}
              onTestSlide={testTransition}
            />

            <!-- Section 4: Background -->
            <div class="sec">
              <div class="sec-title">Default Background</div>
              <label class="f">
                <span>Media Override (Video / Image)</span>
                <select
                  value={draft.backgroundMediaId ?? ""}
                  onchange={(e) => {
                    if (draft) draft.backgroundMediaId = e.currentTarget.value || null;
                  }}
                >
                  <option value="">Use Preset / Shader Below</option>
                  {#each bgMedia as m (m.id)}
                    <option value={m.id}>{m.name}</option>
                  {/each}
                </select>
              </label>

              <label class="f">
                <span>Preset / GPU Shader</span>
                <div class="inline">
                  <select
                    value={isGrad ? "__grad" : isSolid ? "__solid" : draft.backgroundPreset}
                    onchange={(e) => {
                      if (!draft) return;
                      const v = e.currentTarget.value;
                      draft.backgroundPreset = v === "__grad" ? `grad:${pHex}` : v === "__solid" ? pHex : v;
                    }}
                  >
                    {#if isUnlistedPreset}
                      <option value={draft.backgroundPreset}>Custom Shader ({draft.backgroundPreset.split("?")[0].replace("shader:", "")})</option>
                    {/if}
                    <optgroup label="Classic Gradients">
                      <option value="slate-amber">Slate Amber</option>
                      <option value="deep-ocean">Deep Ocean</option>
                      <option value="charcoal-emerald">Charcoal Emerald</option>
                      <option value="obsidian-gold">Obsidian Gold</option>
                      <option value="pure-black">Pure Black</option>
                    </optgroup>
                    {#if customBgs.length > 0}
                      <optgroup label="Background Studio (Custom)">
                        {#each customBgs as cb (cb.id)}
                          <option value={cb.preset}>{cb.name}</option>
                        {/each}
                      </optgroup>
                    {/if}
                    <optgroup label="GPU Shaders (46 Engines)">
                      {#each SHADER_ENGINES as eng (eng.id)}
                        <option value={`shader:${eng.id}`}>Shader: {eng.label}</option>
                      {/each}
                    </optgroup>
                    <optgroup label="Custom Color">
                      <option value="__grad">Custom Gradient…</option>
                      <option value="__solid">Solid Color…</option>
                    </optgroup>
                  </select>
                  {#if isGrad || isSolid}
                    <input
                      type="color"
                      class="color-in"
                      value={pHex}
                      oninput={(e) => {
                        if (draft) {
                          draft.backgroundPreset = isGrad ? `grad:${e.currentTarget.value}` : e.currentTarget.value;
                        }
                      }}
                    />
                  {/if}
                </div>
              </label>
            </div>
          </div>

          <!-- Sticky Action Footer -->
          <footer class="inspector-footer">
            <div class="left-acts">
              {#if draft.id !== snapshot.activeTemplateId}
                <button class="btn btn-compact" onclick={() => draft && onSetActive(draft.id)}>Set Global</button>
              {/if}
              {#if snapshot.templates.length > 1}
                <button class="btn btn-compact danger" onclick={() => draft && onDeleteTemplate(draft.id)}>Delete</button>
              {/if}
            </div>
            <button class="btn save-btn" class:dirty={isDirty} onclick={handleSave}>
              {isDirty ? "Save Changes" : "Save Template"}
            </button>
          </footer>
        </aside>
      {/if}
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed; inset: 0; background: rgba(0, 0, 0, 0.72);
    display: flex; align-items: center; justify-content: center; z-index: 65;
  }
  .tpl-modal {
    width: min(1180px, 95vw); height: min(740px, 92vh);
    display: flex; flex-direction: column;
    background: var(--bg-panel); border: 1px solid var(--border-strong);
    border-radius: 9px; overflow: hidden;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.55);
  }
  .head {
    display: flex; align-items: center; justify-content: space-between;
    height: 40px; padding: 0 14px; flex-shrink: 0;
    border-bottom: 1px solid var(--border-hairline); font-weight: 600; font-size: 13px;
  }
  .head-left { display: flex; align-items: center; gap: 8px; }
  .dirty-pill {
    font-size: 10px; font-weight: 600; padding: 2px 6px; border-radius: 99px;
    background: rgba(245, 158, 11, 0.2); color: #fcd34d; border: 1px solid rgba(245, 158, 11, 0.45);
  }

  .tpl-body {
    flex: 1; min-height: 0;
    display: grid; grid-template-columns: 185px minmax(0, 1fr) 340px;
  }

  /* Left Template List */
  .tpl-list {
    display: flex; flex-direction: column; min-height: 0;
    background: var(--bg-well); border-right: 1px solid var(--border-hairline);
  }
  .list-actions { display: flex; gap: 6px; padding: 8px; border-bottom: 1px solid var(--border-hairline); flex-shrink: 0; }
  .list-scroll { flex: 1; min-height: 0; overflow-y: auto; }
  .tpl-row {
    width: 100%; display: flex; align-items: center; justify-content: space-between; gap: 6px;
    padding: 8px 10px; border: none; border-left: 2px solid transparent;
    background: transparent; text-align: left; font-size: 12px; cursor: pointer;
  }
  .tpl-row:hover { background: var(--bg-row-hover); }
  .tpl-row.selected { background: var(--bg-row-selected); border-left-color: var(--accent-preview); }
  .tpl-name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .global-badge {
    font-family: var(--font-mono); font-size: 9px; padding: 1px 4px; border-radius: 3px;
    background: rgba(16, 185, 129, 0.22); color: #a7f3d0; flex-shrink: 0;
  }

  /* Center Stage Column */
  .stage-col {
    display: flex; flex-direction: column; min-width: 0; min-height: 0;
    background: #090d14; padding: 12px 16px; gap: 10px;
  }
  .stage-toolbar {
    display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap;
  }
  .stage-hint { font-size: 11px; color: var(--text-secondary); }
  .stage-tools { display: flex; align-items: center; gap: 6px; }

  .stage-wrap {
    flex: 1; min-height: 0; min-width: 0;
    container-type: size;
    display: flex; align-items: center; justify-content: center;
  }
  .stage-preview {
    position: relative;
    width: min(100cqw, calc(100cqh * 16 / 9));
    height: min(100cqh, calc(100cqw * 9 / 16));
    border: 1px solid var(--border-strong); border-radius: 7px; overflow: hidden;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.48);
    user-select: none;
  }

  /* Interactive Overlay */
  .stage-overlay {
    position: absolute; inset: 0; z-index: 12;
    cursor: grab; touch-action: none;
  }
  .stage-overlay.dragging { cursor: grabbing; }
  .stage-overlay.guides-hidden .safe-frame { opacity: 0; }
  .stage-overlay.guides-hidden:hover .safe-frame { opacity: 0.55; }

  .guide-v, .guide-h {
    position: absolute; pointer-events: none; transition: opacity 120ms ease;
  }
  .guide-v {
    top: 0; bottom: 0; left: 50%; width: 1px;
    background: rgba(148, 163, 184, 0.22);
  }
  .guide-h {
    left: 0; right: 0; top: 50%; height: 1px;
    background: rgba(148, 163, 184, 0.22);
  }
  .guide-v.snapped, .guide-h.snapped {
    background: rgba(56, 189, 248, 0.7);
    box-shadow: 0 0 6px rgba(56, 189, 248, 0.5);
  }

  .snap-grid {
    position: absolute; inset: 0; pointer-events: none;
    display: grid; grid-template-columns: repeat(3, 1fr); grid-template-rows: repeat(3, 1fr);
    padding: 4px; gap: 4px;
  }
  .snap-cell {
    border: 1px dashed rgba(148, 163, 184, 0.28); border-radius: 4px;
    display: flex; align-items: center; justify-content: center;
    background: rgba(15, 23, 42, 0.14);
    font-size: 10px; font-weight: 600; color: rgba(226, 232, 240, 0.55);
  }
  .snap-cell.active {
    border-color: #38bdf8; background: rgba(56, 189, 248, 0.18); color: #e0f2fe;
  }

  .safe-frame {
    position: absolute; border: 1px dashed rgba(96, 165, 250, 0.65);
    border-radius: 3px; pointer-events: none; transition: opacity 140ms ease;
  }
  .edge-handle {
    position: absolute; pointer-events: auto; background: transparent;
  }
  .edge-handle:hover { background: rgba(56, 189, 248, 0.35); }
  .edge-t { top: -5px; left: 10px; right: 10px; height: 10px; cursor: ns-resize; }
  .edge-b { bottom: -5px; left: 10px; right: 10px; height: 10px; cursor: ns-resize; }
  .edge-l { left: -5px; top: 10px; bottom: 10px; width: 10px; cursor: ew-resize; }
  .edge-r { right: -5px; top: 10px; bottom: 10px; width: 10px; cursor: ew-resize; }

  .font-handle {
    position: absolute; right: -10px; bottom: -10px; width: 22px; height: 22px;
    pointer-events: auto; cursor: nwse-resize;
    border-radius: 50%; background: #2563eb; border: 1.5px solid #e0f2fe;
    color: #fff; font-size: 9px; font-weight: 700;
    display: flex; align-items: center; justify-content: center;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.5);
  }
  .font-handle:hover { background: #3b82f6; transform: scale(1.08); }

  .drag-hud {
    position: absolute; top: 10px; left: 50%; transform: translateX(-50%);
    padding: 4px 10px; border-radius: 99px; pointer-events: none;
    background: rgba(15, 23, 42, 0.88); border: 1px solid #38bdf8;
    color: #e0f2fe; font-size: 11px; font-weight: 600; white-space: nowrap;
    box-shadow: 0 4px 12px rgba(0, 0, 0, 0.45);
  }

  /* Sample Lyric Bar */
  .sample-bar {
    display: flex; flex-direction: column; gap: 6px;
    padding-top: 8px; border-top: 1px solid var(--border-hairline);
  }
  .sample-tabs { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .sample-lbl { font-size: 11px; color: var(--text-secondary); }
  .status-meta {
    margin-left: auto; font-family: var(--font-mono); font-size: 10.5px; color: var(--text-secondary);
  }
  .sample-input {
    width: 100%; resize: none; padding: 6px 8px; border-radius: 5px;
    border: 1px solid var(--border-strong); background: var(--bg-well);
    color: var(--text-primary); font-size: 12px; font-family: inherit; outline: none;
  }
  .sample-input:focus { border-color: var(--accent-preview); }

  .tool-chip {
    height: 24px; padding: 0 9px; border-radius: 4px;
    border: 1px solid var(--border-strong); background: var(--bg-well);
    color: var(--text-secondary); font-size: 11px; cursor: pointer;
  }
  .tool-chip:hover { color: var(--text-primary); border-color: #64748b; }
  .tool-chip.active { background: rgba(59, 130, 246, 0.22); border-color: var(--accent-preview); color: #dbeafe; }
  .tool-chip.primary { background: rgba(59, 130, 246, 0.28); border-color: #3b82f6; color: #eff6ff; font-weight: 600; }

  /* Right Inspector Column */
  .inspector-col {
    display: flex; flex-direction: column; min-height: 0;
    border-left: 1px solid var(--border-hairline); background: var(--bg-panel);
  }
  .inspector-scroll {
    flex: 1; min-height: 0; overflow-y: auto;
    padding: 12px 12px 20px; display: flex; flex-direction: column; gap: 12px;
  }
  .sec {
    display: flex; flex-direction: column; gap: 8px;
    padding: 9px 10px; border: 1px solid var(--border-hairline);
    border-radius: 6px; background: rgba(15, 23, 42, 0.24);
  }
  .sec-title {
    font-size: 10.5px; font-weight: 700; text-transform: uppercase;
    letter-spacing: 0.05em; color: var(--text-secondary);
  }
  .two-col { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .f { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); min-width: 0; }
  .f input[type="text"],
  .f select {
    height: 26px; padding: 0 7px; border: 1px solid var(--border-strong);
    border-radius: 4px; background: var(--bg-well); color: var(--text-primary);
    font-size: 12px; outline: none; width: 100%;
  }
  .f select option,
  .f select optgroup {
    background: var(--bg-panel);
    color: var(--text-primary);
  }
  .f input[type="range"] { width: 100%; accent-color: var(--accent-preview); }
  .inline { display: flex; align-items: center; gap: 6px; }
  .inline select { flex: 1; min-width: 0; }
  .inline .wt-sel { flex: 0 0 64px; }
  .color-in {
    width: 28px; height: 24px; padding: 0; flex-shrink: 0;
    border: 1px solid var(--border-strong); border-radius: 4px; background: transparent; cursor: pointer;
  }
  .chk { display: flex; align-items: center; gap: 4px; font-size: 11px; color: var(--text-primary); cursor: pointer; white-space: nowrap; }

  /* 3x3 Alignment Matrix */
  .pos-row { display: flex; align-items: center; gap: 10px; }
  .align-matrix {
    display: grid; grid-template-columns: repeat(3, 20px); grid-template-rows: repeat(3, 20px);
    gap: 4px; padding: 6px; border-radius: 6px; flex-shrink: 0;
    background: var(--bg-well); border: 1px solid var(--border-strong);
  }
  .align-dot {
    border-radius: 3px; border: 1px solid var(--border-strong);
    background: rgba(148, 163, 184, 0.14); cursor: pointer; padding: 0;
  }
  .align-dot:hover { border-color: #60a5fa; background: rgba(96, 165, 250, 0.25); }
  .align-dot.active { background: #3b82f6; border-color: #93c5fd; }
  .pos-sliders { flex: 1; display: flex; flex-direction: column; gap: 6px; min-width: 0; }

  /* Sticky Footer */
  .inspector-footer {
    flex-shrink: 0; display: flex; align-items: center; justify-content: space-between; gap: 8px;
    padding: 10px 12px; border-top: 1px solid var(--border-hairline);
    background: var(--bg-well);
  }
  .left-acts { display: flex; gap: 6px; }
  .save-btn { background: rgba(59, 130, 246, 0.24); border-color: var(--accent-preview); font-weight: 600; }
  .save-btn.dirty { background: #2563eb; border-color: #60a5fa; color: #fff; }
  .danger { border-color: var(--accent-live); background: var(--accent-live-soft); color: #ffe4e6; }
</style>
