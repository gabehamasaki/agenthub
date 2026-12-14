import { defineAsset } from '@core';
import { PixelCanvas } from '@core/pixel';
import { stampPixels } from '../_pixels';
import { PALETTE, type Ramp } from '../_theme';

const HALF_TILE = 32;

type Point = [number, number];
type Corner = [number, number, number];

/** In tiles for `x`, `y`, `width` and `depth`; in pixels for `z` and `height`. */
export interface Box {
  x: number;
  y: number;
  z: number;
  width: number;
  depth: number;
  height: number;
}

/**
 * Draws in the coordinates of the floor: `x` goes down-right, `y` goes down-left and `z` goes up.
 * Boxes must be drawn from the back to the front.
 */
export class IsoCanvas {
  readonly pixels: PixelCanvas;
  private readonly originX: number;
  private readonly originY: number;

  constructor(width: number, depth: number, height: number) {
    this.originX = depth * HALF_TILE;
    this.originY = height;
    this.pixels = new PixelCanvas(
      (width + depth) * HALF_TILE,
      height + ((width + depth) * HALF_TILE) / 2,
    );
  }

  at(x: number, y: number, z: number): Point {
    return [
      Math.round(this.originX + (x - y) * HALF_TILE),
      Math.round(this.originY + ((x + y) * HALF_TILE) / 2 - z),
    ];
  }

  /** A flat shape on any plane, given by its corners. */
  face(corners: Corner[], color: string): this {
    this.pixels.fillPolygon(corners.map((corner) => this.at(...corner)), color);
    return this;
  }

  edge(from: Corner, to: Corner, color: string): this {
    this.pixels.line(...this.at(...from), ...this.at(...to), color);
    return this;
  }

  box({ x, y, z, width, depth, height }: Box, ramp: Ramp): this {
    const [right, front, top] = [x + width, y + depth, z + height];
    const box = new PixelCanvas(this.pixels.width, this.pixels.height);
    const face = (corners: Corner[], color: string) =>
      box.fillPolygon(corners.map((corner) => this.at(...corner)), color);
    face([[x, front, z], [right, front, z], [right, front, top], [x, front, top]], ramp.base);
    face([[right, y, z], [right, front, z], [right, front, top], [right, y, top]], ramp.dark);
    face([[x, y, top], [right, y, top], [right, front, top], [x, front, top]], ramp.lit);
    stampPixels(box.addOutline(PALETTE.ink), this.pixels);
    return this;
  }
}

/** The image is exactly as wide as the footprint, and its last row is the front corner of it. */
export function defineFurniture(
  width: number,
  depth: number,
  height: number,
  draw: (canvas: IsoCanvas) => void,
) {
  const { pixels } = new IsoCanvas(width, depth, height);
  return defineAsset({
    width: pixels.width,
    height: pixels.height,
    scale: 1,
    antialiasing: 'none',
    render({ ctx }) {
      const canvas = new IsoCanvas(width, depth, height);
      draw(canvas);
      canvas.pixels.render(ctx);
    },
  });
}
