import { useRef } from "react";
import { useWhiteboard } from "../hooks/use-whiteboard";
import { ZoomControls } from "./zoom-controls";

/** Anything laid out on a board without edges: drag to move, Ctrl and the wheel to zoom. */
export function Whiteboard({ label, children }: { label: string; children: React.ReactNode }) {
  const viewport = useRef<HTMLDivElement>(null);
  const content = useRef<HTMLDivElement>(null);
  const board = useWhiteboard({ viewport, content, scalesContent: true });

  return (
    <div className="whiteboard-view">
      <ZoomControls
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
