import { useState } from "react";
import { useApproveDagProposal, useDagProposal, useDiscardDagProposal } from "../api/work-items";
import type { DagProposal, Person } from "../types/work-item";
import { removeNode, renameNode } from "../utils/dag-proposal";
import { KIND_LABELS } from "./work-item-dialog";

interface DagProposalPanelProps {
  projectId: string;
  people: Person[];
}

export function DagProposalPanel({ projectId, people }: DagProposalPanelProps) {
  const proposal = useDagProposal(projectId);
  if (!proposal.data) return null;
  // A new proposal from the CEO replaces whatever the user was editing.
  return <Editor key={JSON.stringify(proposal.data)} projectId={projectId} people={people} proposal={proposal.data} />;
}

interface EditorProps extends DagProposalPanelProps {
  proposal: DagProposal;
}

function Editor({ projectId, people, proposal }: EditorProps) {
  const [draft, setDraft] = useState(proposal);
  const approve = useApproveDagProposal(projectId);
  const discard = useDiscardDagProposal(projectId);
  const nameOf = (id: string | null) => people.find((person) => person.id === id)?.name;
  const titleOf = (key: string) => draft.nodes.find((node) => node.key === key)?.title ?? key;

  return (
    <section className="window dag-proposal" aria-label="Proposta do CEO">
      <h2>O CEO propôs {draft.nodes.length} cards</h2>
      <p>Nada foi criado ainda. Ajuste os títulos, tire o que não quiser e aprove.</p>
      <ul className="dag-nodes">
        {draft.nodes.map((node) => (
          <li key={node.key}>
            <span className="work-kind">{KIND_LABELS[node.kind]}</span>
            <input
              aria-label={`Título de ${node.key}`}
              value={node.title}
              onChange={(event) => setDraft(renameNode(draft, node.key, event.target.value))}
            />
            <small>
              {nameOf(node.assigneeId) ?? "sem responsável"}
              {node.dependsOn.length > 0 && ` · depois de ${node.dependsOn.map(titleOf).join(", ")}`}
            </small>
            <button type="button" className="button" onClick={() => setDraft(removeNode(draft, node.key))}>
              Tirar
            </button>
          </li>
        ))}
      </ul>
      {(approve.error || discard.error) && <p className="error">{(approve.error ?? discard.error)?.message}</p>}
      <div className="dag-actions">
        <button
          type="button"
          className="button primary"
          disabled={draft.nodes.length === 0 || approve.isPending}
          onClick={() => approve.mutate(draft)}
        >
          Criar os cards
        </button>
        <button type="button" className="button" disabled={discard.isPending} onClick={() => discard.mutate()}>
          Descartar
        </button>
      </div>
    </section>
  );
}
