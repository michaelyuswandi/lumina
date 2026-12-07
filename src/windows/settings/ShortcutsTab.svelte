<script lang="ts">
  const groups = [
    {
      title: "Live Slide Navigation",
      color: "#3b82f6",
      rows: [
        { keys: ["→", "↓", "Space"], desc: "Next live slide" },
        { keys: ["←", "↑"], desc: "Previous live slide" },
        { keys: ["1 – 9"], desc: "Jump directly to slide 1–9" },
        { keys: ["Enter"], desc: "Push selected Preview item Live" },
      ],
    },
    {
      title: "Spontaneous Song Sections",
      color: "#8b5cf6",
      rows: [
        { keys: ["V"], desc: "Jump to Verse (V1)" },
        { keys: ["P"], desc: "Jump to Pre-Chorus (PC)" },
        { keys: ["C"], desc: "Jump to Chorus / Reff (C)" },
        { keys: ["B"], desc: "Jump to Bridge (B)" },
        { keys: ["T"], desc: "Jump to Tag / Ending (T)" },
      ],
    },
    {
      title: "Output Overrides",
      color: "#e5484d",
      rows: [
        { keys: ["F1"], desc: "Live Mode (Full background + text)" },
        { keys: ["F2"], desc: "Clear Text (Keep video/image background)" },
        { keys: ["F3"], desc: "Church Logo screen" },
        { keys: ["Esc"], desc: "Blackout screen (pauses clips)" },
      ],
    },
    {
      title: "Workspace & Audio Deck",
      color: "#10b981",
      rows: [
        { keys: ["⌘", ","], desc: "Open Preferences" },
        { keys: ["⌘", "O"], desc: "Open Service Schedule (.lumina.json)" },
        { keys: ["⌘", "S"], desc: "Save Service Schedule" },
        { keys: ["⌘", "⇧", "P"], desc: "Play / Pause Audio Deck" },
        { keys: ["⌘", "⇧", "F"], desc: "Fade Out Audio Deck" },
      ],
    },
  ];
</script>

<div class="stg-pane">
  <div class="stg-header">
    <h3>Keyboard Shortcuts</h3>
    <p>Instant keyboard cues active whenever the Operator window is focused (outside text inputs).</p>
  </div>

  <div class="sc-grid">
    {#each groups as g (g.title)}
      <div class="stg-section">
        <div class="stg-label"><span class="stg-label-dot" style:background={g.color}></span>{g.title}</div>
        <div class="stg-group">
          {#each g.rows as r (r.desc)}
            <div class="sc-row">
              <span class="sc-desc">{r.desc}</span>
              <span class="sc-keys">
                {#each r.keys as k (k)}
                  <kbd class="keycap">{k}</kbd>
                {/each}
              </span>
            </div>
          {/each}
        </div>
      </div>
    {/each}
  </div>
</div>

<style>
  .sc-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px; }
  .sc-row { display: flex; align-items: center; justify-content: space-between; gap: 10px; padding: 9px 14px; }
  .sc-row + .sc-row { border-top: 1px solid var(--border-hairline); }
  .sc-desc { font-size: 12px; color: var(--text-primary); }
  .sc-keys { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
  .keycap {
    display: inline-flex; align-items: center; justify-content: center; min-width: 22px; height: 21px;
    padding: 0 6px; border-radius: 4px;
    background: var(--kbd-bg); border: 1px solid var(--kbd-border); box-shadow: var(--kbd-shadow);
    font-family: var(--font-mono); font-size: 10.5px; font-weight: 600; color: var(--text-primary);
  }
</style>
