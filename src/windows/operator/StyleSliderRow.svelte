<script lang="ts">
  interface Props {
    label: string;
    value: number;
    min: number;
    max: number;
    step: number;
    display: string;
    isOverridden: boolean;
    onChange: (val: number) => void;
    onReset: () => void;
  }

  let { label, value, min, max, step, display, isOverridden, onChange, onReset }: Props = $props();
</script>

<div class="slider-row">
  <span class="lbl" class:overridden={isOverridden}>{label}</span>
  <input
    class="track"
    type="range"
    {min}
    {max}
    {step}
    {value}
    oninput={(e) => onChange(Number(e.currentTarget.value))}
  />
  <span class="val tabular" class:overridden={isOverridden}>{display}</span>
  <button
    type="button"
    class="rst"
    class:visible={isOverridden}
    title="Reset to inherited value"
    onclick={onReset}
  >
    ↺
  </button>
</div>

<style>
  .slider-row {
    display: grid;
    grid-template-columns: 74px minmax(0, 1fr) 44px 16px;
    align-items: center;
    gap: 8px;
  }

  .lbl {
    font-size: 11px;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .lbl.overridden {
    color: var(--accent-preview);
    font-weight: 600;
  }

  .track {
    width: 100%;
    min-width: 0;
  }

  .val {
    font-family: var(--font-mono);
    font-size: 10.5px;
    color: var(--text-muted);
    text-align: right;
  }

  .val.overridden {
    color: var(--text-primary);
  }

  .rst {
    width: 16px;
    height: 16px;
    padding: 0;
    border: none;
    border-radius: 3px;
    background: transparent;
    color: var(--text-muted);
    font-size: 11px;
    cursor: pointer;
    opacity: 0;
    pointer-events: none;
  }

  .rst.visible {
    opacity: 1;
    pointer-events: auto;
  }

  .rst:hover {
    background: var(--bg-control);
    color: var(--text-primary);
  }
</style>
