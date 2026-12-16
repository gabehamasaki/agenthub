import { Button } from "hamasakis-ui/button";
import { Form, Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Window } from "hamasakis-ui/window";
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
        {prompts.error && <Notice variant="error">{prompts.error.message}</Notice>}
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
    <Window title={prompt.title} className="overflow-hidden">
      <p>{prompt.description}</p>
      {prompt.placeholders.length > 0 && (
        <p>
          O app troca pelo valor real:{" "}
          {prompt.placeholders.map((name) => (
            <code key={name} className="mr-2 bg-well px-1">{`{${name}}`}</code>
          ))}
        </p>
      )}
      <Form
        className="min-h-0 flex-1"
        onSubmit={(event) => {
          event.preventDefault();
          savePrompt.mutate(text, { onSuccess: () => onChange() });
        }}
      >
        <Textarea
          aria-label={`Texto de ${prompt.title}`}
          spellCheck={false}
          value={text}
          onChange={(event) => onChange(event.target.value)}
          className="min-h-0 flex-1 resize-none leading-normal"
        />
        {error && <Notice variant="error">{error.message}</Notice>}
        <div className="flex flex-wrap items-center gap-2">
          <Button type="submit" variant="primary" disabled={!hasChanges || isBusy}>
            Salvar
          </Button>
          {hasChanges && <Button onClick={() => onChange()}>Desfazer</Button>}
          {prompt.isEdited && !hasChanges && (
            <Button disabled={isBusy} onClick={() => resetPrompt.mutate()}>
              Restaurar padrão
            </Button>
          )}
          <small className="text-soft">Vale a partir da próxima tarefa de cada guaxinim.</small>
        </div>
      </Form>
    </Window>
  );
}
