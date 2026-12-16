import { useEffect, useRef, useState } from "react";
import { usePlaybooks, useRunPlaybook } from "../features/board/api/work-items";
import type { Playbook } from "../features/board/types/work-item";
import { matchPlaybooks } from "../features/board/utils/palette";

interface CommandPaletteProps {
  projectId: string;
  onRan: () => void;
}

/** Ctrl+K (or Cmd+K) opens it: pick a playbook, say what it is about, and its cards are created. */
export function CommandPalette({ projectId, onRan }: CommandPaletteProps) {
  const [isOpen, setIsOpen] = useState(false);
  useEffect(() => {
    const toggle = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "k") return;
      event.preventDefault();
      setIsOpen((open) => !open);
    };
    window.addEventListener("keydown", toggle);
    return () => window.removeEventListener("keydown", toggle);
  }, []);
  if (!isOpen) return null;
  return <Palette projectId={projectId} onClose={() => setIsOpen(false)} onRan={onRan} />;
}

interface PaletteProps extends CommandPaletteProps {
  onClose: () => void;
}

function Palette({ projectId, onClose, onRan }: PaletteProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const playbooks = usePlaybooks();
  const run = useRunPlaybook(projectId);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const [chosen, setChosen] = useState<Playbook | null>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);
  const matches = matchPlaybooks(playbooks.data ?? [], query);

  const start = (subject: string) => {
    if (!chosen) return;
    run.mutate(
      { playbookId: chosen.id, subject },
      {
        onSuccess: () => {
          onClose();
          onRan();
        },
      },
    );
  };

  const onKeyDown = (event: React.KeyboardEvent) => {
    if (chosen || matches.length === 0) return;
    if (event.key === "ArrowDown") setSelected((selected + 1) % matches.length);
    if (event.key === "ArrowUp") setSelected((selected - 1 + matches.length) % matches.length);
  };

  return (
    <dialog ref={dialog} className="window command-palette" aria-label="Comandos" onClose={onClose}>
      <form
        onKeyDown={onKeyDown}
        onSubmit={(event) => {
          event.preventDefault();
          if (chosen) return start(query);
          const first = matches[selected];
          if (!first) return;
          setChosen(first);
          setQuery("");
        }}
      >
        <input
          autoFocus
          aria-label={chosen ? `Sobre o quê é /${chosen.id}?` : "Buscar comando"}
          placeholder={chosen ? `/${chosen.id}: sobre o quê?` : "Playbooks: /bugfix, /refactor…"}
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setSelected(0);
          }}
        />
        {!chosen && (
          <ul role="listbox" aria-label="Playbooks">
            {matches.map((playbook, index) => (
              <li key={playbook.id}>
                <button
                  type="button"
                  role="option"
                  aria-selected={index === selected}
                  onClick={() => {
                    setChosen(playbook);
                    setQuery("");
                  }}
                >
                  <strong>/{playbook.id}</strong>
                  <span>
                    {playbook.title} <small>· {playbook.steps} cards</small>
                  </span>
                </button>
              </li>
            ))}
            {matches.length === 0 && <li><small>Nenhum playbook com “{query}”.</small></li>}
          </ul>
        )}
        {run.error && <p className="error">{run.error.message}</p>}
      </form>
    </dialog>
  );
}
