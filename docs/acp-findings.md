# Achados do protótipo ACP

Testado em 2026-12-14 com `claude-agent-acp` 0.117.1 (Claude Code 2.1.346) e `agy` 1.5.24, protocolo v1, via stdio.

| Capacidade | Claude | Antigravity |
|---|---|---|
| Usa o login já existente | sim | sim |
| Texto em streaming e eventos de ferramenta | sim | sim |
| MCP injetado em `session/new`, com token por variável de ambiente | sim | sim |
| Permissão negada impede a ação (comando e arquivo) | sim, no modo `default` | sim, no modo `default`, fora de `/tmp` |
| `session/cancel` encerra com `cancelled` e a sessão continua utilizável | sim | sim |
| `session/resume` em um processo novo mantém o contexto | sim | sim |

## O que o runtime precisa fazer

- **Forçar o modo manual.** O Claude abriu a sessão em `auto`, sem perguntar nada. Chamar `session/set_mode` com `default` logo após `session/new`, nos dois.
- **Instruções do cargo** vão no `session/new`, em formatos diferentes:
  - Claude: `systemPrompt: { mode: "append", content: [{ type: "text", text }] }`
  - Antigravity: `_meta: { antigravity: { systemPrompt: { append: text } } }`. O formato do Claude é ignorado sem erro.
- **Ferramentas MCP próprias.** As duas CLIs pedem permissão para elas, e cada uma diz o nome num lugar: o Claude em `_meta.claudeCode.toolName` (`mcp__agenthub__<ferramenta>`, lido no código do adaptador); o Antigravity 1.5.24 manda `name: "call_mcp_tool"` e o nome em `rawInput.ServerName` e `rawInput.ToolName`. O app aprova só as ferramentas dele.
  - O Antigravity lê a descrição das ferramentas em arquivos que ele mesmo grava em `~/.gemini/antigravity-cli/mcp/<servidor>/`, sem pedir permissão.
  - Um servidor MCP simples (com `initialize`) atende os dois. Clientes da versão 2026-07-28 do MCP perguntam `server/discover` antes e, com erro, voltam ao `initialize`.
- **Opções de permissão variam.** O Claude oferece `allow_always` em alguns casos; o Antigravity só ofereceu `allow_once` e `reject_once`. A tela deve mostrar as opções recebidas.
- **Títulos de ferramenta** podem faltar em `tool_call_update`. Guardar o último título por `toolCallId`.
- **Notificações extras** (`quota/status_update`, `auth/status_update`) devem ser ignoradas sem erro.
- **Uso de contexto.** Os dois mandam `usage_update` com `used` e `size`. O Antigravity envia `used: 0` primeiro; ignorar.
- **Tokens gastos.** O Claude (adaptador 0.117.1) manda, na resposta de cada `session/prompt`, `_meta.quota.model_usage`: tokens do turno por modelo (input, output, cache read como `cachedInputTokens`, cache write), subagentes incluídos. O `usage_update` traz também `cost`, o custo acumulado da sessão em USD. O Antigravity não foi conferido; o app lê o `usage` do protocolo, se vier, e o põe no modelo do agente.
- **Um processo por turno.** Abrir o processo e retomar a sessão leva de 1 a 1,5 s. Como o processo morre no fim do turno, comandos em segundo plano morreriam junto: o Claude roda com `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`, e aí executa em primeiro plano.
- **Pasta do processo.** O Antigravity descreve arquivos relativos à pasta onde o processo nasceu, não ao `cwd` da sessão. Iniciar o processo na pasta do projeto.
- **Sessão inexistente** ao retomar: erro `-32002` no Claude e `-32603` no Antigravity.
- **Permissão negada encerra o turno do Antigravity**, com `end_turn` e sem texto. Para só ler, pedir no texto que não use o terminal. Sem terminal ele não lista pastas e chuta nomes de arquivo: mandar a lista pronta.
- **Limites do plano.** O Claude responde `quota/status` (janelas `five_hour` e `seven_day`, com percentual **usado**), mas só com uma sessão aberta, que não precisa de mensagem. A primeira resposta pode ser um valor antigo que a CLI guardou: ler de novo 2 s depois. O Antigravity não tem isso no ACP; `agy usage --json` traz a fração **restante** por grupo de modelos. Nenhum dos dois gasta tokens.
- **Frequência dos limites.** Com a conexão aberta, `quota/status` responde em 2 ms, mas o número só mudou a cada 60 s: a CLI guarda o valor nesse intervalo. Já `agy usage --json` abre um processo e leva cerca de 3 s.
- **Modelo e esforço.** São opções da sessão (`session/set_config_option`), com categorias `model` e `thought_level`; os ids mudam de uma CLI para a outra. Os níveis dependem do modelo e só aparecem depois de escolhê-lo. Valor inválido: erro `-32602`.
  - Ao retomar um chat, o Antigravity volta ao modelo padrão. O Claude mantém o último usado (lido no código do adaptador), e `session/options` informa o padrão de um chat novo.
  - Uma sessão do Antigravity sem nenhuma mensagem fica no histórico do usuário como "(untitled)", mesmo após `session/close`. Para listar modelos, usar `agy models`, que imprime uma linha por modelo e nível. No Claude, a sessão sem mensagens não é gravada.
- **Login.** `claude-agent-acp --cli auth login --claudeai` e `agy acp --login` imprimem um link e leem o código pela entrada padrão, sem terminal. Com código incompleto, o Claude reclama e pergunta de novo em vez de encerrar. O adaptador abre um segundo processo: encerrar o grupo inteiro. Deslogado, o Claude ainda abre sessão; conferir com `auth/status`.
- **Navegador no WSL.** As CLIs não o encontram sem `xdg-open`, então o app abre o link.
- **Visitantes.** Sessões abertas pelo adaptador aparecem em `claude agents --json` como `interactive`. Filtrar pelo `sessionId`.

## Cuidados

- No modo `default`, o Claude Code executa sem perguntar os comandos que considera inofensivos (ex.: `sleep`). Comandos que alteram arquivos geram pedido.
- O Antigravity grava arquivos em `/tmp` sem pedir permissão. Não usar `/tmp` como pasta de projeto nem para testar permissões.
- Regras de permissão que o usuário já salvou em cada CLI continuam valendo: o que está liberado lá não gera pedido no app.
- O primeiro turno do Claude carregou cerca de 62 mil tokens de contexto antes de qualquer trabalho. Cada agente Claude novo paga esse custo.

- O Claude Code grava memória própria em `~/.claude/projects/<pasta>/memory`, sem pedir permissão. Ela vale para a pasta: todos os agentes Claude do projeto, e as sessões que o usuário abre ali, leem as mesmas anotações.
- Ignorar as configurações globais do usuário (`settingSources`) reduziria o contexto inicial do Claude de 41 para 34 mil tokens, mas o agente perderia o `CLAUDE.md` global. Não adotado.

## Não verificado

- Como o uso pelo adaptador é cobrado na conta Claude. Indício: ele informa as janelas de 5 horas e semanal do plano, o que sugere uso da assinatura.
- O pedido de permissão do Claude para as ferramentas do app, com um agente real. O formato foi lido no código do adaptador e testado com a CLI falsa.
