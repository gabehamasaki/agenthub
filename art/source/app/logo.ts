import { defineAsset } from '@core';
import { PixelCanvas } from '@core/pixel';
import { stampPixels } from '../_pixels';
import { RAMPS } from '../_theme';
import { ANIMATIONS, FRAMES } from '../characters/_poses';
import { drawRaccoon, type Outfit } from '../characters/_raccoon';
import { CAST } from '../characters/_cast';
import { IsoCanvas } from '../room/_iso';
import { drawChair } from '../room/_seat';
import { drawDesk } from '../room/desk';
import { drawPlant } from '../room/plant';

const TILES_ACROSS = 3;
const TILES_DOWN = 3;
const SLAB = 8;
const HEADROOM = 64;
/** Where the feet are in a character frame. */
const FEET: [number, number] = [32, 74];
/** A worker stands this much closer to the desk, in front of it, than the center of its tile. */
const AT_DESK: [number, number] = [11, 5];
const SCALE = 4;

const { pixels: size } = new IsoCanvas(TILES_ACROSS, TILES_DOWN, HEADROOM);

/** The project's mark: a floating piece of the office, with the team at work. No text. */
export default defineAsset({
  width: size.width * SCALE,
  height: size.height * SCALE,
  scale: 1,
  antialiasing: 'none',
  render({ ctx }) {
    const office = new IsoCanvas(TILES_ACROSS, TILES_DOWN, HEADROOM);
    office.box(
      { x: 0, y: 0, z: 0, width: TILES_ACROSS, depth: TILES_DOWN, height: SLAB },
      RAMPS.floor,
    );
    for (let x = 1; x < TILES_ACROSS; x++) {
      office.edge([x, 0, SLAB], [x, TILES_DOWN, SLAB], RAMPS.floor.dark);
    }
    for (let y = 1; y < TILES_DOWN; y++) {
      office.edge([0, y, SLAB], [TILES_ACROSS, y, SLAB], RAMPS.floor.dark);
    }

    const furniture = (tileX: number, tileY: number, depth: number, height: number, draw: (canvas: IsoCanvas) => void) => {
      const piece = new IsoCanvas(1, depth, height);
      draw(piece);
      const [x, y] = office.at(tileX + 1, tileY + depth, SLAB);
      const [frontX, frontY] = piece.at(1, depth, 0);
      stampPixels(piece.pixels, office.pixels, x - frontX, y - frontY);
    };
    const stand = (tileX: number, tileY: number, outfit: Outfit, animation: string, shift = [0, 0]) => {
      const { view, pose } = FRAMES[ANIMATIONS[animation][0]];
      const [x, y] = office.at(tileX + 0.5, tileY + 0.5, SLAB);
      stampPixels(drawRaccoon(view, pose, outfit), office.pixels, x - FEET[0] + shift[0], y - FEET[1] + shift[1]);
    };
    // Back to front.
    furniture(0, 0, 1, 36, (canvas) => drawChair(canvas, RAMPS.slate, false));
    stand(0, 0, CAST.dwight, 'work-front', AT_DESK);
    furniture(1, 0, 2, 44, drawDesk);
    furniture(2, 0, 1, 44, drawPlant);
    stand(0, 2, CAST.michael, 'idle-front');
    stand(2, 2, CAST.pam, 'idle-front');

    const logo = new PixelCanvas(size.width, size.height, SCALE);
    stampPixels(office.pixels, logo);
    logo.render(ctx);
  },
});
