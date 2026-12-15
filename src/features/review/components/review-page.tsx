import { useState } from "react";
import { type ChangedFile, useFileDiff, useProjectChanges } from "../api/review";
import { HunkDiff } from "./hunk-diff";

const KIND_LABELS = { added: "novo", modified: "alterado", deleted: "apagado" };

function splitPath(path: string) {
  const end = path.lastIndexOf("/");
  return { folder: path.slice(0, Math.max(end, 0)), name: path.slice(end + 1) };
}

/** What the agents changed in the project since the last commit, file by file. */
export function ReviewPage({ projectId }: { projectId: string }) {
  const changes = useProjectChanges(projectId);
  const [chosen, setChosen] = useState<string | null>(null);
  const files = changes.data ?? [];
  const open = files.find(({ path }) => path === chosen) ?? files[0];

  if (changes.error) return <main className="reader"><p className="error">{changes.error.message}</p></main>;
  if (changes.data === null) {
    return (
      <main className="reader">
        <p className="window review-empty">
          A pasta deste projeto não é um repositório git, então não há como saber o que mudou. Rode
          <code> git init </code> nela para começar a acompanhar.
        </p>
      </main>
    );
  }
  if (changes.data && files.length === 0) {
    return (
      <main className="reader">
        <p className="window review-empty">Nenhuma mudança desde o último commit. Quando um guaxinim mexer no código, ela aparece aqui.</p>
      </main>
    );
  }

  return (
    <main className="reader">
      <aside className="window document-list">
        <h2 className="window-title">
          {files.length === 1 ? "1 arquivo alterado" : `${files.length} arquivos alterados`}
        </h2>
        <ul>
          {files.map((file) => (
            <FileItem key={file.path} file={file} isOpen={file === open} onOpen={() => setChosen(file.path)} />
          ))}
        </ul>
      </aside>
      {open && <FileDiffView key={open.path} projectId={projectId} file={open} />}
    </main>
  );
}

interface FileItemProps {
  file: ChangedFile;
  isOpen: boolean;
  onOpen: () => void;
}

function FileItem({ file, isOpen, onOpen }: FileItemProps) {
  const { folder, name } = splitPath(file.path);
  return (
    <li>
      <button type="button" aria-current={isOpen ? "true" : undefined} title={file.path} onClick={onOpen}>
        <strong>{name}</strong>
        <small>{folder || "Raiz do projeto"}</small>
        <LineCount file={file} />
      </button>
    </li>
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

function FileDiffView({ projectId, file }: { projectId: string; file: ChangedFile }) {
  const diff = useFileDiff(projectId, file.path);

  return (
    <article className="window review-file" aria-label={file.path} tabIndex={0}>
      <h2 className="window-title" title={file.path}>
        {file.path}
      </h2>
      {diff.error && <p className="error">{diff.error.message}</p>}
      {diff.data && <HunkDiff text={diff.data.text} truncated={diff.data.truncated} />}
    </article>
  );
}
