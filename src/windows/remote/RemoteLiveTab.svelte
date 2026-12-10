<script lang="ts">
  import { OVERRIDE_MODES, remoteAction } from "../../lib/remoteApi";
  import { resolveScheduleItem, stripSectionTag } from "../../lib/style";
  import type { OverrideMode, ProjectionSnapshot, RemoteRole } from "../../lib/types";
  import RemoteAudioPanel from "./RemoteAudioPanel.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    role: RemoteRole;
    token: string;
    locked: boolean;
    onNotice: (msg: string) => void;
  }

  let { snapshot, role, token, locked, onNotice }: Props = $props();
  let confirmBlackout = $state(false);
  let alertDraft = $state("");

  let liveItem = $derived(snapshot.live.item);
  let liveIdx = $derived(snapshot.live.slideIndex);
  let curSlide = $derived(liveItem?.slides[liveIdx] ?? null);
  let nextSlide = $derived(liveItem?.slides[liveIdx + 1] ?? null);
  let isFull = $derived(role === "full");
  let canLive = $derived((role === "clicker" || role === "full") && !locked);

  async function act(payload: Record<string, unknown>, msg?: string) {
    try {
      await remoteAction(token, payload);
      if (msg) onNotice(msg);
    } catch (err) {
      onNotice(err instanceof Error ? err.message : String(err));
    }
  }

  function handleOverride(mode: OverrideMode) {
    if (mode === "blackout" && !confirmBlackout) {
      confirmBlackout = true;
      setTimeout(() => (confirmBlackout = false), 2200);
      return;
    }
    confirmBlackout = false;
    void act({ type: "setOverride", mode });
  }
</script>

<div class="live-wrap">
  <div class="slide-cards">
    <div class="card cur">
      <div class="card-head">
        <span class="tag live">{snapshot.overrideMode.toUpperCase()}</span>
        <span class="title">{liveItem?.title ?? "Nothing Live"}</span>
        {#if liveItem}<span class="cnt tabular">{#if (snapshot.htmlNav?.totalSlides ?? 0) > 0}HTML {(snapshot.htmlNav?.currentSlide ?? 0) + 1}/{snapshot.htmlNav?.totalSlides}{:else}{liveIdx + 1}/{liveItem.slides.length}{/if}</span>{/if}
      </div>
      <div class="card-body">{curSlide ? stripSectionTag(curSlide.lines) || `[${curSlide.label}]` : "Waiting for Go Live…"}</div>
    </div>

    <div class="card nxt">
      <div class="card-head">
        <span class="tag">NEXT</span>
        <span class="title">{nextSlide ? nextSlide.label : "End of item"}</span>
      </div>
      <div class="card-body dim">{nextSlide ? stripSectionTag(nextSlide.lines) : "—"}</div>
    </div>
  </div>

  <div class="step-row">
    <button class="step-btn" disabled={!canLive} onclick={() => void act({ type: "stepSlide", delta: -1 })}>‹ Prev</button>
    <button class="step-btn primary" disabled={!canLive} onclick={() => void act({ type: "stepSlide", delta: 1 })}>Next ›</button>
  </div>

  {#if isFull}
    <div class="ovr-row">
      {#each OVERRIDE_MODES as o (o.mode)}
        <button
          class="ovr-btn"
          class:active={snapshot.overrideMode === o.mode}
          class:confirm={o.mode === "blackout" && confirmBlackout}
          disabled={!canLive}
          onclick={() => handleOverride(o.mode)}
        >
          {o.mode === "blackout" && confirmBlackout ? "Tap Again" : o.label}
        </button>
      {/each}
    </div>

    {#if liveItem?.kind === "video"}
      <div class="media-bar">
        <button class="mini-btn" disabled={!canLive} onclick={() => void act({ type: "controlVideo", playing: !snapshot.videoTransport.playing })}>
          {snapshot.videoTransport.playing ? "⏸ Pause Video" : "▶ Play Video"}
        </button>
      </div>
    {/if}
    <RemoteAudioPanel
      deck={snapshot.audioDeck}
      media={snapshot.media}
      playlists={snapshot.audioPlaylists ?? []}
      disabled={!canLive}
      onAct={(payload, msg) => void act(payload, msg)}
    />

    <div class="alert-row">
      <input class="al-in" placeholder="Stage Alert message..." bind:value={alertDraft} />
      <button class="mini-btn" onclick={() => void act({ type: "stageAlert", alertText: alertDraft, alertActive: true }, "Alert sent")}>Send</button>
      {#if snapshot.stageControl.alertActive}
        <button class="mini-btn danger" onclick={() => void act({ type: "stageAlert", alertActive: false }, "Alert cleared")}>Clear</button>
      {/if}
    </div>

    {#if (snapshot.actionMacros?.length ?? 0) > 0}
      <div class="mac-grid">
        {#each snapshot.actionMacros ?? [] as mac (mac.id)}
          <button class="mac-btn" style:border-color={mac.color} disabled={!canLive} onclick={() => void act({ type: "executeMacro", macroId: mac.id }, mac.name)}>
            <span>{mac.icon || "⚡"}</span> {mac.name}
          </button>
        {/each}
      </div>
    {/if}

    {#if (snapshot.props?.length ?? 0) > 0 && (snapshot.remoteConfig?.allowPropsControl ?? true)}
      <div class="rem-props">
        <div class="props-hdr">
          <span class="sec-lbl">Live Props ({snapshot.activeProps?.length ?? 0})</span>
          {#if (snapshot.activeProps?.length ?? 0) > 0}
            <button class="mini-btn danger" disabled={!canLive} onclick={() => void act({ type: "clearAllProps", groupFilter: null }, "All props cleared")}>Clear All</button>
          {/if}
        </div>
        <div class="mac-grid">
          {#each snapshot.props ?? [] as p (p.id)}
            {@const isOn = Boolean(snapshot.activeProps?.some((a) => a.propId === p.id))}
            <button class="mac-btn prop-btn" class:on={isOn} disabled={!canLive} onclick={() => void act({ type: "toggleProp", propId: p.id, active: !isOn }, `${p.name} ${isOn ? "OFF" : "ON"}`)}>
              <span class="p-dot" class:on={isOn}></span> {p.name}
            </button>
          {/each}
        </div>
      </div>
    {/if}

    <div class="sch-quick">
      <div class="sec-lbl">Quick Go Live from Schedule</div>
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

<style>
  .live-wrap { display: flex; flex-direction: column; gap: 12px; }
  .slide-cards { display: grid; grid-template-columns: 1fr; gap: 10px; }
  .card { padding: 12px 14px; border-radius: 10px; border: 1px solid #262b36; background: #141820; }
  .card.cur { border-color: rgba(229, 72, 77, 0.55); }
  .card-head { display: flex; align-items: center; gap: 8px; margin-bottom: 8px; font-size: 12px; }
  .tag { padding: 2px 6px; border-radius: 4px; font-weight: 700; font-size: 10px; background: #1e293b; color: #94a3b8; }
  .tag.live { background: rgba(229, 72, 77, 0.22); color: #fda4af; }
  .title { flex: 1; font-weight: 600; color: #e2e8f0; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .cnt { color: #94a3b8; font-size: 11px; }
  .card-body { font-size: 18px; font-weight: 600; line-height: 1.35; white-space: pre-line; color: #f8fafc; min-height: 52px; }
  .card-body.dim { font-size: 14px; font-weight: 500; color: #94a3b8; min-height: 32px; }
  .step-row { display: grid; grid-template-columns: 1fr 1.5fr; gap: 10px; }
  .step-btn { height: 64px; border-radius: 10px; border: 1px solid #334155; background: #1e293b; color: #f8fafc; font-size: 18px; font-weight: 700; cursor: pointer; }
  .step-btn.primary { background: #2563eb; border-color: #3b82f6; }
  .step-btn:disabled { opacity: 0.4; cursor: not-allowed; }
  .ovr-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; }
  .ovr-btn { height: 38px; border-radius: 7px; border: 1px solid #2d3340; background: #141820; color: #cbd5e1; font-size: 12px; font-weight: 600; cursor: pointer; }
  .ovr-btn.active { border-color: #e5484d; background: rgba(229, 72, 77, 0.22); color: #fff; }
  .ovr-btn.confirm { border-color: #f59e0b; background: #78350f; color: #fef3c7; }
  .media-bar, .alert-row { display: flex; gap: 6px; flex-wrap: wrap; }
  .mini-btn { height: 34px; padding: 0 12px; border-radius: 7px; border: 1px solid #334155; background: #1a202c; color: #e2e8f0; font-size: 12px; font-weight: 600; cursor: pointer; }
  .mini-btn.danger { border-color: #dc2626; color: #fecaca; }
  .al-in { flex: 1; min-width: 140px; height: 34px; padding: 0 10px; border-radius: 7px; border: 1px solid #334155; background: #0f131a; color: #f8fafc; font-size: 13px; }
  .mac-grid { display: grid; grid-template-columns: repeat(2, 1fr); gap: 6px; }
  .mac-btn { height: 38px; padding: 0 10px; border-radius: 8px; border: 1px solid #334155; background: #141820; color: #f8fafc; font-size: 12.5px; font-weight: 700; cursor: pointer; text-align: left; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .mac-btn:disabled { opacity: 0.4; }
  .rem-props { display: flex; flex-direction: column; gap: 6px; }
  .props-hdr { display: flex; align-items: center; justify-content: space-between; }
  .prop-btn { display: inline-flex; align-items: center; gap: 6px; }
  .prop-btn.on { border-color: #e5484d; background: rgba(229, 72, 77, 0.2); }
  .p-dot { width: 7px; height: 7px; border-radius: 50%; background: #475569; flex-shrink: 0; }
  .p-dot.on { background: #ef4444; }
  .sch-quick { display: flex; flex-direction: column; gap: 6px; margin-top: 4px; }
  .sec-lbl { font-size: 11px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: #94a3b8; }
  .sec-hdr { padding: 4px 8px; border-left: 3px solid #3b82f6; background: rgba(255,255,255,0.04); font-size: 10.5px; font-weight: 700; letter-spacing: 0.06em; text-transform: uppercase; color: #94a3b8; }
  .sch-item { display: flex; align-items: center; gap: 8px; padding: 8px 10px; border-radius: 8px; border: 1px solid #262b36; background: #141820; }
  .sch-item.active { border-color: #e5484d; }
  .name { flex: 1; font-size: 13px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .go-btn { height: 30px; padding: 0 10px; border-radius: 6px; border: 1px solid #e5484d; background: rgba(229, 72, 77, 0.2); color: #ffe4e6; font-size: 12px; font-weight: 700; cursor: pointer; }
</style>
