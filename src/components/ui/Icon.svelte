<script lang="ts">
  import { ICON_PATHS, type IconName } from "./IconPaths";

  interface Props {
    name: IconName;
    size?: number;
    strokeWidth?: number;
    filled?: boolean;
    class?: string;
  }

  let { name, size = 14, strokeWidth = 1.7, filled = false, class: cls = "" }: Props = $props();
</script>

<svg
  class="ui-icon {cls}"
  width={size}
  height={size}
  viewBox="0 0 24 24"
  fill={filled ? "currentColor" : "none"}
  stroke="currentColor"
  stroke-width={strokeWidth}
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
>
  <!-- eslint-disable-next-line svelte/no-at-html-tags -->
  {@html ICON_PATHS[name]}
</svg>

<style>
  .ui-icon {
    display: inline-block;
    flex-shrink: 0;
    vertical-align: middle;
  }
</style>
