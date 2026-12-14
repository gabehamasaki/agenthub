import { defineAsset } from '@core';
import { PixelCanvas } from '@core/pixel';
import { stampPixels } from '../_pixels';
import { PALETTE, RAMPS } from '../_theme';
import { HEIGHT, WIDTH } from '../characters/_parts';
import { FRAMES } from '../characters/_poses';
import { drawHead } from '../characters/_raccoon';
import { drawHeadphones } from '../characters/_wardrobe';

const GRID = 48;
const PIXEL = 22;

export default defineAsset({
  width: GRID * PIXEL,
  height: GRID * PIXEL,
  scale: 1,
  antialiasing: 'none',
  render({ ctx }) {
    const icon = new PixelCanvas(GRID, GRID, PIXEL);
    icon
      .fillPolygon([[5, 1], [43, 1], [47, 5], [47, 43], [43, 47], [5, 47], [1, 43], [1, 5]], RAMPS.floor.base)
      .addOutline(PALETTE.ink);
    const head = new PixelCanvas(WIDTH, HEIGHT);
    drawHead(head, FRAMES[0].pose, 'front');
    drawHeadphones(head, 0, 'front');
    stampPixels(head, icon, -8, -1);
    icon.render(ctx);
  },
});
