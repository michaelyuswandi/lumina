<script lang="ts">
  import { onMount } from "svelte";
  import { aiConfigApi, EMPTY_AI_CONFIG } from "../../lib/aiConfig";
  import { buildRichAiSlides, type AiSlideSpec } from "../../lib/aiDeckBuilder";
  import { presentationApi } from "../../lib/presentationApi";
  import {
    createBlankDeck,
    type MotionTransitionKind,
    type PresentationItem,
    type ProjectionSnapshot,
  } from "../../lib/types";

  interface Props {
    onClose: () => void;
    onSnapshot: (snap: ProjectionSnapshot, notice?: string) => void;
  }

  let { onClose, onSnapshot }: Props = $props();

  let title = $state("");
  let promptText = $state("");
  let deckStyle = $state("sermon");
  let bgPreset = $state("shader:rays");
  let transitionKind = $state<MotionTransitionKind>("fade");
  let addToSchedule = $state(true);
  let stepReveal = $state(true);
  let showProxyCfg = $state(false);
  let baseUrl = $state(EMPTY_AI_CONFIG.baseUrl);
  let model = $state(EMPTY_AI_CONFIG.model);
  let apiKey = $state(EMPTY_AI_CONFIG.apiKey);
  let availableModels = $state<string[]>([]);
  let proxyStatus = $state<string | null>(null);
  let busy = $state(false);
  let errorMsg = $state<string | null>(null);

  onMount(() => {
    void aiConfigApi.getConfig().then((c) => {
      baseUrl = c.baseUrl;
      model = c.model;
      apiKey = c.apiKey;
    }).catch(() => {});
  });

  async function checkProxyModels() {
    proxyStatus = "Mengecek endpoint & model…";
    errorMsg = null;
    try {
      const res = await aiConfigApi.probeModels(baseUrl, apiKey, model);
      availableModels = res.models;
      if (!res.ok) throw new Error(res.message);
      if (!model.trim() && res.activeModel) model = res.activeModel;
      proxyStatus = res.message;
    } catch (err) {
      proxyStatus = null;
      errorMsg = err instanceof Error ? err.message : String(err);
    }
  }

  async function generateWithAi() {
    const raw = promptText.trim() || title.trim();
    if (!raw) { errorMsg = "Isi topik, catatan khotbah, atau pengumuman terlebih dahulu."; return; }
    busy = true;
    errorMsg = null;
    try {
      await aiConfigApi.saveConfig({ baseUrl: baseUrl.trim(), apiKey: apiKey.trim(), model: model.trim(), allowLiveControl: false });

      const systemPrompt =
        `You are a church presentation designer for Lumina. Return ONLY valid JSON with shape: ` +
        `{"title": string, "slides": [{"label": string, "layout": "cover"|"points"|"quote"|"twoCol"|"bigStat", "title": string, "subtitle": string, "bullets": string[], "notes": string, "entrance": "riseUp"|"fadeIn"|"slideLeft"|"zoomIn"|"blurReveal"}]}. ` +
        `Style preset: ${deckStyle}. Match the user's language (Indonesian or English). Make 4-8 concise, projector-ready slides with varied layouts, short bullets (<=12 words), and helpful presenter notes.`;

      const jsonText = await presentationApi.aiChatCompletion({
        baseUrl,
        apiKey,
        model,
        systemPrompt,
        userPrompt: title.trim() ? `Judul: ${title.trim()}\n\nMateri:\n${raw}` : raw,
      });

      const parsed = JSON.parse(jsonText) as { title?: string; slides?: AiSlideSpec[] };
      if (!Array.isArray(parsed.slides) || parsed.slides.length === 0) {
        throw new Error("Format JSON slide dari AI tidak valid.");
      }

      const deckTitle = title.trim() || parsed.title || "AI Presentation";
      const deck: PresentationItem = {
        ...createBlankDeck(deckTitle),
        author: `AI (${model.trim() || "AI"})`,
        slides: buildRichAiSlides(parsed.slides, { bgPreset, transitionKind, stepReveal }),
        backgroundPreset: bgPreset,
        transition: { kind: transitionKind, durationMs: 420, direction: "left" },
      };
      const snap = await presentationApi.upsertPresentationDeck(deck, addToSchedule, false);
      onSnapshot(snap, `AI Deck "${deckTitle}" dibuat (${deck.slides.length} slide)`);
      onClose();
    } catch (err) {
      errorMsg = err instanceof Error ? err.message : String(err);
    } finally {
      busy = false;
    }
  }
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div class="modal" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
    <header class="head">
      <span>✨ AI Slide &amp; Deck Builder</span>
      <div class="head-right">
        <span class="model-pill">{model || "Model belum diatur"}</span>
        <button type="button" class="btn-icon" title="Pengaturan AI Provider" onclick={() => (showProxyCfg = !showProxyCfg)}>⚙</button>
        <button type="button" class="btn-icon" onclick={onClose}>×</button>
      </div>
    </header>
    <div class="body scroll-area">
      <div class="row2">
        <label class="field">
          <span>Judul Deck (opsional)</span>
          <input type="text" placeholder="mis. Khotbah Minggu — Berjalan dalam Iman" bind:value={title} />
        </label>
        <label class="field">
          <span>Gaya Deck</span>
          <select bind:value={deckStyle}>
            <option value="sermon">Khotbah / Sermon</option>
            <option value="announcement">Pengumuman / Info Gereja</option>
            <option value="youth">Ibadah Pemuda / Kreatif</option>
            <option value="event">Acara / Seminar</option>
          </select>
        </label>
      </div>
      <label class="field">
        <span>Topik, Poin Khotbah, Ayat, atau Catatan</span>
        <textarea rows="5" placeholder={"Contoh:\nTema: Berjalan dengan Iman (2 Korintus 5:7)\n1. Iman melampaui apa yang terlihat\n2. Ketaatan dalam langkah kecil setiap hari\n3. Pengharapan di tengah badai"} bind:value={promptText}></textarea>
      </label>
      <div class="row2">
        <label class="field">
          <span>Background / Shader</span>
          <select bind:value={bgPreset}>
            <option value="shader:rays">Shader: Light Rays</option><option value="shader:bokeh">Shader: Warm Bokeh</option>
            <option value="shader:clouds">Shader: Passing Clouds</option><option value="shader:fluted">Shader: Fluted Glass</option>
            <option value="shader:nebula">Shader: Deep Nebula</option><option value="shader:gold">Shader: Molten Gold</option>
            <option value="obsidian-gold">Static: Obsidian Gold</option><option value="deep-ocean">Static: Deep Ocean</option>
          </select>
        </label>
        <label class="field">
          <span>Transisi Slide</span>
          <select bind:value={transitionKind}>
            <option value="fade">Fade</option><option value="crossfade">Crossfade</option>
            <option value="door">3D Door</option><option value="push">Push</option>
            <option value="zoom">Zoom</option><option value="blurFade">Blur Fade</option>
          </select>
        </label>
      </div>
      <div class="checks">
        <label class="chk"><input type="checkbox" bind:checked={stepReveal} /> Muncul bertahap per poin (Reveal Step)</label>
        <label class="chk"><input type="checkbox" bind:checked={addToSchedule} /> Tambah ke Schedule</label>
      </div>
      {#if showProxyCfg}
        <div class="proxy-box">
          <div class="proxy-head">
            <span>AI Provider (OpenAI-compatible)</span>
            <div class="proxy-right">
              {#if proxyStatus}<span class="proxy-ok">{proxyStatus}</span>{/if}
              <button type="button" class="btn btn-compact" onclick={checkProxyModels}>Cek Model</button>
            </div>
          </div>
          <div class="row2">
            <label class="field"><span>Endpoint (Base URL)</span><input type="text" placeholder="https://api.openai.com/v1" bind:value={baseUrl} /></label>
            <label class="field">
              <span>Model</span>
              <input type="text" list="ai-model-list" placeholder="mis. gpt-4.1-mini" bind:value={model} />
              <datalist id="ai-model-list">
                {#each availableModels as m (m)}<option value={m}></option>{/each}
              </datalist>
            </label>
          </div>
          <label class="field"><span>API Key</span><input type="password" placeholder="sk-... / AIza..." bind:value={apiKey} /></label>
        </div>
      {/if}
      {#if errorMsg}<div class="err">{errorMsg}</div>{/if}
    </div>
    <footer class="foot">
      <button class="btn" onclick={onClose}>Batal</button>
      <button class="btn primary" disabled={busy} onclick={generateWithAi}>{busy ? "Membuat Deck via AI…" : "Generate dengan AI"}</button>
    </footer>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; background: rgba(0,0,0,0.68); display: flex; align-items: center; justify-content: center; z-index: 70; }
  .modal { width: min(560px, 95vw); max-height: 90vh; background: var(--bg-panel); border: 1px solid var(--border-strong); border-radius: 8px; overflow: hidden; display: flex; flex-direction: column; }
  .head { display: flex; align-items: center; justify-content: space-between; height: 38px; padding: 0 12px 0 14px; border-bottom: 1px solid var(--border-hairline); font-weight: 600; font-size: 13px; }
  .head-right { display: flex; align-items: center; gap: 6px; }
  .model-pill { font-family: var(--font-mono); font-size: 10px; padding: 2px 6px; border-radius: 999px; background: rgba(59, 130, 246, 0.16); color: #93c5fd; border: 1px solid rgba(59, 130, 246, 0.3); }
  .body { padding: 12px 14px; display: flex; flex-direction: column; gap: 10px; }
  .field { display: flex; flex-direction: column; gap: 4px; font-size: 11px; color: var(--text-secondary); }
  .field input, .field select, .field textarea { padding: 6px 8px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 12px; font-family: inherit; outline: none; }
  .row2 { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; }
  .checks { display: flex; gap: 14px; font-size: 11.5px; color: var(--text-primary); }
  .chk { display: flex; align-items: center; gap: 5px; cursor: pointer; }
  .proxy-box { display: flex; flex-direction: column; gap: 8px; padding: 9px 10px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); }
  .proxy-head { display: flex; align-items: center; justify-content: space-between; font-size: 11px; font-weight: 600; color: var(--text-secondary); }
  .proxy-right { display: flex; align-items: center; gap: 8px; }
  .proxy-ok { font-size: 10.5px; color: #6ee7b7; }
  .err { font-size: 11px; color: #fca5a5; background: rgba(239, 68, 68, 0.14); padding: 6px 8px; border-radius: 4px; }
  .foot { display: flex; justify-content: flex-end; gap: 8px; padding: 10px 14px; border-top: 1px solid var(--border-hairline); }
  .primary { background: rgba(59, 130, 246, 0.28); border-color: var(--accent-preview); color: #dbeafe; }
</style>
