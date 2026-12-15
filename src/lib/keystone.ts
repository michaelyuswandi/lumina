export interface KeystoneCorners {
  tlX: number;
  tlY: number;
  trX: number;
  trY: number;
  brX: number;
  brY: number;
  blX: number;
  blY: number;
}

export const ZERO_KEYSTONE: KeystoneCorners = {
  tlX: 0,
  tlY: 0,
  trX: 0,
  trY: 0,
  brX: 0,
  brY: 0,
  blX: 0,
  blY: 0,
};

export function isKeystoneActive(k?: KeystoneCorners | null): boolean {
  if (!k) return false;
  return (
    Math.abs(k.tlX) >= 0.05 ||
    Math.abs(k.tlY) >= 0.05 ||
    Math.abs(k.trX) >= 0.05 ||
    Math.abs(k.trY) >= 0.05 ||
    Math.abs(k.brX) >= 0.05 ||
    Math.abs(k.brY) >= 0.05 ||
    Math.abs(k.blX) >= 0.05 ||
    Math.abs(k.blY) >= 0.05
  );
}

/**
 * Solves an 8x8 linear system (Gaussian elimination with partial pivoting)
 * mapping source rectangle (0,0)-(w,h) to destination corners offset by `k` (%).
 * Returns a CSS `matrix3d(...)` string for `transform-origin: 0 0`.
 */
export function solveKeystoneMatrix3d(
  w: number,
  h: number,
  k?: KeystoneCorners | null,
): string {
  if (!isKeystoneActive(k) || !k || w <= 0 || h <= 0) return "none";

  const src: Array<[number, number]> = [
    [0, 0],
    [w, 0],
    [w, h],
    [0, h],
  ];
  const dst: Array<[number, number]> = [
    [(k.tlX / 100) * w, (k.tlY / 100) * h],
    [w + (k.trX / 100) * w, (k.trY / 100) * h],
    [w + (k.brX / 100) * w, h + (k.brY / 100) * h],
    [(k.blX / 100) * w, h + (k.blY / 100) * h],
  ];

  // Build augmented matrix A * x = b (8x9)
  const M: number[][] = [];
  for (let i = 0; i < 4; i++) {
    const [x, y] = src[i];
    const [u, v] = dst[i];
    M.push([x, y, 1, 0, 0, 0, -u * x, -u * y, u]);
    M.push([0, 0, 0, x, y, 1, -v * x, -v * y, v]);
  }

  for (let col = 0; col < 8; col++) {
    let pivot = col;
    for (let row = col + 1; row < 8; row++) {
      if (Math.abs(M[row][col]) > Math.abs(M[pivot][col])) pivot = row;
    }
    if (Math.abs(M[pivot][col]) < 1e-9) return "none";
    if (pivot !== col) [M[col], M[pivot]] = [M[pivot], M[col]];

    const div = M[col][col];
    for (let j = col; j < 9; j++) M[col][j] /= div;
    for (let row = 0; row < 8; row++) {
      if (row === col) continue;
      const factor = M[row][col];
      if (Math.abs(factor) < 1e-12) continue;
      for (let j = col; j < 9; j++) M[row][j] -= factor * M[col][j];
    }
  }

  const h0 = M[0][8];
  const h1 = M[1][8];
  const h2 = M[2][8];
  const h3 = M[3][8];
  const h4 = M[4][8];
  const h5 = M[5][8];
  const h6 = M[6][8];
  const h7 = M[7][8];

  const vals = [h0, h3, 0, h6, h1, h4, 0, h7, 0, 0, 1, 0, h2, h5, 0, 1].map((n) =>
    Math.abs(n) < 1e-10 ? 0 : Number(n.toFixed(8)),
  );
  return `matrix3d(${vals.join(",")})`;
}
