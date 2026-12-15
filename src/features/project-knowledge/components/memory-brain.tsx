import { useState } from "react";
import { Whiteboard } from "../../../components/whiteboard";
import { type Memory, memoryKey } from "../api/project-knowledge";
import { BRAIN_HEIGHT, BRAIN_WIDTH, RECENT_DAYS, authorsOf, colorOfAuthor, placesOf, sizeOf, statsOf } from "../utils/brain";

interface MemoryBrainProps {
  memories: Memory[];
  openKey: string | null;
  onOpen: (key: string) => void;
}

/** The notes of the project as points in a cloud that the owner can move around and zoom into. */
export function MemoryBrain({ memories, openKey, onOpen }: MemoryBrainProps) {
  const [now] = useState(() => Date.now());
  const stats = statsOf(memories, now);
  const authors = authorsOf(memories);
  const places = placesOf(memories.map(memoryKey));

  return (
    <div className="brain-panel">
      <div className="brain-stats">
        <span>
          <strong>{stats.total}</strong> notas
        </span>
        <span>
          <strong>{stats.consultedRecently}</strong> consultadas ({RECENT_DAYS} dias)
        </span>
        <span>
          <strong>{stats.neverConsulted}</strong> nunca consultadas
        </span>
      </div>
      <ul className="brain-legend" aria-label="Quem escreveu">
        {authors.map((author) => (
          <li key={author ?? "owner"}>
            <span className="brain-dot" style={{ "--node-size": "12px", "--node-color": colorOfAuthor(author, authors) } as React.CSSProperties} />
            {author ?? "Você"}
          </li>
        ))}
      </ul>
      {stats.neverConsulted > 0 && (
        <p className="brain-alert" role="status">
          {stats.neverConsulted === 1
            ? "1 nota nunca foi consultada por nenhum guaxinim."
            : `${stats.neverConsulted} notas nunca foram consultadas por nenhum guaxinim.`}{" "}
          Veja se ainda valem a pena.
        </p>
      )}
      {memories.length === 0 && (
        <p className="hint">O cérebro está vazio. As notas aparecem aqui assim que alguém guardar uma.</p>
      )}
      <Whiteboard label="Zoom da memória" fitZoom={1}>
        <div className="brain" style={{ width: BRAIN_WIDTH, height: BRAIN_HEIGHT }}>
          {memories.map((memory) => {
            const key = memoryKey(memory);
            const { x, y } = places.get(key) ?? { x: 0, y: 0 };
            const size = sizeOf(memory);
            return (
              <button
                key={key}
                type="button"
                className="brain-node"
                data-unused={memory.recallCount === 0}
                data-personal={memory.ownerId !== null}
                aria-current={key === openKey ? "true" : undefined}
                style={{ left: x, top: y, "--node-color": colorOfAuthor(memory.author, authors), "--node-size": `${size}px` } as React.CSSProperties}
                title={`${memory.owner ? `Individual de ${memory.owner}` : (memory.author ?? "Você")} · consultada ${memory.recallCount} ${memory.recallCount === 1 ? "vez" : "vezes"}`}
                onClick={() => onOpen(key)}
              >
                <span className="brain-dot" />
                <span className="brain-label">{memory.title}</span>
              </button>
            );
          })}
        </div>
      </Whiteboard>
    </div>
  );
}
