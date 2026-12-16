import { Input } from "hamasakis-ui/form";
import { useEffect, useRef, useState } from "react";
import { useAgents } from "../features/agents/api/agents";
import type { Agent } from "../features/agents/types/agent";
import { usePlaybooks, useRunPlaybook } from "../features/board/api/work-items";
import {
  OPEN_PALETTE_EVENT,
  type PaletteCommand,
  matchCommands,
  agentCommands,
  playbookCommands,
} from "../features/board/utils/palette";

interface Page {
  id: string;
  label: string;
}

interface CommandPaletteProps {
  /** Without a project there is nothing to run commands on. */
  projectId: string | undefined;
  teamId: string | undefined;
  /** The CEO works on every project, so it is not in the team. */
  ceo: Agent | null | undefined;
  pages: Page[];
  onGo: (pageId: string) => void;
  onTalkTo: (agentId: string) => void;
}

/** Ctrl+K (or Cmd+K) anywhere in the app: go to a screen, or run a playbook on the open project. */
export function CommandPalette(props: CommandPaletteProps) {
  const [isOpen, setIsOpen] = useState(false);
  useEffect(() => {
    const toggle = (event: KeyboardEvent) => {
      if (!(event.ctrlKey || event.metaKey) || event.key.toLowerCase() !== "k") return;
      event.preventDefault();
      setIsOpen((open) => !open);
    };
    const open = () => setIsOpen(true);
    window.addEventListener("keydown", toggle);
    window.addEventListener(OPEN_PALETTE_EVENT, open);
    return () => {
      window.removeEventListener("keydown", toggle);
      window.removeEventListener(OPEN_PALETTE_EVENT, open);
    };
  }, []);
  if (!isOpen) return null;
  const onClose = () => setIsOpen(false);
  if (!props.projectId || !props.teamId) return <NoProject onClose={onClose} />;
  return <Palette {...props} projectId={props.projectId} teamId={props.teamId} onClose={onClose} />;
}

function NoProject({ onClose }: { onClose: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);
  return (
    <dialog ref={dialog} className="window command-palette" aria-label="Comandos" onClose={onClose}>
      <p className="palette-chosen">Abra ou crie um projeto para usar os comandos.</p>
    </dialog>
  );
}

interface PaletteProps extends CommandPaletteProps {
  projectId: string;
  teamId: string;
  onClose: () => void;
}

function Palette({ projectId, teamId, ceo, pages, onGo, onTalkTo, onClose }: PaletteProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const playbooks = usePlaybooks();
  const team = useAgents(teamId);
  const run = useRunPlaybook(projectId);
  const [query, setQuery] = useState("");
  const [selected, setSelected] = useState(0);
  const [chosen, setChosen] = useState<Extract<PaletteCommand, { kind: "playbook" }> | null>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);
  const commands: PaletteCommand[] = [
    ...pages.map(({ id, label }): PaletteCommand => ({ kind: "page", id, title: `Ir para ${label}`, hint: "Tela" })),
    ...agentCommands([...(ceo ? [ceo] : []), ...(team.data ?? [])]),
    ...playbookCommands(playbooks.data ?? []),
  ];
  const matches = matchCommands(commands, query);

  const choose = (command: PaletteCommand) => {
    if (command.kind !== "playbook") {
      if (command.kind === "page") onGo(command.id);
      else onTalkTo(command.id);
      return onClose();
    }
    setChosen(command);
    setQuery("");
  };

  const start = (subject: string) => {
    if (!chosen || !subject.trim() || run.isPending) return;
    run.mutate(
      { playbookId: chosen.playbook.id, subject },
      {
        onSuccess: () => {
          onClose();
          onGo("board");
        },
      },
    );
  };

  const onKeyDown = (event: React.KeyboardEvent) => {
    if (event.key === "Backspace" && chosen && query === "") return setChosen(null);
    if (chosen || matches.length === 0) return;
    if (event.key === "ArrowDown") {
      event.preventDefault();
      setSelected((selected + 1) % matches.length);
    }
    if (event.key === "ArrowUp") {
      event.preventDefault();
      setSelected((selected - 1 + matches.length) % matches.length);
    }
  };

  return (
    <dialog ref={dialog} className="window command-palette" aria-label="Comandos" onClose={onClose}>
      <form
        onKeyDown={onKeyDown}
        onSubmit={(event) => {
          event.preventDefault();
          if (chosen) return start(query);
          const first = matches[selected];
          if (first) choose(first);
        }}
      >
        {chosen && (
          <p className="palette-chosen">
            <strong>{chosen.id}</strong> <small>{chosen.title} · Backspace volta</small>
          </p>
        )}
        <Input
          autoFocus
          aria-label={chosen ? `Sobre o quê é ${chosen.id}?` : "Buscar comando"}
          placeholder={chosen ? `${chosen.id}: sobre o quê?` : "Ir para uma tela, falar com um agente ou rodar um playbook (/bugfix…)"}
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
            setSelected(0);
          }}
        />
        {!chosen && (
          <ul role="listbox" aria-label="Comandos">
            {matches.map((command, index) => (
              <li key={command.id}>
                <button
                  type="button"
                  role="option"
                  aria-selected={index === selected}
                  onClick={() => choose(command)}
                >
                  <strong>{command.kind === "playbook" ? command.id : "→"}</strong>
                  <span>
                    {command.title} <small>· {command.hint}</small>
                  </span>
                </button>
              </li>
            ))}
            {matches.length === 0 && (
              <li>
                <small>Nada com “{query}”.</small>
              </li>
            )}
          </ul>
        )}
        {run.error && <p className="error">{run.error.message}</p>}
      </form>
    </dialog>
  );
}
