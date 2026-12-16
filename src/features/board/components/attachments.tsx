import { Button } from "hamasakis-ui/button";
import { Field, Form, Input, Textarea } from "hamasakis-ui/form";
import { Notice } from "hamasakis-ui/notice";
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
      {attachments.error && <Notice variant="error">{attachments.error.message}</Notice>}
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
      <Form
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
        <Field label="Nome do documento">
          <Input value={name} onChange={(event) => setName(event.target.value)} placeholder="PRD" />
        </Field>
        <Field label="Conteúdo (Markdown)">
          <Textarea rows={4} value={content} onChange={(event) => setContent(event.target.value)} />
        </Field>
        {attach.error && <Notice variant="error">{attach.error.message}</Notice>}
        <Button type="submit" className="self-start" disabled={attach.isPending}>
          Anexar
        </Button>
      </Form>
    </section>
  );
}
