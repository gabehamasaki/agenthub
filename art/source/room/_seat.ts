import { RAMPS, type Ramp } from '../_theme';
import type { IsoCanvas } from './_iso';

/** An office chair on wheels. `isFacingAway` puts the back between the camera and who sits. */
export function drawChair(canvas: IsoCanvas, cloth: Ramp, isFacingAway: boolean): void {
  const { mask, steel } = RAMPS;
  canvas
    .box({ x: 0.22, y: 0.45, z: 0, width: 0.56, depth: 0.1, height: 2 }, mask)
    .box({ x: 0.45, y: 0.22, z: 0, width: 0.1, depth: 0.56, height: 2 }, mask)
    .box({ x: 0.45, y: 0.45, z: 2, width: 0.1, depth: 0.1, height: 7 }, steel);
  const seat = () => canvas.box({ x: 0.22, y: 0.2, z: 9, width: 0.56, depth: 0.6, height: 4 }, cloth);
  if (isFacingAway) {
    seat();
    canvas
      .box({ x: 0.45, y: 0.74, z: 9, width: 0.1, depth: 0.06, height: 8 }, steel)
      .box({ x: 0.2, y: 0.8, z: 16, width: 0.6, depth: 0.1, height: 17 }, cloth);
    return;
  }
  canvas
    .box({ x: 0.14, y: 0.45, z: 9, width: 0.06, depth: 0.1, height: 8 }, steel)
    .box({ x: 0.08, y: 0.2, z: 16, width: 0.1, depth: 0.6, height: 17 }, cloth);
  seat();
}

export interface SofaStyle {
  cloth: Ramp;
  backHeight: number;
  /** Without arms, as the bench of a bar. */
  isBench?: boolean;
}

/** Two seats, facing down-right. */
export function drawSofa(canvas: IsoCanvas, { cloth, backHeight, isBench = false }: SofaStyle): void {
  const { wood } = RAMPS;
  const arm = isBench ? 0.06 : 0.28;
  const seatDepth = (2 - 2 * arm) / 2;
  for (const y of [0.1, 1.78]) canvas.box({ x: 0.76, y, z: 0, width: 0.1, depth: 0.12, height: 3 }, wood);
  canvas.box({ x: 0.06, y: 0.06, z: 3, width: 0.84, depth: 1.88, height: 6 }, cloth);
  // The back, with one cushion for each seat.
  canvas.box({ x: 0.06, y: 0.06, z: 9, width: 0.16, depth: 1.88, height: backHeight - 9 }, cloth);
  for (const side of [0, 1]) {
    const y = arm + side * seatDepth;
    canvas.box({ x: 0.22, y: y + 0.02, z: 13, width: 0.12, depth: seatDepth - 0.04, height: backHeight - 16 }, cloth);
  }
  if (!isBench) canvas.box({ x: 0.12, y: 0.04, z: 9, width: 0.78, depth: 0.24, height: 10 }, cloth);
  for (const side of [0, 1]) {
    const y = arm + side * seatDepth;
    canvas.box({ x: 0.3, y: y + 0.01, z: 9, width: 0.6, depth: seatDepth - 0.02, height: 4 }, cloth);
  }
  if (isBench) {
    canvas.edge([0.06, 1.94, backHeight - 3], [0.22, 1.94, backHeight - 3], cloth.lit);
    return;
  }
  canvas.box({ x: 0.12, y: 1.72, z: 9, width: 0.78, depth: 0.24, height: 10 }, cloth);
}
