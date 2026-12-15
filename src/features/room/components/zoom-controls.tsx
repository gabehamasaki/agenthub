interface ZoomControlsProps {
  zoom: number;
  /** The zoom is the one that fits the room, not one the user picked. */
  isFitted: boolean;
  canZoomIn: boolean;
  canZoomOut: boolean;
  onZoomIn: () => void;
  onZoomOut: () => void;
  onFit: () => void;
}

export function ZoomControls({
  zoom,
  isFitted,
  canZoomIn,
  canZoomOut,
  onZoomIn,
  onZoomOut,
  onFit,
}: ZoomControlsProps) {
  return (
    <div className="zoom-controls" role="group" aria-label="Zoom do escritório">
      <button type="button" className="button" aria-label="Afastar (Ctrl -)" title="Afastar (Ctrl -)" disabled={!canZoomOut} onClick={onZoomOut}>
        −
      </button>
      <button type="button" className="button" aria-label="Ajustar à tela (Ctrl 0)" title="Ajustar à tela (Ctrl 0)" disabled={isFitted} onClick={onFit}>
        {zoom}×
      </button>
      <button type="button" className="button" aria-label="Aproximar (Ctrl +)" title="Aproximar (Ctrl +)" disabled={!canZoomIn} onClick={onZoomIn}>
        +
      </button>
    </div>
  );
}
