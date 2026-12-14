import type { PixelCanvas } from '@core/pixel';
import { RAMPS } from '../_theme';
import { defineCharacter } from './_character';
import { Part, type Point, WIDTH } from './_parts';
import type { View } from './_raccoon';

function drawStripedShirt(part: Part, view: View): void {
  part.inside((pixels) => {
    for (let y = 45; y <= 57; y += 4) pixels.rect(20, y, 24, 2, RAMPS.mask.base);
    const knot: Point[] = [[26, 39], [40, 39], [38, 43], [34, 45], [29, 43]];
    pixels.fillPolygon(knot, RAMPS.scarlet.base);
    if (view === 'front') pixels.fillPolygon([[32, 43], [37, 43], [38, 49], [35, 47], [32, 49]], RAMPS.scarlet.base);
  });
}

/** Falls to one side of the head, so it flips when seen from behind. */
function drawBeret(target: PixelCanvas, drop: number, view: View): void {
  const side = (points: Point[]) =>
    view === 'front' ? points : points.map(([x, y]): Point => [WIDTH + 1 - x, y]);
  new Part()
    .shape(side([[30, 4], [33, 4], [32, 9], [30, 9]]), RAMPS.scarlet)
    .stamp(target, 0, drop);
  new Part()
    .shape(side([[19, 21], [15, 17], [16, 12], [22, 8], [31, 7], [39, 9], [43, 14], [42, 18], [32, 17]]), RAMPS.scarlet)
    .stamp(target, 0, drop);
}

export default defineCharacter({
  top: RAMPS.cream,
  trousers: RAMPS.suit,
  body: drawStripedShirt,
  headwear: drawBeret,
});
