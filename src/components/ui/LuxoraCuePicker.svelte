<script lang="ts">
  import type {
    LuxoraChaserSummary,
    LuxoraCue,
    LuxoraCueAction,
    LuxoraSceneSummary,
    LuxoraShowfileSummary,
  } from "../../lib/luxoraTypes";

  interface Props {
    cue: LuxoraCue | null;
    scenes: LuxoraSceneSummary[];
    chasers?: LuxoraChaserSummary[];
    showfiles?: LuxoraShowfileSummary[];
    allowClear?: boolean;
    compact?: boolean;
    onChange: (next: LuxoraCue | null) => void;
  }

  let { cue, scenes, chasers = [], showfiles = [], allowClear = true, compact = false, onChange }: Props = $props();

  const ATMOS = ["normal", "tense", "holy", "joy", "battle", "sorrow"];
  const WAVES = ["none", "symmetric_ballyhoo", "slow_worship_fan", "circle_sway", "tilt_wave", "pan_sweep", "dimmer_breathing", "sparkle_twinkle"];

  function setAction(action: LuxoraCueAction | "") {
    if (!action) { onChange(null); return; }
    if (action === "triggerScene") {
      const first = scenes[0];
      onChange({ action, sceneId: cue?.sceneId ?? first?.id ?? "", sceneLabel: first ? `${first.code} ${first.name}`.trim() : cue?.sceneLabel ?? "", fadeSec: cue?.fadeSec ?? null });
    } else if (action === "releaseToStandby") {
      onChange({ action, fadeSec: cue?.fadeSec ?? 1.2 });
    } else if (action === "setDramaAtmosphere") {
      onChange({ action, atmosphere: cue?.atmosphere ?? "holy", bpm: cue?.bpm ?? null });
    } else if (action === "controlChaser") {
      onChange({ action, chaserId: cue?.chaserId ?? chasers[0]?.id ?? null, bpm: cue?.bpm ?? null });
    } else if (action === "loadShowfile") {
      const firstShow = showfiles[0];
      onChange({
        action,
        showFilename: cue?.showFilename ?? firstShow?.filename ?? "",
        showName: firstShow?.name ?? cue?.showName ?? "",
      });
    } else {
      onChange({ action, waveFx: cue?.waveFx ?? "slow_worship_fan", bpm: cue?.bpm ?? 80 });
    }
  }

  function pickShowfile(filename: string) {
    if (!filename && allowClear) { onChange(null); return; }
    const sh = showfiles.find((s) => s.filename === filename);
    onChange({
      action: "loadShowfile",
      showFilename: filename,
      showName: sh?.name ?? filename,
    });
  }

  function pickScene(sceneId: string) {
    if (!sceneId && allowClear) { onChange(null); return; }
    const sc = scenes.find((s) => s.id === sceneId);
    onChange({
      action: "triggerScene",
      sceneId,
      sceneLabel: sc ? `${sc.code} ${sc.name}`.trim() : sceneId,
      fadeSec: cue?.fadeSec ?? null,
    });
  }
</script>

<div class="lux-pick" class:compact>
  <select
    class="lux-sel"
    value={cue?.action ?? ""}
    onchange={(e) => setAction(e.currentTarget.value as LuxoraCueAction | "")}
  >
    {#if allowClear}<option value="">No Lighting Cue</option>{/if}
    <option value="triggerScene">Trigger Scene</option>
    <option value="releaseToStandby">Standby / Release</option>
    <option value="setDramaAtmosphere">Drama Atmosphere</option>
    <option value="controlChaser">Chaser ON / OFF</option>
    <option value="setWaveFx">Wave FX</option>
    <option value="loadShowfile">Load Showfile</option>
  </select>

  {#if cue?.action === "triggerScene"}
    <select class="lux-sel grow" value={cue.sceneId ?? ""} onchange={(e) => pickScene(e.currentTarget.value)}>
      <option value="">Select Luxora Scene…</option>
      {#each scenes as sc (sc.id)}
        <option value={sc.id}>{sc.code ? `${sc.code} — ` : ""}{sc.name}</option>
      {/each}
    </select>
    <input
      class="lux-num tabular"
      type="number"
      min="0"
      max="30"
      step="0.5"
      placeholder="Fade s"
      title="Fade override (seconds)"
      value={cue.fadeSec ?? ""}
      onchange={(e) => onChange({ ...cue, fadeSec: e.currentTarget.value === "" ? null : Math.max(0, Number(e.currentTarget.value)) })}
    />
  {:else if cue?.action === "setDramaAtmosphere"}
    <select class="lux-sel grow" value={cue.atmosphere ?? "normal"} onchange={(e) => onChange({ ...cue, atmosphere: e.currentTarget.value })}>
      {#each ATMOS as a (a)}<option value={a}>{a}</option>{/each}
    </select>
  {:else if cue?.action === "controlChaser"}
    <select class="lux-sel grow" value={cue.chaserId ?? ""} onchange={(e) => onChange({ ...cue, chaserId: e.currentTarget.value || null })}>
      <option value="">Stop Chaser</option>
      {#each chasers as ch (ch.id)}<option value={ch.id}>{ch.name} ({Math.round(ch.bpm)} BPM)</option>{/each}
    </select>
  {:else if cue?.action === "setWaveFx"}
    <select class="lux-sel grow" value={cue.waveFx ?? "none"} onchange={(e) => onChange({ ...cue, waveFx: e.currentTarget.value })}>
      {#each WAVES as w (w)}<option value={w}>{w}</option>{/each}
    </select>
  {:else if cue?.action === "loadShowfile"}
    <select class="lux-sel grow" value={cue.showFilename ?? ""} onchange={(e) => pickShowfile(e.currentTarget.value)}>
      <option value="">Select Luxora Showfile…</option>
      {#each showfiles as sf (sf.filename)}
        <option value={sf.filename}>{sf.name || sf.filename}</option>
      {/each}
    </select>
  {:else if cue?.action === "releaseToStandby"}
    <input
      class="lux-num tabular"
      type="number"
      min="0"
      max="30"
      step="0.5"
      placeholder="Fade s"
      value={cue.fadeSec ?? 1.2}
      onchange={(e) => onChange({ ...cue, fadeSec: Math.max(0, Number(e.currentTarget.value)) })}
    />
  {/if}
</div>

<style>
  .lux-pick { display: flex; flex-wrap: wrap; align-items: center; gap: 5px; }
  .lux-pick.compact { flex-wrap: nowrap; }
  .lux-sel { height: 24px; padding: 0 7px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; max-width: 190px; }
  .lux-sel.grow { flex: 1; min-width: 110px; }
  .lux-num { width: 58px; height: 24px; padding: 0 6px; border: 1px solid var(--border-strong); border-radius: 5px; background: var(--bg-well); color: var(--text-primary); font-size: 11px; }
</style>
