import { Button } from "hamasakis-ui/button";
import { Notice } from "hamasakis-ui/notice";
import { Select } from "hamasakis-ui/select";
import { Window } from "hamasakis-ui/window";
import { useState } from "react";
import { reviewMessage } from "../utils/review-message";
import { type ChangedFile, type ReviewComment, useFileDiff, useMarkdownFile, useProjectChanges, useReviewComments } from "../api/review";
import { Markdown } from "../../../components/markdown";
import { PixelIcon } from "../../../components/pixel-icon";
import { GitActions } from "./git-actions";
import { HunkDiff } from "./hunk-diff";

const KIND_LABELS = { added: "novo", modified: "alterado", deleted: "apagado" };
const KIND_LETTERS = { added: "N", modified: "M", deleted: "D" };

function splitPath(path: string) {
  const end = path.lastIndexOf("/");
  return { folder: path.slice(0, Math.max(end, 0)), name: path.slice(end + 1) };
}

export interface Reviewer {
  id: string;
  name: string;
  roleTitle: string;
}

interface ReviewPageProps {
  projectId: string;
  /** Who can receive the review. */
  people: Reviewer[];
  onSend: (agentId: string, message: string) => void;
  isSending: boolean;
  sendError?: string;
}

/** What the agents changed in the project since the last commit, file by file. */
export function ReviewPage({ projectId, people, onSend, isSending, sendError }: ReviewPageProps) {
  const changes = useProjectChanges(projectId);
  const comments = useReviewComments(projectId);
  const [reviewerId, setReviewerId] = useState<string | null>(null);
  const reviewer = people.find(({ id }) => id === reviewerId) ?? people[0];
  const openComments = (comments.data ?? []).filter((comment) => !comment.isResolved);
  const [chosen, setChosen] = useState<string | null>(null);
  const files = changes.data ?? [];
  const open = files.find(({ path }) => path === chosen) ?? files[0];

  if (changes.error) return <main className="reader"><Notice variant="error">{changes.error.message}</Notice></main>;
  if (changes.data === null) {
    return (
      <main className="reader">
        <Window className="review-empty">
          <p>
          A pasta deste projeto não é um repositório git, então não há como saber o que mudou. Rode
          <code> git init </code> nela para começar a acompanhar.
          </p>
        </Window>
      </main>
    );
  }
  if (changes.data && files.length === 0) {
    return (
      <main className="reader">
        <Window className="review-empty">
          <p>Nenhuma mudança desde o último commit. Quando um guaxinim mexer no código, ela aparece aqui.</p>
        </Window>
        <Window className="document-list">
          <GitActions projectId={projectId} files={[]} />
        </Window>
      </main>
    );
  }

  return (
    <main className="reader">
      <Window
        title={files.length === 1 ? "1 arquivo alterado" : `${files.length} arquivos alterados`}
        className="document-list"
      >
        {openComments.length > 0 && reviewer && (
          <form
            className="review-send"
            onSubmit={(event) => {
              event.preventDefault();
              onSend(reviewer.id, reviewMessage(openComments));
            }}
          >
            <label>
              <span>Enviar para</span>
              <Select
                value={reviewer.id}
                onValueChange={setReviewerId}
                options={people.map(({ id, name, roleTitle }) => ({ value: id, label: `${name}, ${roleTitle}` }))}
              />
            </label>
            <Button type="submit" variant="primary" disabled={isSending}>
              {openComments.length === 1 ? "Enviar 1 comentário" : `Enviar ${openComments.length} comentários`}
            </Button>
            {sendError && <Notice variant="error">{sendError}</Notice>}
          </form>
        )}
        <ul>
          {files.map((file) => (
            <FileItem key={file.path} file={file} count={countOpen(comments.data, file.path)} isOpen={file === open} onOpen={() => setChosen(file.path)} />
          ))}
        </ul>
        <GitActions projectId={projectId} files={files} writerId={reviewer?.id} />
      </Window>
      {open && <FileDiffView
          key={open.path}
          projectId={projectId}
          file={open}
          comments={(comments.data ?? []).filter(({ path }) => path === open.path)}
        />}
    </main>
  );
}

function countOpen(comments: ReviewComment[] | undefined, path: string) {
  return (comments ?? []).filter((comment) => comment.path === path && !comment.isResolved).length;
}

interface FileItemProps {
  file: ChangedFile;
  count: number;
  isOpen: boolean;
  onOpen: () => void;
}

function FileItem({ file, count, isOpen, onOpen }: FileItemProps) {
  const { folder, name } = splitPath(file.path);
  return (
    <li>
      <button type="button" aria-current={isOpen ? "true" : undefined} title={file.path} onClick={onOpen}>
        <span className="file-name">
          <b className="file-kind" data-kind={file.kind} title={KIND_LABELS[file.kind]} aria-label={KIND_LABELS[file.kind]}>
            {KIND_LETTERS[file.kind]}
          </b>
          <strong>{name}</strong>
        </span>
        <small>{folder || "Raiz do projeto"}</small>
        <LineCount file={file} />
        <ChangeBar file={file} />
        {count > 0 && <span className="line-count">{count === 1 ? "1 comentário" : `${count} comentários`}</span>}
      </button>
    </li>
  );
}

/** Five blocks, as many green as the share of added lines, like the bar of a pull request. */
function ChangeBar({ file }: { file: ChangedFile }) {
  const total = (file.added ?? 0) + (file.removed ?? 0);
  if (file.added === null || total === 0) return null;
  const green = Math.round((file.added / total) * 5);
  return (
    <span className="change-bar" aria-hidden="true">
      {[0, 1, 2, 3, 4].map((index) => (
        <i key={index} data-kind={index < green ? "added" : "removed"} />
      ))}
    </span>
  );
}

function LineCount({ file }: { file: ChangedFile }) {
  if (file.added === null || file.removed === null) return <span className="line-count">{KIND_LABELS[file.kind]}, binário</span>;
  return (
    <span className="line-count">
      {file.kind !== "modified" && `${KIND_LABELS[file.kind]} `}
      <ins>+{file.added}</ins> <del>-{file.removed}</del>
    </span>
  );
}

function FileDiffView({ projectId, file, comments }: { projectId: string; file: ChangedFile; comments: ReviewComment[] }) {
  const diff = useFileDiff(projectId, file.path);
  const [isPreview, setIsPreview] = useState(false);
  const canPreview = /\.md$/i.test(file.path) && file.kind !== "deleted";
  const markdown = useMarkdownFile(projectId, file.path, canPreview && isPreview);
  const error = isPreview ? markdown.error : diff.error;

  return (
    <Window
      aria-label={file.path}
      tabIndex={0}
      className="review-file"
      title={
        <span className="flex items-center justify-between gap-3">
          <span className="min-w-0 truncate" title={file.path}>
            {file.path}
          </span>
          {canPreview && (
            <Button
              type="button"
              size="sm"
              variant={isPreview ? "primary" : "default"}
              className="flex shrink-0 items-center gap-1.5"
              aria-pressed={isPreview}
              title={isPreview ? "Voltar para o texto com as mudanças" : "Ver o markdown renderizado"}
              onClick={() => setIsPreview((current) => !current)}
            >
              <PixelIcon name="eye" />
              Prévia
            </Button>
          )}
        </span>
      }
    >
      <div className="-mx-3.5 -mb-3.5 min-w-0">
        {error && <Notice variant="error">{error.message}</Notice>}
        {isPreview && markdown.data !== undefined && (
          <div className="review-preview">
            <Markdown text={markdown.data} onOpenDocument={() => {}} stripsHtml />
          </div>
        )}
        {!isPreview && diff.data && (
          <HunkDiff projectId={projectId} path={file.path} text={diff.data.text} truncated={diff.data.truncated} comments={comments} />
        )}
      </div>
    </Window>
  );
}
