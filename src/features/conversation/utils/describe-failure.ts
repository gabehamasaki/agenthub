import type { TaskFailure } from "../types/conversation";

/** In one plain sentence, for a notification or a summary. */
export function describeFailure(failure: TaskFailure): string {
  switch (failure.code) {
    case "interrupted":
      return "O AgentHub foi fechado antes de a tarefa terminar.";
    case "refused":
      return "O modelo se recusou a continuar.";
    case "limitReached":
      return "A CLI atingiu um limite de uso.";
    case "programNotFound":
      return "A CLI não está instalada.";
    case "loginRequired":
      return "A CLI pede login.";
    case "modelUnavailable":
      return `A CLI não oferece mais “${failure.detail}”.`;
    case "unexpected":
      return `A CLI parou com um erro: ${failure.detail}`;
  }
}
