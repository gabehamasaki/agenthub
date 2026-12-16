import { invoke } from "@tauri-apps/api/core";

const MESSAGES: Record<string, string> = {
  blankProjectName: "Dê um nome ao projeto.",
  relativePath: "Informe o caminho completo da pasta.",
  directoryNotFound: "Essa pasta não existe. Confira o caminho.",
  directoryInUse: "Já existe um projeto nessa pasta.",
  projectNotFound: "Esse projeto não existe mais.",
  blankMemoryTitle: "Dê um título à nota.",
  blankMemoryText: "Escreva o texto da nota.",
  invalidSkillName: "O nome da skill só tem letras minúsculas, números e hífen, porque você a chama com /nome.",
  blankSkillDescription: "Diga quando usar a skill, para os guaxinins saberem escolher.",
  blankSkillSteps: "Escreva os passos da skill.",
  skillNameTaken: "Já existe uma skill do app com esse nome. Escolha outro.",
  blankComment: "Escreva o comentário.",
  blankAttachmentName: "Dê um nome ao documento.",
  invalidCommentLines: "Essas linhas não são válidas para um comentário.",
  reviewCommentNotFound: "Esse comentário não existe mais.",
  homeNotFound: "Não encontrei a sua pasta de usuário, onde as CLIs guardam o que foi instalado.",
  blankAgentName: "Dê um nome ao guaxinim.",
  ceoAlreadyExists: "A empresa já tem um CEO. Abra o AgentHub de novo para vê-lo.",
  blankRoleTitle: "Informe o cargo.",
  blankTeamName: "Dê um nome ao time.",
  teamNotFound: "Esse time não existe mais.",
  teamIsWorking:
    "O time atual ainda tem tarefas abertas nesta sala. Espere terminarem ou cancele antes de trocar de time.",
  agentOutsideProject: "Esse guaxinim não faz parte do time deste projeto.",
  managerOutsideTeam: "O gestor precisa ser do mesmo time.",
  reportingCycle: "Esse gestor já responde a este guaxinim. Escolha outro.",
  agentNotFound: "Esse guaxinim não existe mais.",
  notGodot: "Esse caminho não abre como um Godot. Aponte para o executável do Godot 4 (no Windows, o _console.exe).",
  pluginNotFound: "Esse plugin não existe mais.",
  blankDescription: "Escreva o que o guaxinim deve fazer.",
  blankReport: "O relatório não pode ficar vazio.",
  taskNotFound: "Essa tarefa não existe mais.",
  taskAlreadyFinished: "Essa tarefa já terminou.",
  agentBusy: "O guaxinim está trabalhando. Espere terminar ou pare a tarefa para limpar o chat.",
  permissionNotFound: "Esse pedido já foi respondido ou cancelado.",
  delegationRefused: "Essa tarefa não pôde ser repassada.",
  programNotFound: "A CLI não está instalada.",
  installFailed: "A instalação não terminou. Confira a internet e tente de novo.",
  loginRequired: "Você não está logado nesta CLI.",
  modelUnavailable: "A CLI não oferece mais o modelo escolhido.",
  usageLimit: "A CLI atingiu o limite de uso do plano. Confira o painel Planos.",
  unreadableDirectory: "Não consegui ler a pasta do projeto. Confira se ela ainda existe.",
  gitFailure: "Não consegui usar o Git. Confira se ele está instalado.",
  invalidRepositoryUrl: "Esse endereço não parece de um repositório Git.",
  blankCommitMessage: "Escreva a mensagem do commit.",
  noFilesChosen: "Marque pelo menos um arquivo para commitar.",
  invalidCommitPath: "Um dos arquivos escolhidos não está dentro da pasta do projeto.",
  protectedFiles: "Esse commit mexe em arquivos protegidos pelo projeto. Desmarque-os e tente de novo.",
  selfDependency: "Um card não pode esperar por ele mesmo.",
  dependencyCycle: "Essa dependência faria os cards esperarem uns pelos outros.",
  invalidDagProposal: "O grafo de cards tem um problema (chave ou dependência repetida, dependência que não existe ou ciclo).",
  blankDagTitle: "Dê um título a todos os cards.",
  blankPlaybookSubject: "Diga sobre o quê é o playbook.",
  unknownPlaybook: "Esse playbook não existe.",
  runNotFound: "Essa execução não existe mais.",
  runWrongStatus: "Essa execução não está num estado que permita isso.",
  invalidAutonomyMode: "Esse modo de autonomia não existe.",
  verificationFailure: "Não consegui rodar as verificações antes do merge.",
  runWithoutWorkspace: "Essa execução não tem uma área de trabalho própria.",
  workspaceFailure: "Não consegui preparar a área de trabalho isolada. Confira o Git e o espaço em disco.",
  noCommitMessage: "O agente não conseguiu escrever a mensagem. Tente de novo ou escreva você mesmo.",
  cloneFailed: "Não consegui clonar o repositório. Confira o endereço, o acesso e se a pasta de destino já não existe.",
  documentNotFound: "Esse documento não existe mais neste projeto.",
  documentNotAllowed: "O leitor só abre arquivos .md de dentro da pasta do projeto.",
  documentTooLarge: "Esse documento passa de 1 MB, grande demais para o leitor.",
  unreadableDocument: "Não consegui ler esse documento. Confira as permissões do arquivo.",
  blankProjectKind: "Diga que tipo de projeto é este.",
  blankPrompt: "O texto não pode ficar vazio. Para voltar ao original, use Restaurar padrão.",
  promptNotFound: "Esse prompt não existe mais.",
  invalidProposal: "Alguém da proposta responde a um guaxinim que não está nela nem no time. Confira os gestores.",
  cliFailure: "A CLI não respondeu como esperado. Tente de novo.",
  loginNotStarted: "Esse login expirou. Clique em Entrar para gerar outro link.",
  voiceDownloadFailed: "O download da voz falhou. Confira a internet e tente de novo.",
  voiceNotInstalled: "A voz ainda não foi baixada.",
  voiceUnsupported: "Por enquanto, a leitura em voz alta só funciona no Linux e no Windows.",
  voiceFailed: "O motor de voz falhou. Tente de novo.",
  nothingHeard: "Não ouvi nenhuma palavra. Fale mais perto do microfone e tente de novo.",
  invalidAudio: "A gravação veio num formato que o app não lê.",
  blankText: "Não há texto para ler.",
  updateFailed: "A atualização não terminou. Confira a internet e tente de novo.",
  noUpdate: "Você já está na versão mais nova.",
  notMainWindow: "Só a janela principal do AgentHub instala atualizações.",
  unsupportedImage: "Só dá para colar imagens png, jpg, gif ou webp.",
  emptyImage: "A imagem colada está vazia.",
  imageTooLarge: "A imagem é grande demais para abrir aqui (mais de 15 MB).",
  attachmentNotSaved: "Não consegui guardar a imagem colada. Confira o espaço em disco.",
  meetingNotFound: "Essa reunião não existe mais.",
  meetingClosed: "Essa reunião já foi encerrada.",
  noCeo: "A empresa ainda não tem um CEO.",
  blankMessage: "Escreva a mensagem.",
  blankMeetingTopic: "Diga a pauta da reunião.",
  noMeetingParticipants: "Chame pelo menos uma pessoa para a reunião.",
  minutesInProgress: "A ata já está sendo escrita. Aguarde o CEO terminar.",
  noMinutesToApprove: "Ainda não há ata para aprovar. Peça a ata primeiro.",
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

/** `args` is an `ArrayBuffer` for commands that take raw bytes, like a recording. */
export async function callCommand<T>(
  command: string,
  args?: Record<string, unknown> | ArrayBuffer,
  options?: { headers: Record<string, string> },
): Promise<T> {
  try {
    return await invoke<T>(command, args, options);
  } catch (cause) {
    throw toError(cause);
  }
}
