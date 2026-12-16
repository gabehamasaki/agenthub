import { Notice } from "hamasakis-ui/notice";
import { Window } from "hamasakis-ui/window";
import type { ReactNode } from "react";
import { Markdown } from "../../../components/markdown";
import { useDocument, useDocumentEvents, useDocuments } from "../api/documents";
import { frontmatterAsCode } from "../utils/frontmatter";

interface DocumentReaderProps {
  projectId: string;
  /** Null until the user picks one. */
  path: string | null;
  onOpen: (path: string) => void;
  /** Shown while the project has no README. */
  missingReadme: ReactNode;
  /** Receives the path as it was written in the open document. */
  onFollow: (path: string, folder: string) => void;
}

function splitPath(path: string) {
  const end = path.lastIndexOf("/");
  return { folder: path.slice(0, Math.max(end, 0)), name: path.slice(end + 1) };
}

export function DocumentReader({
  projectId,
  path,
  onOpen,
  missingReadme,
  onFollow,
}: DocumentReaderProps) {
  useDocumentEvents();
  const documents = useDocuments(projectId);
  const paths = documents.data ?? [];
  const readme = paths.find((item) => item.toLowerCase() === "readme.md");
  const openPath = path ?? readme ?? paths[0];

  return (
    <main className="reader">
      <Window title="Documentos" className="document-list">
        {documents.error && <Notice variant="error">{documents.error.message}</Notice>}
        {documents.data && !readme && missingReadme}
        <ul>
          {paths.map((item) => {
            const { folder, name } = splitPath(item);
            return (
              <li key={item}>
                <button
                  type="button"
                  aria-current={item === openPath ? "true" : undefined}
                  title={item}
                  onClick={() => onOpen(item)}
                >
                  <strong>{name}</strong>
                  <small>{folder || "Pasta do projeto"}</small>
                </button>
              </li>
            );
          })}
        </ul>
      </Window>
      {openPath && <Paper key={openPath} projectId={projectId} path={openPath} onFollow={onFollow} />}
    </main>
  );
}

interface PaperProps {
  projectId: string;
  path: string;
  onFollow: (path: string, folder: string) => void;
}

function Paper({ projectId, path, onFollow }: PaperProps) {
  const document = useDocument(projectId, path);

  return (
    <Window className="paper" aria-label={path} tabIndex={0}>
      {document.error && (
        <Notice variant="error">
          {path}: {document.error.message}
        </Notice>
      )}
      {document.data?.trim() === "" && <p className="hint">Este documento está vazio.</p>}
      {document.data && (
        <Markdown
          text={frontmatterAsCode(document.data)}
          stripsHtml
          onOpenDocument={(link) => onFollow(link, splitPath(path).folder)}
        />
      )}
    </Window>
  );
}
