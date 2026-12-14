import { useState } from "react";
import { type Prompt, usePrompts, useResetPrompt, useSavePrompt } from "../api/prompts";

/** Texts not saved yet, by prompt. */
export type PromptDrafts = Record<string, string | undefined>;

interface PromptEditorProps {
  drafts: PromptDrafts;
  onDraftsChange: (drafts: PromptDrafts) => void;
}

function describeState(prompt: Prompt, drafts: PromptDrafts): string {
  if ((drafts[prompt.id] ?? prompt.text) !== prompt.text) return "Não salvo";
  return prompt.isEdited ? "Editado por você" : "Padrão do app";
}

export function PromptEditor({ drafts, onDraftsChange }: PromptEditorProps) {
  const prompts = usePrompts();
  const [chosenId, setChosenId] = useState<string | null>(null);
  const all = prompts.data ?? [];
  const open = all.find(({ id }) => id === chosenId) ?? all[0];
  const groups = [
    { title: "Skills", prompts: all.filter(({ isSkill }) => isSkill) },
    { title: "Textos do app", prompts: all.filter(({ isSkill }) => !isSkill) },
  ];

  return (
    <main className="reader">
      <aside className="window document-list">
        <h2 className="window-title">Prompts</h2>
        {prompts.error && <p className="error">{prompts.error.message}</p>}
        {groups.map((group) => (
          <section key={group.title} className="prompt-group">
            <h3>{group.title}</h3>
            <ul>
              {group.prompts.map((prompt) => (
                <li key={prompt.id}>
                  <button
                    type="button"
                    aria-current={prompt.id === open?.id ? "true" : undefined}
                    onClick={() => setChosenId(prompt.id)}
                  >
                    <strong>{prompt.title}</strong>
                    <small>{describeState(prompt, drafts)}</small>
                  </button>
                </li>
              ))}
            </ul>
          </section>
        ))}
      </aside>
      {open && (
        <PromptForm
          key={open.id}
          prompt={open}
          text={drafts[open.id] ?? open.text}
          onChange={(text) => onDraftsChange({ ...drafts, [open.id]: text })}
        />
      )}
    </main>
  );
}

interface PromptFormProps {
  prompt: Prompt;
  text: string;
  /** Without a text, goes back to the saved one. */
  onChange: (text?: string) => void;
}

function PromptForm({ prompt, text, onChange }: PromptFormProps) {
  const savePrompt = useSavePrompt(prompt.id);
  const resetPrompt = useResetPrompt(prompt.id);
  const error = savePrompt.error ?? resetPrompt.error;
  const isBusy = savePrompt.isPending || resetPrompt.isPending;
  const hasChanges = text !== prompt.text;

  return (
    <form
      className="window form prompt-form"
      onSubmit={(event) => {
        event.preventDefault();
        savePrompt.mutate(text, { onSuccess: () => onChange() });
      }}
    >
      <h2 className="window-title">{prompt.title}</h2>
      <p>{prompt.description}</p>
      {prompt.placeholders.length > 0 && (
        <p>
          O app troca pelo valor real:{" "}
          {prompt.placeholders.map((name) => (
            <code key={name}>{`{${name}}`}</code>
          ))}
        </p>
      )}
      <textarea
        aria-label={`Texto de ${prompt.title}`}
        spellCheck={false}
        value={text}
        onChange={(event) => onChange(event.target.value)}
      />
      {error && (
        <p className="error" role="alert">
          {error.message}
        </p>
      )}
      <div className="actions">
        <button type="submit" className="button primary" disabled={!hasChanges || isBusy}>
          Salvar
        </button>
        {hasChanges && (
          <button type="button" className="button" onClick={() => onChange()}>
            Desfazer
          </button>
        )}
        {prompt.isEdited && !hasChanges && (
          <button
            type="button"
            className="button"
            disabled={isBusy}
            onClick={() => resetPrompt.mutate()}
          >
            Restaurar padrão
          </button>
        )}
        <small>Vale a partir da próxima tarefa de cada guaxinim.</small>
      </div>
    </form>
  );
}
