import { useState } from "react";
import { useAddComment, useComments } from "../api/work-items";

interface CommentsProps {
  workItemId: string;
  people: { id: string; name: string }[];
}

export function Comments({ workItemId, people }: CommentsProps) {
  const comments = useComments(workItemId);
  const add = useAddComment(workItemId);
  const [body, setBody] = useState("");
  const list = comments.data ?? [];

  return (
    <section className="comments" aria-label="Comentários">
      <h3>Comentários {list.length > 0 && <small>{list.length}</small>}</h3>
      {comments.error && <p className="error">{comments.error.message}</p>}
      {list.length === 0 && (
        <p className="board-empty">Nenhum comentário ainda. Quem resolver o card conta aqui o que fez.</p>
      )}
      {list.map((comment) => (
        <article key={comment.id} className="comment">
          <small>
            <strong>{people.find(({ id }) => id === comment.authorId)?.name ?? "você"}</strong>
            {" · "}
            {new Date(comment.createdAt).toLocaleString("pt-BR", {
              day: "2-digit",
              month: "2-digit",
              hour: "2-digit",
              minute: "2-digit",
            })}
          </small>
          <p>{comment.body}</p>
        </article>
      ))}
      <form
        className="form"
        onSubmit={(event) => {
          event.preventDefault();
          add.mutate(body, { onSuccess: () => setBody("") });
        }}
      >
        <label>
          Novo comentário
          <textarea rows={3} value={body} onChange={(event) => setBody(event.target.value)} />
        </label>
        {add.error && <p className="error">{add.error.message}</p>}
        <button type="submit" className="button" disabled={add.isPending}>
          Comentar
        </button>
      </form>
    </section>
  );
}
