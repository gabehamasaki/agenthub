import { Button } from "hamasakis-ui/button";
import { Checkbox } from "hamasakis-ui/checkbox";
import { Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
import { useState } from "react";
import type { ChangedFile } from "../api/review";
import { useCommitChanges, usePull, usePush, useSuggestCommitMessage } from "../api/git-actions";

interface GitActionsProps {
  projectId: string;
  /** What changed. Nothing to commit when the folder is clean. */
  files: ChangedFile[];
  /** Who writes the suggested message. Without anyone, the suggestion is not offered. */
  writerId?: string;
}

/** Commit the files that are checked, then push; or pull what others pushed. */
export function GitActions({ projectId, files, writerId }: GitActionsProps) {
  const [message, setMessage] = useState("");
  const [unchecked, setUnchecked] = useState<Set<string>>(new Set());
  const hasChanges = files.length > 0;
  const chosen = files.filter((file) => !file.protected && !unchecked.has(file.path)).map((file) => file.path);
  const commit = useCommitChanges(projectId);
  const push = usePush(projectId);
  const pull = usePull(projectId);
  const suggest = useSuggestCommitMessage(projectId);
  const isBusy = commit.isPending || push.isPending || pull.isPending || suggest.isPending;
  const error = commit.error ?? push.error ?? pull.error ?? suggest.error;

  return (
    <form
      className="git-panel"
      onSubmit={(event) => {
        event.preventDefault();
        commit.mutate({ message, files: chosen }, { onSuccess: () => setMessage("") });
      }}
    >
      {hasChanges && (
        <fieldset className="commit-files">
          <legend>Arquivos do commit</legend>
          {files.map((file) => (
            <label key={file.path} title={file.protected ? "Protegido pelo projeto: não entra em commits." : file.path}>
              <Checkbox
                disabled={file.protected}
                checked={!file.protected && !unchecked.has(file.path)}
                onCheckedChange={(checked) => {
                  const next = new Set(unchecked);
                  if (checked === true) next.delete(file.path);
                  else next.add(file.path);
                  setUnchecked(next);
                }}
              />
              <span>{file.path}</span>
              {file.protected && <small>protegido</small>}
            </label>
          ))}
        </fieldset>
      )}
      {hasChanges && (
        <label>
          <span>Commit</span>
          <Textarea
            rows={4}
            value={message}
            placeholder="feat: o que mudou"
            onChange={(event) => setMessage(event.target.value)}
          />
        </label>
      )}
      {hasChanges && writerId && (
        <Button
          disabled={isBusy}
          title="O agente lê as mudanças e escreve o título e a descrição. Você edita antes de commitar."
          onClick={() => suggest.mutate(writerId, { onSuccess: setMessage })}
        >
          {suggest.isPending ? "Escrevendo…" : "✦ Gerar com IA"}
        </Button>
      )}
      {hasChanges && (
        <Button type="submit" variant="primary" disabled={isBusy || message.trim() === "" || chosen.length === 0}>
          {chosen.length === files.length ? "Commitar tudo" : `Commitar ${chosen.length} de ${files.length}`}
        </Button>
      )}
      <div className="git-sync">
        <Button disabled={isBusy} onClick={() => pull.mutate()}>
          {pull.isPending ? "Baixando…" : "Pull"}
        </Button>
        <Button disabled={isBusy} onClick={() => push.mutate()}>
          {push.isPending ? "Enviando…" : "Push"}
        </Button>
      </div>
      {error && <Notice variant="error">{error.message}</Notice>}
      {push.isSuccess && !error && <p className="review-note">Push feito.</p>}
      {pull.isSuccess && !error && <p className="review-note">Pull feito.</p>}
    </form>
  );
}
