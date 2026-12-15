import { useState } from "react";
import {
  type ReviewComment,
  useDeleteComment,
  useResolveComment,
  useRewordComment,
} from "../api/review";

interface CommentFormProps {
  /** What the person is commenting on, such as "linhas 4-6". */
  label: string;
  initialBody?: string;
  isSaving: boolean;
  error?: string;
  onSave: (body: string) => void;
  onCancel: () => void;
}

export function CommentForm({ label, initialBody = "", isSaving, error, onSave, onCancel }: CommentFormProps) {
  const [body, setBody] = useState(initialBody);
  return (
    <form
      className="comment-form"
      onSubmit={(event) => {
        event.preventDefault();
        onSave(body);
      }}
    >
      <label>
        <span>{label}</span>
        <textarea autoFocus rows={3} value={body} onChange={(event) => setBody(event.target.value)} />
      </label>
      {error && <p className="error">{error}</p>}
      <div className="comment-actions">
        <button type="submit" disabled={isSaving || body.trim() === ""}>
          Comentar
        </button>
        <button type="button" onClick={onCancel}>
          Cancelar
        </button>
      </div>
    </form>
  );
}

interface CommentThreadProps {
  projectId: string;
  comment: ReviewComment;
  isOutdated: boolean;
}

export function CommentThread({ projectId, comment, isOutdated }: CommentThreadProps) {
  const [isEditing, setIsEditing] = useState(false);
  const reword = useRewordComment(projectId);
  const resolve = useResolveComment(projectId);
  const remove = useDeleteComment(projectId);
  const lines =
    comment.firstLine === comment.lastLine ? `linha ${comment.firstLine}` : `linhas ${comment.firstLine}-${comment.lastLine}`;

  if (isEditing) {
    return (
      <CommentForm
        label={`Editando comentário na ${lines}`}
        initialBody={comment.body}
        isSaving={reword.isPending}
        error={reword.error?.message}
        onSave={(body) => reword.mutate({ id: comment.id, body }, { onSuccess: () => setIsEditing(false) })}
        onCancel={() => setIsEditing(false)}
      />
    );
  }

  return (
    <article className="comment" data-resolved={comment.isResolved} aria-label={`Comentário na ${lines}`}>
      <header>
        <strong>{comment.side === "old" ? `${lines} (antes)` : lines}</strong>
        {isOutdated && <span className="comment-outdated">desatualizado</span>}
        {comment.isResolved && <span>resolvido</span>}
      </header>
      {isOutdated && <pre className="comment-quote">{comment.quoted}</pre>}
      <p>{comment.body}</p>
      <div className="comment-actions">
        <button type="button" onClick={() => resolve.mutate({ id: comment.id, isResolved: !comment.isResolved })}>
          {comment.isResolved ? "Reabrir" : "Resolver"}
        </button>
        <button type="button" onClick={() => setIsEditing(true)}>
          Editar
        </button>
        <button type="button" onClick={() => remove.mutate(comment.id)}>
          Apagar
        </button>
      </div>
    </article>
  );
}
