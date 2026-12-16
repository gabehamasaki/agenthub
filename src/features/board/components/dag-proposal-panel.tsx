import { Button } from "hamasakis-ui/button";
import { Dialog } from "hamasakis-ui/dialog";
import { Input } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
import { useState } from "react";
import { useApproveDagProposal, useDagProposal, useDiscardDagProposal } from "../api/work-items";
import type { DagNode, DagProposal, Person } from "../types/work-item";
import { removeNode, renameNode, setAssignee, setAutonomy } from "../utils/dag-proposal";
import { KIND_LABELS } from "./work-item-dialog";

interface DagProposalPanelProps {
  projectId: string;
  people: Person[];
}

/** Radix Select cannot hold an empty value, so "no assignee" has its own. */
const NONE = "none";

export const AUTONOMY_LABELS: Record<NonNullable<DagNode["autonomy"]>, string> = {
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
        <Button variant="primary" onClick={() => setIsReviewing(true)}>
          Revisar
        </Button>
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
  const [draft, setDraft] = useState(proposal);
  const approve = useApproveDagProposal(projectId);
  const discard = useDiscardDagProposal(projectId);
  const titleOf = (key: string) => draft.nodes.find((node) => node.key === key)?.title ?? key;
  const error = approve.error ?? discard.error;
  const hasBlankTitle = draft.nodes.some((node) => !node.title.trim());

  return (
    <Dialog open title="Proposta do CEO" className="w-[min(42.5rem,calc(100vw-2.5rem))]" onClose={onClose}>
      <p className="dag-hint">Ajuste o que quiser. Nada vira card até você criar.</p>
      <ul className="dag-nodes">
        {draft.nodes.map((node) => (
          <li key={node.key}>
            <div className="dag-title">
              <span className="work-kind">{KIND_LABELS[node.kind]}</span>
              <Input
                aria-label={`Título de ${node.key}`}
                value={node.title}
                onChange={(event) => setDraft(renameNode(draft, node.key, event.target.value))}
              />
              <Button aria-label={`Tirar ${node.title}`} onClick={() => setDraft(removeNode(draft, node.key))}>
                Tirar
              </Button>
            </div>
            <div className="dag-meta">
              <Select
                aria-label={`Responsável por ${node.title}`}
                value={node.assigneeId ?? NONE}
                onValueChange={(id) => setDraft(setAssignee(draft, node.key, id === NONE ? null : id))}
                options={[{ value: NONE, label: "Sem responsável" }, ...people.map(({ id, name }) => ({ value: id, label: name }))]}
              />
              <Select
                aria-label={`Autonomia de ${node.title}`}
                value={node.autonomy ?? "supervised"}
                onValueChange={(value) => setDraft(setAutonomy(draft, node.key, value as NonNullable<DagNode["autonomy"]>))}
                options={Object.entries(AUTONOMY_LABELS).map(([value, label]) => ({ value, label }))}
              />
              {node.dependsOn.length > 0 && <small>depois de {node.dependsOn.map(titleOf).join(", ")}</small>}
            </div>
          </li>
        ))}
      </ul>
      {error && <Notice variant="error">{error.message}</Notice>}
      <div className="flex gap-2">
        <Button
          variant="primary"
          disabled={draft.nodes.length === 0 || hasBlankTitle || approve.isPending}
          onClick={() => approve.mutate(draft, { onSuccess: onClose })}
        >
          Criar {draft.nodes.length} {draft.nodes.length === 1 ? "card" : "cards"}
        </Button>
        <Button onClick={onClose}>Depois</Button>
        <Button
          variant="danger"
          className="ml-auto"
          disabled={discard.isPending}
          onClick={() => discard.mutate(undefined, { onSuccess: onClose })}
        >
          Descartar proposta
        </Button>
      </div>
    </Dialog>
  );
}
