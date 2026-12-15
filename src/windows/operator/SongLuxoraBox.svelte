<script lang="ts">
  import LuxoraCuePicker from "../../components/ui/LuxoraCuePicker.svelte";
  import {
    formatLuxoraCueLabel,
    luxoraApi,
    resolveEffectiveSlideLuxoraCue,
    resolveSlideSectionKey,
    subscribeLuxoraStatus,
  } from "../../lib/luxoraApi";
  import type {
    LuxoraCue,
    LuxoraSceneSummary,
    LuxoraStatus,
    PresentationItem,
    ProjectionSnapshot,
    Slide,
  } from "../../lib/types";

  interface Props {
    cueKey: string;
    scopeLabel: string;
    snapshot: ProjectionSnapshot;
    onSnapshot?: (snap: ProjectionSnapshot) => void;
    item?: PresentationItem | null;
    activeSlide?: Slide | null;
  }

  let { cueKey, scopeLabel, snapshot, onSnapshot, item = null, activeSlide = null }: Props = $props();
  let status = $state<LuxoraStatus | null>(null);
  let tab = $state<"default" | "sections" | "slide">("default");
  let matchMsg = $state<string | null>(null);

  $effect(() => {
    if (!snapshot.luxoraConfig?.enabled) return;
    return subscribeLuxoraStatus((s) => (status = s));
  });

  let sections = $derived.by(() => {
    if (!item) return [];
    const map = new Map<string, { sectionKey: string; displayLabel: string; count: number }>();
    for (const s of item.slides) {
      const info = resolveSlideSectionKey(item.id, s.label, s.groupLabel);
      if (!info.sectionKey.endsWith(":")) {
        const cur = map.get(info.sectionKey);
        if (cur) cur.count += 1;
        else map.set(info.sectionKey, { ...info, count: 1 });
      }
    }
    return [...map.values()];
  });

  let itemKey = $derived(item ? `item:${item.id}` : cueKey);
  let slideKey = $derived(item && activeSlide ? `slide:${item.id}:${activeSlide.id}` : cueKey);
  let currentDefaultCue = $derived<LuxoraCue | null>(snapshot.luxoraCues?.[itemKey] ?? null);
  let currentSlideCue = $derived<LuxoraCue | null>(snapshot.luxoraCues?.[slideKey] ?? null);
  let effectiveSlide = $derived(
    item && activeSlide
      ? resolveEffectiveSlideLuxoraCue(snapshot.luxoraCues, item.id, activeSlide)
      : { cue: null, source: null },
  );

  async function saveCue(key: string, next: LuxoraCue | null) {
    try {
      const snap = await luxoraApi.setCue(key, next);
      onSnapshot?.(snap);
    } catch {}
  }

  function matchScore(sc: LuxoraSceneSummary, titleWords: string[], sectionSlug: string): number {
    const hay = `${sc.name} ${sc.category}`.toLowerCase();
    const titleHits = titleWords.filter((w) => hay.includes(w)).length;
    if (titleWords.length > 0 && titleHits === 0) return 0;
    const kwMap: Record<string, string[]> = {
      intro: ["intro", "pembuka"],
      verse: ["verse", "bait"],
      "pre-chorus": ["pre-chorus", "pre chorus"],
      chorus: ["chorus", "reff", "refrain"],
      bridge: ["bridge", "jembatan"],
      outro: ["outro", "ending", "penutup"],
      tag: ["tag", "coda"],
      instrumental: ["instrumental", "interlude"],
    };
    const kws = kwMap[sectionSlug] ?? [sectionSlug];
    const secHit = kws.some((k) => hay.includes(k));
    if (!secHit) return 0;
    return titleHits * 10 + 5;
  }

  async function autoMatchByTitle() {
    if (!item || !status?.scenes?.length) return;
    const words = item.title
      .toLowerCase()
      .split(/[^a-z0-9]+/)
      .filter((w) => w.length >= 3);
    let count = 0;
    let latestSnap: ProjectionSnapshot | null = null;
    for (const sec of sections) {
      const slug = sec.sectionKey.split(":").pop() ?? "";
      let best: LuxoraSceneSummary | null = null;
      let bestScore = 0;
      for (const sc of status.scenes) {
        const s = matchScore(sc, words, slug);
        if (s > bestScore) {
          bestScore = s;
          best = sc;
        }
      }
      if (best) {
        const cue: LuxoraCue = {
          action: "triggerScene",
          sceneId: best.id,
          sceneLabel: `${best.code} ${best.name}`.trim(),
        };
        latestSnap = await luxoraApi.setCue(sec.sectionKey, cue);
        count += 1;
      }
    }
    if (latestSnap) onSnapshot?.(latestSnap);
    matchMsg = count > 0
      ? `Matched ${count} bait otomatis`
      : "Belum ada scene Luxora bertema judul + bait lagu ini";
    setTimeout(() => { matchMsg = null; }, 4000);
  }
</script>

{#if snapshot.luxoraConfig?.enabled}
  <div class="lux-box">
    <div class="lux-hdr">
      <span>Luxora Lighting {!item ? `(${scopeLabel})` : ""}</span>
      <div class="hdr-acts">
        {#if item && sections.length > 0 && (status?.scenes?.length ?? 0) > 0}
          <button
            type="button"
            class="lux-auto"
            title="Cocokkan otomatis dengan scene Luxora yang namanya memuat judul lagu + Verse/Chorus/Bridge"
            onclick={() => void autoMatchByTitle()}
          >Auto-Match</button>
        {/if}
        {#if (tab === "default" && currentDefaultCue) || (tab === "slide" && currentSlideCue) || (!item && currentDefaultCue)}
          <button
            type="button"
            class="lux-clr"
            onclick={() => void saveCue(tab === "slide" ? slideKey : itemKey, null)}
          >Clear</button>
        {/if}
      </div>
    </div>

    {#if matchMsg}
      <div class="lux-note">{matchMsg}</div>
    {/if}

    {#if item}
      <div class="lux-tabs">
        <button type="button" class="ltab" class:active={tab === "default"} onclick={() => (tab = "default")}>
          Default{currentDefaultCue ? " ●" : ""}
        </button>
        <button type="button" class="ltab" class:active={tab === "sections"} onclick={() => (tab = "sections")}>
          Per Bait ({sections.length})
        </button>
        {#if activeSlide}
          <button type="button" class="ltab" class:active={tab === "slide"} onclick={() => (tab = "slide")}>
            Slide{currentSlideCue ? " ●" : ""}
          </button>
        {/if}
      </div>

      {#if tab === "default"}
        <div class="lux-sub">Default saat Go Live / bait tanpa cue khusus</div>
        <LuxoraCuePicker
          cue={currentDefaultCue}
          scenes={status?.scenes ?? []}
          chasers={status?.chasers ?? []}
          showfiles={status?.showfiles ?? []}
          onChange={(next) => void saveCue(itemKey, next)}
        />
      {:else if tab === "sections"}
        <div class="lux-sec-list">
          {#each sections as sec (sec.sectionKey)}
            {@const secCue = snapshot.luxoraCues?.[sec.sectionKey] ?? null}
            <div class="lux-sec-row">
              <div class="sec-head">
                <span class="sec-name">{sec.displayLabel}</span>
                <span class="sec-cnt">{sec.count}×</span>
                {#if secCue}
                  <button type="button" class="lux-clr" onclick={() => void saveCue(sec.sectionKey, null)}>Clear</button>
                {/if}
              </div>
              <LuxoraCuePicker
                cue={secCue}
                scenes={status?.scenes ?? []}
                chasers={status?.chasers ?? []}
                showfiles={status?.showfiles ?? []}
                compact={true}
                onChange={(next) => void saveCue(sec.sectionKey, next)}
              />
            </div>
          {:else}
            <div class="lux-note">Tambahkan slide berlabel Verse/Chorus/Bridge terlebih dahulu.</div>
          {/each}
        </div>
      {:else if activeSlide}
        <div class="lux-sub">
          Override Slide: <strong>{activeSlide.label}</strong>
          {#if !currentSlideCue && effectiveSlide.cue}
            • Mewarisi {effectiveSlide.source === "section" ? "Bait" : "Default"} ({formatLuxoraCueLabel(effectiveSlide.cue, status?.scenes ?? [])})
          {/if}
        </div>
        <LuxoraCuePicker
          cue={currentSlideCue}
          scenes={status?.scenes ?? []}
          chasers={status?.chasers ?? []}
          showfiles={status?.showfiles ?? []}
          onChange={(next) => void saveCue(slideKey, next)}
        />
      {/if}
    {:else}
      <LuxoraCuePicker
        cue={snapshot.luxoraCues?.[cueKey] ?? null}
        scenes={status?.scenes ?? []}
        chasers={status?.chasers ?? []}
        showfiles={status?.showfiles ?? []}
        onChange={(next) => void saveCue(cueKey, next)}
      />
    {/if}
  </div>
{/if}

<style>
  .lux-box { display: flex; flex-direction: column; gap: 6px; padding: 9px 10px; border-radius: 7px; border: 1px solid var(--border-hairline); background: var(--bg-well); }
  .lux-hdr { display: flex; align-items: center; justify-content: space-between; font-size: 11px; font-weight: 600; color: var(--text-secondary); }
  .hdr-acts { display: flex; align-items: center; gap: 6px; }
  .lux-auto { border: 1px solid var(--badge-amber-border); background: var(--badge-amber-bg); color: var(--badge-amber-fg); border-radius: 4px; padding: 1px 6px; font-size: 10px; font-weight: 600; cursor: pointer; }
  .lux-auto:hover { filter: brightness(1.06); }
  .lux-clr { border: none; background: transparent; color: var(--text-muted); font-size: 10.5px; cursor: pointer; }
  .lux-clr:hover { color: var(--text-primary); }
  .lux-tabs { display: grid; grid-template-columns: repeat(auto-fit, minmax(60px, 1fr)); border: 1px solid var(--border-strong); border-radius: 5px; overflow: hidden; background: var(--bg-panel); }
  .ltab { height: 23px; border: none; border-right: 1px solid var(--border-hairline); background: transparent; color: var(--text-secondary); font-size: 10.5px; font-weight: 600; cursor: pointer; }
  .ltab:last-child { border-right: none; }
  .ltab.active { background: var(--badge-amber-bg); color: var(--badge-amber-fg); }
  .lux-sub, .lux-note { font-size: 10.5px; color: var(--text-muted); line-height: 1.3; }
  .lux-note { color: var(--badge-amber-fg); }
  .lux-sec-list { display: flex; flex-direction: column; gap: 7px; max-height: 220px; overflow-y: auto; padding-right: 2px; }
  .lux-sec-row { display: flex; flex-direction: column; gap: 3px; padding-top: 5px; border-top: 1px solid var(--border-hairline); }
  .lux-sec-row:first-child { border-top: none; padding-top: 0; }
  .sec-head { display: flex; align-items: center; gap: 6px; font-size: 10.5px; }
  .sec-name { font-weight: 600; color: var(--text-primary); flex: 1; }
  .sec-cnt { font-family: var(--font-mono); font-size: 10px; color: var(--text-muted); }
</style>
