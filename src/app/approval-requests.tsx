import { Button } from "hamasakis-ui/button";
import { Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { useQueryClient } from "@tanstack/react-query";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef, useState } from "react";
import { Markdown } from "../components/markdown";
import { ImageStrip } from "../features/conversation/components/image-strip";
import { baseName } from "../features/conversation/utils/attachments";
import { isImagePath } from "../features/conversation/utils/image-paths";
import { callCommand } from "../lib/tauri";
import { findAgentName, notifySystem } from "./work-alerts";

interface ApprovalRequest {
  id: number;
  projectId: string;
  agentId: string;
  title: string;
  /** Markdown. */
  description: string;
  files: string[];
}

interface ApprovalRequestsProps {
  onOpenDocument: (path: string) => void;
}

/**
 * An agent that needs the owner's yes, such as for a design or a briefing, waits for it: the
 * request opens here, over a dimmed backdrop, and the answer goes back with what the owner typed.
 */
export function ApprovalRequests({ onOpenDocument }: ApprovalRequestsProps) {
  const queryClient = useQueryClient();
  const [requests, setRequests] = useState<ApprovalRequest[]>([]);

  useEffect(() => {
    const add = (request: ApprovalRequest) =>
      setRequests((current) => [...current.filter(({ id }) => id !== request.id), request]);
    // The app may have reloaded while an agent waits.
    callCommand<ApprovalRequest[]>("list_pending_approvals")
      .then((pending) => pending.forEach(add))
      .catch((error: unknown) => console.error("could not read the pending approvals", error));
    const listening = listen<ApprovalRequest>("approval-requested", ({ payload }) => {
      add(payload);
      const who = findAgentName(queryClient, payload.agentId);
      notifySystem({ title: `${who} pede sua aprovação`, body: payload.title, kind: "paused" }).catch(
        (error: unknown) => console.error("could not notify the user", error),
      );
    });
    return () => {
      void listening.then((stopListening) => stopListening());
    };
  }, [queryClient]);

  const request = requests[0];
  if (!request) return null;
  return (
    <ApprovalDialog
      key={request.id}
      request={request}
      agentName={findAgentName(queryClient, request.agentId)}
      pending={requests.length}
      onOpenDocument={onOpenDocument}
      onAnswered={() => setRequests((current) => current.filter(({ id }) => id !== request.id))}
    />
  );
}

interface ApprovalDialogProps {
  request: ApprovalRequest;
  agentName: string;
  pending: number;
  onOpenDocument: (path: string) => void;
  onAnswered: () => void;
}

function ApprovalDialog({ request, agentName, pending, onOpenDocument, onAnswered }: ApprovalDialogProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const [comment, setComment] = useState("");
  const [isSending, setIsSending] = useState(false);
  const [failure, setFailure] = useState<string | null>(null);
  useEffect(() => {
    if (!dialog.current?.open) dialog.current?.showModal();
  }, []);

  const images = request.files.filter(isImagePath);
  const others = request.files.filter((path) => !isImagePath(path));

  async function answer(approved: boolean) {
    setIsSending(true);
    setFailure(null);
    try {
      await callCommand<boolean>("answer_approval", { id: request.id, approved, comment: comment.trim() });
      onAnswered();
    } catch (error) {
      setFailure(error instanceof Error ? error.message : String(error));
      setIsSending(false);
    }
  }

  return (
    <dialog
      ref={dialog}
      className="window work-alert-dialog approval-dialog"
      aria-label="Pedido de aprovação"
      // Closing without answering would leave the agent waiting with nothing on screen.
      onCancel={(event) => event.preventDefault()}
    >
      <section role="status" className="work-alert">
        <h2 className="window-title">{request.title}</h2>
        <p className="approval-from">
          {agentName} pede sua aprovação{pending > 1 ? ` (mais ${pending - 1} na fila)` : ""}
        </p>
        {request.description && (
          <div className="work-alert-message">
            <Markdown text={request.description} onOpenDocument={onOpenDocument} />
          </div>
        )}
        <ImageStrip paths={images} />
        {others.length > 0 && (
          <ul className="approval-files" aria-label="Arquivos">
            {others.map((path) => (
              <li key={path}>
                <Button type="button" size="sm" title={path} onClick={() => onOpenDocument(path)}>
                  {baseName(path)}
                </Button>
              </li>
            ))}
          </ul>
        )}
        <div className="approval-comment">
          <Textarea
            aria-label="Comentário"
            placeholder="Algum comentário, ideia ou melhoria? (opcional)"
            value={comment}
            rows={2}
            onChange={(event) => setComment(event.target.value)}
          />
        </div>
        {failure && <Notice variant="error">Não deu para enviar: {failure}</Notice>}
        <footer className="actions">
          <Button type="button" variant="primary" disabled={isSending} onClick={() => void answer(true)}>
            Aprovar
          </Button>
          <Button type="button" disabled={isSending} onClick={() => void answer(false)}>
            Não aprovar
          </Button>
        </footer>
      </section>
    </dialog>
  );
}
