import { PALETTE, RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

export default defineFurniture(1, 2, 38, (canvas) => {
  const { brown, wood, mask, lamp, cream, hoodie } = RAMPS;
  canvas
    .box({ x: 0.42, y: 0.9, z: 0, width: 0.16, depth: 0.2, height: 18 }, mask)
    .box({ x: 0.12, y: 0.1, z: 18, width: 0.76, depth: 1.8, height: 3 }, wood)
    .edge([0.18, 1, 21], [0.82, 1, 21], brown.lit);
  for (const [x, y] of [[0.34, 0.5], [0.62, 1.1], [0.36, 1.56]]) {
    const [left, bottom] = canvas.at(x, y, 21);
    canvas.pixels
      .rect(left - 3, bottom - 9, 7, 10, PALETTE.ink)
      .rect(left - 2, bottom - 8, 5, 8, lamp.base)
      .rect(left - 2, bottom - 8, 5, 2, cream.lit)
      .vSpan(left + 2, bottom - 6, bottom - 1, lamp.dark);
  }
  const [bowlX, bowlY] = canvas.at(0.62, 0.62, 21);
  canvas.pixels
    .rect(bowlX - 5, bowlY - 4, 11, 5, PALETTE.ink)
    .rect(bowlX - 4, bowlY - 3, 9, 3, hoodie.base)
    .hSpan(bowlY - 4, bowlX - 3, bowlX + 3, lamp.lit);
});
