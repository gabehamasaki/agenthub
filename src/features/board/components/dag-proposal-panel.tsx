import { useEffect, useRef, useState } from "react";
import { useApproveDagProposal, useDagProposal, useDiscardDagProposal } from "../api/work-items";
import type { DagNode, DagProposal, Person } from "../types/work-item";
import { removeNode, renameNode, setAssignee, setAutonomy } from "../utils/dag-proposal";
import { KIND_LABELS } from "./work-item-dialog";

interface DagProposalPanelProps {
  projectId: string;
  people: Person[];
}

const AUTONOMY_LABELS: Record<NonNullable<DagNode["autonomy"]>, string> = {
  ask: "Só responde",
  plan: "Planeja antes",
  supervised: "Supervisionado",
  autonomous: "Autônomo",
};

/** A line on the board while the CEO's graph waits; the review happens in a dialog. */
export function DagProposalPanel({ projectId, people }: DagProposalPanelProps) {
  const proposal = useDagProposal(projectId);
  const [isReviewing, setIsReviewing] = useState(false);
  if (!proposal.data) return null;
  return (
    <>
      <div className="dag-banner" role="status">
        <span>
          O CEO propôs <strong>{proposal.data.nodes.length} cards</strong>. Nada foi criado ainda.
        </span>
        <button type="button" className="button primary" onClick={() => setIsReviewing(true)}>
          Revisar
        </button>
      </div>
      {isReviewing && (
        // A new proposal from the CEO replaces whatever the user was editing.
        <ReviewDialog
          key={JSON.stringify(proposal.data)}
          projectId={projectId}
          people={people}
          proposal={proposal.data}
          onClose={() => setIsReviewing(false)}
        />
      )}
    </>
  );
}

interface ReviewDialogProps extends DagProposalPanelProps {
  proposal: DagProposal;
  onClose: () => void;
}

function ReviewDialog({ projectId, people, proposal, onClose }: ReviewDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [draft, setDraft] = useState(proposal);
  const approve = useApproveDagProposal(projectId);
  const discard = useDiscardDagProposal(projectId);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);
  const titleOf = (key: string) => draft.nodes.find((node) => node.key === key)?.title ?? key;
  const error = approve.error ?? discard.error;

  return (
    <dialog ref={dialog} className="window dag-dialog" aria-label="Proposta do CEO" onClose={onClose}>
      <h2 className="window-title">Proposta do CEO</h2>
      <p className="dag-hint">Ajuste o que quiser. Nada vira card até você criar.</p>
      <ul className="dag-nodes">
        {draft.nodes.map((node) => (
          <li key={node.key}>
            <div className="dag-title">
              <span className="work-kind">{KIND_LABELS[node.kind]}</span>
              <input
                aria-label={`Título de ${node.key}`}
                value={node.title}
                onChange={(event) => setDraft(renameNode(draft, node.key, event.target.value))}
              />
              <button
                type="button"
                className="button"
                aria-label={`Tirar ${node.title}`}
                onClick={() => setDraft(removeNode(draft, node.key))}
              >
                Tirar
              </button>
            </div>
            <div className="dag-meta">
              <select
                aria-label={`Responsável por ${node.title}`}
                value={node.assigneeId ?? ""}
                onChange={(event) => setDraft(setAssignee(draft, node.key, event.target.value || null))}
              >
                <option value="">Sem responsável</option>
                {people.map(({ id, name }) => (
                  <option key={id} value={id}>
                    {name}
                  </option>
                ))}
              </select>
              <select
                aria-label={`Autonomia de ${node.title}`}
                value={node.autonomy ?? "supervised"}
                onChange={(event) =>
                  setDraft(setAutonomy(draft, node.key, event.target.value as NonNullable<DagNode["autonomy"]>))
                }
              >
                {Object.entries(AUTONOMY_LABELS).map(([value, label]) => (
                  <option key={value} value={value}>
                    {label}
                  </option>
                ))}
              </select>
              {node.dependsOn.length > 0 && <small>depois de {node.dependsOn.map(titleOf).join(", ")}</small>}
            </div>
          </li>
        ))}
      </ul>
      {error && <p className="error">{error.message}</p>}
      <div className="dag-actions">
        <button
          type="button"
          className="button primary"
          disabled={draft.nodes.length === 0 || draft.nodes.some((node) => !node.title.trim()) || approve.isPending}
          onClick={() => approve.mutate(draft, { onSuccess: onClose })}
        >
          Criar {draft.nodes.length} {draft.nodes.length === 1 ? "card" : "cards"}
        </button>
        <button type="button" className="button" onClick={onClose}>
          Depois
        </button>
        <button
          type="button"
          className="button dag-discard"
          disabled={discard.isPending}
          onClick={() => discard.mutate(undefined, { onSuccess: onClose })}
        >
          Descartar proposta
        </button>
      </div>
    </dialog>
  );
}
