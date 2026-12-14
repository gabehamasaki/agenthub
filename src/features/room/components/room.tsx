import { useEffect, useEffectEvent, useMemo, useRef, useState } from "react";
import { type Sprites, useSprites } from "../api/sprites";
import type { RoomMember } from "../types/room-member";
import { type Actor, destinationOf, seatActor, stepActor } from "../utils/actor";
import { CHARACTER, drawBackground, drawScene, feetAt, getContext, poseCharacter, roomSize } from "../utils/draw-room";
import { planRoom, type RoomPlan, type Tile } from "../utils/room-plan";

interface RoomProps {
  members: RoomMember[];
  selectedId: string | null;
  onSelect: (memberId: string) => void;
}

/**
 * Smooth walking. Only frames where something changed are drawn, so the cost comes while someone
 * walks: without a video card, four walking agents take about 35% of a processor core at this
 * rate, 20% at 12 frames a second and 70% at 60.
 */
const FRAME_SECONDS = 1 / 30;
/** After a pause, such as a hidden window, nobody jumps ahead. */
const LONGEST_STEP_SECONDS = 0.2;
/** The art is drawn small. Below twice its size, names and gestures are hard to make out. */
const SMALLEST_ZOOM = 2;

export function Room(props: RoomProps) {
  const sprites = useSprites();
  if (sprites.error) {
    return (
      <p className="error" role="alert">
        Não consegui carregar os desenhos da sala. Use o organograma enquanto isso.
      </p>
    );
  }
  if (!sprites.data) return null;
  // A room with another number of desks is another room: everyone starts again at their own.
  return <Office key={props.members.length} {...props} sprites={sprites.data} />;
}

function Office({ members, selectedId, onSelect, sprites }: RoomProps & { sprites: Sprites }) {
  const memberCount = members.length;
  const plan = useMemo(() => planRoom(memberCount), [memberCount]);
  const size = roomSize(plan);
  const viewport = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const buttons = useRef(new Map<string, HTMLButtonElement>());
  const shownId = useRef<string | null>(null);
  const zoom = useZoom(viewport, size);

  /** Whoever is selected is brought into view, and followed while walking. */
  function follow(member: RoomMember, actor: Actor, feet: Tile) {
    if (member.id !== selectedId || !viewport.current) return;
    if (member.id === shownId.current && actor.motion !== "walk") return;
    shownId.current = member.id;
    if (!canvas.current) return;
    const { clientWidth, clientHeight } = viewport.current;
    const { offsetLeft, offsetTop } = canvas.current;
    const x = offsetLeft + feet.x * zoom;
    const y = offsetTop + (feet.y - CHARACTER.height / 2) * zoom;
    viewport.current.scrollTo(x - clientWidth / 2, y - clientHeight / 2);
  }

  useScene(canvas, sprites, plan, members, (actors) => {
    if (!selectedId) shownId.current = null;
    actors.forEach((actor, index) => {
      const button = buttons.current.get(members[index].id);
      if (!button) return;
      const feet = feetAt(plan, actor.position);
      follow(members[index], actor, feet);
      button.style.transform = `translate(${feet.x * zoom}px, ${feet.y * zoom}px) translate(-50%, -100%)`;
    });
  });

  return (
    <div className="room" ref={viewport}>
      <div className="room-floor" style={{ width: size.width * zoom, height: size.height * zoom }}>
        <canvas ref={canvas} width={size.width} height={size.height} />
        {members.map((member) => (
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
            onClick={() => onSelect(member.id)}
          >
            <span className="labels">
              {member.isWorking && (
                <span className="balloon" data-asking={member.isAsking}>
                  {member.isAsking && <strong>!</strong>}
                  <span>{member.status}</span>
                </span>
              )}
              <span className="plate">
                <span>{member.name}</span>
                {member.badge}
              </span>
            </span>
          </button>
        ))}
      </div>
    </div>
  );
}

/** The largest whole number that shows the entire room, so that the pixels stay square. */
function useZoom(viewport: React.RefObject<HTMLDivElement | null>, size: { width: number; height: number }) {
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
function useScene(
  canvas: React.RefObject<HTMLCanvasElement | null>,
  sprites: Sprites,
  plan: RoomPlan,
  members: RoomMember[],
  onMoved: (actors: Actor[]) => void,
) {
  const step = useEffectEvent((actors: Actor[], seconds: number) =>
    actors.forEach((actor, index) => {
      const { isWorking, isAsking } = members[index];
      const taken = actors.filter((other) => other !== actor).map(destinationOf);
      const surroundings = { plan, seat: plan.seats[index], taken, random: Math.random };
      const moved = stepActor(actor, isWorking, seconds, surroundings);
      // Waiting for an answer, the hands leave the keyboard.
      actors[index] = isAsking && moved.motion === "work" ? { ...moved, motion: "idle" } : moved;
    }),
  );
  const pose = useEffectEvent((actors: Actor[], time: number) => {
    onMoved(actors);
    return actors.map((actor, index) =>
      poseCharacter(plan, members[index].outfit, actor, time, index),
    );
  });

  useEffect(() => {
    if (!canvas.current) return;
    const context = getContext(canvas.current);
    const background = drawBackground(plan, sprites);
    const actors = plan.seats.map((seat) => seatActor(seat, Math.random));
    // Time stands still for whoever asked the system for less motion: everyone stays at the desk.
    const pace = matchMedia("(prefers-reduced-motion: reduce)").matches ? 0 : 1;
    let last = performance.now();
    let lastPicture = "";
    let request = requestAnimationFrame(function draw(now) {
      request = requestAnimationFrame(draw);
      const elapsed = (now - last) / 1000;
      // A little less than a frame, because the screen never refreshes at the exact moment.
      if (elapsed < FRAME_SECONDS * 0.9) return;
      last = now;
      step(actors, Math.min(elapsed, LONGEST_STEP_SECONDS) * pace);
      const characters = pose(actors, (now / 1000) * pace);
      const picture = JSON.stringify(characters);
      if (picture === lastPicture) return;
      lastPicture = picture;
      drawScene(context, background, plan, sprites, characters);
    });
    return () => cancelAnimationFrame(request);
  }, [canvas, plan, sprites]);
}
