export type ExtendedShapeKind =
  | "rect"
  | "rounded"
  | "circle"
  | "pill"
  | "line"
  | "triangle"
  | "diamond"
  | "star"
  | "arrowRight"
  | "arrowLeft"
  | "badge";

export function isPolygonShape(kind: string): boolean {
  return (
    kind === "triangle" ||
    kind === "diamond" ||
    kind === "star" ||
    kind === "arrowRight" ||
    kind === "arrowLeft" ||
    kind === "badge"
  );
}

export function shapeSvgPoints(kind: string): string {
  switch (kind) {
    case "triangle":
      return "50,4 96,94 4,94";
    case "diamond":
      return "50,3 97,50 50,97 3,50";
    case "star":
      return "50,4 63,34 96,38 71,61 78,94 50,77 22,94 29,61 4,38 37,34";
    case "arrowRight":
      return "4,30 62,30 62,10 96,50 62,90 62,70 4,70";
    case "arrowLeft":
      return "96,30 38,30 38,10 4,50 38,90 38,70 96,70";
    case "badge":
      return "4,14 86,14 96,50 86,86 4,86 14,50";
    default:
      return "0,0 100,0 100,100 0,100";
  }
}

export function tracePolygonOnCanvas(
  ctx: CanvasRenderingContext2D,
  kind: string,
  x: number,
  y: number,
  w: number,
  h: number,
): void {
  const pts = shapeSvgPoints(kind)
    .split(" ")
    .map((pair) => {
      const [px, py] = pair.split(",").map(Number);
      return { x: x + (px / 100) * w, y: y + (py / 100) * h };
    });
  if (pts.length === 0) return;
  ctx.beginPath();
  ctx.moveTo(pts[0].x, pts[0].y);
  for (let i = 1; i < pts.length; i++) {
    ctx.lineTo(pts[i].x, pts[i].y);
  }
  ctx.closePath();
}
