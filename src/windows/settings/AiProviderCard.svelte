<script lang="ts">
  import { onMount } from "svelte";
  import {
    AI_PROVIDER_PRESETS, aiConfigApi, EMPTY_AI_CONFIG,
    type AiProbeResult, type AiProviderConfig, type AiProviderPreset,
  } from "../../lib/aiConfig";

  interface Props {
    compact?: boolean;
    onSaved?: (cfg: AiProviderConfig, probe?: AiProbeResult | null) => void;
  }

  let { compact = false, onSaved }: Props = $props();

  let cfg = $state<AiProviderConfig>({ ...EMPTY_AI_CONFIG });
  let showKey = $state(false);
  let probing = $state(false);
  let saving = $state(false);
  let probe = $state<AiProbeResult | null>(null);
  let errMsg = $state<string | null>(null);
  let saveNote = $state<string | null>(null);
  let customModelMode = $state(false);

  onMount(() => {
    void aiConfigApi.getConfig().then((loaded) => {
      cfg = loaded;
      if (loaded.baseUrl && loaded.model) {
        void checkModels(true);
      }
    }).catch(() => {});
  });

  function detectPresetId(url: string): AiProviderPreset["id"] {
    const clean = url.trim().replace(/\/+$/, "");
    const hit = AI_PROVIDER_PRESETS.find((p) => p.baseUrl && p.baseUrl === clean);
    return hit ? hit.id : "custom";
  }

  function applyPreset(p: AiProviderPreset) {
    cfg.baseUrl = p.baseUrl;
    if (p.hintModel && !cfg.model) cfg.model = p.hintModel;
    probe = null;
    errMsg = null;
  }

  async function checkModels(silent = false) {
    if (!cfg.baseUrl.trim()) {
      if (!silent) errMsg = "Isi Endpoint (Base URL) terlebih dahulu.";
      return;
    }
    probing = true;
    if (!silent) errMsg = null;
    try {
      const res = await aiConfigApi.probeModels(cfg.baseUrl, cfg.apiKey, cfg.model);
      probe = res;
      if (res.ok) {
        if (!cfg.model.trim() && res.activeModel) {
          cfg.model = res.activeModel;
        }
        customModelMode = res.models.length === 0 || (Boolean(cfg.model) && !res.models.includes(cfg.model));
        if (!silent) {
          const saved = await aiConfigApi.saveConfig(cfg);
          cfg = saved;
          onSaved?.(saved, res);
        }
      } else if (!silent) {
        errMsg = res.message;
      }
    } catch (e) {
      if (!silent) errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      probing = false;
    }
  }

  async function save() {
    saving = true;
    errMsg = null;
    saveNote = null;
    try {
      const saved = await aiConfigApi.saveConfig(cfg);
      cfg = saved;
      saveNote = "Pengaturan AI tersimpan";
      onSaved?.(saved, probe);
      setTimeout(() => (saveNote = null), 2000);
    } catch (e) {
      errMsg = e instanceof Error ? e.message : String(e);
    } finally {
      saving = false;
    }
  }

  let activePreset = $derived(detectPresetId(cfg.baseUrl));
</script>

<div class="ai-card" class:compact>
  <div class="preset-row">
    <span class="lbl">Provider</span>
    <div class="pills">
      {#each AI_PROVIDER_PRESETS as p (p.id)}
        <button
          type="button"
          class="pill"
          class:active={activePreset === p.id}
          onclick={() => applyPreset(p)}
        >{p.label}</button>
      {/each}
    </div>
  </div>

  <div class="grid2">
    <label class="field">
      <span>Endpoint (Base URL)</span>
      <input type="text" placeholder="https://api.openai.com/v1" bind:value={cfg.baseUrl} />
    </label>
    <label class="field">
      <span>API Key</span>
      <div class="key-row">
        <input type={showKey ? "text" : "password"} placeholder="sk-... / AIza..." bind:value={cfg.apiKey} />
        <button type="button" class="btn btn-compact" onclick={() => (showKey = !showKey)}>{showKey ? "Hide" : "Show"}</button>
      </div>
    </label>
  </div>

  <div class="model-row">
    <div class="field model-field">
      <div class="model-head">
        <span>Model Aktif</span>
        {#if probe?.models.length}
          <button type="button" class="link-btn" onclick={() => (customModelMode = !customModelMode)}>
            {customModelMode ? "Pilih dari daftar" : "Input manual"}
          </button>
        {/if}
      </div>
      {#if !customModelMode && probe && probe.models.length > 0}
        <select bind:value={cfg.model} onchange={() => void save()}>
          {#each probe.models as m (m)}
            <option value={m}>{m}</option>
          {/each}
        </select>
      {:else}
        <input type="text" placeholder="mis. gpt-4.1-mini atau gemini-2.5-flash" bind:value={cfg.model} />
      {/if}
    </div>

    <div class="act-btns">
      <button type="button" class="btn btn-compact probe-btn" disabled={probing} onclick={() => void checkModels(false)}>
        {probing ? "Mengecek…" : "Cek Model Aktif"}
      </button>
      <button type="button" class="btn btn-compact save-btn" disabled={saving} onclick={() => void save()}>
        {saving ? "…" : "Simpan"}
      </button>
    </div>
  </div>

  {#if probe}
    <div class="probe-banner" class:ok={probe.ok && (probe.modelVerified || !cfg.model)} class:warn={probe.ok && !probe.modelVerified && Boolean(cfg.model)} class:err={!probe.ok}>
      <span class="dot"></span>
      <span>{probe.message}</span>
    </div>
  {/if}
  {#if errMsg && (!probe || probe.ok)}
    <div class="probe-banner err"><span class="dot"></span><span>{errMsg}</span></div>
  {/if}
  {#if saveNote}
    <div class="save-note">{saveNote}</div>
  {/if}
</div>

<style>
  .ai-card { display: flex; flex-direction: column; gap: 9px; padding: 10px 12px; border-radius: 7px; border: 1px solid var(--border-hairline); background: var(--bg-elevated); }
  .ai-card.compact { padding: 8px 10px; gap: 7px; background: var(--bg-well); }
  .preset-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; flex-wrap: wrap; }
  .lbl { font-size: 11px; font-weight: 600; color: var(--text-secondary); }
  .pills { display: flex; gap: 4px; flex-wrap: wrap; }
  .pill { height: 22px; padding: 0 8px; border-radius: 4px; border: 1px solid var(--border-strong); background: var(--bg-well); color: var(--text-secondary); font-size: 10.5px; cursor: pointer; }
  .pill.active { background: var(--badge-blue-bg); border-color: var(--badge-blue-border); color: var(--badge-blue-fg); font-weight: 600; }
  .grid2 { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .compact .grid2 { grid-template-columns: 1fr; }
  .field { display: flex; flex-direction: column; gap: 3px; font-size: 10.5px; color: var(--text-secondary); min-width: 0; }
  .field input, .field select { height: 26px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-panel); color: var(--text-primary); font-size: 11.5px; outline: none; min-width: 0; }
  .key-row { display: flex; gap: 4px; }
  .key-row input { flex: 1; }
  .model-row { display: flex; align-items: flex-end; gap: 7px; flex-wrap: wrap; }
  .model-field { flex: 1; min-width: 170px; }
  .model-head { display: flex; justify-content: space-between; align-items: center; }
  .link-btn { background: none; border: none; padding: 0; color: var(--accent-preview); font-size: 10px; cursor: pointer; }
  .act-btns { display: flex; gap: 5px; flex-shrink: 0; }
  .probe-btn { border-color: var(--badge-blue-border); background: var(--badge-blue-bg); color: var(--badge-blue-fg); font-weight: 600; }
  .save-btn { background: var(--bg-control); }
  .probe-banner { display: flex; align-items: center; gap: 6px; padding: 6px 8px; border-radius: 5px; font-size: 10.5px; line-height: 1.35; }
  .probe-banner .dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
  .probe-banner.ok { background: var(--badge-green-bg); border: 1px solid var(--badge-green-border); color: var(--badge-green-fg); }
  .probe-banner.ok .dot { background: #22c55e; }
  .probe-banner.warn { background: var(--badge-amber-bg); border: 1px solid var(--badge-amber-border); color: var(--badge-amber-fg); }
  .probe-banner.warn .dot { background: #f59e0b; }
  .probe-banner.err { background: var(--badge-live-bg); border: 1px solid var(--badge-live-border); color: var(--badge-live-fg); }
  .probe-banner.err .dot { background: #ef4444; }
  .save-note { font-size: 10.5px; color: var(--badge-green-fg); }
</style>
