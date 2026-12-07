<script lang="ts">
  import { SLIDE_LAYOUTS, type SlideLayoutDef } from "../../../lib/slideLayouts";

  interface Props {
    onPick: (layout: SlideLayoutDef) => void;
    onClose: () => void;
  }

  let { onPick, onClose }: Props = $props();
</script>

<div class="layout-pop" role="dialog" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => { if (e.key === "Escape") onClose(); }}>
  <div class="lp-title">Choose Slide Layout</div>
  <div class="lp-grid">
    {#each SLIDE_LAYOUTS as lay (lay.id)}
      <button type="button" class="lp-card" title={lay.description} onclick={() => { onPick(lay); onClose(); }}>
        <div class="wf wf-{lay.id}">
          {#if lay.id === "title-cover"}
            <span class="b t-center"></span><span class="b line"></span><span class="b sub"></span>
          {:else if lay.id === "sermon-point"}
            <span class="b pill"></span><span class="b head"></span><span class="b ln"></span><span class="b ln s"></span>
          {:else if lay.id === "scripture-quote"}
            <span class="b box-c"></span>
          {:else if lay.id === "two-columns"}
            <span class="b top"></span><span class="b col-l"></span><span class="b col-r"></span>
          {:else if lay.id === "media-text"}
            <span class="b med-l"></span><span class="b txt-r"></span><span class="b txt-r s"></span>
          {:else if lay.id === "lower-third"}
            <span class="b l3"></span>
          {:else if lay.id === "countdown-cover"}
            <span class="b timer"></span><span class="b qr"></span>
          {/if}
        </div>
        <span class="lp-name">{lay.name}</span>
      </button>
    {/each}
  </div>
</div>

<style>
  .layout-pop {
    position: absolute; top: 30px; left: 0; z-index: 60; width: 256px; padding: 8px;
    border-radius: 8px; background: var(--bg-panel); border: 1px solid var(--border-strong);
    box-shadow: 0 16px 36px rgba(0,0,0,0.68); display: flex; flex-direction: column; gap: 6px;
  }
  .lp-title { font-size: 10px; font-weight: 700; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); padding: 0 2px; }
  .lp-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; max-height: 280px; overflow-y: auto; }
  .lp-card { display: flex; flex-direction: column; gap: 4px; padding: 5px; border: 1px solid var(--border-hairline); border-radius: 6px; background: var(--bg-well); text-align: left; cursor: pointer; transition: border-color 120ms ease, background 120ms ease; }
  .lp-card:hover { border-color: var(--accent-preview); background: var(--bg-row-selected); }
  .wf { position: relative; aspect-ratio: 16 / 9; border-radius: 3px; background: #090d16; border: 1px solid rgba(255,255,255,0.08); overflow: hidden; }
  .b { position: absolute; border-radius: 1.5px; background: rgba(148, 163, 184, 0.45); }
  .t-center { left: 20%; right: 20%; top: 30%; height: 14%; background: rgba(255,255,255,0.75); }
  .line { left: 38%; right: 38%; top: 52%; height: 4%; background: #fbbf24; }
  .sub { left: 28%; right: 28%; top: 62%; height: 8%; }
  .pill { left: 10%; top: 12%; width: 18%; height: 10%; background: #fbbf24; border-radius: 4px; }
  .head { left: 10%; right: 20%; top: 28%; height: 14%; background: rgba(255,255,255,0.75); }
  .ln { left: 10%; right: 26%; top: 50%; height: 9%; }
  .ln.s { top: 64%; right: 34%; }
  .box-c { inset: 18% 12%; background: rgba(59, 130, 246, 0.25); border: 1px solid rgba(147, 197, 253, 0.5); border-radius: 3px; }
  .top { left: 10%; right: 35%; top: 10%; height: 12%; background: rgba(255,255,255,0.75); }
  .col-l { left: 10%; width: 37%; top: 28%; bottom: 12%; background: rgba(59, 130, 246, 0.25); }
  .col-r { right: 10%; width: 37%; top: 28%; bottom: 12%; background: rgba(59, 130, 246, 0.25); }
  .med-l { left: 8%; width: 40%; top: 16%; bottom: 16%; background: rgba(16, 185, 129, 0.35); }
  .txt-r { left: 54%; right: 8%; top: 24%; height: 14%; background: rgba(255,255,255,0.75); }
  .txt-r.s { top: 44%; height: 24%; }
  .l3 { left: 8%; right: 8%; bottom: 10%; height: 22%; background: rgba(251, 191, 36, 0.35); border-bottom: 2px solid #fbbf24; }
  .timer { left: 22%; right: 22%; top: 34%; height: 26%; background: rgba(255,255,255,0.72); }
  .qr { right: 8%; bottom: 10%; width: 16%; height: 28%; background: rgba(255,255,255,0.88); }
  .lp-name { font-size: 10.5px; font-weight: 600; color: var(--text-primary); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
