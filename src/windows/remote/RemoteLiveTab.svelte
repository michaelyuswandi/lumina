<script lang="ts">
  import { OVERRIDE_MODES, RemoteAuthError, remoteAction } from "../../lib/remoteApi";
  import { resolveScheduleItem, stripSectionTag } from "../../lib/style";
  import { maxRevealStep, type OverrideMode, type ProjectionSnapshot, type RemoteRole } from "../../lib/types";
  import RemoteAudioPanel from "./RemoteAudioPanel.svelte";
  import RemoteLiveMonitor from "./RemoteLiveMonitor.svelte";
  import RemotePropsGrid from "./RemotePropsGrid.svelte";
  import RemoteStagePanel from "./RemoteStagePanel.svelte";
  import RemoteVideoPanel from "./RemoteVideoPanel.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    role: RemoteRole;
    token: string;
    locked: boolean;
    wide?: boolean;
    onNotice: (msg: string) => void;
    onAuthError: (msg: string) => void;
  }

  let { snapshot, role, token, locked, wide = false, onNotice, onAuthError }: Props = $props();
  let confirmBlackout = $state(false);
  let showSlides = $state(true);
  let touchStartX = 0;
  let touchStartY = 0;

  let liveItem = $derived(snapshot.live.item);
  let liveIdx = $derived(snapshot.live.slideIndex);
  let curSlide = $derived(liveItem?.slides[liveIdx] ?? null);
  let nextSlide = $derived.by(() => {
    if (!liveItem) return null;
    for (let i = liveIdx + 1; i < liveItem.slides.length; i++) {
      if (!liveItem.slides[i].disabled) return liveItem.slides[i];
    }
    return null;
  });
  let nextScheduleItem = $derived.by(() => {
    if (!liveItem) return null;
    const idx = snapshot.schedule.findIndex((e) => !e.sectionHeader && e.itemId === liveItem.id);
    if (idx < 0) return null;
    for (let i = idx + 1; i < snapshot.schedule.length; i++) {
      const e = snapshot.schedule[i];
      if (!e.sectionHeader) return resolveScheduleItem(snapshot, e);
    }
    return null;
  });
  let curNotes = $derived(curSlide?.notes?.trim() ?? "");
  let liveMaxStep = $derived(maxRevealStep(curSlide));
  let liveStep = $derived(snapshot.live.revealStep ?? 0);
  let isHtmlLive = $derived(Boolean(snapshot.htmlNav?.activeMediaId));
  let isFull = $derived(role === "full");
  let canLive = $derived((role === "clicker" || role === "full") && !locked);
  let liveClipMeta = $derived(liveItem?.clipMediaId ? (snapshot.audioMeta?.[liveItem.clipMediaId] ?? undefined) : undefined);

  function haptic() {
    try { navigator.vibrate?.(12); } catch {}
  }

  async function act(payload: Record<string, unknown>, msg?: string) {
    try {
      haptic();
      await remoteAction(token, payload);
      if (msg) onNotice(msg);
    } catch (err) {
      if (err instanceof RemoteAuthError) onAuthError(err.message);
      else onNotice(err instanceof Error ? err.message : String(err));
    }
  }

  function handleOverride(mode: OverrideMode) {
    if (mode === "blackout" && !confirmBlackout) {
      confirmBlackout = true;
      setTimeout(() => (confirmBlackout = false), 2200);
      return;
    }
    confirmBlackout = false;
    const textCleared = Boolean(snapshot.textCleared || snapshot.overrideMode === "clearText");
    if (mode === "clearText" && snapshot.overrideMode === "clearText") { void act({ type: "setOverride", mode: "live" }); return; }
    if (mode === "logo" && snapshot.overrideMode === "logo") { void act({ type: "setOverride", mode: textCleared ? "clearText" : "live" }); return; }
    void act({ type: "setOverride", mode });
  }

  function onTouchStart(e: TouchEvent) {
    if (e.touches.length !== 1) return;
    touchStartX = e.touches[0].clientX;
    touchStartY = e.touches[0].clientY;
  }

  function onTouchEnd(e: TouchEvent) {
    if (!canLive || e.changedTouches.length !== 1) return;
    const dx = e.changedTouches[0].clientX - touchStartX;
    const dy = e.changedTouches[0].clientY - touchStartY;
    if (Math.abs(dx) >= 56 && Math.abs(dx) > Math.abs(dy) * 1.6) {
      void act({ type: "stepSlide", delta: dx < 0 ? 1 : -1 });
    }
  }
</script>

<div class="live-wrap" class:wide-full={wide && isFull} class:wide-clicker={wide && !isFull}>
  <div class="live-main">
    <RemoteLiveMonitor {snapshot} />

    <div class="slide-cards" role="region" aria-label="Slide preview" ontouchstart={onTouchStart} ontouchend={onTouchEnd}>
      <div class="card cur">
        <div class="card-head">
          <span class="tag live">{snapshot.overrideMode.toUpperCase()}</span>
          <span class="title">{liveItem?.title ?? "Nothing Live"}</span>
          {#if liveItem}
            <span class="cnt tabular">
              {#if (snapshot.htmlNav?.totalSlides ?? 0) > 0}HTML {(snapshot.htmlNav?.currentSlide ?? 0) + 1}/{snapshot.htmlNav?.totalSlides}
              {:else}{liveIdx + 1}/{liveItem.slides.length}{#if liveMaxStep > 0} • {liveStep}/{liveMaxStep}{/if}{/if}
            </span>
          {/if}
        </div>
        <div class="card-body">{curSlide ? stripSectionTag(curSlide.lines) || `[${curSlide.label}]` : "Menunggu Go Live…"}</div>
        {#if canLive}<div class="swipe-hint">Geser kiri/kanan pada kartu untuk Next / Prev</div>{/if}
      </div>

      <div class="card nxt">
        <div class="card-head">
          <span class="tag">{nextSlide ? "NEXT" : nextScheduleItem ? "NEXT ITEM" : "END"}</span>
          <span class="title">{nextSlide ? nextSlide.label : nextScheduleItem ? nextScheduleItem.title : "Akhir item"}</span>
        </div>
        <div class="card-body dim">
          {#if nextSlide}{stripSectionTag(nextSlide.lines) || `[${nextSlide.label}]`}
          {:else if nextScheduleItem}Berikutnya: {nextScheduleItem.title} ({nextScheduleItem.slides.length} slide)
          {:else}—{/if}
        </div>
      </div>
    </div>

    {#if curNotes}
      <div class="notes-card">
        <span class="notes-lbl">Speaker Notes</span>
        <div class="notes-body">{curNotes}</div>
      </div>
    {/if}

    <div class="step-row">
      <button class="step-btn" disabled={!canLive} onclick={() => void act({ type: "stepSlide", delta: -1 })}>‹ Prev</button>
      <button class="step-btn primary" disabled={!canLive} onclick={() => void act({ type: "stepSlide", delta: 1 })}>Next ›</button>
    </div>

    {#if isHtmlLive}
      <div class="html-bar">
        <span class="sec-lbl">HTML Deck</span>
        <button class="mini-btn" disabled={!canLive} onclick={() => void act({ type: "controlHtml", action: "prev" })}>‹ HTML</button>
        <button class="mini-btn" disabled={!canLive} onclick={() => void act({ type: "controlHtml", action: "next" })}>HTML ›</button>
        <button class="mini-btn" disabled={!canLive} onclick={() => void act({ type: "controlHtml", action: "reload" }, "HTML di-reload")}>↻ Reload</button>
      </div>
    {/if}

    {#if liveItem && liveItem.slides.length > 1}
      <div class="jump-box">
        <button class="jump-toggle" onclick={() => (showSlides = !showSlides)}>
          <span>Slides / Sections ({liveItem.slides.filter((s) => !s.disabled).length})</span>
          <span>{showSlides ? "▾" : "▸"}</span>
        </button>
        {#if showSlides}
          <div class="slide-pills">
            {#each liveItem.slides as sl, i (`${sl.id}-${i}`)}
              {#if !sl.disabled}
                <button
                  class="sl-pill"
                  class:active={i === liveIdx}
                  disabled={!canLive}
                  onclick={() => void act({ type: "goLive", itemId: liveItem?.id ?? null, slideIndex: i })}
                >
                  <span class="sl-lbl">{sl.label || `S${i + 1}`}</span>
                  {#if stripSectionTag(sl.lines)}
                    <span class="sl-txt">{stripSectionTag(sl.lines).split("\n")[0]}</span>
                  {/if}
                </button>
              {/if}
            {/each}
          </div>
        {/if}
      </div>
    {/if}

    <RemoteStagePanel
      stage={snapshot.stageControl}
      canEditAlert={isFull && !locked}
      canEditTimer={isFull && !locked}
      onAct={(payload, msg) => void act(payload, msg)}
    />
  </div>

  {#if isFull}
    <div class="live-side">
      <div class="ovr-row">
        {#each OVERRIDE_MODES as o (o.mode)}
          <button
            class="ovr-btn"
            class:active={o.mode === "live" ? snapshot.overrideMode !== "blackout" : o.mode === "clearText" ? Boolean(snapshot.textCleared || snapshot.overrideMode === "clearText") : snapshot.overrideMode === o.mode}
            class:confirm={o.mode === "blackout" && confirmBlackout}
            disabled={!canLive}
            onclick={() => handleOverride(o.mode)}
          >
            {o.mode === "blackout" && confirmBlackout ? "Tap Lagi" : o.label}
          </button>
        {/each}
      </div>

      {#if liveItem?.kind === "video"}
        <RemoteVideoPanel transport={snapshot.videoTransport} overrideMode={snapshot.overrideMode} meta={liveClipMeta} disabled={!canLive} onAct={(p, m) => void act(p, m)} />
      {/if}

      <RemoteAudioPanel deck={snapshot.audioDeck} media={snapshot.media} playlists={snapshot.audioPlaylists ?? []} disabled={!canLive} onAct={(p, m) => void act(p, m)} />

      {#if (snapshot.actionMacros?.length ?? 0) > 0}
        <div class="mac-grid">
          {#each snapshot.actionMacros ?? [] as mac (mac.id)}
            <button class="mac-btn" style:border-color={mac.color} disabled={!canLive} onclick={() => void act({ type: "executeMacro", macroId: mac.id }, mac.name)}>
              <span>{mac.icon || "⚡"}</span> {mac.name}
            </button>
          {/each}
        </div>
      {/if}

      {#if (snapshot.remoteConfig?.allowPropsControl ?? true)}
        <RemotePropsGrid propsList={snapshot.props ?? []} activeProps={snapshot.activeProps ?? []} disabled={!canLive} onAct={(p, m) => void act(p, m)} />
      {/if}

      {#if !wide}
        <div class="sch-quick">
          <div class="sec-lbl">Quick Go Live dari Schedule</div>
          {#each snapshot.schedule as entry (entry.entryId)}
            {#if entry.sectionHeader}
              <div class="sec-hdr" style:border-left-color={entry.sectionColor || "#3b82f6"}>{entry.sectionHeader}</div>
            {:else}
              {@const item = resolveScheduleItem(snapshot, entry)}
              {#if item}
                <div class="sch-item" class:active={liveItem?.id === item.id}>
                  <span class="name">{item.title}</span>
                  <button class="go-btn" disabled={!canLive} onclick={() => void act({ type: "goLive", itemId: item.id, slideIndex: 0 })}>Go Live</button>
                </div>
              {/if}
            {/if}
          {/each}
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .live-wrap { display: flex; flex-direction: column; gap: 12px; }
  .live-main, .live-side { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
  .live-wrap.wide-clicker .slide-cards { grid-template-columns: 1.25fr 1fr; }
  @media (min-width: 1160px) {
    .live-wrap.wide-full { display: grid; grid-template-columns: minmax(0, 1.15fr) minmax(290px, 0.85fr); align-items: start; gap: 14px; }
  }
  .slide-cards { display: grid; grid-template-columns: 1fr; gap: 10px; touch-action: pan-y; }
  .card { padding: 12px 14px; border-radius: 10px; border: 1px solid #262b36; background: #141820; }
  .card.cur { border-color: rgba(229, 72, 77, 0.55); }
  .card-head { display: flex; align-items: center; gap: 8px; margin-bottom: 8px; font-size: 12px; }
  .tag { padding: 2px 6px; border-radius: 4px; font-weight: 700; font-size: 10px; background: #1e293b; color: #94a3b8; }
  .tag.live { background: rgba(229, 72, 77, 0.22); color: #fda4af; }
  .title { flex: 1; font-weight: 600; color: #e2e8f0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cnt { color: #94a3b8; font-size: 11px; }
  .card-body { font-size: 18px; font-weight: 600; line-height: 1.35; white-space: pre-line; color: #f8fafc; min-height: 52px; }
  .card-body.dim { font-size: 14px; font-weight: 500; color: #94a3b8; min-height: 30px; }
  .swipe-hint { margin-top: 8px; font-size: 10.5px; color: #64748b; }
  .notes-card { padding: 10px 12px; border-radius: 10px; border: 1px solid rgba(59, 130, 246, 0.35); background: rgba(30, 58, 138, 0.16); display: flex; flex-direction: column; gap: 4px; }
  .notes-lbl { font-size: 10px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: #93c5fd; }
  .notes-body { font-size: 13.5px; line-height: 1.45; white-space: pre-line; color: #e2e8f0; }
  .step-row { display: grid; grid-template-columns: 1fr 1.6fr; gap: 10px; }
  .step-btn { height: 64px; border-radius: 12px; border: 1px solid #334155; background: #1e293b; color: #f8fafc; font-size: 18px; font-weight: 700; cursor: pointer; touch-action: manipulation; }
  .step-btn.primary { background: #2563eb; border-color: #3b82f6; }
  .step-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .html-bar { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
  .jump-box { display: flex; flex-direction: column; gap: 6px; padding: 8px 10px; border-radius: 10px; border: 1px solid #262b36; background: #12161e; }
  .jump-toggle { display: flex; justify-content: space-between; align-items: center; min-height: 30px; border: none; background: transparent; color: #94a3b8; font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; padding: 2px 0; cursor: pointer; }
  .slide-pills { display: grid; grid-template-columns: repeat(auto-fill, minmax(112px, 1fr)); gap: 6px; max-height: 230px; overflow-y: auto; }
  .sl-pill { display: flex; flex-direction: column; gap: 2px; min-height: 44px; padding: 7px 9px; border-radius: 8px; border: 1px solid #2b3240; background: #171c26; color: #e2e8f0; text-align: left; cursor: pointer; min-width: 0; touch-action: manipulation; }
  .sl-pill.active { border-color: #e5484d; background: rgba(229, 72, 77, 0.2); }
  .sl-lbl { font-size: 10.5px; font-weight: 700; color: #93c5fd; }
  .sl-txt { font-size: 11px; color: #cbd5e1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .ovr-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; }
  .ovr-btn { min-height: 44px; border-radius: 8px; border: 1px solid #2d3340; background: #141820; color: #cbd5e1; font-size: 12px; font-weight: 700; cursor: pointer; touch-action: manipulation; }
  .ovr-btn.active { border-color: #e5484d; background: rgba(229, 72, 77, 0.22); color: #fff; }
  .ovr-btn.confirm { border-color: #f59e0b; background: #78350f; color: #fef3c7; }
  .mini-btn { min-height: 36px; padding: 0 12px; border-radius: 7px; border: 1px solid #334155; background: #1a202c; color: #e2e8f0; font-size: 12px; font-weight: 600; cursor: pointer; touch-action: manipulation; }
  .mac-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 6px; }
  .mac-btn { min-height: 42px; padding: 0 10px; border-radius: 8px; border: 1px solid #334155; background: #141820; color: #f8fafc; font-size: 12.5px; font-weight: 700; cursor: pointer; text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; touch-action: manipulation; }
  .mac-btn:disabled { opacity: 0.4; }
  .sch-quick { display: flex; flex-direction: column; gap: 6px; margin-top: 4px; }
  .sec-lbl { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: #94a3b8; }
  .sec-hdr { padding: 5px 8px; border-left: 3px solid #3b82f6; background: rgba(255,255,255,0.04); font-size: 10.5px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: #94a3b8; }
  .sch-item { display: flex; align-items: center; gap: 8px; padding: 8px 10px; border-radius: 8px; border: 1px solid #262b36; background: #141820; }
  .sch-item.active { border-color: #e5484d; }
  .name { flex: 1; font-size: 13px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .go-btn { min-height: 36px; padding: 0 12px; border-radius: 7px; border: 1px solid #e5484d; background: rgba(229, 72, 77, 0.2); color: #ffe4e6; font-size: 12px; font-weight: 700; cursor: pointer; touch-action: manipulation; }
</style>
