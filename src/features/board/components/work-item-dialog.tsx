import { Button } from "hamasakis-ui/button";
import { Dialog } from "hamasakis-ui/dialog";
import { Field, Form, Input, Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
import { useState } from "react";
import { useCreateWorkItem, useEditWorkItem } from "../api/work-items";
import type {
  Person,
  WorkItem,
  WorkItemKind,
  WorkItemStatus,
} from "../types/work-item";
import { Attachments } from "./attachments";
import { Comments } from "./comments";
import { CardWorkflowSection } from "./card-workflow";
import { needsParent, possibleParents } from "../utils/hierarchy";

/** Radix Select cannot hold an empty value, so "none" has its own. */
const NONE = "none";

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
  const title = item
    ? `${KIND_LABELS[item.kind]} #${item.number}`
    : "Novo card";

  return (
    <Dialog open onClose={onClose} title={title}>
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
          <CardWorkflowSection projectId={projectId} item={item} items={items} people={people} />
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
    </Dialog>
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
    <Form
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
      <Field label="Tipo">
        <Select
          value={kind}
          onValueChange={(value) => setKind(value as WorkItemKind)}
          options={Object.entries(KIND_LABELS).map(([value, label]) => ({
            value,
            label,
          }))}
        />
      </Field>
      {kind !== "epic" && (
        <Field
          label={needsParent(kind) ? "Card pai" : "Épico"}
          hint={
            needsParent(kind) && parents.length === 0
              ? "Crie antes uma história, task ou bug para dividir."
              : undefined
          }
        >
          <Select
            value={chosenParent || NONE}
            onValueChange={(value) => setParentId(value === NONE ? "" : value)}
            options={[
              {
                value: NONE,
                label: needsParent(kind) ? "Escolha um card" : "Nenhum",
              },
              ...parents.map((parent) => ({
                value: parent.id,
                label: `#${parent.number} ${parent.title}`,
              })),
            ]}
          />
        </Field>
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
      {create.error && <Notice variant="error">{create.error.message}</Notice>}
      <div className="flex gap-2">
        <Button
          type="submit"
          variant="primary"
          disabled={create.isPending || (needsParent(kind) && !chosenParent)}
        >
          Criar
        </Button>
        <Button type="button" onClick={onDone}>
          Cancelar
        </Button>
      </div>
    </Form>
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
    <Form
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
      <small className="text-soft">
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
      <Field label="Status">
        <Select
          value={status}
          onValueChange={(value) => setStatus(value as WorkItemStatus)}
          options={Object.entries(STATUS_LABELS).map(([value, label]) => ({
            value,
            label,
          }))}
        />
      </Field>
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
      {edit.error && <Notice variant="error">{edit.error.message}</Notice>}
      <div className="flex gap-2">
        <Button type="submit" variant="primary" disabled={edit.isPending}>
          Salvar
        </Button>
        <Button type="button" onClick={onDone}>
          Fechar
        </Button>
      </div>
    </Form>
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
      <Field label="Título">
        <Input value={title} onChange={(event) => onTitle(event.target.value)} />
      </Field>
      <Field label="Descrição">
        <Textarea
          rows={5}
          value={description}
          onChange={(event) => onDescription(event.target.value)}
          placeholder="O que se espera e como saber que está pronto"
        />
      </Field>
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
    <Field label="Responsável">
      <Select
        value={value || NONE}
        onValueChange={(id) => onChange(id === NONE ? "" : id)}
        options={[
          { value: NONE, label: "Ninguém" },
          ...people.map(({ id, name }) => ({ value: id, label: name })),
        ]}
      />
    </Field>
  );
}
