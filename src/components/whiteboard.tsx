import { useRef } from "react";
import { useWhiteboard } from "../hooks/use-whiteboard";
import { ZoomControls } from "hamasakis-ui/pan-zoom";

/** Anything laid out on a board without edges: drag to move, Ctrl and the wheel to zoom. */
export function Whiteboard({
  label,
  fitZoom,
  children,
}: {
  label: string;
  /** The zoom that shows everything, when it is not just the content made to fit the view. */
  fitZoom?: number;
  children: React.ReactNode;
}) {
  const viewport = useRef<HTMLDivElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const board = useWhiteboard({ viewport, content, scalesContent: true, fitZoom });

  return (
    <div className="whiteboard-view">
      <ZoomControls
        className="zoom-controls"
        label={label}
        zoom={board.zoom}
        isFitted={board.isFitted}
        canZoomIn={board.canZoomIn}
        canZoomOut={board.canZoomOut}
        onZoomIn={board.zoomIn}
        onZoomOut={board.zoomOut}
        onFit={board.showAll}
      />
      <div className="whiteboard" ref={viewport} {...board.bind}>
        <div className="whiteboard-content" ref={content}>
          {children}
        </div>
      </div>
    </div>
  );
}
