import { type RefObject, useEffect, useEffectEvent, useRef, useState } from "react";
import { flushSync } from "react-dom";

export const LOWEST_ZOOM = 0.1;
export const HIGHEST_ZOOM = 20;
/** A button or a key press is this much closer or farther. */
export const ZOOM_STEP = 1.25;
/** A turn of the wheel with Ctrl (or a pinch) is `deltaY` times this, in powers of the number e. */
const WHEEL_ZOOM_SPEED = 0.003;
/** Less than this and a press is a click, not the start of a drag. */
const DRAG_THRESHOLD = 4;
/** The org chart opens at its real size, and only shrinks down to this to show it whole. */
const LOWEST_FITTED_ZOOM = 0.5;
/** Room kept free around the content for the zoom buttons and the team dock. */
const FREE_WIDTH = 64;
const FREE_HEIGHT = 200;

export interface Point {
  x: number;
  y: number;
}

interface WhiteboardOptions {
  viewport: RefObject<HTMLElement | null>;
  content: RefObject<HTMLElement | null>;
  /**
   * `true` when the content is enlarged by a CSS scale. `false` when whoever owns the content
   * draws it already enlarged, and only needs it to be moved.
   */
  scalesContent: boolean;
  /** The zoom that shows everything. Without it, the content is measured to find it. */
  fitZoom?: number;
  /** The point of the content, in its own units, that stays in the middle when it is fitted. */
  focus?: () => Point;
}

/**
 * A board without edges: the content goes anywhere, with no scrollbars, and zooms in and out as
 * far as the user wants. The viewport sends `viewchange` each time the content moves or zooms.
 * It is placed by `transform`, set straight on the element: a drag would be a render per pixel.
 */
export function useWhiteboard({ viewport, content, scalesContent, fitZoom, focus }: WhiteboardOptions) {
  const [measured, setMeasured] = useState(1);
  const fit = fitZoom ?? measured;
  const [chosen, setChosen] = useState<number | null>(null);
  const zoom = chosen ?? fit;
  const current = useRef(zoom);
  const pan = useRef<Point>({ x: 0, y: 0 });
  const drag = useRef<{ x: number; y: number; from: Point; isActive: boolean } | null>(null);
  /** Whoever moved the board by hand does not want it taken back by itself. */
  const isHandled = useRef(false);

  useEffect(() => {
    current.current = zoom;
  }, [zoom]);

  function place(next: Point) {
    pan.current = next;
    const element = content.current;
    if (!element) return;
    const move = `translate(${next.x}px, ${next.y}px)`;
    element.style.setProperty("transform", scalesContent ? `${move} scale(${current.current})` : move);
    viewport.current?.dispatchEvent(new Event("viewchange"));
  }

  /** Where the content goes so that `point` is in the middle of the viewport. */
  function centered(point: Point, atZoom: number): Point {
    const view = viewport.current;
    if (!view) return pan.current;
    return { x: view.clientWidth / 2 - point.x * atZoom, y: view.clientHeight / 2 - point.y * atZoom };
  }

  function middle(): Point {
    if (focus) return focus();
    const element = content.current;
    return { x: (element?.offsetWidth ?? 0) / 2, y: (element?.offsetHeight ?? 0) / 2 };
  }

  /** Puts `point` of the content in the middle of the viewport, at the zoom that is on. */
  function centerOn(point: Point) {
    isHandled.current = false;
    place(centered(point, current.current));
  }

  /** `at` is where on the viewport the zoom happens. It stays under the same spot. */
  function zoomTo(next: number, at?: Point) {
    const view = viewport.current;
    const target = Math.min(HIGHEST_ZOOM, Math.max(LOWEST_ZOOM, next));
    if (!view || target === current.current) return;
    isHandled.current = true;
    const spot = at ?? { x: view.clientWidth / 2, y: view.clientHeight / 2 };
    const ratio = target / current.current;
    pan.current = { x: spot.x - (spot.x - pan.current.x) * ratio, y: spot.y - (spot.y - pan.current.y) * ratio };
    current.current = target;
    // The content is drawn at the new size before it is moved, so that nothing blinks in between.
    flushSync(() => setChosen(target));
    place(pan.current);
  }

  function showAll() {
    isHandled.current = false;
    current.current = fit;
    setChosen(null);
    place(centered(middle(), fit));
  }

  const refit = useEffectEvent(() => {
    const view = viewport.current;
    const element = content.current;
    if (!view || !element) return;
    let next = fitZoom;
    if (next === undefined) {
      const { offsetWidth, offsetHeight } = element;
      const whole = Math.min(
        1,
        (view.clientWidth - FREE_WIDTH) / offsetWidth,
        (view.clientHeight - FREE_HEIGHT) / offsetHeight,
      );
      next = Math.max(LOWEST_FITTED_ZOOM, whole || 1);
      setMeasured(next);
    }
    if (chosen !== null) return;
    current.current = next;
    place(centered(middle(), next));
  });
  useEffect(() => {
    const view = viewport.current;
    const element = content.current;
    if (!view || !element) return;
    const observer = new ResizeObserver(refit);
    observer.observe(view);
    if (fitZoom === undefined) observer.observe(element);
    return () => observer.disconnect();
  }, [viewport, content, fitZoom]);

  const zoomByWheel = useEffectEvent((event: WheelEvent) => {
    const view = viewport.current;
    if (!view || (event.target instanceof Element && event.target.closest("textarea, select"))) return;
    // React listens to the wheel without the right to cancel it, and the page would zoom too.
    event.preventDefault();
    isHandled.current = true;
    if (event.ctrlKey || event.metaKey) {
      const box = view.getBoundingClientRect();
      zoomTo(current.current * Math.exp(-event.deltaY * WHEEL_ZOOM_SPEED), {
        x: event.clientX - box.left,
        y: event.clientY - box.top,
      });
      return;
    }
    place({ x: pan.current.x - event.deltaX, y: pan.current.y - event.deltaY });
  });
  const zoomByKey = useEffectEvent((event: KeyboardEvent) => {
    if (!event.ctrlKey && !event.metaKey) return;
    const { target } = event;
    if (target instanceof HTMLElement && target.closest("input, textarea, select, [contenteditable]")) return;
    const steps: Record<string, () => void> = {
      "0": showAll,
      "=": () => zoomTo(current.current * ZOOM_STEP),
      "+": () => zoomTo(current.current * ZOOM_STEP),
      "-": () => zoomTo(current.current / ZOOM_STEP),
    };
    const step = steps[event.key];
    if (!step) return;
    event.preventDefault();
    step();
  });
  useEffect(() => {
    const view = viewport.current;
    if (!view) return;
    view.addEventListener("wheel", zoomByWheel, { passive: false });
    window.addEventListener("keydown", zoomByKey);
    return () => {
      view.removeEventListener("wheel", zoomByWheel);
      window.removeEventListener("keydown", zoomByKey);
    };
  }, [viewport]);

  const bind = {
    onPointerDown(event: React.PointerEvent<HTMLElement>) {
      if (event.button !== 0) return;
      if (event.target instanceof Element && event.target.closest("input, textarea, select")) return;
      drag.current = { x: event.clientX, y: event.clientY, from: pan.current, isActive: false };
    },
    onPointerMove(event: React.PointerEvent<HTMLElement>) {
      const started = drag.current;
      if (!started) return;
      const dx = event.clientX - started.x;
      const dy = event.clientY - started.y;
      if (!started.isActive && Math.hypot(dx, dy) < DRAG_THRESHOLD) return;
      if (!started.isActive) {
        started.isActive = true;
        isHandled.current = true;
        // From now on the gesture belongs to the board, so it does not end as a click.
        event.currentTarget.setPointerCapture(event.pointerId);
        event.currentTarget.dataset.dragging = "true";
      }
      place({ x: started.from.x + dx, y: started.from.y + dy });
    },
    onPointerUp: endDrag,
    onPointerCancel: endDrag,
  };

  function endDrag(event: React.PointerEvent<HTMLElement>) {
    if (drag.current?.isActive) delete event.currentTarget.dataset.dragging;
    drag.current = null;
  }

  return {
    zoom,
    isFitted: chosen === null,
    canZoomIn: zoom < HIGHEST_ZOOM,
    canZoomOut: zoom > LOWEST_ZOOM,
    zoomIn: () => zoomTo(current.current * ZOOM_STEP),
    zoomOut: () => zoomTo(current.current / ZOOM_STEP),
    showAll,
    centerOn,
    /** Goes back to the middle of the content, at the zoom that is on. */
    recenter: () => centerOn(middle()),
    isDragging: () => drag.current?.isActive === true,
    isHandled: () => isHandled.current,
    bind,
  };
}
