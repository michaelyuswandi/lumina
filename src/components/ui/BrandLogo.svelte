<script lang="ts">
  interface Props {
    size?: number;
    variant?: "tile" | "glyph";
    className?: string;
  }

  let { size = 24, variant = "tile", className = "" }: Props = $props();
  const uid = $props.id();
</script>

<svg
  viewBox="0 0 64 64"
  width={size}
  height={size}
  class={className}
  aria-hidden="true"
>
  <defs>
    <radialGradient id="{uid}-aura" cx="42" cy="20" r="32" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#f59e0b" stop-opacity="0.3" />
      <stop offset="55%" stop-color="#f59e0b" stop-opacity="0.06" />
      <stop offset="100%" stop-color="#f59e0b" stop-opacity="0" />
    </radialGradient>
    <linearGradient id="{uid}-rim" x1="32" y1="2" x2="32" y2="62" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#ffffff" stop-opacity="0.24" />
      <stop offset="40%" stop-color="#ffffff" stop-opacity="0.06" />
      <stop offset="100%" stop-color="#000000" stop-opacity="0.35" />
    </linearGradient>
    <linearGradient id="{uid}-beam" x1="42" y1="20" x2="21" y2="43" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#fbbf24" stop-opacity="0.24" />
      <stop offset="100%" stop-color="#f59e0b" stop-opacity="0" />
    </linearGradient>
    <linearGradient id="{uid}-l" x1="18" y1="15" x2="46" y2="48" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#ffffff" />
      <stop offset="100%" stop-color="#d2d8e4" />
    </linearGradient>
    <linearGradient id="{uid}-star" x1="42" y1="13" x2="42" y2="27" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#fef3c7" />
      <stop offset="50%" stop-color="#fbbf24" />
      <stop offset="100%" stop-color="#d97706" />
    </linearGradient>
    {#if variant === "tile"}
      <clipPath id="{uid}-clip">
        <rect x="2" y="2" width="60" height="60" rx="14" />
      </clipPath>
    {/if}
  </defs>

  {#if variant === "tile"}
    <rect x="2" y="2" width="60" height="60" rx="14" fill="#14161d" />
    <g clip-path="url(#{uid}-clip)">
      <rect x="2" y="2" width="60" height="60" fill="url(#{uid}-aura)" />
      <polygon points="42,20 30,46 18,38 18,28" fill="url(#{uid}-beam)" />
      <rect x="2.5" y="2.5" width="59" height="59" rx="13.5" fill="none" stroke="url(#{uid}-rim)" stroke-width="1" />
    </g>
  {/if}

  <path
    d="M 18 16.5 C 18 15.67 18.67 15 19.5 15 H 25.5 C 26.33 15 27 15.67 27 16.5 V 39 H 44.5 C 45.33 39 46 39.67 46 40.5 V 46.5 C 46 47.33 45.33 48 44.5 48 H 19.5 C 18.67 48 18 47.33 18 46.5 Z"
    fill="url(#{uid}-l)"
  />

  <path
    d="M 42 12.5 Q 42 20 49.5 20 Q 42 20 42 27.5 Q 42 20 34.5 20 Q 42 20 42 12.5 Z"
    fill="url(#{uid}-star)"
  />
  <circle cx="42" cy="20" r="1.45" fill="#fffbeb" />
</svg>
