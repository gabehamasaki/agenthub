import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture, type IsoCanvas } from './_iso';

/** For someone facing down-right, on the tile up-left of it: the screen faces that person. */
export function drawDesk(canvas: IsoCanvas): void {
  const { wood, steel, scarlet, cream, lamp } = RAMPS;
  canvas
    .box({ x: 0.14, y: 0.08, z: 0, width: 0.1, depth: 0.1, height: 18 }, wood)
    .box({ x: 0.14, y: 0.82, z: 0, width: 0.1, depth: 0.1, height: 18 }, wood)
    .box({ x: 0.3, y: 0.1, z: 0, width: 0.5, depth: 0.28, height: 18 }, wood)
    .box({ x: 0.74, y: 0.82, z: 0, width: 0.1, depth: 0.1, height: 18 }, wood)
    .box({ x: 0.08, y: 0.03, z: 18, width: 0.84, depth: 0.94, height: 3 }, wood);
  // Laptop: base, then the lid standing on its far side.
  canvas
    .box({ x: 0.2, y: 0.3, z: 21, width: 0.34, depth: 0.46, height: 1 }, steel)
    .box({ x: 0.54, y: 0.3, z: 21, width: 0.04, depth: 0.46, height: 14 }, steel);
  const [logoX, logoY] = canvas.at(0.58, 0.53, 28);
  canvas.pixels.rect(logoX - 1, logoY - 1, 3, 3, lamp.base);
  // Papers and a mug.
  canvas
    .face([[0.62, 0.62, 21], [0.84, 0.62, 21], [0.84, 0.9, 21], [0.62, 0.9, 21]], cream.lit)
    .edge([0.68, 0.68, 21], [0.68, 0.84, 21], cream.dark)
    .edge([0.76, 0.68, 21], [0.76, 0.8, 21], cream.dark);
  const [mugX, mugY] = canvas.at(0.74, 0.2, 21);
  canvas.pixels
    .rect(mugX - 3, mugY - 7, 7, 8, PALETTE.ink)
    .rect(mugX - 2, mugY - 6, 5, 6, scarlet.base)
    .hSpan(mugY - 6, mugX - 2, mugX + 2, scarlet.lit)
    .vSpan(mugX + 2, mugY - 5, mugY - 1, scarlet.dark);
}

export default defineFurniture(1, 1, 40, drawDesk);
