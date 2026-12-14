import type { PixelCanvas } from '@core/pixel';
import { PALETTE, RAMPS } from '../_theme';
import { defineCharacter } from './_character';
import { Part } from './_parts';
import type { View } from './_raccoon';

/** A badge hangs from the neck, as for anyone who does not work in the office. */
function drawJacket(part: Part, view: View): void {
  if (view === 'back') return;
  part.inside((pixels) => {
    pixels.vSpan(34, 46, 60, RAMPS.khaki.dark);
    pixels.rect(25, 39, 3, 15, RAMPS.scarlet.base).rect(39, 39, 3, 15, RAMPS.scarlet.base);
    pixels.line(30, 41, 34, 48, RAMPS.lamp.dark).line(38, 41, 34, 48, RAMPS.lamp.dark);
    pixels.rect(31, 48, 7, 6, RAMPS.lamp.base);
    pixels.hSpan(50, 32, 36, PALETTE.ink).hSpan(52, 32, 34, PALETTE.ink);
  });
}

function drawBackpack(target: PixelCanvas, drop: number, view: View): void {
  if (view === 'front') {
    new Part()
      .shape([[18, 40], [24, 36], [42, 36], [47, 40], [47, 54], [18, 54]], RAMPS.scarlet)
      .stamp(target, 0, drop);
    return;
  }
  new Part()
    .shape([[23, 43], [27, 39], [38, 39], [42, 43], [43, 56], [40, 59], [25, 59], [22, 56]], RAMPS.scarlet)
    .inside((pixels) => {
      pixels.hSpan(47, 24, 41, RAMPS.scarlet.dark).rect(31, 46, 3, 4, RAMPS.lamp.base);
      pixels.rect(27, 51, 12, 6, RAMPS.scarlet.dark, false);
    })
    .stamp(target, 0, drop);
}

export default defineCharacter({
  top: RAMPS.khaki,
  trousers: RAMPS.denim,
  body: drawJacket,
  pack: drawBackpack,
});
