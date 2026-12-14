import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture, type IsoCanvas } from './_iso';

/** A clunky office monitor. The screen faces whoever works, so its back is in sight. */
export function drawMonitor(canvas: IsoCanvas, x: number, y: number, z: number): void {
  const { steel, lamp } = RAMPS;
  canvas
    .box({ x, y: y + 0.14, z, width: 0.22, depth: 0.28, height: 2 }, steel)
    .box({ x: x + 0.02, y, z: z + 3, width: 0.1, depth: 0.56, height: 15 }, steel)
    .box({ x: x + 0.12, y: y + 0.1, z: z + 5, width: 0.1, depth: 0.36, height: 10 }, steel);
  const [ledX, ledY] = canvas.at(x + 0.22, y + 0.36, z + 8);
  canvas.pixels.rect(ledX, ledY, 2, 2, lamp.base);
}

export function drawPapers(canvas: IsoCanvas, x: number, y: number, z: number): void {
  const { cream } = RAMPS;
  canvas
    .face([[x, y, z], [x + 0.26, y, z], [x + 0.26, y + 0.34, z], [x, y + 0.34, z]], cream.lit)
    .edge([x + 0.08, y + 0.08, z], [x + 0.08, y + 0.26, z], cream.dark)
    .edge([x + 0.17, y + 0.08, z], [x + 0.17, y + 0.22, z], cream.dark);
}

export function drawMug(canvas: IsoCanvas, x: number, y: number, z: number, color: string): void {
  const [left, bottom] = canvas.at(x, y, z);
  canvas.pixels
    .rect(left - 3, bottom - 7, 7, 8, PALETTE.ink)
    .rect(left - 2, bottom - 6, 5, 6, color)
    .hSpan(bottom - 6, left - 2, left + 2, RAMPS.brown.dark);
}

const TOP = 20;

/** Two tiles long. Whoever works sits up-left of it, by the keyboard. */
export function drawDesk(canvas: IsoCanvas): void {
  const { laminate, wood, steel, scarlet, mask } = RAMPS;
  canvas
    .box({ x: 0.16, y: 0.1, z: 0, width: 0.66, depth: 0.5, height: 17 }, laminate)
    .box({ x: 0.66, y: 0.6, z: 5, width: 0.1, depth: 0.82, height: 12 }, laminate)
    .box({ x: 0.16, y: 1.42, z: 0, width: 0.66, depth: 0.48, height: 17 }, laminate);
  // Drawers on the side in sight.
  for (const z of [5, 11]) canvas.edge([0.2, 1.9, z], [0.78, 1.9, z], PALETTE.ink);
  for (const z of [8, 14]) canvas.edge([0.42, 1.9, z], [0.56, 1.9, z], laminate.lit);
  canvas.box({ x: 0.06, y: 0.03, z: 17, width: 0.88, depth: 1.94, height: 3 }, wood);
  // Keyboard.
  canvas
    .face([[0.16, 0.36, TOP], [0.36, 0.36, TOP], [0.36, 0.92, TOP], [0.16, 0.92, TOP]], PALETTE.ink)
    .face([[0.19, 0.4, TOP + 1], [0.34, 0.4, TOP + 1], [0.34, 0.88, TOP + 1], [0.19, 0.88, TOP + 1]], steel.lit);
  drawMonitor(canvas, 0.5, 0.96, TOP);
  // Phone.
  canvas.box({ x: 0.58, y: 0.14, z: TOP, width: 0.24, depth: 0.28, height: 3 }, mask);
  drawPapers(canvas, 0.22, 1.2, TOP);
  canvas.box({ x: 0.54, y: 1.62, z: TOP, width: 0.3, depth: 0.26, height: 4 }, steel);
  drawMug(canvas, 0.3, 1.74, TOP, scarlet.base);
}

export default defineFurniture(1, 2, 44, drawDesk);
