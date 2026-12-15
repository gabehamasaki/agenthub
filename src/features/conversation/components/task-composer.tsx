import { type ComponentType, type KeyboardEvent, useId, useLayoutEffect, useRef, useState } from "react";
import { PixelIcon } from "../../../components/pixel-icon";
import { useAssignTask, useProjectFiles } from "../api/conversation";
import { completeMention, findMention, type Mention } from "../utils/mention";

export interface Skill {
  name: string;
  description: string;
}

interface Suggestion {
  value: string;
  detail?: string;
}

interface TaskComposerProps {
  projectId: string;
  agentId: string;
  agentName: string;
  skills: Skill[];
  /** A control that puts spoken words at the caret. */
  Dictation?: ComponentType<{ onText: (text: string) => void }>;
  onAssigned: () => void;
}

export function TaskComposer({
  projectId,
  agentId,
  agentName,
  skills,
  Dictation,
  onAssigned,
}: TaskComposerProps) {
  const assignTask = useAssignTask(projectId, agentId);
  const [description, setDescription] = useState("");
  const [caret, setCaret] = useState(0);
  const [highlighted, setHighlighted] = useState(0);
  /** Where the user closed the list, so that it stays closed for that word. */
  const [dismissedAt, setDismissedAt] = useState<number | null>(null);
  const [hasFocus, setHasFocus] = useState(false);
  const textarea = useRef<HTMLTextAreaElement>(null);
  const nextCaret = useRef<number | null>(null);
  const menuId = useId();

  const found = findMention(description, caret);
  const mention = hasFocus && found && found.start !== dismissedAt ? found : null;
  const files = useProjectFiles(projectId, mention?.trigger === "@" ? mention.query : null);
  const suggestions = suggest(mention, skills, files.data);
  const isOpen = mention !== null;
  const active = Math.min(highlighted, Math.max(suggestions.length - 1, 0));

  useLayoutEffect(() => {
    if (nextCaret.current === null || !textarea.current) return;
    textarea.current.setSelectionRange(nextCaret.current, nextCaret.current);
    nextCaret.current = null;
  }, [description]);

  function write(text: string, at: number) {
    setDescription(text);
    setCaret(at);
    setHighlighted(0);
    if (dismissedAt !== null && findMention(text, at)?.start !== dismissedAt) setDismissedAt(null);
  }

  function choose(open: Mention, { value }: Suggestion) {
    const completed = completeMention(description, open, value);
    nextCaret.current = completed.caret;
    write(completed.text, completed.caret);
  }

  function insert(spoken: string) {
    const before = description.slice(0, caret);
    const after = description.slice(caret);
    const gap = before === "" || /\s$/.test(before) ? "" : " ";
    const text = `${before}${gap}${spoken}${after === "" || /^\s/.test(after) ? "" : " "}`;
    const at = before.length + gap.length + spoken.length;
    nextCaret.current = at;
    write(`${text}${after}`, at);
    textarea.current?.focus();
  }

  function submit() {
    if (assignTask.isPending) return;
    assignTask.mutate(description, {
      onSuccess: () => {
        write("", 0);
        onAssigned();
      },
    });
  }

  function onKeyDown(event: KeyboardEvent<HTMLTextAreaElement>) {
    if (event.nativeEvent.isComposing) return;
    if (mention && handleMenuKey(event, mention)) return;
    if (event.key !== "Enter" || event.shiftKey) return;
    event.preventDefault();
    submit();
  }

  /** Returns whether the key was for the list. */
  function handleMenuKey(event: KeyboardEvent, open: Mention): boolean {
    if (event.key === "Escape") {
      event.preventDefault();
      setDismissedAt(open.start);
      return true;
    }
    if (suggestions.length === 0) return false;
    const moves: Record<string, number> = { ArrowDown: 1, ArrowUp: -1 };
    if (event.key in moves) {
      event.preventDefault();
      setHighlighted((active + moves[event.key] + suggestions.length) % suggestions.length);
      return true;
    }
    if (event.key === "Enter" || event.key === "Tab") {
      event.preventDefault();
      choose(open, suggestions[active]);
      return true;
    }
    return false;
  }

  return (
    <form
      className="composer"
      onSubmit={(event) => {
        event.preventDefault();
        submit();
      }}
    >
      {mention && (
        <ul id={menuId} className="mention-menu" role="listbox" aria-label={LIST_LABELS[mention.trigger]}>
          {suggestions.map((suggestion, index) => (
            <li
              key={suggestion.value}
              id={`${menuId}-${index}`}
              role="option"
              aria-selected={index === active}
              onMouseDown={(event) => {
                event.preventDefault();
                choose(mention, suggestion);
              }}
            >
              <strong>
                {mention.trigger}
                {suggestion.value}
              </strong>
              {suggestion.detail && <small>{suggestion.detail}</small>}
            </li>
          ))}
          {suggestions.length === 0 && (
            <li className="empty" aria-disabled="true">
              {describeEmpty(mention, skills.length, files.isFetching)}
            </li>
          )}
        </ul>
      )}
      {assignTask.error && (
        <p className="error" role="alert">
          {assignTask.error.message}
        </p>
      )}
      {files.error && isOpen && <p className="error">{files.error.message}</p>}
      <textarea
        ref={textarea}
        rows={2}
        aria-label={`Tarefa para ${agentName}`}
        placeholder={`O que ${agentName} deve fazer? Use / para skills e @ para arquivos.`}
        aria-autocomplete="list"
        aria-expanded={isOpen}
        aria-controls={isOpen ? menuId : undefined}
        aria-activedescendant={isOpen && suggestions.length > 0 ? `${menuId}-${active}` : undefined}
        value={description}
        onChange={(event) => write(event.target.value, event.target.selectionStart)}
        onSelect={(event) => setCaret(event.currentTarget.selectionStart)}
        onFocus={() => setHasFocus(true)}
        onBlur={() => setHasFocus(false)}
        onKeyDown={onKeyDown}
      />
      {Dictation && <Dictation onText={insert} />}
      <button
        type="submit"
        className="button primary"
        aria-label="Enviar"
        title="Enviar (Enter)"
        disabled={assignTask.isPending}
      >
        <PixelIcon name="send" />
      </button>
    </form>
  );
}

const LIST_LABELS = { "/": "Skills", "@": "Arquivos do projeto" };

function suggest(mention: Mention | null, skills: Skill[], files: string[] = []): Suggestion[] {
  if (mention?.trigger === "@") return files.map((value) => ({ value }));
  if (mention?.trigger !== "/") return [];
  const query = mention.query.toLowerCase();
  return skills
    .filter(({ name }) => name.includes(query))
    .map(({ name, description }) => ({ value: name, detail: description }));
}

function describeEmpty(mention: Mention, skillCount: number, isSearching: boolean): string {
  if (mention.trigger === "@") {
    if (isSearching) return "Procurando…";
    return mention.query ? `Nenhum arquivo com “${mention.query}”.` : "A pasta do projeto está vazia.";
  }
  if (skillCount === 0) return "Nenhuma skill disponível.";
  return `Nenhuma skill com “${mention.query}”. Edite as skills na tela Prompts.`;
}
