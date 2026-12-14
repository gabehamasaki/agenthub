import type { PixelCanvas } from '@core/pixel';

export function forEachPixel(
  pixels: PixelCanvas,
  visit: (x: number, y: number, color: string) => void,
): void {
  for (let y = 0; y < pixels.height; y++) {
    for (let x = 0; x < pixels.width; x++) {
      const color = pixels.get(x, y);
      if (color) visit(x, y, color);
    }
  }
}

export function stampPixels(source: PixelCanvas, target: PixelCanvas, dx = 0, dy = 0): void {
  forEachPixel(source, (x, y, color) => target.set(x + dx, y + dy, color));
}
