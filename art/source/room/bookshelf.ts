import { RAMPS } from '../_theme';
import { defineFurniture } from './_iso';

/** Stands against the up-right wall, facing down-left. */
export default defineFurniture(1, 1, 66, (canvas) => {
  const { wood, scarlet, hoodie, denim, lamp, cream, teal } = RAMPS;
  canvas.box({ x: 0.06, y: 0.04, z: 0, width: 0.88, depth: 0.38, height: 62 }, wood);
  const shelf = (bottom: number, books: [number, number, string][]) => {
    canvas.face(
      [[0.12, 0.42, bottom], [0.88, 0.42, bottom], [0.88, 0.42, bottom + 15], [0.12, 0.42, bottom + 15]],
      wood.dark,
    );
    let x = 0.14;
    for (const [width, height, color] of books) {
      canvas.face(
        [[x, 0.42, bottom], [x + width, 0.42, bottom], [x + width, 0.42, bottom + height], [x, 0.42, bottom + height]],
        color,
      );
      x += width + 0.03;
    }
  };
  shelf(4, [[0.2, 10, cream.base], [0.1, 12, denim.lit], [0.1, 11, denim.base], [0.22, 9, cream.dark]]);
  shelf(23, [[0.1, 12, scarlet.base], [0.1, 13, hoodie.base], [0.08, 11, lamp.base], [0.1, 12, scarlet.lit], [0.1, 10, teal.base]]);
  shelf(42, [[0.1, 11, teal.lit], [0.1, 13, denim.base], [0.24, 7, lamp.dark], [0.1, 12, hoodie.lit]]);
});
