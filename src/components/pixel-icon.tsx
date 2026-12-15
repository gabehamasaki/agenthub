/** 12×12 pixel drawings, on the same grid as the theme toggle's sun and moon. */
const PATHS = {
  speaker: "M5 1h1v1H5zM4 2h2v1H4zM9 2h1v1H9zM3 3h3v1H3zM7 3h1v1H7zM10 3h1v1H10zM0 4h4v1H0zM5 4h1v1H5zM8 4h1v1H8zM10 4h1v1H10zM0 5h4v1H0zM5 5h1v1H5zM8 5h1v1H8zM11 5h1v1H11zM0 6h4v1H0zM5 6h1v1H5zM8 6h1v1H8zM11 6h1v1H11zM0 7h4v1H0zM5 7h1v1H5zM8 7h1v1H8zM10 7h1v1H10zM3 8h3v1H3zM7 8h1v1H7zM10 8h1v1H10zM4 9h2v1H4zM9 9h1v1H9zM5 10h1v1H5z",
  fullscreen: "M0 0h4v1H0zM8 0h4v1H8zM0 1h1v1H0zM11 1h1v1H11zM0 2h1v1H0zM11 2h1v1H11zM0 3h1v1H0zM11 3h1v1H11zM0 8h1v1H0zM11 8h1v1H11zM0 9h1v1H0zM11 9h1v1H11zM0 10h1v1H0zM11 10h1v1H11zM0 11h4v1H0zM8 11h4v1H8z",
  windowed: "M2 2h3v1H2zM7 2h3v1H7zM2 3h1v1H2zM9 3h1v1H9zM2 4h1v1H2zM9 4h1v1H9zM2 7h1v1H2zM9 7h1v1H9zM2 8h1v1H2zM9 8h1v1H9zM2 9h3v1H2zM7 9h3v1H7z",
  stop: "M2 2h8v1H2zM2 3h8v1H2zM2 4h8v1H2zM2 5h8v1H2zM2 6h8v1H2zM2 7h8v1H2zM2 8h8v1H2zM2 9h8v1H2z",
  microphone: "M4 0h4v1H4zM3 1h6v1H3zM3 2h6v1H3zM3 3h6v1H3zM3 4h6v1H3zM1 5h1v1H1zM3 5h6v1H3zM10 5h1v1H10zM1 6h1v1H1zM3 6h6v1H3zM10 6h1v1H10zM1 7h1v1H1zM4 7h4v1H4zM10 7h1v1H10zM2 8h1v1H2zM9 8h1v1H9zM3 9h6v1H3zM5 10h2v1H5zM3 11h6v1H3z",
  send: "M7 2h1v1H7zM7 3h2v1H7zM7 4h3v1H7zM0 5h11v1H0zM0 6h11v1H0zM7 7h3v1H7zM7 8h2v1H7zM7 9h1v1H7z",
  retry: "M3 1h5v1H3zM9 1h1v1H9zM2 2h2v1H2zM7 2h4v1H7zM1 3h2v1H1zM8 3h3v1H8zM1 4h1v1H1zM7 4h4v1H7zM1 5h1v1H1zM1 6h1v1H1zM1 7h1v1H1zM9 7h1v1H9zM1 8h2v1H1zM8 8h2v1H8zM2 9h2v1H2zM7 9h2v1H7zM3 10h5v1H3z",
  expand: "M2 3h1v1H2zM9 3h1v1H9zM1 4h2v1H1zM9 4h2v1H9zM0 5h12v1H0zM0 6h12v1H0zM1 7h2v1H1zM9 7h2v1H9zM2 8h1v1H2zM9 8h1v1H9z",
  collapse: "M2 3h1v1H2zM9 3h1v1H9zM2 4h2v1H2zM8 4h2v1H8zM0 5h5v1H0zM7 5h5v1H7zM0 6h5v1H0zM7 6h5v1H7zM2 7h2v1H2zM8 7h2v1H8zM2 8h1v1H2zM9 8h1v1H9z",
};

export type PixelIconName = keyof typeof PATHS;

export function PixelIcon({ name }: { name: PixelIconName }) {
  return (
    <svg className="pixel-icon" viewBox="0 0 12 12" shapeRendering="crispEdges" aria-hidden="true">
      <path d={PATHS[name]} fill="currentColor" />
    </svg>
  );
}
