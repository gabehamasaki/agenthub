import { invoke } from "@tauri-apps/api/core";

const MESSAGES: Record<string, string> = {
  blankProjectName: "Dê um nome ao projeto.",
  relativePath: "Informe o caminho completo da pasta.",
  directoryNotFound: "Essa pasta não existe. Confira o caminho.",
  directoryInUse: "Já existe um projeto nessa pasta.",
  projectNotFound: "Esse projeto não existe mais.",
  blankAgentName: "Dê um nome ao guaxinim.",
  blankRoleTitle: "Informe o cargo.",
  managerOutsideProject: "O gestor precisa ser do mesmo projeto.",
  reportingCycle: "Esse gestor já responde a este guaxinim. Escolha outro.",
  contextLimitTooLow: "O limite de contexto precisa ser de pelo menos 80 mil tokens.",
  agentNotFound: "Esse guaxinim não existe mais.",
  blankDescription: "Escreva o que o guaxinim deve fazer.",
  taskNotFound: "Essa tarefa não existe mais.",
  taskAlreadyFinished: "Essa tarefa já terminou.",
  permissionNotFound: "Esse pedido já foi respondido ou cancelado.",
};

function toError(cause: unknown): Error {
  if (typeof cause !== "object" || cause === null || !("code" in cause)) {
    return new Error(`Falha inesperada: ${String(cause)}`, { cause });
  }
  const { code, detail } = cause as { code: string; detail: string };
  return new Error(MESSAGES[code] ?? `Falha ao acessar os dados: ${detail}`, { cause });
}

export async function callCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    throw toError(cause);
  }
}
