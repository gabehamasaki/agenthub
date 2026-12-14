import { invoke } from "@tauri-apps/api/core";

const MESSAGES: Record<string, string> = {
  blankProjectName: "Dê um nome ao projeto.",
  relativePath: "Informe o caminho completo da pasta.",
  directoryNotFound: "Essa pasta não existe. Confira o caminho.",
  directoryInUse: "Já existe um projeto nessa pasta.",
  projectNotFound: "Esse projeto não existe mais.",
  blankAgentName: "Dê um nome ao guaxinim.",
  blankRoleTitle: "Informe o cargo.",
  blankTeamName: "Dê um nome ao time.",
  teamNotFound: "Esse time não existe mais.",
  teamIsWorking:
    "O time ainda tem tarefas abertas nesta sala. Espere terminarem ou cancele antes de trocar.",
  agentOutsideProject: "Esse guaxinim não faz parte do time deste projeto.",
  managerOutsideTeam: "O gestor precisa ser do mesmo time.",
  reportingCycle: "Esse gestor já responde a este guaxinim. Escolha outro.",
  contextLimitTooLow: "O limite de contexto precisa ser de pelo menos 80 mil tokens.",
  agentNotFound: "Esse guaxinim não existe mais.",
  blankDescription: "Escreva o que o guaxinim deve fazer.",
  taskNotFound: "Essa tarefa não existe mais.",
  taskAlreadyFinished: "Essa tarefa já terminou.",
  permissionNotFound: "Esse pedido já foi respondido ou cancelado.",
  programNotFound: "A CLI não está instalada.",
  loginRequired: "Você não está logado nesta CLI.",
  modelUnavailable: "A CLI não oferece mais o modelo escolhido.",
  alreadyScanning: "Este projeto já está sendo lido.",
  unreadableDirectory: "Não consegui ler a pasta do projeto. Confira se ela ainda existe.",
  documentNotFound: "Esse documento não existe mais neste projeto.",
  documentNotAllowed: "O leitor só abre arquivos .md de dentro da pasta do projeto.",
  documentTooLarge: "Esse documento passa de 1 MB, grande demais para o leitor.",
  unreadableDocument: "Não consegui ler esse documento. Confira as permissões do arquivo.",
  scanLimitReached: "A CLI atingiu o limite antes de terminar. Tente com a outra ou mais tarde.",
  invalidProposal: "O agente não devolveu um time válido. Tente de novo ou monte à mão.",
  cliFailure: "A CLI não respondeu como esperado. Tente de novo.",
  loginNotStarted: "Esse login expirou. Clique em Entrar para gerar outro link.",
  loginRejected: "O código está incompleto ou não foi aceito. Clique em Entrar para gerar outro link.",
};

function toError(cause: unknown): Error {
  if (typeof cause !== "object" || cause === null || !("code" in cause)) {
    return new Error(`Falha inesperada: ${String(cause)}`, { cause });
  }
  const { code, detail } = cause as { code: string; detail: string };
  return new Error(MESSAGES[code] ?? `Falha ao acessar os dados: ${detail}`, { cause });
}

export function hasErrorCode(error: Error | null, code: string): boolean {
  const cause = error?.cause;
  return typeof cause === "object" && cause !== null && "code" in cause && cause.code === code;
}

export async function callCommand<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (cause) {
    throw toError(cause);
  }
}
