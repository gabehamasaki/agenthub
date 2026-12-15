import { open } from "@tauri-apps/plugin-dialog";
import {
  type ClipboardEvent,
  type ComponentType,
  type KeyboardEvent,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from "react";
import { PixelIcon } from "../../../components/pixel-icon";
import { useAssignTask, useProjectFiles, useSavePastedImage } from "../api/conversation";
import { useImage } from "../api/images";
import { isImagePath } from "../utils/image-paths";
import { addAttachments, baseName, withAttachments } from "../utils/attachments";
import { useDroppedFiles } from "../utils/use-dropped-files";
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
  /** A control that puts spoken words at the caret, showing them as they are heard. */
  Dictation?: ComponentType<{ onText: (text: string) => void; onDraft: (text: string | null) => void }>;
  onAssigned: () => void;
  /** A message taken back from the queue; each new `id` puts its text in the box to edit. */
  restored?: { text: string; id: number } | null;
}

export function TaskComposer({
  projectId,
  agentId,
  agentName,
  skills,
  Dictation,
  onAssigned,
  restored,
}: TaskComposerProps) {
  const assignTask = useAssignTask(projectId, agentId);
  const savePastedImage = useSavePastedImage();
  const [attachments, setAttachments] = useState<string[]>([]);
  const form = useRef<HTMLFormElement>(null);
  const [description, setDescription] = useState("");
  const [caret, setCaret] = useState(0);
  const [highlighted, setHighlighted] = useState(0);
  /** Where the user closed the list, so that it stays closed for that word. */
  const [dismissedAt, setDismissedAt] = useState<number | null>(null);
  const [hasFocus, setHasFocus] = useState(false);
  /** What dictation heard so far; while it is set, the message waits for the final text. */
  const [spokenDraft, setSpokenDraft] = useState<string | null>(null);
  const isDictating = spokenDraft !== null;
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

  const restoredId = useRef(restored?.id);
  useEffect(() => {
    if (!restored || restored.id === restoredId.current) return;
    restoredId.current = restored.id;
    const text = description === "" ? restored.text : `${description}\n${restored.text}`;
    nextCaret.current = text.length;
    write(text, text.length);
    textarea.current?.focus();
    // Only a new message taken back writes; typing must not.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [restored]);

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
    const spliced = insertSpoken(description, caret, spoken);
    nextCaret.current = spliced.caret;
    write(spliced.text, spliced.caret);
    textarea.current?.focus();
  }

  const attach = (paths: string[]) => setAttachments((current) => addAttachments(current, paths));
  useDroppedFiles(form, attach);

  async function chooseFiles() {
    const chosen = await open({ multiple: true, title: "Anexar arquivos" });
    if (chosen) attach(chosen);
  }

  function pasteImages(event: ClipboardEvent<HTMLTextAreaElement>) {
    const images = [...event.clipboardData.files].filter(({ type }) => type.startsWith("image/"));
    if (images.length === 0) return;
    event.preventDefault();
    for (const image of images) savePastedImage.mutate(image, { onSuccess: (path) => attach([path]) });
  }

  function submit() {
    if (assignTask.isPending || isDictating) return;
    assignTask.mutate(withAttachments(description, attachments), {
      onSuccess: () => {
        write("", 0);
        setAttachments([]);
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
      ref={form}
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
      {(assignTask.error ?? savePastedImage.error) && (
        <p className="error" role="alert">
          {(assignTask.error ?? savePastedImage.error)?.message}
        </p>
      )}
      {attachments.length > 0 && (
        <ul className="attachments" aria-label="Anexos">
          {attachments.map((path) => (
            <li key={path} title={path}>
              <ComposerThumbnail path={path} />
              <span>{baseName(path)}</span>
              <button
                type="button"
                aria-label={`Remover ${baseName(path)}`}
                onClick={() => setAttachments((current) => current.filter((other) => other !== path))}
              >
                ×
              </button>
            </li>
          ))}
        </ul>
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
        className={isDictating ? "is-dictating" : undefined}
        readOnly={isDictating}
        value={isDictating ? insertSpoken(description, caret, spokenDraft).text : description}
        onChange={(event) => write(event.target.value, event.target.selectionStart)}
        onSelect={(event) => {
          if (!isDictating) setCaret(event.currentTarget.selectionStart);
        }}
        onFocus={() => setHasFocus(true)}
        onBlur={() => setHasFocus(false)}
        onKeyDown={onKeyDown}
        onPaste={pasteImages}
      />
      <button
        type="button"
        className="button"
        aria-label="Anexar arquivos"
        title="Anexar arquivos, ou arraste para cá"
        onClick={() => void chooseFiles()}
      >
        <PixelIcon name="attach" />
      </button>
      {Dictation && <Dictation onText={insert} onDraft={setSpokenDraft} />}
      <button
        type="submit"
        className="button primary"
        aria-label="Enviar"
        title={isDictating ? "Espere o ditado terminar para enviar" : "Enviar (Enter)"}
        disabled={assignTask.isPending || isDictating}
      >
        <PixelIcon name="send" />
      </button>
    </form>
  );
}

/** Puts spoken words at the caret, with a space on each side where needed. */
function insertSpoken(text: string, caret: number, spoken: string) {
  if (spoken === "") return { text, caret };
  const before = text.slice(0, caret);
  const after = text.slice(caret);
  const gap = before === "" || /\s$/.test(before) ? "" : " ";
  const trailing = after === "" || /^\s/.test(after) ? "" : " ";
  return {
    text: `${before}${gap}${spoken}${trailing}${after}`,
    caret: before.length + gap.length + spoken.length,
  };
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

function ComposerThumbnail({ path }: { path: string }) {
  const image = useImage(path, isImagePath(path));
  if (!image.data) return null;
  return <img className="attachment-thumbnail" src={image.data} alt="" />;
}
