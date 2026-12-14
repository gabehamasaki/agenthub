import { defineAsset } from '@core';
import { PixelCanvas } from '@core/pixel';
import { RAMPS } from '../_theme';

const { lit, base, dark } = RAMPS.floor;

/** Rows are drawn one by one so that neighboring tiles meet without gaps. */
export default defineAsset({
  width: 64,
  height: 32,
  scale: 1,
  antialiasing: 'none',
  render({ ctx }) {
    const pixels = new PixelCanvas(64, 32);
    for (let y = 0; y < 32; y++) {
      const half = 2 * Math.min(y + 1, 32 - y);
      pixels.hSpan(y, 32 - half, 31 + half, base);
      const edge = y < 16 ? lit : dark;
      pixels.hSpan(y, 32 - half, 33 - half, edge).hSpan(y, 30 + half, 31 + half, edge);
    }
    pixels.render(ctx);
  },
});
