import { defineAsset } from '@core';
import { HEIGHT, WIDTH } from './_parts';
import { ANIMATIONS, FRAMES } from './_poses';
import { drawRaccoon, type Outfit } from './_raccoon';

/** Every character has the same frames, so the app can swap one for another. */
export function defineCharacter(outfit: Outfit) {
  return defineAsset({
    width: WIDTH,
    height: HEIGHT,
    scale: 1,
    frames: FRAMES.length,
    fps: 6,
    animations: ANIMATIONS,
    antialiasing: 'none',
    render({ ctx, frameIndex = 0 }) {
      const { view, pose } = FRAMES[frameIndex];
      drawRaccoon(view, pose, outfit).render(ctx);
    },
  });
}
