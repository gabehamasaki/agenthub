import { useState } from "react";
import { useCommitChanges, usePull, usePush } from "../api/git-actions";

interface GitActionsProps {
  projectId: string;
  /** Nothing to commit when the folder is clean. */
  hasChanges: boolean;
}

/** Commit everything that changed, then push; or pull what others pushed. */
export function GitActions({ projectId, hasChanges }: GitActionsProps) {
  const [message, setMessage] = useState("");
  const commit = useCommitChanges(projectId);
  const push = usePush(projectId);
  const pull = usePull(projectId);
  const isBusy = commit.isPending || push.isPending || pull.isPending;
  const error = commit.error ?? push.error ?? pull.error;

  return (
    <form
      className="git-panel"
      onSubmit={(event) => {
        event.preventDefault();
        commit.mutate(message, { onSuccess: () => setMessage("") });
      }}
    >
      {hasChanges && (
        <label>
          <span>Commit</span>
          <textarea
            rows={2}
            value={message}
            placeholder="feat: o que mudou"
            onChange={(event) => setMessage(event.target.value)}
          />
        </label>
      )}
      {hasChanges && (
        <button type="submit" className="button primary" disabled={isBusy || message.trim() === ""}>
          Commitar tudo
        </button>
      )}
      <div className="git-sync">
        <button type="button" className="button" disabled={isBusy} onClick={() => pull.mutate()}>
          {pull.isPending ? "Baixando…" : "Pull"}
        </button>
        <button type="button" className="button" disabled={isBusy} onClick={() => push.mutate()}>
          {push.isPending ? "Enviando…" : "Push"}
        </button>
      </div>
      {error && <p className="error">{error.message}</p>}
      {push.isSuccess && !error && <p className="review-note">Push feito.</p>}
      {pull.isSuccess && !error && <p className="review-note">Pull feito.</p>}
    </form>
  );
}
