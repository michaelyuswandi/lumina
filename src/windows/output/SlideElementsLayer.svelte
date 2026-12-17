<script lang="ts">
  import { computeEffectiveDelays } from "../../lib/buildOrder";
  import { fontStack, mediaUrl, thumbUrl } from "../../lib/ipc";
  import { resolvePropTextTokens } from "../../lib/propTokens";
  import { isPolygonShape, isStrokeOnlyShape, parseLinearGradientCss, shapeSvgPath, shapeSvgPoints, strokeDashArray } from "../../lib/shapeSvg";
  import type { ProjectionSnapshot, SlideElement } from "../../lib/types";

  interface Props {
    elements: SlideElement[];
    revealStep?: number;
    slideKey?: string;
    animate?: boolean;
    exiting?: boolean;
    snapshot?: ProjectionSnapshot | null;
    nowMs?: number;
    allowLiveCompositions?: boolean;
  }

  let { elements, revealStep = 999, slideKey = "s", animate = true, exiting = false, snapshot = null, nowMs = Date.now(), allowLiveCompositions = false }: Props = $props();

  let visible = $derived([...elements].filter((el) => !el.hidden && (el.motion?.revealStep ?? 0) <= revealStep).sort((a, b) => (a.zIndex ?? 0) - (b.zIndex ?? 0)));
  let effectiveDelays = $derived(computeEffectiveDelays(visible));

  function formatElementText(el: SlideElement): string {
    let raw = resolvePropTextTokens(el.text ?? "", snapshot, nowMs);
    if (el.listStyle && el.listStyle !== "none") {
      raw = raw.split("\n").map((line, i) => (!line.trim() ? line : el.listStyle === "numbered" ? `${i + 1}. ${line}` : `• ${line}`)).join("\n");
    }
    return raw;
  }

  function boxTransform(el: SlideElement): string | undefined {
    const parts: string[] = [];
    if (el.rotationDeg) parts.push(`rotate(${el.rotationDeg}deg)`);
    if (el.flipX || el.flipY) parts.push(`scale(${el.flipX ? -1 : 1}, ${el.flipY ? -1 : 1})`);
    return parts.length > 0 ? parts.join(" ") : undefined;
  }

  function shapeRadius(el: SlideElement): string {
    if (el.shapeKind === "circle") return "50%";
    if (el.shapeKind === "pill") return "9999px";
    if (el.shapeKind === "rect" || el.shapeKind === "line") return "0px";
    return `${el.borderRadiusPx ?? 12}px`;
  }

  function verticalJustify(v: SlideElement["verticalAlign"]): string {
    return v === "top" ? "flex-start" : v === "bottom" ? "flex-end" : "center";
  }

  function shadowCss(s: SlideElement["boxShadow"]): string | undefined {
    if (s === "soft") return "0 6px 18px rgba(0, 0, 0, 0.35)";
    if (s === "medium") return "0 12px 28px rgba(0, 0, 0, 0.55)";
    if (s === "dramatic") return "0 20px 48px rgba(0, 0, 0, 0.78)";
    return undefined;
  }

  function textShadowFor(el: SlideElement): string {
    if (el.textShadowEnabled === false) return "none";
    return `0 3px ${el.textShadowBlur ?? 16}px ${el.textShadowColor ?? "rgba(0, 0, 0, 0.85)"}, 0 1px 4px rgba(0, 0, 0, 0.9)`;
  }

  function imgFilterFor(el: SlideElement): string | undefined {
    const b = el.imgBrightness ?? 1, c = el.imgContrast ?? 1, s = el.imgSaturate ?? 1, bl = el.imgBlurPx ?? 0;
    return b === 1 && c === 1 && s === 1 && bl === 0 ? undefined : `brightness(${b}) contrast(${c}) saturate(${s}) blur(${bl}px)`;
  }

  function imgCropClip(el: SlideElement): string | undefined {
    const c = el.cropInsetPct;
    return !c || !c.some((v) => v > 0) ? undefined : `inset(${c[0]}% ${c[1]}% ${c[2]}% ${c[3]}% round ${el.borderRadiusPx ?? 0}px)`;
  }

  function borderStyle(el: SlideElement): string {
    if (!el.strokeColor || !(el.strokeWidthPx > 0)) return "none";
    const style = el.strokeDash === "dashed" ? "dashed" : el.strokeDash === "dotted" ? "dotted" : "solid";
    return `${el.strokeWidthPx}px ${style} ${el.strokeColor}`;
  }
</script>

<div class="elements-layer">
  {#each visible as el (`${slideKey}-${el.id}`)}
    {@const anim = animate && !exiting ? (el.motion?.entrance ?? "none") : "none"}
    {@const exitAnim = animate && exiting ? (el.motion?.exit ?? "none") : "none"}
    {@const emph = animate && !exiting ? (el.motion?.emphasis ?? "none") : "none"}
    {@const dur = el.motion?.durationMs ?? 380}
    {@const delay = effectiveDelays.get(el.id) ?? (el.motion?.delayMs ?? 0)}
    {@const imgSrc = el.kind === "image" ? mediaUrl(el.mediaId) : null}
    <div
      class="el-box"
      style:left="{el.xPct}%" style:top="{el.yPct}%" style:width="{el.wPct}%"
      style:height="{el.kind === 'shape' && el.shapeKind === 'line' ? `${Math.max(2, el.strokeWidthPx || 4)}px` : `${el.hPct}%`}"
      style:opacity={el.opacity ?? 1} style:z-index={el.zIndex ?? 1} style:transform={boxTransform(el)}
      style:--el-ms="{dur}ms" style:--el-delay="{delay}ms"
    >
      <div class="el-motion anim-{anim} exit-{exitAnim}">
        <div class="el-emph emph-{emph}">
          {#if el.kind === "text"}
            <div
              class="el-text-wrap"
              class:scroll-up={animate && el.scrollDir === "up"}
              class:scroll-left={animate && el.scrollDir === "left"}
              style:justify-content={verticalJustify(el.verticalAlign)}
              style:font-family={fontStack(el.fontFamily)} style:font-size="{el.fontSizePx}px" style:font-weight={el.fontWeight}
              style:font-style={el.italic ? "italic" : "normal"} style:text-decoration={el.underline ? "underline" : "none"}
              style:text-transform={el.textTransform ?? "none"} style:line-height={el.lineHeight ?? 1.24}
              style:letter-spacing="{el.letterSpacingEm ?? 0}em" style:color={el.color} style:text-align={el.align}
              style:background={el.fillGradient ?? el.bgColor ?? "transparent"}
              style:backdrop-filter={el.backdropBlurPx ? `blur(${el.backdropBlurPx}px)` : undefined}
              style:box-shadow={shadowCss(el.boxShadow)} style:border-radius="{el.borderRadiusPx ?? 10}px"
              style:padding="{el.paddingPx ?? 12}px" style:text-shadow={textShadowFor(el)}
              style:-webkit-text-stroke={el.textOutlinePx ? `${el.textOutlinePx}px ${el.textOutlineColor ?? "#000000"}` : undefined}
            >
              <span class="el-text-body">{formatElementText(el)}</span>
            </div>
          {:else if el.kind === "shape"}
            {@const svgPath = shapeSvgPath(el.shapeKind)}
            {@const strokeOnly = isStrokeOnlyShape(el.shapeKind)}
            {@const parsedGrad = parseLinearGradientCss(el.fillGradient)}
            {@const gradId = `sg-${slideKey}-${el.id}`}
            <div class="el-shape-host">
              {#if el.shapeKind === "line"}
                <div class="el-line" style:border-top="{Math.max(2, el.strokeWidthPx || 4)}px {el.strokeDash === 'dashed' ? 'dashed' : el.strokeDash === 'dotted' ? 'dotted' : 'solid'} {el.strokeColor ?? el.fillColor}"></div>
              {:else if isPolygonShape(el.shapeKind)}
                <svg class="el-poly" viewBox="0 0 100 100" preserveAspectRatio="none" style:filter={shadowCss(el.boxShadow) ? `drop-shadow(${shadowCss(el.boxShadow)})` : undefined}>
                  {#if parsedGrad}
                    <defs>
                      <linearGradient id={gradId} gradientTransform={`rotate(${parsedGrad.angleDeg - 90} 0.5 0.5)`}>
                        {#each parsedGrad.stops as st (st.offset)}<stop offset={st.offset} stop-color={st.color} />{/each}
                      </linearGradient>
                    </defs>
                  {/if}
                  {#if svgPath}
                    <path
                      d={svgPath} fill={strokeOnly ? "none" : (parsedGrad ? `url(#${gradId})` : el.fillColor)} fill-rule="evenodd"
                      stroke={strokeOnly ? (el.strokeColor ?? el.fillColor) : (el.strokeColor ?? "none")}
                      stroke-width={strokeOnly ? Math.max(3, el.strokeWidthPx || 4) : (el.strokeWidthPx || 0)}
                      stroke-dasharray={strokeDashArray(el.strokeDash, el.strokeWidthPx || 3)}
                      stroke-linecap="round" stroke-linejoin="round" vector-effect="non-scaling-stroke"
                    />
                  {:else}
                    <polygon
                      points={shapeSvgPoints(el.shapeKind)} fill={parsedGrad ? `url(#${gradId})` : el.fillColor}
                      stroke={el.strokeColor ?? "none"} stroke-width={el.strokeWidthPx || 0}
                      stroke-dasharray={strokeDashArray(el.strokeDash, el.strokeWidthPx || 2)}
                      stroke-linejoin="round" vector-effect="non-scaling-stroke"
                    />
                  {/if}
                </svg>
              {:else}
                <div
                  class="el-shape"
                  style:background={el.fillGradient ?? el.fillColor}
                  style:backdrop-filter={el.backdropBlurPx ? `blur(${el.backdropBlurPx}px)` : undefined}
                  style:box-shadow={shadowCss(el.boxShadow)} style:border={borderStyle(el)} style:border-radius={shapeRadius(el)}
                ></div>
              {/if}
              {#if (el.text ?? "").trim() && el.shapeKind !== "line" && el.shapeKind !== "lineArrow"}
                <div
                  class="el-shape-txt"
                  style:font-family={fontStack(el.fontFamily)} style:font-size="{el.fontSizePx || 32}px" style:font-weight={el.fontWeight || 600}
                  style:color={el.color || "#ffffff"} style:text-align={el.align || "center"} style:padding="{el.paddingPx ?? 10}px"
                  style:transform={el.flipX || el.flipY ? `scale(${el.flipX ? -1 : 1}, ${el.flipY ? -1 : 1})` : undefined}
                >{formatElementText(el)}</div>
              {/if}
            </div>
          {:else if el.kind === "image" && imgSrc}
            <img
              class="el-img" src={imgSrc} alt=""
              style:object-fit={el.fit ?? "contain"} style:border-radius="{el.borderRadiusPx ?? 0}px"
              style:clip-path={imgCropClip(el)} style:filter={imgFilterFor(el)} style:box-shadow={shadowCss(el.boxShadow)}
            />
          {:else if el.kind === "video" && el.mediaId}
            {@const vidSrc = animate ? mediaUrl(el.mediaId) : thumbUrl(el.mediaId)}
            {#if vidSrc && animate}
              <video
                class="el-img" src={vidSrc} autoplay loop={el.videoLoop ?? true} muted={el.videoMuted ?? true} playsinline
                onloadedmetadata={(e) => { e.currentTarget.playbackRate = el.videoPlaybackRate ?? 1.0; }}
                style:object-fit={el.fit ?? "cover"} style:border-radius="{el.borderRadiusPx ?? 0}px" style:box-shadow={shadowCss(el.boxShadow)}
              ></video>
            {:else if vidSrc}
              <img class="el-img" src={vidSrc} alt="" style:object-fit={el.fit ?? "cover"} style:border-radius="{el.borderRadiusPx ?? 0}px" style:box-shadow={shadowCss(el.boxShadow)} />
            {/if}
          {:else if el.kind === "qrCode"}
            {#await import("./QrElementView.svelte") then { default: QrElementView }}<QrElementView element={el} />{/await}
          {:else if el.kind === "timer"}
            {#await import("./TimerElementView.svelte") then { default: TimerElementView }}<TimerElementView element={el} {animate} />{/await}
          {:else if el.kind === "liveInput"}
            {#await import("./LiveInputElementView.svelte") then { default: LiveInputElementView }}<LiveInputElementView element={el} media={snapshot?.media ?? []} {animate} webPort={snapshot?.webServer?.port ?? 4242} />{/await}
          {:else if el.kind === "programPreview" && allowLiveCompositions}
            {#await import("./ProgramPreviewElementView.svelte") then { default: ProgramPreviewElementView }}<ProgramPreviewElementView element={el} {snapshot} />{/await}
          {/if}
        </div>
      </div>
    </div>
  {/each}
</div>

<style>
  .elements-layer { position: absolute; inset: 0; pointer-events: none; overflow: hidden; }
  .el-box { position: absolute; display: flex; align-items: center; justify-content: center; }
  .el-motion, .el-emph { width: 100%; height: 100%; display: flex; align-items: center; justify-content: center; }
  .el-text-wrap { width: 100%; height: 100%; display: flex; flex-direction: column; overflow: hidden; paint-order: stroke fill; }
  .el-text-body { white-space: pre-line; word-break: break-word; }
  .el-shape-host { position: relative; width: 100%; height: 100%; display: flex; align-items: center; justify-content: center; }
  .el-shape, .el-img, .el-poly { width: 100%; height: 100%; }
  .el-line { width: 100%; height: 0; }
  .el-shape-txt { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center; white-space: pre-line; word-break: break-word; line-height: 1.2; text-shadow: 0 2px 8px rgba(0, 0, 0, 0.55); overflow: hidden; }
  .scroll-up .el-text-body { animation: elScrollUp 14s linear infinite; }
  .scroll-left { justify-content: center; }
  .scroll-left .el-text-body { white-space: nowrap; animation: elScrollLeft 14s linear infinite; }
  .anim-fadeIn { animation: elFadeIn var(--el-ms) ease var(--el-delay) both; }
  .anim-riseUp { animation: elRiseUp var(--el-ms) cubic-bezier(0.16, 1, 0.3, 1) var(--el-delay) both; }
  .anim-slideLeft { animation: elSlideLeft var(--el-ms) cubic-bezier(0.16, 1, 0.3, 1) var(--el-delay) both; }
  .anim-slideRight { animation: elSlideRight var(--el-ms) cubic-bezier(0.16, 1, 0.3, 1) var(--el-delay) both; }
  .anim-zoomIn { animation: elZoomIn var(--el-ms) cubic-bezier(0.16, 1, 0.3, 1) var(--el-delay) both; }
  .anim-blurReveal { animation: elBlurReveal var(--el-ms) cubic-bezier(0.16, 1, 0.3, 1) var(--el-delay) both; }
  .anim-typeReveal { animation: elTypeReveal var(--el-ms) cubic-bezier(0.22, 1, 0.36, 1) var(--el-delay) both; }
  .exit-fadeIn, .exit-typeReveal { animation: elFadeOut var(--el-ms) ease forwards; }
  .exit-riseUp { animation: elRiseDownOut var(--el-ms) ease forwards; }
  .exit-slideLeft { animation: elSlideLeftOut var(--el-ms) ease forwards; }
  .exit-slideRight { animation: elSlideRightOut var(--el-ms) ease forwards; }
  .exit-zoomIn { animation: elZoomOut var(--el-ms) ease forwards; }
  .exit-blurReveal { animation: elBlurOut var(--el-ms) ease forwards; }
  .emph-pulse { animation: emphPulse 2.6s ease-in-out infinite; }
  .emph-float { animation: emphFloat 3.2s ease-in-out infinite; }
  .emph-subtleZoom { animation: emphZoom 8s ease-out forwards; }
  .emph-shimmer { animation: emphShimmer 2.8s ease-in-out infinite; }
  @keyframes elFadeIn { from { opacity: 0; } to { opacity: 1; } }
  @keyframes elFadeOut { from { opacity: 1; } to { opacity: 0; } }
  @keyframes elRiseUp { from { opacity: 0; transform: translateY(26px); } to { opacity: 1; transform: translateY(0); } }
  @keyframes elRiseDownOut { from { opacity: 1; transform: translateY(0); } to { opacity: 0; transform: translateY(26px); } }
  @keyframes elSlideLeft { from { opacity: 0; transform: translateX(48px); } to { opacity: 1; transform: translateX(0); } }
  @keyframes elSlideLeftOut { from { opacity: 1; transform: translateX(0); } to { opacity: 0; transform: translateX(-48px); } }
  @keyframes elSlideRight { from { opacity: 0; transform: translateX(-48px); } to { opacity: 1; transform: translateX(0); } }
  @keyframes elSlideRightOut { from { opacity: 1; transform: translateX(0); } to { opacity: 0; transform: translateX(48px); } }
  @keyframes elZoomIn { from { opacity: 0; transform: scale(0.86); } to { opacity: 1; transform: scale(1); } }
  @keyframes elZoomOut { from { opacity: 1; transform: scale(1); } to { opacity: 0; transform: scale(0.86); } }
  @keyframes elBlurReveal { from { opacity: 0; filter: blur(10px); transform: scale(1.03); } to { opacity: 1; filter: blur(0); transform: scale(1); } }
  @keyframes elBlurOut { from { opacity: 1; filter: blur(0); } to { opacity: 0; filter: blur(10px); } }
  @keyframes elTypeReveal { from { clip-path: inset(0 100% 0 0); } to { clip-path: inset(0 0% 0 0); } }
  @keyframes emphPulse { 0%, 100% { transform: scale(1); } 50% { transform: scale(1.035); } }
  @keyframes emphFloat { 0%, 100% { transform: translateY(0); } 50% { transform: translateY(-6px); } }
  @keyframes emphZoom { from { transform: scale(1); } to { transform: scale(1.05); } }
  @keyframes emphShimmer { 0%, 100% { opacity: 1; } 50% { opacity: 0.72; } }
  @keyframes elScrollUp { 0% { transform: translateY(55%); } 100% { transform: translateY(-65%); } }
  @keyframes elScrollLeft { 0% { transform: translateX(65%); } 100% { transform: translateX(-85%); } }
</style>
