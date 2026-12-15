import { useEffect, useRef, useState } from "react";
import { useCreateWorkItem, useEditWorkItem } from "../api/work-items";
import type {
  Person,
  WorkItem,
  WorkItemKind,
  WorkItemStatus,
} from "../types/work-item";
import { Attachments } from "./attachments";
import { Comments } from "./comments";
import { needsParent, possibleParents } from "../utils/hierarchy";

export const KIND_LABELS: Record<WorkItemKind, string> = {
  epic: "Épico",
  story: "História",
  task: "Task",
  subtask: "Subtask",
  bug: "Bug",
};

export const STATUS_LABELS: Record<WorkItemStatus, string> = {
  backlog: "Backlog",
  todo: "A fazer",
  inProgress: "Em andamento",
  testing: "Em teste",
  readyToDeploy: "Pronto p/ deploy",
  done: "Concluído",
};

interface WorkItemDialogProps {
  projectId: string;
  /** `null` creates a new card. */
  item: WorkItem | null;
  items: WorkItem[];
  people: Person[];
  /** Opens another card, such as a child. */
  onOpen: (id: string) => void;
  onClose: () => void;
}

export function WorkItemDialog({
  projectId,
  item,
  items,
  people,
  onOpen,
  onClose,
}: WorkItemDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);
  const title = item
    ? `${KIND_LABELS[item.kind]} #${item.number}`
    : "Novo card";

  return (
    <dialog
      ref={dialog}
      className="window work-item-dialog"
      aria-label={title}
      onClose={onClose}
    >
      <h2 className="window-title">{title}</h2>
      {item ? (
        <>
          <EditForm
            projectId={projectId}
            item={item}
            items={items}
            people={people}
            onOpen={onOpen}
            onDone={onClose}
          />
          <Comments workItemId={item.id} people={people} />
          <Attachments workItemId={item.id} people={people} />
        </>
      ) : (
        <CreateForm
          projectId={projectId}
          items={items}
          people={people}
          onDone={onClose}
        />
      )}
    </dialog>
  );
}

interface CreateFormProps {
  projectId: string;
  items: WorkItem[];
  people: Person[];
  onDone: () => void;
}

function CreateForm({ projectId, items, people, onDone }: CreateFormProps) {
  const create = useCreateWorkItem(projectId);
  const [kind, setKind] = useState<WorkItemKind>("task");
  const [title, setTitle] = useState("");
  const [description, setDescription] = useState("");
  const [parentId, setParentId] = useState("");
  const [assigneeId, setAssigneeId] = useState("");
  const parents = possibleParents(items, kind);
  const chosenParent = parents.some(({ id }) => id === parentId)
    ? parentId
    : "";

  return (
    <form
      className="form"
      onSubmit={(event) => {
        event.preventDefault();
        const draft = {
          kind,
          title,
          description,
          parentId: chosenParent || null,
          assigneeId: assigneeId || null,
        };
        create.mutate(draft, { onSuccess: onDone });
      }}
    >
      <label>
        Tipo
        <select
          value={kind}
          onChange={(event) => setKind(event.target.value as WorkItemKind)}
        >
          {Object.entries(KIND_LABELS).map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
      </label>
      {kind !== "epic" && (
        <label>
          {needsParent(kind) ? "Card pai" : "Épico"}
          <select
            value={chosenParent}
            onChange={(event) => setParentId(event.target.value)}
          >
            <option value="">
              {needsParent(kind) ? "Escolha um card" : "Nenhum"}
            </option>
            {parents.map((parent) => (
              <option key={parent.id} value={parent.id}>
                #{parent.number} {parent.title}
              </option>
            ))}
          </select>
          {needsParent(kind) && parents.length === 0 && (
            <small>Crie antes uma história, task ou bug para dividir.</small>
          )}
        </label>
      )}
      <TextFields
        title={title}
        description={description}
        onTitle={setTitle}
        onDescription={setDescription}
      />
      <AssigneeField
        people={people}
        value={assigneeId}
        onChange={setAssigneeId}
      />
      {create.error && <p className="error">{create.error.message}</p>}
      <div className="actions">
        <button
          type="submit"
          className="button primary"
          disabled={create.isPending || (needsParent(kind) && !chosenParent)}
        >
          Criar
        </button>
        <button type="button" className="button" onClick={onDone}>
          Cancelar
        </button>
      </div>
    </form>
  );
}

interface EditFormProps {
  projectId: string;
  item: WorkItem;
  items: WorkItem[];
  people: Person[];
  onOpen: (id: string) => void;
  onDone: () => void;
}

function EditForm({
  projectId,
  item,
  items,
  people,
  onOpen,
  onDone,
}: EditFormProps) {
  const edit = useEditWorkItem(projectId);
  const [title, setTitle] = useState(item.title);
  const [description, setDescription] = useState(item.description);
  const [status, setStatus] = useState(item.status);
  const [assigneeId, setAssigneeId] = useState(item.assigneeId ?? "");
  const parent = items.find(({ id }) => id === item.parentId);
  const children = items.filter(({ parentId }) => parentId === item.id);
  const reporter = people.find(({ id }) => id === item.reporterId);
  const tester = people.find(({ id }) => id === item.testedById);

  return (
    <form
      className="form"
      onSubmit={(event) => {
        event.preventDefault();
        const changes = {
          title,
          description,
          status,
          assigneeId: assigneeId || null,
        };
        edit.mutate({ id: item.id, edit: changes }, { onSuccess: onDone });
      }}
    >
      <small>
        Criado por{" "}
        {reporter?.name ??
          (item.reporterId ? "alguém que saiu do time" : "você")}
        {parent && ` · em #${parent.number} ${parent.title}`}
        {item.status === "testing" &&
          ` · ${tester ? `sendo testado por ${tester.name}` : "esperando quem teste"}`}
        {item.status !== "testing" && tester && ` · testado por ${tester.name}`}
      </small>
      <TextFields
        title={title}
        description={description}
        onTitle={setTitle}
        onDescription={setDescription}
      />
      <label>
        Status
        <select
          value={status}
          onChange={(event) => setStatus(event.target.value as WorkItemStatus)}
        >
          {Object.entries(STATUS_LABELS).map(([value, label]) => (
            <option key={value} value={value}>
              {label}
            </option>
          ))}
        </select>
      </label>
      <AssigneeField
        people={people}
        value={assigneeId}
        onChange={setAssigneeId}
      />
      {children.length > 0 && (
        <div className="field">
          Dentro deste card
          <ul className="work-children">
            {children.map((child) => (
              <li key={child.id}>
                <button type="button" onClick={() => onOpen(child.id)}>
                  {KIND_LABELS[child.kind]} #{child.number} {child.title}
                  <small>{STATUS_LABELS[child.status]}</small>
                </button>
              </li>
            ))}
          </ul>
        </div>
      )}
      {edit.error && <p className="error">{edit.error.message}</p>}
      <div className="actions">
        <button
          type="submit"
          className="button primary"
          disabled={edit.isPending}
        >
          Salvar
        </button>
        <button type="button" className="button" onClick={onDone}>
          Fechar
        </button>
      </div>
    </form>
  );
}

interface TextFieldsProps {
  title: string;
  description: string;
  onTitle: (title: string) => void;
  onDescription: (description: string) => void;
}

function TextFields({
  title,
  description,
  onTitle,
  onDescription,
}: TextFieldsProps) {
  return (
    <>
      <label>
        Título
        <input
          value={title}
          onChange={(event) => onTitle(event.target.value)}
        />
      </label>
      <label>
        Descrição
        <textarea
          rows={5}
          value={description}
          onChange={(event) => onDescription(event.target.value)}
          placeholder="O que se espera e como saber que está pronto"
        />
      </label>
    </>
  );
}

interface AssigneeFieldProps {
  people: Person[];
  value: string;
  onChange: (id: string) => void;
}

function AssigneeField({ people, value, onChange }: AssigneeFieldProps) {
  return (
    <label>
      Responsável
      <select value={value} onChange={(event) => onChange(event.target.value)}>
        <option value="">Ninguém</option>
        {people.map(({ id, name }) => (
          <option key={id} value={id}>
            {name}
          </option>
        ))}
      </select>
    </label>
  );
}
