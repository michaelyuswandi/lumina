<script lang="ts">
  import { fmtMod } from "../../lib/shortcuts";
  import type { ProjectionSnapshot } from "../../lib/types";
  import { applyUiScale, getUiScale, UI_SCALE_OPTIONS } from "../../lib/uiTheme";
  import UpdateSection from "./UpdateSection.svelte";

  interface Props {
    snapshot: ProjectionSnapshot;
    onSetAutoOpenOutput: (enabled: boolean) => void;
    onSetWebPort: (port: number) => void;
    onSetLiveSafety: (opts: { blackoutMutesAudio?: boolean; audioFadeMs?: number; overrideFadeMs?: number; clearTextFadeMs?: number }) => void;
  }

  let { snapshot, onSetAutoOpenOutput, onSetWebPort, onSetLiveSafety }: Props = $props();
  let portDraft = $state(4242);
  let uiScale = $state(getUiScale());

  function setScale(next: number) {
    uiScale = applyUiScale(next);
  }

  $effect(() => {
    portDraft = snapshot.webServer.port;
  });
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>Live Safety &amp; Audio</h3>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>Operator Interface</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info" title="{fmtMod('+')} / {fmtMod('-')} / {fmtMod('0')}">
          <div class="stg-title">UI Scale (Text &amp; Controls)</div>
        </div>
        <div class="stg-ctrl">
          <button type="button" class="btn btn-compact" onclick={() => setScale(uiScale - 0.1)}>−</button>
          <select class="stg-select tabular" value={uiScale} onchange={(e) => setScale(Number(e.currentTarget.value))}>
            {#each UI_SCALE_OPTIONS as opt (opt)}
              <option value={opt}>{Math.round(opt * 100)}%</option>
            {/each}
          </select>
          <button type="button" class="btn btn-compact" onclick={() => setScale(uiScale + 0.1)}>+</button>
        </div>
      </div>
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#f59e0b"></span>Live Worship Behavior</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Auto-open Main Output on Go Live</div>
        </div>
        <label class="stg-switch" aria-label="Auto-open Main Output on Go Live">
          <input
            type="checkbox"
            checked={snapshot.autoOpenOutputOnLive}
            onchange={(e) => onSetAutoOpenOutput(e.currentTarget.checked)}
          />
          <span class="stg-track"></span>
        </label>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Stop Audio BGM during Blackout (Esc)</div>
        </div>
        <label class="stg-switch" aria-label="Stop Audio BGM during Blackout">
          <input
            type="checkbox"
            checked={snapshot.blackoutMutesAudio}
            onchange={(e) => onSetLiveSafety({ blackoutMutesAudio: e.currentTarget.checked })}
          />
          <span class="stg-track"></span>
        </label>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Blackout / Logo Fade</div>
          <div class="stg-sub">Smoothness when switching to or from Blackout (Esc) and Logo (F3).</div>
        </div>
        <select
          class="stg-select tabular"
          value={snapshot.overrideFadeMs ?? 600}
          onchange={(e) => onSetLiveSafety({ overrideFadeMs: Number(e.currentTarget.value) })}
        >
          <option value={0}>Cut (0ms)</option>
          <option value={300}>Fast (0.3s)</option>
          <option value={600}>Smooth (0.6s)</option>
          <option value={1000}>Slow (1.0s)</option>
          <option value={1500}>Worship (1.5s)</option>
        </select>
      </div>

      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Clear Text Fade</div>
          <div class="stg-sub">Fade duration for hiding or showing lyrics while keeping the background live (F2).</div>
        </div>
        <select
          class="stg-select tabular"
          value={snapshot.clearTextFadeMs ?? 300}
          onchange={(e) => onSetLiveSafety({ clearTextFadeMs: Number(e.currentTarget.value) })}
        >
          <option value={0}>Cut (0ms)</option>
          <option value={300}>Fast (0.3s)</option>
          <option value={600}>Smooth (0.6s)</option>
          <option value={1000}>Slow (1.0s)</option>
        </select>
      </div>
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#8b5cf6"></span>Audio Deck</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Fade-Out Duration</div>
        </div>
        <select
          class="stg-select tabular"
          value={snapshot.audioFadeMs}
          onchange={(e) => onSetLiveSafety({ audioFadeMs: Number(e.currentTarget.value) })}
        >
          <option value={800}>Fast (0.8s)</option>
          <option value={1400}>Balanced (1.4s)</option>
          <option value={2200}>Smooth (2.2s)</option>
          <option value={3200}>Long Worship (3.2s)</option>
        </select>
      </div>
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#10b981"></span>LAN Web &amp; OBS Server</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">
            HTTP / SSE Port
            <span class="srv-pill" class:on={snapshot.webServer.running}>
              {snapshot.webServer.running ? "RUNNING" : "STANDBY"}
            </span>
          </div>
          {#if snapshot.webServer.running}
            <div class="stg-sub">Active on :{snapshot.webServer.port} ({snapshot.webServer.activeClients} connected)</div>
          {/if}
        </div>
        <div class="stg-ctrl">
          <input class="port-in tabular" type="number" min="1024" max="65535" bind:value={portDraft} />
          <button class="btn" onclick={() => onSetWebPort(Number(portDraft) || 4242)}>Apply</button>
        </div>
      </div>
    </div>
  </div>

  <UpdateSection outputOpen={snapshot.outputOpen} />
</div>

<style>
  .stg-title { display: flex; align-items: center; gap: 8px; }
  .srv-pill {
    font-family: var(--font-mono); font-size: 9px; font-weight: 700; letter-spacing: 0.05em;
    padding: 1px 6px; border-radius: 4px;
    background: var(--bg-well); border: 1px solid var(--border-strong); color: var(--text-muted);
  }
  .srv-pill.on { background: var(--badge-green-bg); border-color: var(--badge-green-border); color: var(--badge-green-fg); }
  .port-in {
    width: 82px; height: 28px; padding: 0 9px;
    border: 1px solid var(--border-strong); border-radius: 6px;
    background: var(--bg-well); color: var(--text-primary); font-size: 12px;
  }
</style>
