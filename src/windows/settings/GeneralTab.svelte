<script lang="ts">
  import { fmtMod } from "../../lib/shortcuts";
  import type { ProjectionSnapshot } from "../../lib/types";
  import { applyUiScale, getUiScale, UI_SCALE_OPTIONS } from "../../lib/uiTheme";

  interface Props {
    snapshot: ProjectionSnapshot;
    onSetAutoOpenOutput: (enabled: boolean) => void;
    onSetWebPort: (port: number) => void;
    onSetLiveSafety: (opts: { blackoutMutesAudio?: boolean; audioFadeMs?: number }) => void;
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
    <p>Configure projection safety rules, audio fade curves, UI scale, and LAN web server port.</p>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#3b82f6"></span>Operator Interface</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">UI Scale (Text &amp; Controls)</div>
          <div class="stg-sub">Enlarge operator text, buttons, and panels without affecting Audience/Stage outputs ({fmtMod("+")} / {fmtMod("-")} / {fmtMod("0")})</div>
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
          <div class="stg-sub">Automatically opens the Audience Output window when pressing Go Live or F1</div>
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
          <div class="stg-sub">Immediately stops Audio Deck playback in addition to video clips on Blackout</div>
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
    </div>
  </div>

  <div class="stg-section">
    <div class="stg-label"><span class="stg-label-dot" style="background:#8b5cf6"></span>Audio Deck</div>
    <div class="stg-group">
      <div class="stg-row">
        <div class="stg-info">
          <div class="stg-title">Fade-Out Duration</div>
          <div class="stg-sub">Smooth volume ramp duration when clicking Fade Out in the Audio Deck</div>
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
          <div class="stg-sub">
            {snapshot.webServer.running
              ? `Active on :${snapshot.webServer.port} (${snapshot.webServer.activeClients} connected)`
              : "On-demand only — starts automatically when a Web screen is enabled"}
          </div>
        </div>
        <div class="stg-ctrl">
          <input class="port-in tabular" type="number" min="1024" max="65535" bind:value={portDraft} />
          <button class="btn" onclick={() => onSetWebPort(Number(portDraft) || 4242)}>Apply</button>
        </div>
      </div>
    </div>
  </div>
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
