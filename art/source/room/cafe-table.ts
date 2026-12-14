import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** High and round, for a quick coffee. */
export default defineFurniture(1, 1, 34, (canvas) => {
  const { cream, steel, lamp, scarlet, wood } = RAMPS;
  const { pixels } = canvas;
  canvas
    .box({ x: 0.34, y: 0.34, z: 0, width: 0.32, depth: 0.32, height: 2 }, steel)
    .box({ x: 0.45, y: 0.45, z: 2, width: 0.1, depth: 0.1, height: 18 }, steel);
  const [x, y] = canvas.at(0.5, 0.5, 21);
  const disk = (dy: number, grow: number, color: string) => {
    for (let row = -10; row <= 10; row++) {
      const half = Math.round(2 * Math.sqrt(Math.max(0, 100 - row * row))) + grow;
      if (Math.abs(row) < 10 || grow > 0) pixels.hSpan(y + row + dy, x - half, x + half - 1, color);
    }
  };
  disk(4, 1, PALETTE.ink);
  disk(3, 0, cream.dark);
  disk(0, 1, PALETTE.ink);
  disk(0, 0, cream.lit);
  pixels.rect(x - 11, y - 8, 7, 9, PALETTE.ink).rect(x - 10, y - 7, 5, 7, scarlet.base);
  pixels.hSpan(y - 7, x - 10, x - 6, wood.dark);
  // A plate with a cookie.
  pixels.hSpan(y + 2, x + 3, x + 12, cream.dark).hSpan(y + 3, x + 2, x + 13, cream.dark);
  pixels.hSpan(y + 4, x + 3, x + 12, cream.dark);
  pixels.rect(x + 5, y, 6, 4, lamp.dark).set(x + 6, y + 1, wood.dark).set(x + 9, y + 2, wood.dark);
});
