<script lang="ts">
  import Icon from "./Icon.svelte";
  import type { IconName } from "./IconPaths";

  interface Props {
    icon: IconName;
    label?: string;
    tooltip?: string;
    shortcut?: string;
    active?: boolean;
    disabled?: boolean;
    variant?: "default" | "ghost" | "danger" | "live" | "primary" | "stream";
    size?: number;
    onclick?: (e: MouseEvent) => void;
  }

  let {
    icon,
    label = "",
    tooltip = "",
    shortcut = "",
    active = false,
    disabled = false,
    variant = "default",
    size = 14,
    onclick,
  }: Props = $props();

  let titleAttr = $derived(
    tooltip ? (shortcut ? `${tooltip} (${shortcut})` : tooltip) : shortcut || label || undefined,
  );
</script>

<button
  type="button"
  class="ibtn v-{variant}"
  class:active
  class:icon-only={!label}
  title={titleAttr}
  aria-label={titleAttr}
  {disabled}
  {onclick}
>
  <Icon name={icon} {size} />
  {#if label}
    <span class="ibtn-lbl">{label}</span>
  {/if}
</button>

<style>
  .ibtn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    height: 26px;
    padding: 0 9px;
    border-radius: 6px;
    border: 1px solid var(--border-strong);
    background: var(--bg-control);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
    color: var(--text-primary);
    font-size: 11px;
    font-weight: 500;
    letter-spacing: -0.01em;
    cursor: pointer;
    white-space: nowrap;
    flex-shrink: 0;
    transition: background 120ms ease, border-color 120ms ease, color 120ms ease, transform 80ms ease;
  }
  .ibtn.icon-only { width: 26px; padding: 0; }
  .ibtn:hover:not(:disabled) { background: var(--bg-control-hover); }
  .ibtn:active:not(:disabled) { transform: translateY(0.5px) scale(0.98); }
  .ibtn:focus-visible { outline: 2px solid var(--accent-preview); outline-offset: 1px; }
  .ibtn:disabled { opacity: 0.38; cursor: not-allowed; box-shadow: none; }
  .ibtn.v-ghost { border-color: transparent; background: transparent; box-shadow: none; color: var(--text-secondary); }
  .ibtn.v-ghost:hover:not(:disabled) { background: var(--bg-row-hover); color: var(--text-primary); }
  .ibtn.active,
  .ibtn.v-primary {
    border-color: var(--badge-blue-border);
    background: var(--badge-blue-bg);
    color: var(--badge-blue-fg);
    font-weight: 600;
  }
  .ibtn.v-stream { border-color: var(--badge-green-border); background: var(--badge-green-bg); color: var(--badge-green-fg); }
  .ibtn.v-danger { border-color: var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); }
  .ibtn.v-live { border-color: var(--badge-live-border); background: var(--badge-live-bg); color: var(--badge-live-fg); font-weight: 600; }
</style>
