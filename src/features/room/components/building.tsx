import { listen } from "@tauri-apps/api/event";
import { useEffect, useEffectEvent, useRef, useState } from "react";
import { showContextMenu } from "../../../lib/context-menu";
import { type Sprites, useSprites } from "../api/sprites";
import type { RoomMember, TeamArea } from "../types/room-member";
import { Balloon } from "./balloon";
import { ZoomControls } from "./zoom-controls";
import { type Actor, seatActor, stepActor } from "../utils/actor";
import {
  type Area,
  areaOf,
  CHARACTER,
  type Character,
  drawBackground,
  drawScene,
  feetAt,
  getContext,
  layFurniture,
  overlap,
  poseCharacter,
  roomSize,
} from "../utils/draw-room";
import { type BuildingPlan, planBuilding, type Tile } from "../utils/building-plan";

interface BuildingProps {
  ceo: RoomMember;
  areas: TeamArea[];
  /** The area on screen. */
  areaId: string | null;
  onAreaChange: (areaId: string) => void;
  selectedId: string | null;
  /** `areaId` is `null` for the CEO, who belongs to no team. */
  onSelect: (memberId: string, areaId: string | null) => void;
}

/**
 * Smooth walking. Only who changed is drawn again, so the cost comes while someone walks: without
 * a video card, four walking agents took about 35% of a processor core at this rate in a small
 * room, 20% at 12 frames a second and 70% at 60.
 */
const FRAME_SECONDS = 1 / 30;
/** Walking is what costs, so in a large company only some stroll at the same time. */
const MOST_STROLLING = 4;
/** After a pause, such as a hidden window, nobody jumps ahead. */
const LONGEST_STEP_SECONDS = 0.2;
/** The art is drawn small. Below twice its size, names and gestures are hard to make out. */
const SMALLEST_ZOOM = 2;
/** Whoever zooms out on purpose may see the whole company, even if the art gets tiny. */
const LOWEST_CHOSEN_ZOOM = 1;
const HIGHEST_CHOSEN_ZOOM = 6;
/** A pinch or a wheel with Ctrl sends many small turns: this much of them is one step. */
const WHEEL_PER_STEP = 50;
/** Less than this and a press is a click on a character, not the start of a drag. */
const DRAG_THRESHOLD = 4;

/** The whole company in one place: a team in each area, and the rooms that everyone shares. */
export function Building(props: BuildingProps) {
  const sprites = useSprites();
  if (sprites.error) {
    return (
      <p className="error" role="alert">
        Não consegui carregar os desenhos do prédio. Use o organograma enquanto isso.
      </p>
    );
  }
  if (!sprites.data) return null;
  // With other desks it is another building: everyone starts again at their own.
  const desks = props.areas.map(({ directors, staff }) => `${directors.length}+${staff.length}`);
  return <Floor key={desks.join()} {...props} sprites={sprites.data} />;
}

interface FloorProps extends BuildingProps {
  sprites: Sprites;
}

function Floor({ ceo, areas, areaId, onAreaChange, selectedId, onSelect, sprites }: FloorProps) {
  // Where everyone sits never changes while this component lives: see its key.
  const [plan] = useState(() =>
    planBuilding(areas.map(({ directors, staff }) => ({ directors: directors.length, staff: staff.length }))),
  );
  // In the order of the seats of the plan.
  const seated = [
    { member: ceo, areaId: null },
    ...areas.flatMap(({ id, directors, staff }) =>
      [...directors, ...staff].map((member) => ({ member, areaId: id })),
    ),
  ];
  const members = seated.map(({ member }) => member);
  const size = roomSize(plan);
  const viewport = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const floor = useRef<HTMLDivElement>(null);
  const buttons = useRef(new Map<string, HTMLButtonElement>());
  const shownId = useRef<string | null>(null);
  const fit = useFittingZoom(viewport, size);
  const [chosen, setChosen] = useState<number | null>(null);
  const zoom = chosen ?? fit;
  const highest = Math.max(HIGHEST_CHOSEN_ZOOM, fit);
  /** The spot of the room that stays under the same place of the screen while the zoom changes. */
  const anchor = useRef<{ x: number; y: number; atX: number; atY: number } | null>(null);
  const drag = useRef<{ x: number; y: number; left: number; top: number; isActive: boolean } | null>(null);
  const wheeled = useRef(0);

  /** `next` is `null` for the zoom that fits the room. `at` is where on the viewport to zoom. */
  function zoomTo(next: number | null, at?: { x: number; y: number }) {
    const view = viewport.current;
    const ground = floor.current;
    const target = next === null ? null : Math.min(highest, Math.max(LOWEST_CHOSEN_ZOOM, next));
    const nextZoom = target ?? fit;
    setChosen(target);
    if (!view || !ground || nextZoom === zoom) return;
    const atX = at?.x ?? view.clientWidth / 2;
    const atY = at?.y ?? view.clientHeight / 2;
    anchor.current = {
      x: (view.scrollLeft + atX - ground.offsetLeft) / zoom,
      y: (view.scrollTop + atY - ground.offsetTop) / zoom,
      atX,
      atY,
    };
  }

  const zoomByWheel = useEffectEvent((event: WheelEvent) => {
    if (!event.ctrlKey || !viewport.current) return;
    event.preventDefault();
    wheeled.current += event.deltaY;
    if (Math.abs(wheeled.current) < WHEEL_PER_STEP) return;
    const box = viewport.current.getBoundingClientRect();
    zoomTo(zoom + (wheeled.current < 0 ? 1 : -1), { x: event.clientX - box.left, y: event.clientY - box.top });
    wheeled.current = 0;
  });
  const zoomByKey = useEffectEvent((event: KeyboardEvent) => {
    if (!event.ctrlKey && !event.metaKey) return;
    const { target } = event;
    if (target instanceof HTMLElement && target.closest("input, textarea, select, [contenteditable]")) return;
    const steps: Record<string, () => void> = {
      "0": () => zoomTo(null),
      "=": () => zoomTo(zoom + 1),
      "+": () => zoomTo(zoom + 1),
      "-": () => zoomTo(zoom - 1),
    };
    const step = steps[event.key];
    if (!step) return;
    event.preventDefault();
    step();
  });
  useEffect(() => {
    const view = viewport.current;
    if (!view) return;
    // React listens to the wheel without the right to cancel it, and the page would zoom too.
    view.addEventListener("wheel", zoomByWheel, { passive: false });
    window.addEventListener("keydown", zoomByKey);
    return () => {
      view.removeEventListener("wheel", zoomByWheel);
      window.removeEventListener("keydown", zoomByKey);
    };
  }, []);

  function startDrag(event: React.PointerEvent<HTMLDivElement>) {
    // Touch already scrolls by itself.
    if (event.button !== 0 || event.pointerType === "touch") return;
    const { scrollLeft, scrollTop } = event.currentTarget;
    drag.current = { x: event.clientX, y: event.clientY, left: scrollLeft, top: scrollTop, isActive: false };
  }

  function moveDrag(event: React.PointerEvent<HTMLDivElement>) {
    const started = drag.current;
    if (!started) return;
    const dx = event.clientX - started.x;
    const dy = event.clientY - started.y;
    if (!started.isActive && Math.hypot(dx, dy) < DRAG_THRESHOLD) return;
    if (!started.isActive) {
      started.isActive = true;
      // From now on the gesture belongs to the room, so it does not end as a click on a character.
      event.currentTarget.setPointerCapture(event.pointerId);
      event.currentTarget.dataset.dragging = "true";
    }
    event.currentTarget.scrollTo(started.left - dx, started.top - dy);
  }

  function endDrag(event: React.PointerEvent<HTMLDivElement>) {
    if (drag.current?.isActive) delete event.currentTarget.dataset.dragging;
    drag.current = null;
  }

  /** Whoever is selected is brought into view, and followed while walking. */
  function follow(member: RoomMember, actor: Actor, feet: Tile) {
    if (member.id !== selectedId || !viewport.current || drag.current?.isActive) return;
    if (member.id === shownId.current && actor.motion !== "walk") return;
    shownId.current = member.id;
    if (!floor.current) return;
    const { clientWidth, clientHeight } = viewport.current;
    const { offsetLeft, offsetTop } = floor.current;
    const x = offsetLeft + feet.x * zoom;
    const y = offsetTop + (feet.y - CHARACTER.height / 2) * zoom;
    viewport.current.scrollTo(x - clientWidth / 2, y - clientHeight / 2);
  }

  const areaIndex = areas.findIndex(({ id }) => id === areaId);
  const isFollowing = selectedId !== null;
  useEffect(() => {
    if (!viewport.current || !floor.current) return;
    if (anchor.current) {
      const { x, y, atX, atY } = anchor.current;
      anchor.current = null;
      viewport.current.scrollTo(
        floor.current.offsetLeft + x * zoom - atX,
        floor.current.offsetTop + y * zoom - atY,
      );
      return;
    }
    const area = plan.areas[areaIndex];
    if (!area || isFollowing) return;
    const middle = feetAt(plan, { x: area.x + (area.width - 1) / 2, y: area.y + (area.depth - 1) / 2 });
    const { clientWidth, clientHeight } = viewport.current;
    const { offsetLeft, offsetTop } = floor.current;
    viewport.current.scrollTo(
      offsetLeft + middle.x * zoom - clientWidth / 2,
      offsetTop + middle.y * zoom - clientHeight / 2,
    );
  }, [plan, areaIndex, isFollowing, zoom]);

  useScene({ canvas, viewport, floor }, sprites, plan, zoom, members, (actors, isInSight) => {
    if (!selectedId) shownId.current = null;
    actors.forEach((actor, index) => {
      const button = buttons.current.get(members[index].id);
      if (!button) return;
      const feet = feetAt(plan, actor.position);
      follow(members[index], actor, feet);
      if (!isInSight(index)) return;
      const place = `translate(${feet.x * zoom}px, ${feet.y * zoom}px) translate(-50%, -100%)`;
      // Moving a button costs, even to where it already is.
      if (button.style.transform !== place) button.style.transform = place;
    });
  });

  return (
    <div className="room-view">
      <canvas ref={canvas} className="room-canvas" />
      <ZoomControls
        zoom={zoom}
        isFitted={chosen === null}
        canZoomIn={zoom < highest}
        canZoomOut={zoom > LOWEST_CHOSEN_ZOOM}
        onZoomIn={() => zoomTo(zoom + 1)}
        onZoomOut={() => zoomTo(zoom - 1)}
        onFit={() => zoomTo(null)}
      />
      <div
        className="room"
        ref={viewport}
        onPointerDown={startDrag}
        onPointerMove={moveDrag}
        onPointerUp={endDrag}
        onPointerCancel={endDrag}
      >
      <div className="room-floor" ref={floor} style={{ width: size.width * zoom, height: size.height * zoom }}>
        {areas.map(({ id, sign }, index) => {
          const { x, y, width, depth } = plan.areas[index];
          const spot = feetAt(plan, { x: x + (width - 1) / 2, y: y + depth });
          return (
            <button
              key={id}
              type="button"
              className="area-sign"
              aria-pressed={id === areaId}
              title={sign}
              style={{ left: spot.x * zoom, top: spot.y * zoom }}
              onClick={() => onAreaChange(id)}
            >
              {sign}
            </button>
          );
        })}
        {seated.map(({ member, areaId: home }) => (
          <button
            key={member.id}
            ref={(button) => {
              if (button) buttons.current.set(member.id, button);
              return () => {
                buttons.current.delete(member.id);
              };
            }}
            type="button"
            className="character"
            data-raised={member.isAsking || member.id === selectedId}
            style={{ width: (CHARACTER.width - 14) * zoom, height: (CHARACTER.feet - 8) * zoom }}
            data-provider={member.provider}
            aria-pressed={member.id === selectedId}
            aria-label={`${member.name}, ${member.roleTitle}: ${member.status}`}
            title={`${member.roleTitle}: ${member.status}`}
            onClick={() => onSelect(member.id, home)}
            onContextMenu={(event) =>
              showContextMenu(event, [{ label: `Abrir conversa com ${member.name}`, onSelect: () => onSelect(member.id, home) }])
            }
          >
            <span className="labels">
              {(member.isWorking || member.isResting) && <Balloon mood={member.mood} status={member.status} />}
              <span className="plate">
                <span>{member.name}</span>
                {member.badge}
              </span>
            </span>
          </button>
        ))}
      </div>
      </div>
    </div>
  );
}

/** The largest whole number that shows the entire room, so that the pixels stay square. */
function useFittingZoom(viewport: React.RefObject<HTMLDivElement | null>, size: { width: number; height: number }) {
  const [zoom, setZoom] = useState(SMALLEST_ZOOM);
  const { width, height } = size;
  useEffect(() => {
    if (!viewport.current) return;
    const observer = new ResizeObserver(([{ contentRect }]) => {
      const fitting = Math.floor(Math.min(contentRect.width / width, contentRect.height / height));
      setZoom(Math.max(SMALLEST_ZOOM, fitting));
    });
    observer.observe(viewport.current);
    return () => observer.disconnect();
  }, [viewport, width, height]);
  return zoom;
}

/** Moves and draws everyone until the room closes. */
interface SceneParts {
  /** Only as large as the viewport: see `frame`. */
  canvas: React.RefObject<HTMLCanvasElement | null>;
  viewport: React.RefObject<HTMLDivElement | null>;
  /** Where the building is in the scrolled viewport. */
  floor: React.RefObject<HTMLDivElement | null>;
}

function useScene(
  { canvas, viewport, floor }: SceneParts,
  sprites: Sprites,
  plan: BuildingPlan,
  zoom: number,
  members: RoomMember[],
  onMoved: (actors: Actor[], isInSight: (index: number) => boolean) => void,
) {
  const step = useEffectEvent((actors: Actor[], seconds: number) =>
    actors.forEach((actor, index) => {
      const { isWorking, isAsking, isResting } = members[index];
      const taken = actors.filter((other) => other !== actor).map(({ spot }) => spot);
      const mayStroll = actors.filter(({ path }) => path.length > 0).length < MOST_STROLLING;
      const surroundings = { plan, seat: plan.seats[index], taken, mayStroll, isResting, random: Math.random };
      const moved = stepActor(actor, isWorking, seconds, surroundings);
      // Waiting for an answer, the hands leave the keyboard.
      actors[index] = isAsking && moved.motion === "work" ? { ...moved, motion: "sit" } : moved;
    }),
  );
  const pose = useEffectEvent((actors: Actor[], time: number, visible: Area, before?: Character[]) => {
    const characters = actors.map((actor, index) =>
      poseCharacter(plan, members[index].outfit, actor, time, index),
    );
    // Whoever has just left is still moved once, out of sight.
    const isInSight = (index: number) =>
      [characters[index], before?.[index]].some((character) => !character || overlap(areaOf(character), visible));
    onMoved(actors, isInSight);
    return characters;
  });

  const [actors] = useState(() => plan.seats.map((seat) => seatActor(seat, Math.random)));

  useEffect(() => {
    const picture = canvas.current;
    const view = viewport.current;
    const ground = floor.current;
    if (!picture || !view || !ground) return;
    const context = getContext(picture);
    const background = drawBackground(plan, sprites);
    const furniture = layFurniture(plan, sprites);
    // Time stands still for whoever asked the system for less motion: everyone stays at the desk.
    const pace = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 1;
    let last = performance.now();
    let drawn: Character[] | undefined;
    let isFramed = false;
    let visible: Area = { left: 0, top: 0, width: 0, height: 0 };

    /**
     * The canvas covers only the viewport, drawn already enlarged. The page would otherwise
     * enlarge and compose the whole building at each frame, too much for a processor alone.
     */
    function frame() {
      if (!picture || !view || !ground) return;
      const ratio = devicePixelRatio;
      const width = Math.round(view.clientWidth * ratio);
      const height = Math.round(view.clientHeight * ratio);
      if (picture.width !== width || picture.height !== height) Object.assign(picture, { width, height });
      context.setTransform(1, 0, 0, 1, 0, 0);
      context.clearRect(0, 0, width, height);
      const viewBox = view.getBoundingClientRect();
      const groundBox = ground.getBoundingClientRect();
      const left = (groundBox.left - viewBox.left) * ratio;
      const top = (groundBox.top - viewBox.top) * ratio;
      context.setTransform(zoom * ratio, 0, 0, zoom * ratio, Math.round(left), Math.round(top));
      context.imageSmoothingEnabled = false;
      const scale = zoom * ratio;
      visible = { left: -left / scale, top: -top / scale, width: width / scale, height: height / scale };
      drawn = undefined;
      isFramed = true;
    }
    const reframe = () => {
      isFramed = false;
    };
    view.addEventListener("scroll", reframe, { passive: true });
    const observer = new ResizeObserver(reframe);
    observer.observe(view);

    let request = 0;
    const draw = (now: number) => {
      request = requestAnimationFrame(draw);
      const elapsed = (now - last) / 1000;
      // A little less than a frame, because the screen never refreshes at the exact moment.
      if (elapsed < FRAME_SECONDS * 0.9 && isFramed) return;
      last = now;
      if (!isFramed) frame();
      step(actors, Math.min(elapsed, LONGEST_STEP_SECONDS) * pace);
      const characters = pose(actors, (now / 1000) * pace, visible, drawn);
      drawScene(context, background, furniture, sprites, characters, visible, drawn);
      drawn = characters;
    };
    // A window hidden in the tray may not stop the page's frames, so nothing is drawn meanwhile.
    const setShown = (isShown: boolean) => {
      cancelAnimationFrame(request);
      if (!isShown) return;
      last = performance.now();
      request = requestAnimationFrame(draw);
    };
    const onVisibility = () => setShown(!document.hidden);
    document.addEventListener("visibilitychange", onVisibility);
    const listening = listen<boolean>("window-shown", ({ payload }) => setShown(payload));
    setShown(!document.hidden);
    return () => {
      cancelAnimationFrame(request);
      document.removeEventListener("visibilitychange", onVisibility);
      void listening.then((stopListening) => stopListening());
      view.removeEventListener("scroll", reframe);
      observer.disconnect();
    };
  }, [canvas, viewport, floor, plan, sprites, zoom, actors]);
}
