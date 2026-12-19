<script lang="ts">
  import BrandLogo from "../../components/ui/BrandLogo.svelte";
  import { presetBgStyle } from "../../lib/style";
  import type { OverrideMode } from "../../lib/types";

  interface Props {
    mode: OverrideMode;
    logoUrl?: string | null;
    logoIsVideo?: boolean;
    playVideoBg?: boolean;
    overrideFadeMs?: number;
    showLogoBg?: boolean;
  }

  let {
    mode,
    logoUrl = null,
    logoIsVideo = false,
    playVideoBg = true,
    overrideFadeMs = 600,
    showLogoBg = true,
  }: Props = $props();

  let showBlackout = $derived(mode === "blackout");
  let showLogo = $derived(mode === "logo");
  let tx = $derived(overrideFadeMs > 0 ? `opacity ${overrideFadeMs}ms cubic-bezier(0.22, 1, 0.36, 1)` : "none");
</script>

<div
  class="ov-logo"
  class:is-on={showLogo}
  style:transition={tx}
  style:background={showLogoBg ? (logoIsVideo && logoUrl ? "#000000" : presetBgStyle("obsidian-gold")) : "transparent"}
  aria-hidden={!showLogo}
>
  {#if logoUrl && logoIsVideo && (showLogo || playVideoBg)}
    {#key logoUrl}
      <video
        class="ov-logo-video"
        src={logoUrl}
        autoplay={playVideoBg}
        loop
        muted
        playsinline
        preload={playVideoBg ? "auto" : "metadata"}
        onloadedmetadata={(e) => {
          e.currentTarget.muted = true;
          e.currentTarget.volume = 0;
          if (playVideoBg) void e.currentTarget.play().catch(() => {});
        }}
        onvolumechange={(e) => {
          if (!e.currentTarget.muted || e.currentTarget.volume !== 0) {
            e.currentTarget.muted = true;
            e.currentTarget.volume = 0;
          }
        }}
      ><track kind="captions" /></video>
    {/key}
  {:else if logoUrl}
    <img class="ov-logo-img" src={logoUrl} alt="Church Logo" />
  {:else if showLogoBg}
    <div class="ov-brand">
      <BrandLogo size={108} variant="glyph" className="logo-emblem" />
      <div class="ov-mark">LUMINA</div>
      <div class="ov-caption">Worship Presentation</div>
    </div>
  {/if}
</div>

<div
  class="ov-blackout"
  class:is-on={showBlackout}
  style:transition={tx}
  aria-hidden={!showBlackout}
></div>

<style>
  .ov-logo, .ov-blackout {
    position: absolute;
    inset: 0;
    opacity: 0;
    pointer-events: none;
    will-change: opacity;
  }
  .ov-logo {
    z-index: 20;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 6%;
  }
  .ov-logo.is-on, .ov-blackout.is-on { opacity: 1; }
  .ov-blackout { z-index: 22; background: #000000; }
  .ov-logo-video { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; display: block; }
  .ov-logo-img { max-width: 68%; max-height: 68%; object-fit: contain; }
  .ov-brand { display: flex; flex-direction: column; align-items: center; justify-content: center; }
  .ov-mark { font-family: var(--font-display); font-size: 84px; font-weight: 700; letter-spacing: 0.2em; color: #fff; }
  .ov-caption { margin-top: 10px; font-size: 19px; letter-spacing: 0.14em; text-transform: uppercase; color: rgba(255, 255, 255, 0.72); }
</style>
