import { Button } from "hamasakis-ui/button";
import { Field, Form, Input, Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { ToggleGroup } from "hamasakis-ui/toggle";
import { Window } from "hamasakis-ui/window";
import { useState } from "react";
import type { Agent } from "../../agents/types/agent";
import { useAssignTask } from "../../conversation/api/conversation";
import { citedBy, resolveLink } from "../utils/links";
import { ContextHealth } from "./context-health";
import { MemoryBrain } from "./memory-brain";
import {
  type Memory,
  memoryKey,
  useDeleteMemory,
  useDeleteProjectSkill,
  useMemories,
  useProjectSkills,
  useSaveMemory,
  useSaveProjectSkill,
} from "../api/project-knowledge";

/** What is open on the right: a saved one by its title or name, or a new one (`key` null). */
type Selection = { kind: "memory" | "skill"; key: string | null };
type View = "list" | "brain";

/**
 * For a project that is already under way and cannot go through the onboarding again: the CEO
 * studies it and fills the memory and the skills. It leaves hiring to the onboarding.
 */
const STUDY_REQUEST = "Este projeto já está em andamento. Faça o estudo dele com a skill study.";

interface ProjectKnowledgePageProps {
  projectId: string;
  /** Absent until the CEO exists. */
  ceo: Agent | null;
  /** Opens the conversation with the CEO. */
  onAsked: () => void;
}

/** What the agents know about this project: the notes they keep and the skills the owner taught. */
export function ProjectKnowledgePage({ projectId, ceo, onAsked }: ProjectKnowledgePageProps) {
  const memories = useMemories(projectId);
  const skills = useProjectSkills(projectId);
  const [selection, setSelection] = useState<Selection | null>(null);
  const [view, setView] = useState<View>("list");
  const error = memories.error ?? skills.error;
  const projectNotes = (memories.data ?? []).filter(({ ownerId }) => ownerId === null);
  const personalGroups = groupByOwner(memories.data ?? []);
  const isSelected = (kind: Selection["kind"], key: string) =>
    selection?.kind === kind && selection.key === key;

  return (
    <main className="reader">
      <Window title="Memória e skills" className="document-list">
        {error && <Notice variant="error">{error.message}</Notice>}
        {ceo && <StudyRequest projectId={projectId} ceo={ceo} onAsked={onAsked} />}
        <ToggleGroup
          options={[
            { value: "list", label: "Lista" },
            { value: "brain", label: "Cérebro" },
          ]}
          value={view}
          onValueChange={(value) => setView(value as View)}
        />
        <ContextHealth
          projectId={projectId}
          memories={memories.data ?? []}
          onOpen={(key) => setSelection({ kind: "memory", key })}
        />
        <section className="prompt-group">
          <h3>Memória do projeto</h3>
          <MemoryList
            memories={projectNotes}
            isSelected={(memory) => isSelected("memory", memoryKey(memory))}
            onSelect={(memory) => setSelection({ kind: "memory", key: memoryKey(memory) })}
          />
          {memories.isSuccess && projectNotes.length === 0 && (
            <p className="hint">Os guaxinins ainda não guardaram nada. Eles anotam o que descobrem, ou você escreve.</p>
          )}
          <Button onClick={() => setSelection({ kind: "memory", key: null })}>Nova nota</Button>
        </section>
        {personalGroups.map(([owner, notes]) => (
          <section key={owner} className="prompt-group">
            <h3>Memória de {owner}</h3>
            <MemoryList
              memories={notes}
              isSelected={(memory) => isSelected("memory", memoryKey(memory))}
              onSelect={(memory) => setSelection({ kind: "memory", key: memoryKey(memory) })}
            />
          </section>
        ))}
        <section className="prompt-group">
          <h3>Skills do projeto</h3>
          <ul>
            {(skills.data ?? []).map(({ name, description }) => (
              <li key={name}>
                <button
                  type="button"
                  aria-current={isSelected("skill", name) ? "true" : undefined}
                  onClick={() => setSelection({ kind: "skill", key: name })}
                >
                  <strong>/{name}</strong>
                  <small>{description}</small>
                </button>
              </li>
            ))}
          </ul>
          {skills.isSuccess && skills.data.length === 0 && (
            <p className="hint">Peça ao CEO para criar uma skill, ou crie uma aqui.</p>
          )}
          <Button onClick={() => setSelection({ kind: "skill", key: null })}>Nova skill</Button>
        </section>
      </Window>
      <div className="knowledge-detail" data-view={view}>
        {view === "brain" && (
          <MemoryBrain
            memories={memories.data ?? []}
            openKey={selection?.kind === "memory" ? selection.key : null}
            onOpen={(key) => setSelection({ kind: "memory", key })}
          />
        )}
        {selection?.kind === "memory" && (
          <MemoryForm
            key={`memory:${selection.key}`}
            projectId={projectId}
            memoryKey={selection.key}
            onOpen={(key) => setSelection({ kind: "memory", key })}
            onClose={() => setSelection(null)}
          />
        )}
        {selection?.kind === "skill" && (
          <SkillForm
            key={`skill:${selection.key}`}
            projectId={projectId}
            name={selection.key}
            onClose={() => setSelection(null)}
          />
        )}
      </div>
    </main>
  );
}

/** The agents' own notes, by agent, in the order the agents first appear. */
function groupByOwner(memories: Memory[]): [string, Memory[]][] {
  const groups = new Map<string, Memory[]>();
  for (const memory of memories) {
    if (memory.owner === null) continue;
    groups.set(memory.owner, [...(groups.get(memory.owner) ?? []), memory]);
  }
  return [...groups];
}

interface MemoryListProps {
  memories: Memory[];
  isSelected: (memory: Memory) => boolean;
  onSelect: (memory: Memory) => void;
}

function MemoryList({ memories, isSelected, onSelect }: MemoryListProps) {
  return (
    <ul>
      {memories.map((memory) => (
        <li key={memoryKey(memory)}>
          <button type="button" aria-current={isSelected(memory) ? "true" : undefined} onClick={() => onSelect(memory)}>
            <strong>{memory.title}</strong>
          </button>
        </li>
      ))}
    </ul>
  );
}

interface MemoryFormProps {
  projectId: string;
  /** The key of a saved note, or null for a new note of the project. */
  memoryKey: string | null;
  onOpen: (key: string) => void;
  onClose: () => void;
}

function MemoryForm({ projectId, memoryKey: savedKey, onOpen, onClose }: MemoryFormProps) {
  const all = useMemories(projectId).data ?? [];
  const saved = all.find((memory) => memoryKey(memory) === savedKey);
  const savedTitle = saved?.title ?? null;
  const save = useSaveMemory(projectId);
  const remove = useDeleteMemory(projectId);
  const [title, setTitle] = useState(savedTitle ?? "");
  const [text, setText] = useState(saved?.text ?? "");
  const error = save.error ?? remove.error;

  return (
    <Window title={savedTitle ?? "Nova nota"} className="prompt-form">
      <p>
        {saved?.owner
          ? `Nota individual de ${saved.owner}: só ele a lê, e vale nos chats dele.`
          : "Todo guaxinim do projeto consulta estas notas antes de investigar algo. Uma nota por assunto."}
      </p>
      {saved && (
        <p className="hint">
          Escrita por {saved.author ?? "você"}.{" "}
          {saved.recallCount === 0
            ? "Nenhum guaxinim a consultou ainda."
            : `Consultada ${saved.recallCount} ${saved.recallCount === 1 ? "vez" : "vezes"}.`}
        </p>
      )}
      <Form
        className="min-h-0 flex-1"
        onSubmit={(event) => {
          event.preventDefault();
          save.mutate({ title, text, ownerId: saved?.ownerId ?? null });
        }}
      >
        <Field label="Título">
          <Input value={title} onChange={(event) => setTitle(event.target.value)} />
        </Field>
        <Textarea aria-label="Texto da nota" value={text} onChange={(event) => setText(event.target.value)} />
        <small>Escreva [[Título]] para ligar esta nota a outra.</small>
        {saved && <NoteLinks note={saved} all={all} onOpen={onOpen} />}
        {error && <Notice variant="error">{error.message}</Notice>}
        <div className="flex flex-wrap items-center gap-2">
          <Button type="submit" variant="primary" disabled={save.isPending}>
            Salvar
          </Button>
          {savedTitle && (
            <Button
              disabled={remove.isPending}
              onClick={() => remove.mutate({ title: savedTitle, ownerId: saved?.ownerId ?? null }, { onSuccess: onClose })}
            >
              Apagar
            </Button>
          )}
        </div>
      </Form>
    </Window>
  );
}

interface SkillFormProps {
  projectId: string;
  name: string | null;
  onClose: () => void;
}

function SkillForm({ projectId, name: savedName, onClose }: SkillFormProps) {
  const saved = useProjectSkills(projectId).data?.find(({ name }) => name === savedName);
  const save = useSaveProjectSkill(projectId);
  const remove = useDeleteProjectSkill(projectId);
  const [name, setName] = useState(savedName ?? "");
  const [description, setDescription] = useState(saved?.description ?? "");
  const [steps, setSteps] = useState(saved?.steps ?? "");
  const error = save.error ?? remove.error;

  return (
    <Window title={savedName ? `/${savedName}` : "Nova skill"} className="prompt-form">
      <p>Os guaxinins leem os passos quando a tarefa combina com a descrição, ou quando você digita /nome.</p>
      <Form
        className="min-h-0 flex-1"
        onSubmit={(event) => {
          event.preventDefault();
          save.mutate({ name, description, steps });
        }}
      >
        <Field label="Nome" hint="Letras minúsculas, números e hífen.">
          <Input value={name} placeholder="publicar-versao" onChange={(event) => setName(event.target.value)} />
        </Field>
        <Field label="Quando usar">
          <Input value={description} onChange={(event) => setDescription(event.target.value)} />
        </Field>
        <Textarea aria-label="Passos da skill" value={steps} onChange={(event) => setSteps(event.target.value)} />
        {error && <Notice variant="error">{error.message}</Notice>}
        <div className="flex flex-wrap items-center gap-2">
          <Button type="submit" variant="primary" disabled={save.isPending}>
            Salvar
          </Button>
          {savedName && (
            <Button disabled={remove.isPending} onClick={() => remove.mutate(savedName, { onSuccess: onClose })}>
              Apagar
            </Button>
          )}
        </div>
      </Form>
    </Window>
  );
}

function StudyRequest({ projectId, ceo, onAsked }: { projectId: string; ceo: Agent; onAsked: () => void }) {
  const assignTask = useAssignTask(projectId, ceo.id);

  return (
    <div className="study-request">
      <Button
        variant="primary"
        disabled={assignTask.isPending}
        onClick={() => assignTask.mutate(STUDY_REQUEST, { onSuccess: onAsked })}
      >
        Pedir a {ceo.name} que estude o projeto
      </Button>
      <small>Ele lê o código a fundo e grava o mapa do projeto na memória, mais as skills, sem contratar ninguém.</small>
      {assignTask.error && <Notice variant="error">{assignTask.error.message}</Notice>}
    </div>
  );
}

interface NoteLinksProps {
  note: Memory;
  all: Memory[];
  onOpen: (key: string) => void;
}

/** Where the note leads, and which notes lead to it. */
function NoteLinks({ note, all, onOpen }: NoteLinksProps) {
  const leadsTo = note.links.map((title) => ({ title, found: resolveLink(all, note, title) }));
  const ledFrom = citedBy(all, note);
  if (leadsTo.length === 0 && ledFrom.length === 0) return null;

  return (
    <div className="note-links">
      {leadsTo.length > 0 && (
        <p>
          <strong>Liga a</strong>
          {leadsTo.map(({ title, found }) =>
            found ? (
              <button key={title} type="button" className="note-link" onClick={() => onOpen(memoryKey(found))}>
                {found.title}
              </button>
            ) : (
              <span key={title} className="note-link" data-missing="true" title="Ainda não existe uma nota com esse título">
                {title}
              </span>
            ),
          )}
        </p>
      )}
      {ledFrom.length > 0 && (
        <p>
          <strong>Citada por</strong>
          {ledFrom.map((from) => (
            <button key={memoryKey(from)} type="button" className="note-link" onClick={() => onOpen(memoryKey(from))}>
              {from.title}
            </button>
          ))}
        </p>
      )}
    </div>
  );
}
