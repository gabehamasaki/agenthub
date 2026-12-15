import { useState } from "react";
import { useAttachDocument, useAttachments } from "../api/work-items";

interface AttachmentsProps {
  workItemId: string;
  people: { id: string; name: string }[];
}

export function Attachments({ workItemId, people }: AttachmentsProps) {
  const attachments = useAttachments(workItemId);
  const attach = useAttachDocument(workItemId);
  const [name, setName] = useState("");
  const [content, setContent] = useState("");
  const documents = attachments.data ?? [];

  return (
    <section className="attachments" aria-label="Anexos">
      <h3>Anexos {documents.length > 0 && <small>{documents.length}</small>}</h3>
      {attachments.error && <p className="error">{attachments.error.message}</p>}
      {documents.length === 0 && <p className="board-empty">Nenhum documento anexado, como um PRD ou um TDD.</p>}
      {documents.map((document) => (
        <details key={document.id} className="attachment">
          <summary>
            {document.name}
            <small> · {people.find(({ id }) => id === document.authorId)?.name ?? "você"}</small>
          </summary>
          <pre>{document.content}</pre>
        </details>
      ))}
      <form
        className="form"
        onSubmit={(event) => {
          event.preventDefault();
          attach.mutate(
            { name, content },
            {
              onSuccess: () => {
                setName("");
                setContent("");
              },
            },
          );
        }}
      >
        <label>
          Nome do documento
          <input value={name} onChange={(event) => setName(event.target.value)} placeholder="PRD" />
        </label>
        <label>
          Conteúdo (Markdown)
          <textarea rows={4} value={content} onChange={(event) => setContent(event.target.value)} />
        </label>
        {attach.error && <p className="error">{attach.error.message}</p>}
        <button type="submit" className="button" disabled={attach.isPending}>
          Anexar
        </button>
      </form>
    </section>
  );
}
