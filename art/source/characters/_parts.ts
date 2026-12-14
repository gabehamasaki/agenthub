import { PixelCanvas } from '@core/pixel';
import { forEachPixel, stampPixels } from '../_pixels';
import { PALETTE, RAMPS, type Ramp } from '../_theme';

export const WIDTH = 64;
export const HEIGHT = 80;

export type Point = [number, number];

const RAMP_OF = new Map<string, Ramp>(Object.values(RAMPS).map((ramp) => [ramp.base, ramp]));

/** A body part: painted flat, then shaded and outlined when stamped on the character. */
export class Part {
  readonly pixels = new PixelCanvas(WIDTH, HEIGHT);

  shape(points: Point[], ramp: Ramp): this {
    this.pixels.fillPolygon(points, ramp.base);
    return this;
  }

  /** A tube along a curve, such as an arm or a tail. */
  tube(curve: Point[], radius: (t: number) => number, ramp: (t: number) => Ramp): this {
    const steps = 100;
    for (let step = 0; step <= steps; step++) {
      const t = step / steps;
      const [x, y] = pointAt(curve, t);
      this.pixels.circle(Math.round(x), Math.round(y), Math.round(radius(t)), ramp(t).base, true);
    }
    return this;
  }

  /** Paints only over what this part already covers. */
  inside(paint: (pixels: PixelCanvas) => void): this {
    const marks = new PixelCanvas(WIDTH, HEIGHT);
    paint(marks);
    forEachPixel(marks, (x, y, color) => {
      if (this.pixels.get(x, y)) this.pixels.set(x, y, color);
    });
    return this;
  }

  /** `details` are drawn after the shading, for marks that must keep their exact color. */
  stamp(target: PixelCanvas, dx = 0, dy = 0, details?: (pixels: PixelCanvas) => void): void {
    const shaded = new PixelCanvas(WIDTH, HEIGHT);
    forEachPixel(this.pixels, (x, y, color) => shaded.set(x, y, this.shade(x, y, color)));
    details?.(shaded);
    shaded.addOutline(PALETTE.ink);
    stampPixels(shaded, target, dx, dy);
  }

  private shade(x: number, y: number, color: string): string {
    const ramp = RAMP_OF.get(color);
    if (!ramp) return color;
    const isOut = (px: number, py: number) => !this.pixels.get(px, py);
    if (isOut(x + 2, y) || isOut(x + 1, y + 2) || isOut(x, y + 2)) return ramp.dark;
    if (isOut(x - 1, y - 1) || isOut(x, y - 2)) return ramp.lit;
    return ramp.base;
  }
}

export function pointAt(curve: Point[], t: number): Point {
  if (curve.length === 1) return curve[0];
  const next = curve.slice(1).map(([x, y], index): Point => {
    const [fromX, fromY] = curve[index];
    return [fromX + (x - fromX) * t, fromY + (y - fromY) * t];
  });
  return pointAt(next, t);
}
